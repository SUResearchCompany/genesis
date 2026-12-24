use crate::ast::{BinaryOp, UnaryOp};
use crate::sema::*;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

pub fn emit_c(program: &TypedProgram, release: bool) -> String {
    let mut gen = CCodegen::new(program, release);
    gen.generate()
}

struct CCodegen<'a> {
    program: &'a TypedProgram,
    release: bool,
    out: String,
    indent: usize,
    active_arenas: Vec<String>,
    loop_arena_depths: Vec<usize>,
    hoisted_soas: HashSet<String>,
    address_taken: HashSet<String>,
    sroa_vec3_scopes: Vec<HashSet<String>>,
    sroa_rotor3_scopes: Vec<HashSet<String>>,
    in_kernel: bool,
    current_ensures: Vec<TypedContract>,
    current_ret_type: Type,
    temp_counter: usize,
    // v0.3 Optional GC codegen state (unused when !program.uses_gc -> 0% tax!)
    str_literals: HashMap<String, String>,
    str_literal_list: Vec<(String, String)>,
    gc_fn_has_frame: bool,
    gc_var_scopes: Vec<HashMap<String, String>>,
    gc_block_owned: Vec<Vec<String>>,
    gc_preallocated_lets: HashMap<usize, String>, // stmt_idx -> unique C name
    gc_stmt_cursor: usize,
}

impl<'a> CCodegen<'a> {
    fn new(program: &'a TypedProgram, release: bool) -> Self {
        Self {
            program,
            release,
            out: String::with_capacity(16384),
            indent: 0,
            active_arenas: Vec::new(),
            loop_arena_depths: Vec::new(),
            hoisted_soas: HashSet::new(),
            address_taken: HashSet::new(),
            sroa_vec3_scopes: Vec::new(),
            sroa_rotor3_scopes: Vec::new(),
            in_kernel: false,
            current_ensures: Vec::new(),
            current_ret_type: Type::Void,
            temp_counter: 0,
            str_literals: HashMap::new(),
            str_literal_list: Vec::new(),
            gc_fn_has_frame: false,
            gc_var_scopes: Vec::new(),
            gc_block_owned: Vec::new(),
            gc_preallocated_lets: HashMap::new(),
            gc_stmt_cursor: 0,
        }
    }

    fn next_temp(&mut self, prefix: &str) -> String {
        self.temp_counter += 1;
        format!("_gen_{}_{}", prefix, self.temp_counter)
    }

    fn push_sroa_scope(&mut self) {
        self.sroa_vec3_scopes.push(HashSet::new());
        self.sroa_rotor3_scopes.push(HashSet::new());
    }

    fn pop_sroa_scope(&mut self) {
        self.sroa_vec3_scopes.pop();
        self.sroa_rotor3_scopes.pop();
    }

    fn is_sroa_vec3(&self, name: &str) -> bool {
        self.sroa_vec3_scopes.iter().rev().any(|s| s.contains(name))
    }

    fn is_sroa_rotor3(&self, name: &str) -> bool {
        self.sroa_rotor3_scopes.iter().rev().any(|s| s.contains(name))
    }

    fn mark_sroa_vec3(&mut self, name: &str) {
        if let Some(s) = self.sroa_vec3_scopes.last_mut() {
            s.insert(name.to_string());
        }
    }

    fn mark_sroa_rotor3(&mut self, name: &str) {
        if let Some(s) = self.sroa_rotor3_scopes.last_mut() {
            s.insert(name.to_string());
        }
    }

    fn resolve_var_cname(&self, name: &str) -> String {
        for scope in self.gc_var_scopes.iter().rev() {
            if let Some(cname) = scope.get(name) {
                return cname.clone();
            }
        }
        c_ident(name)
    }

    fn push_gc_block_scope(&mut self) {
        if self.gc_fn_has_frame {
            self.gc_var_scopes.push(HashMap::new());
            self.gc_block_owned.push(Vec::new());
        }
    }

    fn pop_gc_block_scope_and_clear(&mut self) {
        if self.gc_fn_has_frame {
            self.gc_var_scopes.pop();
            if let Some(owned) = self.gc_block_owned.pop() {
                for cname in owned {
                    self.line(&format!("{} = NULL;", cname));
                }
            }
        }
    }

    fn line(&mut self, s: &str) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn generate(&mut self) -> String {
        if self.program.uses_gc {
            self.collect_all_str_literals();
        }
        self.emit_preamble();
        if self.program.uses_gc {
            self.emit_gc_runtime_header();
        }
        if self.program.uses_ui {
            self.line("struct GenStyle;");
        }
        self.emit_structs();
        if self.program.uses_gc {
            self.emit_ref_structs_and_gc_impl();
            self.emit_static_str_literals();
        }
        self.emit_soas();
        if self.program.uses_ui {
            self.emit_ui_runtime_and_styles();
        }
        self.emit_forward_decls();
        self.emit_functions();
        self.emit_entry_point();
        self.out.clone()
    }

    fn collect_all_str_literals(&mut self) {
        for f in &self.program.functions {
            for r in &f.requires {
                self.collect_strs_expr(&r.expr);
            }
            for e in &f.ensures {
                self.collect_strs_expr(&e.expr);
            }
            self.collect_strs_stmts(&f.body);
        }
    }

    fn intern_str(&mut self, s: &str) -> String {
        if let Some(id) = self.str_literals.get(s) {
            return id.clone();
        }
        let id = format!("_gen_str_{}", self.str_literal_list.len());
        self.str_literals.insert(s.to_string(), id.clone());
        self.str_literal_list.push((id.clone(), s.to_string()));
        id
    }

    fn collect_strs_stmts(&mut self, stmts: &[TypedStmt]) {
        for s in stmts {
            match &s.kind {
                TypedStmtKind::Let { value, .. }
                | TypedStmtKind::Assign { value, .. }
                | TypedStmtKind::ExprStmt { expr: value } => self.collect_strs_expr(value),
                TypedStmtKind::Return { value: Some(e) } => self.collect_strs_expr(e),
                TypedStmtKind::Assert { cond, .. } => self.collect_strs_expr(cond),
                TypedStmtKind::If {
                    cond,
                    then_body,
                    elsif_branches,
                    else_body,
                } => {
                    self.collect_strs_expr(cond);
                    self.collect_strs_stmts(then_body);
                    for (c, b) in elsif_branches {
                        self.collect_strs_expr(c);
                        self.collect_strs_stmts(b);
                    }
                    if let Some(b) = else_body {
                        self.collect_strs_stmts(b);
                    }
                }
                TypedStmtKind::While {
                    cond,
                    invariants,
                    body,
                } => {
                    self.collect_strs_expr(cond);
                    for inv in invariants {
                        self.collect_strs_expr(&inv.expr);
                    }
                    self.collect_strs_stmts(body);
                }
                TypedStmtKind::For {
                    start,
                    end,
                    invariants,
                    body,
                    ..
                } => {
                    self.collect_strs_expr(start);
                    self.collect_strs_expr(end);
                    for inv in invariants {
                        self.collect_strs_expr(&inv.expr);
                    }
                    self.collect_strs_stmts(body);
                }
                TypedStmtKind::Settle {
                    start,
                    end,
                    until,
                    invariants,
                    body,
                    ..
                } => {
                    self.collect_strs_expr(start);
                    self.collect_strs_expr(end);
                    self.collect_strs_expr(until);
                    for inv in invariants {
                        self.collect_strs_expr(&inv.expr);
                    }
                    self.collect_strs_stmts(body);
                }
                TypedStmtKind::Arena { body, .. } | TypedStmtKind::UiPanel { body, .. } => {
                    self.collect_strs_stmts(body)
                }
                _ => {}
            }
        }
    }

    fn collect_strs_expr(&mut self, e: &TypedExpr) {
        match &e.kind {
            TypedExprKind::StrLit(s) => {
                self.intern_str(s);
            }
            TypedExprKind::Unary { operand, .. } => self.collect_strs_expr(operand),
            TypedExprKind::Binary { left, right, .. } => {
                self.collect_strs_expr(left);
                self.collect_strs_expr(right);
            }
            TypedExprKind::Call { args, .. } => {
                for a in args {
                    self.collect_strs_expr(a);
                }
            }
            TypedExprKind::SoaAlloc { count, .. } => self.collect_strs_expr(count),
            TypedExprKind::FieldAccess { object, .. }
            | TypedExprKind::RefFieldAccess { object, .. }
            | TypedExprKind::CollectionLen { object, .. }
            | TypedExprKind::SoaLen { object, .. }
            | TypedExprKind::SoaColumn { object, .. } => self.collect_strs_expr(object),
            TypedExprKind::Index { object, index, .. }
            | TypedExprKind::SoaIndex { object, index, .. } => {
                self.collect_strs_expr(object);
                self.collect_strs_expr(index);
            }
            TypedExprKind::Cast { expr, .. } => self.collect_strs_expr(expr),
            _ => {}
        }
    }

    fn emit_preamble(&mut self) {
        self.out.push_str(
r#"/* Generated by Genesis Compiler v0.4 (C17 backend) */
#ifndef _CRT_SECURE_NO_WARNINGS
#define _CRT_SECURE_NO_WARNINGS
#endif
#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <string.h>

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#include <time.h>
#endif

#if defined(_MSC_VER)
#define GEN_RESTRICT __restrict
#define GEN_INLINE static __forceinline
#else
#define GEN_RESTRICT restrict
#define GEN_INLINE static inline
#endif

static int _gen_argc = 0;
static char** _gen_argv = NULL;

"#,
        );

        if self.release {
            self.out.push_str("#ifndef GEN_RELEASE\n#define GEN_RELEASE 1\n#endif\n\n");
        }

        self.out.push_str(
r#"#ifndef GEN_RELEASE
#define GEN_CONTRACT(kind, cond, msg, line) \
    do { \
        if (!(cond)) { \
            fprintf(stderr, "[Genesis %s failed] line %d: %s\n", (kind), (line), (msg)); \
            exit(1); \
        } \
    } while (0)

GEN_INLINE int64_t gen_bounds_check(int64_t idx, int32_t len, int line) {
    if (idx < 0 || idx >= (int64_t)len) {
        fprintf(stderr, "[Genesis bounds check failed] line %d: index %lld out of bounds (len=%d)\n",
                line, (long long)idx, (int)len);
        exit(1);
    }
    return idx;
}
#else
#define GEN_CONTRACT(kind, cond, msg, line) ((void)0)
#endif

/* Deterministic zero-GC chunked bump-pointer arena (64-byte SIMD aligned) */
typedef struct GenArenaChunk {
    struct GenArenaChunk* next;
    uint8_t* raw;
    uint8_t* base;
    size_t cap;
    size_t offset;
} GenArenaChunk;

typedef struct GenArena {
    GenArenaChunk* head;
} GenArena;

static void gen_arena_init(GenArena* a) {
    a->head = NULL;
}

static void* gen_arena_alloc(GenArena* a, size_t size, size_t align) {
    if (align < 64u) align = 64u;
    size_t eff_size = size == 0u ? align : size;
    size_t aligned_size = (eff_size + align - 1u) & ~(align - 1u);
    if (a->head != NULL) {
        size_t off = (a->head->offset + align - 1u) & ~(align - 1u);
        if (off + aligned_size <= a->head->cap) {
            void* ptr = a->head->base + off;
            a->head->offset = off + aligned_size;
            return ptr;
        }
    }
    size_t min_cap = 4u * 1024u * 1024u;
    size_t cap = aligned_size > min_cap ? aligned_size : min_cap;
    GenArenaChunk* c = (GenArenaChunk*)malloc(sizeof(GenArenaChunk));
    uint8_t* raw = (uint8_t*)malloc(cap + align);
    if (!c || !raw) {
        fprintf(stderr, "[Genesis runtime error] Arena allocation failed (%zu bytes)\n", cap);
        exit(1);
    }
    uintptr_t addr = (uintptr_t)raw;
    uintptr_t aligned_addr = (addr + (align - 1u)) & ~(uintptr_t)(align - 1u);
    c->raw = raw;
    c->base = (uint8_t*)aligned_addr;
    c->cap = cap;
    c->offset = aligned_size;
    c->next = a->head;
    a->head = c;
    return c->base;
}

static void gen_arena_destroy(GenArena* a) {
    GenArenaChunk* c = a->head;
    while (c != NULL) {
        GenArenaChunk* next = c->next;
        free(c->raw);
        free(c);
        c = next;
    }
    a->head = NULL;
}

static double gen_clock_ms(void) {
#ifdef _WIN32
    static LARGE_INTEGER freq = {0};
    if (freq.QuadPart == 0) {
        QueryPerformanceFrequency(&freq);
    }
    LARGE_INTEGER now;
    QueryPerformanceCounter(&now);
    return (double)now.QuadPart * 1000.0 / (double)freq.QuadPart;
#else
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec * 1000.0 + (double)ts.tv_nsec / 1e6;
#endif
}

GEN_INLINE uint8_t gen_min_u8(uint8_t a, uint8_t b) { return a < b ? a : b; }
GEN_INLINE int32_t gen_min_i32(int32_t a, int32_t b) { return a < b ? a : b; }
GEN_INLINE int64_t gen_min_i64(int64_t a, int64_t b) { return a < b ? a : b; }
GEN_INLINE uint32_t gen_min_u32(uint32_t a, uint32_t b) { return a < b ? a : b; }
GEN_INLINE uint64_t gen_min_u64(uint64_t a, uint64_t b) { return a < b ? a : b; }
GEN_INLINE float gen_min_f32(float a, float b) { return a < b ? a : b; }
GEN_INLINE double gen_min_f64(double a, double b) { return a < b ? a : b; }

GEN_INLINE uint8_t gen_max_u8(uint8_t a, uint8_t b) { return a > b ? a : b; }
GEN_INLINE int32_t gen_max_i32(int32_t a, int32_t b) { return a > b ? a : b; }
GEN_INLINE int64_t gen_max_i64(int64_t a, int64_t b) { return a > b ? a : b; }
GEN_INLINE uint32_t gen_max_u32(uint32_t a, uint32_t b) { return a > b ? a : b; }
GEN_INLINE uint64_t gen_max_u64(uint64_t a, uint64_t b) { return a > b ? a : b; }
GEN_INLINE float gen_max_f32(float a, float b) { return a > b ? a : b; }
GEN_INLINE double gen_max_f64(double a, double b) { return a > b ? a : b; }

/* ============================================================
 * Genesis v0.2/v0.3 Built-In 3D Geometry, Cayley Rotors, Fast Math & Top-K
 * ============================================================ */
typedef struct GenVec3 { float x; float y; float z; } GenVec3;
typedef struct GenBall3 { float x; float y; float z; } GenBall3;
typedef struct GenRotor3 { float wx; float wy; float wz; } GenRotor3;

GEN_INLINE GenVec3 gen_vec3(float x, float y, float z) {
    GenVec3 v; v.x = x; v.y = y; v.z = z; return v;
}
GEN_INLINE GenVec3 gen_vec3_add(GenVec3 a, GenVec3 b) {
    return gen_vec3(a.x + b.x, a.y + b.y, a.z + b.z);
}
GEN_INLINE GenVec3 gen_vec3_sub(GenVec3 a, GenVec3 b) {
    return gen_vec3(a.x - b.x, a.y - b.y, a.z - b.z);
}
GEN_INLINE GenVec3 gen_vec3_mul(GenVec3 a, GenVec3 b) {
    return gen_vec3(a.x * b.x, a.y * b.y, a.z * b.z);
}
GEN_INLINE GenVec3 gen_vec3_scale(GenVec3 v, float s) {
    return gen_vec3(v.x * s, v.y * s, v.z * s);
}
GEN_INLINE GenVec3 gen_vec3_div(GenVec3 v, float s) {
    float inv = 1.0f / s;
    return gen_vec3(v.x * inv, v.y * inv, v.z * inv);
}
GEN_INLINE GenVec3 gen_vec3_neg(GenVec3 v) {
    return gen_vec3(-v.x, -v.y, -v.z);
}
GEN_INLINE bool gen_vec3_eq(GenVec3 a, GenVec3 b) {
    return a.x == b.x && a.y == b.y && a.z == b.z;
}
GEN_INLINE float gen_dot(GenVec3 a, GenVec3 b) {
    return a.x * b.x + a.y * b.y + a.z * b.z;
}
GEN_INLINE GenVec3 gen_cross(GenVec3 a, GenVec3 b) {
    return gen_vec3(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x
    );
}
GEN_INLINE float gen_len3(GenVec3 v) {
    return sqrtf(v.x * v.x + v.y * v.y + v.z * v.z);
}
GEN_INLINE float gen_ball3_len3(GenBall3 b) {
    return sqrtf(b.x * b.x + b.y * b.y + b.z * b.z);
}
GEN_INLINE GenVec3 gen_norm3(GenVec3 v) {
    float n2 = v.x * v.x + v.y * v.y + v.z * v.z;
    if (n2 <= 1e-12f) return gen_vec3(0.0f, 0.0f, 0.0f);
    float inv = 1.0f / sqrtf(n2);
    return gen_vec3(v.x * inv, v.y * inv, v.z * inv);
}
GEN_INLINE GenBall3 gen_ball3(float x, float y, float z) {
    float n2 = x * x + y * y + z * z;
    GenBall3 b;
    if (n2 > 1.0f) {
        float inv = 1.0f / sqrtf(n2);
        b.x = x * inv; b.y = y * inv; b.z = z * inv;
    } else {
        b.x = x; b.y = y; b.z = z;
    }
    return b;
}
GEN_INLINE GenBall3 gen_ball3_project(GenVec3 v) {
    float n2 = v.x * v.x + v.y * v.y + v.z * v.z;
    float inv = 1.0f / sqrtf(1.0f + n2);
    GenBall3 b;
    b.x = v.x * inv; b.y = v.y * inv; b.z = v.z * inv;
    return b;
}
GEN_INLINE GenVec3 gen_ball3_to_vec3(GenBall3 b) {
    return gen_vec3(b.x, b.y, b.z);
}
GEN_INLINE GenRotor3 gen_rotor3(float wx, float wy, float wz) {
    GenRotor3 r; r.wx = wx; r.wy = wy; r.wz = wz; return r;
}
GEN_INLINE GenVec3 gen_rotate(GenRotor3 r, GenVec3 v) {
    float w2 = r.wx * r.wx + r.wy * r.wy + r.wz * r.wz;
    float s = 2.0f / (1.0f + w2);
    float tx = r.wy * v.z - r.wz * v.y;
    float ty = r.wz * v.x - r.wx * v.z;
    float tz = r.wx * v.y - r.wy * v.x;
    float ux = r.wy * tz - r.wz * ty;
    float uy = r.wz * tx - r.wx * tz;
    float uz = r.wx * ty - r.wy * tx;
    return gen_vec3(
        v.x + s * (tx + ux),
        v.y + s * (ty + uy),
        v.z + s * (tz + uz)
    );
}
GEN_INLINE float gen_fast_sig(float x) {
    return 0.5f + 0.5f * x / (1.0f + fabsf(x));
}
GEN_INLINE float gen_fast_tanh(float x) {
    return x / (1.0f + fabsf(x));
}
GEN_INLINE float gen_fast_ln(float x) {
    if (x <= 0.0f) return -88.0f;
    uint32_t bits = 0u;
    memcpy(&bits, &x, sizeof(bits));
    int32_t exp_i = (int32_t)((bits >> 23u) & 0xFFu) - 127;
    uint32_t m_bits = (bits & 0x007FFFFFu) | (127u << 23u);
    float m = 1.0f;
    memcpy(&m, &m_bits, sizeof(m));
    float u = (m - 1.0f) / (m + 1.0f);
    float u2 = u * u;
    float ln_m = 2.0f * u * ((15.0f - 4.0f * u2) / (15.0f - 9.0f * u2));
    return (float)exp_i * 0.69314718056f + ln_m;
}
GEN_INLINE float gen_fast_rsqrt(float x) {
    if (x <= 0.0f) return 0.0f;
    uint32_t i = 0u;
    memcpy(&i, &x, sizeof(i));
    i = 0x5f3759dfu - (i >> 1u);
    float y = 0.0f;
    memcpy(&y, &i, sizeof(y));
    float x2 = 0.5f * x;
    y = y * (1.5f - (x2 * y * y));
    y = y * (1.5f - (x2 * y * y));
    return y;
}

static int32_t gen_topk_select_f32(
    const float* GEN_RESTRICT scores,
    int32_t scores_len,
    int32_t n,
    int32_t k,
    int32_t* GEN_RESTRICT out_idx,
    int32_t out_len,
    int line
) {
    GEN_CONTRACT("bounds", n >= 0 && n <= scores_len, "topk_select n out of bounds", line);
    GEN_CONTRACT("bounds", k >= 0 && k <= out_len, "topk_select k out of bounds", line);
    (void)scores_len; (void)out_len; (void)line;
    if (n <= 0 || k <= 0) return 0;
    int32_t m = k < n ? k : n;
    for (int32_t i = 0; i < m; ++i) out_idx[i] = i;
    for (int32_t start = (m / 2) - 1; start >= 0; --start) {
        int32_t cur = start;
        for (;;) {
            int32_t left = 2 * cur + 1;
            int32_t right = left + 1;
            int32_t smallest = cur;
            if (left < m && scores[out_idx[left]] < scores[out_idx[smallest]]) smallest = left;
            if (right < m && scores[out_idx[right]] < scores[out_idx[smallest]]) smallest = right;
            if (smallest == cur) break;
            int32_t tmp = out_idx[cur]; out_idx[cur] = out_idx[smallest]; out_idx[smallest] = tmp;
            cur = smallest;
        }
    }
    for (int32_t i = m; i < n; ++i) {
        if (scores[i] > scores[out_idx[0]]) {
            out_idx[0] = i;
            int32_t cur = 0;
            for (;;) {
                int32_t left = 2 * cur + 1;
                int32_t right = left + 1;
                int32_t smallest = cur;
                if (left < m && scores[out_idx[left]] < scores[out_idx[smallest]]) smallest = left;
                if (right < m && scores[out_idx[right]] < scores[out_idx[smallest]]) smallest = right;
                if (smallest == cur) break;
                int32_t tmp = out_idx[cur]; out_idx[cur] = out_idx[smallest]; out_idx[smallest] = tmp;
                cur = smallest;
            }
        }
    }
    for (int32_t end = m - 1; end > 0; --end) {
        int32_t tmp = out_idx[0]; out_idx[0] = out_idx[end]; out_idx[end] = tmp;
        int32_t cur = 0;
        for (;;) {
            int32_t left = 2 * cur + 1;
            int32_t right = left + 1;
            int32_t smallest = cur;
            if (left < end && scores[out_idx[left]] < scores[out_idx[smallest]]) smallest = left;
            if (right < end && scores[out_idx[right]] < scores[out_idx[smallest]]) smallest = right;
            if (smallest == cur) break;
            int32_t t2 = out_idx[cur]; out_idx[cur] = out_idx[smallest]; out_idx[smallest] = t2;
            cur = smallest;
        }
    }
    return m;
}

"#,
        );
    }

    fn emit_gc_runtime_header(&mut self) {
        self.out.push_str(
r#"/* ============================================================
 * Genesis v0.3 Optional Sub-Millisecond Generational GC (GenGC)
 *   - 4 MB 64-byte-aligned bump-pointer nursery (O(1) ~3 ns alloc)
 *   - Exact shadow-stack root frames (zero conservative UB)
 *   - Evacuating minor GC + exact iterative mark-sweep major GC
 *   - 0% overhead on zero-GC arena / soa / kernel functions
 * ============================================================ */
#define GEN_GC_MARKED     0x01u
#define GEN_GC_TENURED    0x02u
#define GEN_GC_FORWARDED  0x04u
#define GEN_GC_REMEMBERED 0x08u
#define GEN_GC_STATIC     0x10u

#define GEN_GC_TYPE_STR   0u
#define GEN_GC_TYPE_BYTES 1u
#define GEN_GC_TYPE_LIST  2u

typedef struct GenGcHeader {
    uint32_t size_bytes;
    uint16_t type_id;
    uint8_t  flags;
    uint8_t  _pad;
    struct GenGcHeader* link;
} GenGcHeader;

typedef struct GenGcFrame {
    struct GenGcFrame* prev;
    uint32_t count;
    void*** slots;
} GenGcFrame;

typedef struct GenGcTypeDesc {
    uint16_t ptr_count;
    const uint16_t* ptr_offsets;
} GenGcTypeDesc;

typedef struct GenStr {
    GenGcHeader hdr;
    int32_t len;
    const char* data;
} GenStr;

typedef struct GenBytes {
    GenGcHeader hdr;
    int32_t len;
    int32_t cap;
    uint8_t* data;
} GenBytes;

typedef struct GenList {
    GenGcHeader hdr;
    int32_t len;
    int32_t cap;
    uint32_t elem_size;
    uint8_t elem_is_gc;
    uint8_t* data;
} GenList;

typedef struct GenGcState {
    uint8_t* nursery_raw;
    uint8_t* nursery_base;
    uint8_t* nursery_ptr;
    uint8_t* nursery_end;
    GenGcHeader* tenured_head;
    int64_t tenured_bytes;
    int64_t major_threshold;
    int64_t total_allocs;
    int64_t collections;
    double last_pause_us;
    GenGcFrame* root_top;
    GenGcHeader** rem_set;
    size_t rem_len;
    size_t rem_cap;
    GenGcHeader** worklist;
    size_t work_len;
    size_t work_cap;
} GenGcState;

static GenGcState _gen_gc;

static double gen_clock_us(void) {
    return gen_clock_ms() * 1000.0;
}

"#,
        );
    }

    fn emit_ref_structs_and_gc_impl(&mut self) {
        // Forward-declare all ref structs so self/mutually-recursive fields work
        for r in &self.program.ref_structs {
            self.line(&format!("typedef struct {} {};", r.name, r.name));
        }
        self.out.push('\n');

        // Define ref struct layouts
        for r in &self.program.ref_structs {
            self.line(&format!("struct {} {{", r.name));
            self.indent += 1;
            self.line("GenGcHeader hdr;");
            for f in &r.fields {
                self.line(&format!("{} {};", self.c_ty(&f.ty), c_ident(&f.name)));
            }
            self.indent -= 1;
            self.line("};");
        }
        self.out.push('\n');

        // Generate exact pointer-offset trace tables for every ref struct
        for r in &self.program.ref_structs {
            let gc_fields: Vec<&TypedField> = r
                .fields
                .iter()
                .filter(|f| f.ty.is_gc_managed())
                .collect();
            if !gc_fields.is_empty() {
                let offs: Vec<String> = gc_fields
                    .iter()
                    .map(|f| format!("(uint16_t)offsetof({}, {})", r.name, c_ident(&f.name)))
                    .collect();
                self.line(&format!(
                    "static const uint16_t _gen_gc_off_{}[] = {{ {} }};",
                    r.name,
                    offs.join(", ")
                ));
            }
        }

        // Master type descriptor table: [0]=Str, [1]=Bytes, [2]=List, [3..]=ref structs
        self.line("static const GenGcTypeDesc _gen_gc_types[] = {");
        self.indent += 1;
        self.line("{ 0u, NULL }, /* 0: GenStr */");
        self.line("{ 0u, NULL }, /* 1: GenBytes */");
        self.line("{ 0u, NULL }, /* 2: GenList */");
        for (idx, r) in self.program.ref_structs.iter().enumerate() {
            let gc_count = r.fields.iter().filter(|f| f.ty.is_gc_managed()).count();
            if gc_count == 0 {
                self.line(&format!("{{ 0u, NULL }}, /* {}: {} */", idx + 3, r.name));
            } else {
                self.line(&format!(
                    "{{ {}u, _gen_gc_off_{} }}, /* {}: {} */",
                    gc_count,
                    r.name,
                    idx + 3,
                    r.name
                ));
            }
        }
        self.indent -= 1;
        self.line("};");
        self.out.push('\n');

        // Core GenGC implementation (nursery alloc, minor evacuation, major mark-sweep, strings/bytes/lists/IO)
        self.out.push_str(
r#"static void gen_gc_init(void) {
    size_t nursery_sz = 4u * 1024u * 1024u;
    memset(&_gen_gc, 0, sizeof(_gen_gc));
    _gen_gc.nursery_raw = (uint8_t*)malloc(nursery_sz + 64u);
    if (!_gen_gc.nursery_raw) {
        fprintf(stderr, "[Genesis GC error] Failed to allocate nursery\n");
        exit(1);
    }
    uintptr_t a = (uintptr_t)_gen_gc.nursery_raw;
    uintptr_t aligned = (a + 63u) & ~(uintptr_t)63u;
    _gen_gc.nursery_base = (uint8_t*)aligned;
    _gen_gc.nursery_ptr = _gen_gc.nursery_base;
    _gen_gc.nursery_end = _gen_gc.nursery_base + nursery_sz;
    _gen_gc.major_threshold = 8LL * 1024LL * 1024LL;
}

static void gen_gc_work_push(GenGcHeader* h) {
    if (_gen_gc.work_len == _gen_gc.work_cap) {
        size_t nc = _gen_gc.work_cap == 0u ? 256u : _gen_gc.work_cap * 2u;
        _gen_gc.worklist = (GenGcHeader**)realloc(_gen_gc.worklist, nc * sizeof(GenGcHeader*));
        _gen_gc.work_cap = nc;
    }
    _gen_gc.worklist[_gen_gc.work_len++] = h;
}

static void gen_gc_remember(GenGcHeader* parent) {
    if (_gen_gc.rem_len == _gen_gc.rem_cap) {
        size_t nc = _gen_gc.rem_cap == 0u ? 128u : _gen_gc.rem_cap * 2u;
        _gen_gc.rem_set = (GenGcHeader**)realloc(_gen_gc.rem_set, nc * sizeof(GenGcHeader*));
        _gen_gc.rem_cap = nc;
    }
    _gen_gc.rem_set[_gen_gc.rem_len++] = parent;
}

GEN_INLINE void gen_gc_write_barrier(GenGcHeader* parent, GenGcHeader* child) {
    if (parent != NULL && child != NULL &&
        (parent->flags & GEN_GC_TENURED) != 0u &&
        (child->flags & (GEN_GC_TENURED | GEN_GC_STATIC)) == 0u) {
        if ((parent->flags & GEN_GC_REMEMBERED) == 0u) {
            parent->flags |= GEN_GC_REMEMBERED;
            gen_gc_remember(parent);
        }
    }
}

static void gen_gc_evacuate_slot(GenGcHeader** slot) {
    GenGcHeader* obj = *slot;
    if (obj == NULL) return;
    if ((obj->flags & (GEN_GC_TENURED | GEN_GC_STATIC)) != 0u) return;
    if ((obj->flags & GEN_GC_FORWARDED) != 0u) {
        *slot = obj->link;
        return;
    }
    GenGcHeader* dst = (GenGcHeader*)malloc(obj->size_bytes);
    if (!dst) {
        fprintf(stderr, "[Genesis GC error] Out of memory promoting %u bytes\n", obj->size_bytes);
        exit(1);
    }
    memcpy(dst, obj, obj->size_bytes);
    dst->flags = GEN_GC_TENURED;
    if (dst->type_id == GEN_GC_TYPE_STR) {
        ((GenStr*)dst)->data = (const char*)((GenStr*)dst + 1);
    }
    dst->link = _gen_gc.tenured_head;
    _gen_gc.tenured_head = dst;
    _gen_gc.tenured_bytes += (int64_t)dst->size_bytes;
    obj->flags |= GEN_GC_FORWARDED;
    obj->link = dst;
    *slot = dst;
    gen_gc_work_push(dst);
}

static void gen_gc_trace_evacuate_children(GenGcHeader* obj) {
    if (obj->type_id == GEN_GC_TYPE_LIST) {
        GenList* l = (GenList*)obj;
        if (l->elem_is_gc && l->data != NULL) {
            GenGcHeader** elems = (GenGcHeader**)l->data;
            for (int32_t i = 0; i < l->len; ++i) {
                gen_gc_evacuate_slot(&elems[i]);
            }
        }
        return;
    }
    const GenGcTypeDesc* td = &_gen_gc_types[obj->type_id];
    for (uint16_t i = 0; i < td->ptr_count; ++i) {
        GenGcHeader** slot = (GenGcHeader**)((uint8_t*)obj + td->ptr_offsets[i]);
        gen_gc_evacuate_slot(slot);
    }
}

static void gen_gc_minor_core(void) {
    _gen_gc.work_len = 0u;
    for (GenGcFrame* f = _gen_gc.root_top; f != NULL; f = f->prev) {
        for (uint32_t i = 0; i < f->count; ++i) {
            gen_gc_evacuate_slot((GenGcHeader**)f->slots[i]);
        }
    }
    for (size_t i = 0; i < _gen_gc.rem_len; ++i) {
        GenGcHeader* rem = _gen_gc.rem_set[i];
        rem->flags &= (uint8_t)~GEN_GC_REMEMBERED;
        gen_gc_trace_evacuate_children(rem);
    }
    _gen_gc.rem_len = 0u;
    while (_gen_gc.work_len > 0u) {
        GenGcHeader* cur = _gen_gc.worklist[--_gen_gc.work_len];
        gen_gc_trace_evacuate_children(cur);
    }
    _gen_gc.nursery_ptr = _gen_gc.nursery_base;
}

static void gen_gc_mark_obj(GenGcHeader* obj) {
    if (obj == NULL) return;
    if ((obj->flags & GEN_GC_STATIC) != 0u) return;
    if ((obj->flags & GEN_GC_MARKED) != 0u) return;
    obj->flags |= GEN_GC_MARKED;
    gen_gc_work_push(obj);
}

static void gen_gc_collect(void) {
    double t0 = gen_clock_us();
    gen_gc_minor_core();
    _gen_gc.work_len = 0u;
    for (GenGcFrame* f = _gen_gc.root_top; f != NULL; f = f->prev) {
        for (uint32_t i = 0; i < f->count; ++i) {
            gen_gc_mark_obj(*(GenGcHeader**)f->slots[i]);
        }
    }
    while (_gen_gc.work_len > 0u) {
        GenGcHeader* obj = _gen_gc.worklist[--_gen_gc.work_len];
        if (obj->type_id == GEN_GC_TYPE_LIST) {
            GenList* l = (GenList*)obj;
            if (l->elem_is_gc && l->data != NULL) {
                GenGcHeader** elems = (GenGcHeader**)l->data;
                for (int32_t i = 0; i < l->len; ++i) {
                    gen_gc_mark_obj(elems[i]);
                }
            }
        } else {
            const GenGcTypeDesc* td = &_gen_gc_types[obj->type_id];
            for (uint16_t i = 0; i < td->ptr_count; ++i) {
                GenGcHeader* child = *(GenGcHeader**)((uint8_t*)obj + td->ptr_offsets[i]);
                gen_gc_mark_obj(child);
            }
        }
    }
    GenGcHeader** pp = &_gen_gc.tenured_head;
    while (*pp != NULL) {
        GenGcHeader* cur = *pp;
        if ((cur->flags & GEN_GC_MARKED) != 0u) {
            cur->flags &= (uint8_t)~(GEN_GC_MARKED | GEN_GC_REMEMBERED);
            pp = &cur->link;
        } else {
            *pp = cur->link;
            _gen_gc.tenured_bytes -= (int64_t)cur->size_bytes;
            if (cur->type_id == GEN_GC_TYPE_BYTES) {
                free(((GenBytes*)cur)->data);
            } else if (cur->type_id == GEN_GC_TYPE_LIST) {
                free(((GenList*)cur)->data);
            }
            free(cur);
        }
    }
    _gen_gc.rem_len = 0u;
    int64_t next_thresh = _gen_gc.tenured_bytes * 2LL;
    _gen_gc.major_threshold = next_thresh > (8LL * 1024LL * 1024LL) ? next_thresh : (8LL * 1024LL * 1024LL);
    _gen_gc.collections += 1;
    _gen_gc.last_pause_us = gen_clock_us() - t0;
}

static GenGcHeader* gen_gc_alloc_slow(uint32_t aligned, uint16_t type_id) {
    double t0 = gen_clock_us();
    gen_gc_minor_core();
    _gen_gc.collections += 1;
    _gen_gc.last_pause_us = gen_clock_us() - t0;
    if (_gen_gc.tenured_bytes >= _gen_gc.major_threshold) {
        gen_gc_collect();
    }
    if (_gen_gc.nursery_ptr + aligned <= _gen_gc.nursery_end) {
        uint8_t* ptr = _gen_gc.nursery_ptr;
        _gen_gc.nursery_ptr = ptr + aligned;
        _gen_gc.total_allocs += 1;
        GenGcHeader* h = (GenGcHeader*)ptr;
        h->size_bytes = aligned;
        h->type_id = type_id;
        h->flags = 0u;
        h->link = NULL;
        return h;
    }
    /* Large object directly in tenured */
    GenGcHeader* h = (GenGcHeader*)malloc(aligned);
    if (!h) {
        fprintf(stderr, "[Genesis GC error] Out of memory (%u bytes)\n", aligned);
        exit(1);
    }
    h->size_bytes = aligned;
    h->type_id = type_id;
    h->flags = GEN_GC_TENURED;
    h->link = _gen_gc.tenured_head;
    _gen_gc.tenured_head = h;
    _gen_gc.tenured_bytes += (int64_t)aligned;
    _gen_gc.total_allocs += 1;
    return h;
}

GEN_INLINE GenGcHeader* gen_gc_alloc(uint32_t size, uint16_t type_id) {
    uint32_t aligned = (size + 15u) & ~15u;
    uint8_t* ptr = _gen_gc.nursery_ptr;
    uint8_t* next = ptr + aligned;
    if (next <= _gen_gc.nursery_end) {
        _gen_gc.nursery_ptr = next;
        _gen_gc.total_allocs += 1;
        GenGcHeader* h = (GenGcHeader*)ptr;
        h->size_bytes = aligned;
        h->type_id = type_id;
        h->flags = 0u;
        h->link = NULL;
        return h;
    }
    return gen_gc_alloc_slow(aligned, type_id);
}

static int64_t gen_gc_live_bytes(void) {
    return _gen_gc.tenured_bytes + (int64_t)(_gen_gc.nursery_ptr - _gen_gc.nursery_base);
}
static int64_t gen_gc_total_allocs(void) { return _gen_gc.total_allocs; }
static int64_t gen_gc_collections(void) { return _gen_gc.collections; }
static double gen_gc_last_pause_us(void) { return _gen_gc.last_pause_us; }

/* ---- GC-Managed Strings ---- */
static GenStr* gen_str_alloc_copy(const char* src, int32_t len) {
    if (len < 0) len = 0;
    uint32_t total = (uint32_t)(sizeof(GenStr) + (size_t)len + 1u);
    GenStr* s = (GenStr*)gen_gc_alloc(total, GEN_GC_TYPE_STR);
    s->len = len;
    char* buf = (char*)(s + 1);
    if (len > 0 && src != NULL) memcpy(buf, src, (size_t)len);
    buf[len] = '\0';
    s->data = buf;
    return s;
}

static int32_t gen_str_len(GenStr* s) { return s ? s->len : 0; }

static bool gen_str_eq(GenStr* a, GenStr* b) {
    if (a == b) return true;
    if (!a || !b || a->len != b->len) return false;
    return a->len == 0 || memcmp(a->data, b->data, (size_t)a->len) == 0;
}

static GenStr* gen_str_concat(GenStr* a, GenStr* b) {
    void** slots[2] = { (void**)&a, (void**)&b };
    GenGcFrame frame = { _gen_gc.root_top, 2u, slots };
    _gen_gc.root_top = &frame;
    int32_t la = a ? a->len : 0;
    int32_t lb = b ? b->len : 0;
    int32_t total_len = la + lb;
    uint32_t bytes = (uint32_t)(sizeof(GenStr) + (size_t)total_len + 1u);
    GenStr* out = (GenStr*)gen_gc_alloc(bytes, GEN_GC_TYPE_STR);
    out->len = total_len;
    char* buf = (char*)(out + 1);
    if (la > 0) memcpy(buf, a->data, (size_t)la);
    if (lb > 0) memcpy(buf + la, b->data, (size_t)lb);
    buf[total_len] = '\0';
    out->data = buf;
    _gen_gc.root_top = frame.prev;
    return out;
}

static GenStr* gen_str_slice(GenStr* s, int32_t lo, int32_t hi) {
    void** slots[1] = { (void**)&s };
    GenGcFrame frame = { _gen_gc.root_top, 1u, slots };
    _gen_gc.root_top = &frame;
    int32_t n = s ? s->len : 0;
    if (lo < 0) lo = 0;
    if (lo > n) lo = n;
    if (hi < lo) hi = lo;
    if (hi > n) hi = n;
    int32_t slen = hi - lo;
    uint32_t bytes = (uint32_t)(sizeof(GenStr) + (size_t)slen + 1u);
    GenStr* out = (GenStr*)gen_gc_alloc(bytes, GEN_GC_TYPE_STR);
    out->len = slen;
    char* buf = (char*)(out + 1);
    if (slen > 0) memcpy(buf, s->data + lo, (size_t)slen);
    buf[slen] = '\0';
    out->data = buf;
    _gen_gc.root_top = frame.prev;
    return out;
}

static GenStr* gen_str_from_int(int64_t v) {
    char tmp[48];
    int n = snprintf(tmp, sizeof(tmp), "%lld", (long long)v);
    if (n < 0) n = 0;
    uint32_t bytes = (uint32_t)(sizeof(GenStr) + (size_t)n + 1u);
    GenStr* out = (GenStr*)gen_gc_alloc(bytes, GEN_GC_TYPE_STR);
    out->len = (int32_t)n;
    char* buf = (char*)(out + 1);
    if (n > 0) memcpy(buf, tmp, (size_t)n);
    buf[n] = '\0';
    out->data = buf;
    return out;
}

static GenStr* gen_str_from_float(double v, int32_t dec) {
    if (dec < 0) dec = 0;
    if (dec > 6) dec = 6;
    char tmp[64];
    int n = snprintf(tmp, sizeof(tmp), "%.*f", (int)dec, v);
    if (n < 0) n = 0;
    uint32_t bytes = (uint32_t)(sizeof(GenStr) + (size_t)n + 1u);
    GenStr* out = (GenStr*)gen_gc_alloc(bytes, GEN_GC_TYPE_STR);
    out->len = (int32_t)n;
    char* buf = (char*)(out + 1);
    if (n > 0) memcpy(buf, tmp, (size_t)n);
    buf[n] = '\0';
    out->data = buf;
    return out;
}

/* ---- GC-Managed Bytes Buffer ---- */
static GenBytes* gen_bytes_new(int32_t len) {
    if (len < 0) len = 0;
    GenBytes* b = (GenBytes*)gen_gc_alloc((uint32_t)sizeof(GenBytes), GEN_GC_TYPE_BYTES);
    b->len = len;
    b->cap = len;
    if (len > 0) {
        b->data = (uint8_t*)calloc((size_t)len, 1u);
    } else {
        b->data = NULL;
    }
    return b;
}

static void gen_bytes_push(GenBytes* b, uint8_t v) {
    if (b->len >= b->cap) {
        int32_t ncap = b->cap == 0 ? 16 : b->cap * 2;
        b->data = (uint8_t*)realloc(b->data, (size_t)ncap);
        b->cap = ncap;
    }
    b->data[b->len++] = v;
}

static GenStr* gen_bytes_to_str(GenBytes* b) {
    void** slots[1] = { (void**)&b };
    GenGcFrame frame = { _gen_gc.root_top, 1u, slots };
    _gen_gc.root_top = &frame;
    int32_t len = b ? b->len : 0;
    uint32_t bytes = (uint32_t)(sizeof(GenStr) + (size_t)len + 1u);
    GenStr* out = (GenStr*)gen_gc_alloc(bytes, GEN_GC_TYPE_STR);
    out->len = len;
    char* dst = (char*)(out + 1);
    if (len > 0 && b->data != NULL) memcpy(dst, b->data, (size_t)len);
    dst[len] = '\0';
    out->data = dst;
    _gen_gc.root_top = frame.prev;
    return out;
}

static GenBytes* gen_str_to_bytes(GenStr* s) {
    void** slots[1] = { (void**)&s };
    GenGcFrame frame = { _gen_gc.root_top, 1u, slots };
    _gen_gc.root_top = &frame;
    int32_t len = s ? s->len : 0;
    GenBytes* b = gen_bytes_new(len);
    if (len > 0 && s->data != NULL) memcpy(b->data, s->data, (size_t)len);
    _gen_gc.root_top = frame.prev;
    return b;
}

/* ---- GC-Managed Generic Dynamic List ---- */
static GenList* gen_list_new(uint32_t elem_size, uint8_t elem_is_gc) {
    GenList* l = (GenList*)gen_gc_alloc((uint32_t)sizeof(GenList), GEN_GC_TYPE_LIST);
    l->len = 0;
    l->cap = 0;
    l->elem_size = elem_size;
    l->elem_is_gc = elem_is_gc;
    l->data = NULL;
    return l;
}

static void gen_list_push(GenList* l, const void* elem) {
    if (l->len >= l->cap) {
        int32_t ncap = l->cap == 0 ? 8 : l->cap * 2;
        l->data = (uint8_t*)realloc(l->data, (size_t)ncap * (size_t)l->elem_size);
        l->cap = ncap;
    }
    memcpy(l->data + (size_t)l->len * (size_t)l->elem_size, elem, (size_t)l->elem_size);
    l->len += 1;
    if (l->elem_is_gc) {
        gen_gc_write_barrier((GenGcHeader*)l, *(GenGcHeader* const*)elem);
    }
}

/* ---- File I/O (64-bit Streaming Ready), Host Exec & CLI Args ---- */
static int32_t gen_exec_cmd(GenStr* cmd) {
    if (!cmd || !cmd->data) return -1;
    fflush(stdout);
    return (int32_t)system(cmd->data);
}

static int64_t gen_file_size(GenStr* path) {
    if (!path || !path->data) return -1;
    FILE* f = fopen(path->data, "rb");
    if (!f) return -1;
#ifdef _WIN32
    _fseeki64(f, 0, SEEK_END);
    int64_t sz = (int64_t)_ftelli64(f);
#else
    fseeko(f, 0, SEEK_END);
    int64_t sz = (int64_t)ftello(f);
#endif
    fclose(f);
    return sz;
}

static GenBytes* gen_file_read_range(GenStr* path, int64_t offset, int32_t len) {
    if (!path || !path->data || offset < 0 || len <= 0) return gen_bytes_new(0);
    FILE* f = fopen(path->data, "rb");
    if (!f) return gen_bytes_new(0);
#ifdef _WIN32
    if (_fseeki64(f, offset, SEEK_SET) != 0) { fclose(f); return gen_bytes_new(0); }
#else
    if (fseeko(f, (off_t)offset, SEEK_SET) != 0) { fclose(f); return gen_bytes_new(0); }
#endif
    GenBytes* b = gen_bytes_new(len);
    size_t got = fread(b->data, 1u, (size_t)len, f);
    b->len = (int32_t)got;
    fclose(f);
    return b;
}

static GenBytes* gen_file_read_bytes(GenStr* path) {
    if (!path || !path->data) return gen_bytes_new(0);
    FILE* f = fopen(path->data, "rb");
    if (!f) return gen_bytes_new(0);
    fseek(f, 0, SEEK_END);
    long sz = ftell(f);
    fseek(f, 0, SEEK_SET);
    if (sz <= 0) { fclose(f); return gen_bytes_new(0); }
    GenBytes* b = gen_bytes_new((int32_t)sz);
    size_t got = fread(b->data, 1u, (size_t)sz, f);
    b->len = (int32_t)got;
    fclose(f);
    return b;
}

static bool gen_file_write_bytes(GenStr* path, GenBytes* buf) {
    if (!path || !path->data || !buf) return false;
    FILE* f = fopen(path->data, "wb");
    if (!f) return false;
    bool ok = true;
    if (buf->len > 0 && buf->data != NULL) {
        ok = fwrite(buf->data, 1u, (size_t)buf->len, f) == (size_t)buf->len;
    }
    fclose(f);
    return ok;
}

static GenStr* gen_arg_get(int32_t idx) {
    if (idx < 0 || idx >= _gen_argc || _gen_argv == NULL) {
        return gen_str_alloc_copy("", 0);
    }
    const char* s = _gen_argv[idx];
    return gen_str_alloc_copy(s, (int32_t)strlen(s));
}

"#,
        );

        // Emit constructors for every user `ref` struct (rooting GC arguments across allocation!)
        for (idx, r) in self.program.ref_structs.iter().enumerate() {
            let type_id = idx + 3;
            let params: Vec<String> = r
                .fields
                .iter()
                .map(|f| format!("{} {}", self.c_ty(&f.ty), c_ident(&f.name)))
                .collect();
            let pstr = if params.is_empty() {
                "void".to_string()
            } else {
                params.join(", ")
            };
            self.line(&format!("static {}* gen_ref_ctor_{}({}) {{", r.name, r.name, pstr));
            self.indent += 1;
            let gc_params: Vec<String> = r
                .fields
                .iter()
                .filter(|f| f.ty.is_gc_managed())
                .map(|f| format!("(void**)&{}", c_ident(&f.name)))
                .collect();
            if !gc_params.is_empty() {
                self.line(&format!(
                    "void** _slots[{}] = {{ {} }};",
                    gc_params.len(),
                    gc_params.join(", ")
                ));
                self.line(&format!(
                    "GenGcFrame _frame = {{ _gen_gc.root_top, {}u, _slots }};",
                    gc_params.len()
                ));
                self.line("_gen_gc.root_top = &_frame;");
            }
            self.line(&format!(
                "{}* _obj = ({}*)gen_gc_alloc((uint32_t)sizeof({}), {}u);",
                r.name, r.name, r.name, type_id
            ));
            for f in &r.fields {
                let fnm = c_ident(&f.name);
                self.line(&format!("_obj->{} = {};", fnm, fnm));
            }
            if !gc_params.is_empty() {
                self.line("_gen_gc.root_top = _frame.prev;");
            }
            self.line("return _obj;");
            self.indent -= 1;
            self.line("}");
            self.out.push('\n');
        }
    }

    fn emit_static_str_literals(&mut self) {
        for (id, text) in &self.str_literal_list {
            self.out.push_str(&format!(
                "static GenStr {} = {{ {{ 0u, GEN_GC_TYPE_STR, GEN_GC_STATIC, 0u, NULL }}, {}, \"{}\" }};\n",
                id,
                text.len(),
                c_escape(text)
            ));
        }
        if !self.str_literal_list.is_empty() {
            self.out.push('\n');
        }
    }

    fn emit_structs(&mut self) {
        for s in &self.program.structs {
            self.line(&format!("typedef struct {} {{", s.name));
            self.indent += 1;
            if s.fields.is_empty() {
                self.line("uint8_t _empty_pad;");
            } else {
                for f in &s.fields {
                    self.line(&format!("{} {};", self.c_ty(&f.ty), c_ident(&f.name)));
                }
            }
            self.indent -= 1;
            self.line(&format!("}} {};", s.name));

            let params: Vec<String> = s
                .fields
                .iter()
                .map(|f| format!("{} {}", self.c_ty(&f.ty), c_ident(&f.name)))
                .collect();
            let param_str = if params.is_empty() {
                "void".to_string()
            } else {
                params.join(", ")
            };
            self.line(&format!(
                "GEN_INLINE {} gen_ctor_{}({}) {{",
                s.name, s.name, param_str
            ));
            self.indent += 1;
            for inv in &s.invariants {
                let cond_s = self.format_expr(&inv.expr);
                self.line(&format!(
                    "GEN_CONTRACT(\"invariant\", ({}), \"{}\", {});",
                    cond_s,
                    c_escape(&inv.text),
                    inv.span.line
                ));
            }
            self.line(&format!("{} _s;", s.name));
            if s.fields.is_empty() {
                self.line("_s._empty_pad = 0;");
            } else {
                for f in &s.fields {
                    let fnm = c_ident(&f.name);
                    self.line(&format!("_s.{} = {};", fnm, fnm));
                }
            }
            self.line("return _s;");
            self.indent -= 1;
            self.line("}");
            self.out.push('\n');
        }
    }

    fn emit_soas(&mut self) {
        for s in &self.program.soas {
            self.line(&format!(
                "/* First-class Structure-of-Arrays (SoA): {} */",
                s.name
            ));
            self.line(&format!("typedef struct {} {{", s.name));
            self.indent += 1;
            for f in &s.fields {
                self.line(&format!(
                    "{}* GEN_RESTRICT {};",
                    self.c_ty(&f.ty),
                    c_ident(&f.name)
                ));
            }
            self.line("int32_t len;");
            self.indent -= 1;
            self.line(&format!("}} {};", s.name));

            self.line(&format!(
                "static {} {}_alloc(GenArena* arena, int32_t count) {{",
                s.name, s.name
            ));
            self.indent += 1;
            self.line(
                "GEN_CONTRACT(\"runtime\", count >= 0, \"SoA allocation count must be >= 0\", 0);",
            );
            self.line(&format!("{} s;", s.name));
            self.line("s.len = count;");
            self.line("size_t n = (size_t)count;");
            for f in &s.fields {
                let ct = self.c_ty(&f.ty);
                let fnm = c_ident(&f.name);
                self.line(&format!(
                    "s.{} = ({}*)gen_arena_alloc(arena, n * sizeof({}), 64u);",
                    fnm, ct, ct
                ));
                self.line(&format!("if (n > 0u) memset(s.{}, 0, n * sizeof({}));", fnm, ct));
            }
            self.line("return s;");
            self.indent -= 1;
            self.line("}");
            self.out.push('\n');
        }
    }

    fn emit_ui_runtime_and_styles(&mut self) {
        self.out.push_str(crate::ui_runtime::GEN_UI_RUNTIME_C);
        self.out.push('\n');
        for st in &self.program.styles {
            self.line(&format!(
                "/* Compile-time resolved style: {} (zero runtime parsing!) */",
                st.name
            ));
            self.line(&format!("static const GenStyle _gen_style_{} = {{", st.name));
            self.indent += 1;
            self.line(&format!("{},", format_style_props_c(&st.base)));
            self.line(&format!("{},", format_style_props_c(&st.hover)));
            self.line(&format!("{},", format_style_props_c(&st.active)));
            self.line(&format!(
                "{}u, {}u",
                if st.has_hover { 1 } else { 0 },
                if st.has_active { 1 } else { 0 }
            ));
            self.indent -= 1;
            self.line("};");
        }
        if !self.program.styles.is_empty() {
            self.out.push('\n');
        }
    }

    fn format_cstr(&self, expr: &TypedExpr) -> String {
        let s = self.format_expr(expr);
        if self.program.uses_gc {
            format!("(({}) && ({})->data ? ({})->data : \"\")", s, s, s)
        } else {
            s
        }
    }

    fn format_fn_sig(&self, f: &TypedFnDef) -> String {
        let ret = self.c_ty(&f.ret_type);
        let params: Vec<String> = f
            .params
            .iter()
            .map(|p| {
                let ct = self.c_ty(&p.ty);
                if p.is_ref {
                    format!("{}* {}", ct, c_ident(&p.name))
                } else {
                    format!("{} {}", ct, c_ident(&p.name))
                }
            })
            .collect();
        let pstr = if params.is_empty() {
            "void".to_string()
        } else {
            params.join(", ")
        };
        format!("static {} gen_fn_{}({})", ret, f.name, pstr)
    }

    fn emit_forward_decls(&mut self) {
        for f in &self.program.functions {
            let sig = self.format_fn_sig(f);
            self.line(&format!("{};", sig));
        }
        self.out.push('\n');
    }

    fn emit_functions(&mut self) {
        for f in &self.program.functions {
            self.emit_function(f);
        }
    }

    fn emit_function(&mut self, f: &TypedFnDef) {
        self.active_arenas.clear();
        self.loop_arena_depths.clear();
        self.hoisted_soas.clear();
        self.address_taken.clear();
        collect_address_taken(&f.body, &self.program.fn_sigs, &mut self.address_taken);
        self.sroa_vec3_scopes.clear();
        self.sroa_rotor3_scopes.clear();
        self.push_sroa_scope();
        self.in_kernel = f.is_kernel;
        self.current_ensures = f.ensures.clone();
        self.current_ret_type = f.ret_type.clone();
        self.gc_var_scopes.clear();
        self.gc_block_owned.clear();
        self.gc_preallocated_lets.clear();
        self.gc_stmt_cursor = 0;

        if f.is_kernel {
            self.line(&format!("/* Genesis kernel: {} */", f.name));
        }
        let sig = self.format_fn_sig(f);
        self.line(&format!("{} {{", sig));
        self.indent += 1;

        // Pre-scan for GC-managed parameters and local Let bindings (0% overhead on zero-GC functions!)
        let mut gc_decls: Vec<(String, Type)> = Vec::new(); // (unique_cname, ty)
        let mut gc_root_ptrs: Vec<String> = Vec::new();
        if self.program.uses_gc && !f.is_kernel {
            for p in &f.params {
                if p.ty.is_gc_managed() && !p.is_ref {
                    gc_root_ptrs.push(format!("(void**)&{}", c_ident(&p.name)));
                }
            }
            let mut idx_counter = 0usize;
            let mut name_counts: HashMap<String, usize> = HashMap::new();
            collect_gc_lets(
                &f.body,
                &mut idx_counter,
                &mut name_counts,
                &mut self.gc_preallocated_lets,
                &mut gc_decls,
            );
            for (cname, _) in &gc_decls {
                gc_root_ptrs.push(format!("(void**)&{}", cname));
            }
        }

        self.gc_fn_has_frame = !gc_root_ptrs.is_empty();
        if self.gc_fn_has_frame {
            for (cname, ty) in &gc_decls {
                self.line(&format!("{} {} = NULL;", self.c_ty(ty), cname));
            }
            self.line(&format!(
                "void** _gc_slots[{}] = {{ {} }};",
                gc_root_ptrs.len(),
                gc_root_ptrs.join(", ")
            ));
            self.line(&format!(
                "GenGcFrame _gc_frame = {{ _gen_gc.root_top, {}u, _gc_slots }};",
                gc_root_ptrs.len()
            ));
            self.line("_gen_gc.root_top = &_gc_frame;");
            self.push_gc_block_scope();
        }

        // Emit entry requires contracts
        for req in &f.requires {
            let cond_s = self.format_expr(&req.expr);
            self.line(&format!(
                "GEN_CONTRACT(\"requires\", ({}), \"{}\", {});",
                cond_s,
                c_escape(&req.text),
                req.span.line
            ));
        }

        // Hoist SoA parameter columns into local GEN_RESTRICT pointers for SIMD auto-vectorization
        for p in &f.params {
            if let Type::Soa(ref soa_name) = p.ty {
                if let Some(soa_def) = self.program.soa_map.get(soa_name) {
                    let pname = c_ident(&p.name);
                    let qualifier = if p.is_mut { "" } else { "const " };
                    for field in &soa_def.fields {
                        let ct = self.c_ty(&field.ty);
                        let fname = c_ident(&field.name);
                        self.line(&format!(
                            "{}{}* GEN_RESTRICT _soa_{}_{} = {}.{};",
                            qualifier, ct, pname, fname, pname, fname
                        ));
                    }
                    self.line(&format!("(void){};", pname));
                    self.hoisted_soas.insert(p.name.clone());
                }
            }
        }

        for stmt in &f.body {
            self.emit_stmt(stmt);
        }

        if f.ret_type == Type::Void && !f.ensures.is_empty() {
            for ens in &f.ensures {
                let cond_s = self.format_expr(&ens.expr);
                self.line(&format!(
                    "GEN_CONTRACT(\"ensures\", ({}), \"{}\", {});",
                    cond_s,
                    c_escape(&ens.text),
                    ens.span.line
                ));
            }
        }

        if self.gc_fn_has_frame {
            self.gc_var_scopes.pop();
            self.gc_block_owned.pop();
            self.line("_gen_gc.root_top = _gc_frame.prev;");
        }

        self.pop_sroa_scope();
        self.in_kernel = false;
        self.gc_fn_has_frame = false;
        self.indent -= 1;
        self.line("}");
        self.out.push('\n');
    }

    fn emit_entry_point(&mut self) {
        if let Some(main_sig) = self.program.fn_sigs.get("main") {
            self.line("int main(int argc, char** argv) {");
            self.indent += 1;
            self.line("_gen_argc = argc;");
            self.line("_gen_argv = argv;");
            if self.program.uses_gc {
                self.line("gen_gc_init();");
            }
            if main_sig.ret_type == Type::I32 {
                self.line("return (int)gen_fn_main();");
            } else {
                self.line("gen_fn_main();");
                self.line("return 0;");
            }
            self.indent -= 1;
            self.line("}");
        }
    }

    fn emit_arena_cleanups_down_to(&mut self, target_depth: usize) {
        let to_free: Vec<String> = self.active_arenas[target_depth..]
            .iter()
            .rev()
            .cloned()
            .collect();
        for name in to_free {
            self.line(&format!("gen_arena_destroy(&_arena_{});", name));
        }
    }

    fn emit_vec3_scalarized(&mut self, expr: &TypedExpr) -> (String, String, String) {
        match &expr.kind {
            TypedExprKind::Var {
                name,
                is_ref_param: false,
            } if self.is_sroa_vec3(name) => {
                let id = c_ident(name);
                (format!("{}_x", id), format!("{}_y", id), format!("{}_z", id))
            }
            TypedExprKind::Call {
                target: CallTarget::Builtin(BuiltinKind::Vec3Ctor),
                args,
            } => {
                let tx = self.next_temp("vx");
                let ty = self.next_temp("vy");
                let tz = self.next_temp("vz");
                let ax = self.format_expr(&args[0]);
                let ay = self.format_expr(&args[1]);
                let az = self.format_expr(&args[2]);
                self.line(&format!("float {} = {};", tx, ax));
                self.line(&format!("float {} = {};", ty, ay));
                self.line(&format!("float {} = {};", tz, az));
                (tx, ty, tz)
            }
            TypedExprKind::Call {
                target: CallTarget::Builtin(BuiltinKind::Rotate),
                args,
            } => {
                let (wx, wy, wz) = self.emit_rotor3_scalarized(&args[0]);
                let (vx, vy, vz) = self.emit_vec3_scalarized(&args[1]);
                let w2 = self.next_temp("w2");
                let s = self.next_temp("cs");
                let tx = self.next_temp("tx");
                let ty = self.next_temp("ty");
                let tz = self.next_temp("tz");
                let ux = self.next_temp("ux");
                let uy = self.next_temp("uy");
                let uz = self.next_temp("uz");
                let rx = self.next_temp("rx");
                let ry = self.next_temp("ry");
                let rz = self.next_temp("rz");
                self.line(&format!(
                    "float {} = ({} * {} + {} * {} + {} * {});",
                    w2, wx, wx, wy, wy, wz, wz
                ));
                self.line(&format!("float {} = 2.0f / (1.0f + {});", s, w2));
                self.line(&format!(
                    "float {} = {} * {} - {} * {};",
                    tx, wy, vz, wz, vy
                ));
                self.line(&format!(
                    "float {} = {} * {} - {} * {};",
                    ty, wz, vx, wx, vz
                ));
                self.line(&format!(
                    "float {} = {} * {} - {} * {};",
                    tz, wx, vy, wy, vx
                ));
                self.line(&format!(
                    "float {} = {} * {} - {} * {};",
                    ux, wy, tz, wz, ty
                ));
                self.line(&format!(
                    "float {} = {} * {} - {} * {};",
                    uy, wz, tx, wx, tz
                ));
                self.line(&format!(
                    "float {} = {} * {} - {} * {};",
                    uz, wx, ty, wy, tx
                ));
                self.line(&format!(
                    "float {} = {} + {} * ({} + {});",
                    rx, vx, s, tx, ux
                ));
                self.line(&format!(
                    "float {} = {} + {} * ({} + {});",
                    ry, vy, s, ty, uy
                ));
                self.line(&format!(
                    "float {} = {} + {} * ({} + {});",
                    rz, vz, s, tz, uz
                ));
                (rx, ry, rz)
            }
            TypedExprKind::Call {
                target: CallTarget::Builtin(BuiltinKind::Cross),
                args,
            } => {
                let (ax, ay, az) = self.emit_vec3_scalarized(&args[0]);
                let (bx, by, bz) = self.emit_vec3_scalarized(&args[1]);
                let rx = self.next_temp("cx");
                let ry = self.next_temp("cy");
                let rz = self.next_temp("cz");
                self.line(&format!("float {} = {} * {} - {} * {};", rx, ay, bz, az, by));
                self.line(&format!("float {} = {} * {} - {} * {};", ry, az, bx, ax, bz));
                self.line(&format!("float {} = {} * {} - {} * {};", rz, ax, by, ay, bx));
                (rx, ry, rz)
            }
            TypedExprKind::Unary {
                op: UnaryOp::Neg,
                operand,
            } => {
                let (ax, ay, az) = self.emit_vec3_scalarized(operand);
                let rx = self.next_temp("nx");
                let ry = self.next_temp("ny");
                let rz = self.next_temp("nz");
                self.line(&format!("float {} = -{};", rx, ax));
                self.line(&format!("float {} = -{};", ry, ay));
                self.line(&format!("float {} = -{};", rz, az));
                (rx, ry, rz)
            }
            TypedExprKind::Binary { op, left, right } => {
                let rx = self.next_temp("bx");
                let ry = self.next_temp("by");
                let rz = self.next_temp("bz");
                match (&left.ty, &right.ty, op) {
                    (Type::Vec3, Type::Vec3, BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul) => {
                        let (ax, ay, az) = self.emit_vec3_scalarized(left);
                        let (bx, by, bz) = self.emit_vec3_scalarized(right);
                        let sym = match op {
                            BinaryOp::Add => "+",
                            BinaryOp::Sub => "-",
                            BinaryOp::Mul => "*",
                            _ => "+",
                        };
                        self.line(&format!("float {} = {} {} {};", rx, ax, sym, bx));
                        self.line(&format!("float {} = {} {} {};", ry, ay, sym, by));
                        self.line(&format!("float {} = {} {} {};", rz, az, sym, bz));
                    }
                    (Type::Vec3, Type::F32, BinaryOp::Mul) => {
                        let (ax, ay, az) = self.emit_vec3_scalarized(left);
                        let sc = self.next_temp("sc");
                        let rs = self.format_expr(right);
                        self.line(&format!("float {} = {};", sc, rs));
                        self.line(&format!("float {} = {} * {};", rx, ax, sc));
                        self.line(&format!("float {} = {} * {};", ry, ay, sc));
                        self.line(&format!("float {} = {} * {};", rz, az, sc));
                    }
                    (Type::F32, Type::Vec3, BinaryOp::Mul) => {
                        let sc = self.next_temp("sc");
                        let ls = self.format_expr(left);
                        self.line(&format!("float {} = {};", sc, ls));
                        let (bx, by, bz) = self.emit_vec3_scalarized(right);
                        self.line(&format!("float {} = {} * {};", rx, sc, bx));
                        self.line(&format!("float {} = {} * {};", ry, sc, by));
                        self.line(&format!("float {} = {} * {};", rz, sc, bz));
                    }
                    (Type::Vec3, Type::F32, BinaryOp::Div) => {
                        let (ax, ay, az) = self.emit_vec3_scalarized(left);
                        let inv = self.next_temp("inv");
                        let rs = self.format_expr(right);
                        self.line(&format!("float {} = 1.0f / ({});", inv, rs));
                        self.line(&format!("float {} = {} * {};", rx, ax, inv));
                        self.line(&format!("float {} = {} * {};", ry, ay, inv));
                        self.line(&format!("float {} = {} * {};", rz, az, inv));
                    }
                    _ => {
                        let t = self.next_temp("v");
                        let es = self.format_expr(expr);
                        self.line(&format!("GenVec3 {} = {};", t, es));
                        return (format!("{}.x", t), format!("{}.y", t), format!("{}.z", t));
                    }
                }
                (rx, ry, rz)
            }
            _ => {
                let t = self.next_temp("v");
                let es = self.format_expr(expr);
                self.line(&format!("GenVec3 {} = {};", t, es));
                (format!("{}.x", t), format!("{}.y", t), format!("{}.z", t))
            }
        }
    }

    fn emit_rotor3_scalarized(&mut self, expr: &TypedExpr) -> (String, String, String) {
        match &expr.kind {
            TypedExprKind::Var {
                name,
                is_ref_param: false,
            } if self.is_sroa_rotor3(name) => {
                let id = c_ident(name);
                (
                    format!("{}_wx", id),
                    format!("{}_wy", id),
                    format!("{}_wz", id),
                )
            }
            TypedExprKind::Call {
                target: CallTarget::Builtin(BuiltinKind::Rotor3Ctor),
                args,
            } => {
                let twx = self.next_temp("rwx");
                let twy = self.next_temp("rwy");
                let twz = self.next_temp("rwz");
                let a0 = self.format_expr(&args[0]);
                let a1 = self.format_expr(&args[1]);
                let a2 = self.format_expr(&args[2]);
                self.line(&format!("float {} = {};", twx, a0));
                self.line(&format!("float {} = {};", twy, a1));
                self.line(&format!("float {} = {};", twz, a2));
                (twx, twy, twz)
            }
            _ => {
                let t = self.next_temp("r");
                let es = self.format_expr(expr);
                self.line(&format!("GenRotor3 {} = {};", t, es));
                (format!("{}.wx", t), format!("{}.wy", t), format!("{}.wz", t))
            }
        }
    }

    fn emit_stmt(&mut self, stmt: &TypedStmt) {
        let my_stmt_idx = self.gc_stmt_cursor;
        self.gc_stmt_cursor += 1;

        match &stmt.kind {
            TypedStmtKind::Let {
                name, ty, value, ..
            } => {
                if ty.is_gc_managed() && self.gc_fn_has_frame {
                    let cname = self
                        .gc_preallocated_lets
                        .get(&my_stmt_idx)
                        .cloned()
                        .unwrap_or_else(|| c_ident(name));
                    let val_s = self.format_expr(value);
                    self.line(&format!("{} = {};", cname, val_s));
                    if let Some(scope) = self.gc_var_scopes.last_mut() {
                        scope.insert(name.clone(), cname.clone());
                    }
                    if let Some(owned) = self.gc_block_owned.last_mut() {
                        owned.push(cname);
                    }
                } else if *ty == Type::Vec3 && !self.address_taken.contains(name) {
                    let (cx, cy, cz) = self.emit_vec3_scalarized(value);
                    let id = c_ident(name);
                    self.line(&format!("float {}_x = {};", id, cx));
                    self.line(&format!("float {}_y = {};", id, cy));
                    self.line(&format!("float {}_z = {};", id, cz));
                    self.mark_sroa_vec3(name);
                } else if *ty == Type::Rotor3 && !self.address_taken.contains(name) {
                    let (cwx, cwy, cwz) = self.emit_rotor3_scalarized(value);
                    let id = c_ident(name);
                    self.line(&format!("float {}_wx = {};", id, cwx));
                    self.line(&format!("float {}_wy = {};", id, cwy));
                    self.line(&format!("float {}_wz = {};", id, cwz));
                    self.mark_sroa_rotor3(name);
                } else {
                    let val_s = self.format_expr(value);
                    self.line(&format!("{} {} = {};", self.c_ty(ty), c_ident(name), val_s));
                }
            }
            TypedStmtKind::Assign { target, value } => match target {
                TypedAssignTarget::Var {
                    name,
                    ty,
                    is_ref_param,
                } => {
                    if !*is_ref_param && *ty == Type::Vec3 && self.is_sroa_vec3(name) {
                        let (cx, cy, cz) = self.emit_vec3_scalarized(value);
                        let id = c_ident(name);
                        self.line(&format!("{}_x = {};", id, cx));
                        self.line(&format!("{}_y = {};", id, cy));
                        self.line(&format!("{}_z = {};", id, cz));
                    } else if !*is_ref_param && *ty == Type::Rotor3 && self.is_sroa_rotor3(name) {
                        let (cwx, cwy, cwz) = self.emit_rotor3_scalarized(value);
                        let id = c_ident(name);
                        self.line(&format!("{}_wx = {};", id, cwx));
                        self.line(&format!("{}_wy = {};", id, cwy));
                        self.line(&format!("{}_wz = {};", id, cwz));
                    } else {
                        let val_s = self.format_expr(value);
                        let cname = self.resolve_var_cname(name);
                        if *is_ref_param {
                            self.line(&format!("(*{}) = {};", cname, val_s));
                        } else {
                            self.line(&format!("{} = {};", cname, val_s));
                        }
                    }
                }
                TypedAssignTarget::Field {
                    base,
                    field,
                    base_is_ref,
                    ..
                } => {
                    let val_s = self.format_expr(value);
                    if !*base_is_ref && self.is_sroa_vec3(base) {
                        self.line(&format!("{}_{} = {};", c_ident(base), c_ident(field), val_s));
                    } else if *base_is_ref {
                        self.line(&format!(
                            "{}->{} = {};",
                            c_ident(base),
                            c_ident(field),
                            val_s
                        ));
                    } else {
                        self.line(&format!(
                            "{}.{} = {};",
                            c_ident(base),
                            c_ident(field),
                            val_s
                        ));
                    }
                }
                TypedAssignTarget::RefField {
                    base,
                    field,
                    field_ty,
                    ..
                } => {
                    // Evaluate RHS first so any minor GC updates `base` before dereferencing!
                    let rhs_tmp = self.next_temp("rhs");
                    let val_s = self.format_expr(value);
                    let base_c = self.resolve_var_cname(base);
                    self.line("{");
                    self.indent += 1;
                    self.line(&format!("{} {} = {};", self.c_ty(field_ty), rhs_tmp, val_s));
                    self.line(&format!("{}->{} = {};", base_c, c_ident(field), rhs_tmp));
                    if field_ty.is_gc_managed() {
                        self.line(&format!(
                            "gen_gc_write_barrier((GenGcHeader*){}, (GenGcHeader*){});",
                            base_c, rhs_tmp
                        ));
                    }
                    self.indent -= 1;
                    self.line("}");
                }
                TypedAssignTarget::Index {
                    base,
                    index,
                    elem_ty,
                    is_bytes,
                } => {
                    let rhs_tmp = self.next_temp("iv");
                    let idx_tmp = self.next_temp("ii");
                    let val_s = self.format_expr(value);
                    let idx_s = self.format_expr(index);
                    let base_c = self.resolve_var_cname(base);
                    self.line("{");
                    self.indent += 1;
                    self.line(&format!("int64_t {} = (int64_t)({});", idx_tmp, idx_s));
                    self.line(&format!("{} {} = {};", self.c_ty(elem_ty), rhs_tmp, val_s));
                    if !self.release {
                        self.line(&format!(
                            "gen_bounds_check({}, {}->len, {});",
                            idx_tmp, base_c, stmt.span.line
                        ));
                    }
                    if *is_bytes {
                        self.line(&format!("{}->data[{}] = {};", base_c, idx_tmp, rhs_tmp));
                    } else {
                        self.line(&format!(
                            "(({}*){}->data)[{}] = {};",
                            self.c_ty(elem_ty),
                            base_c,
                            idx_tmp,
                            rhs_tmp
                        ));
                        if elem_ty.is_gc_managed() {
                            self.line(&format!(
                                "gen_gc_write_barrier((GenGcHeader*){}, (GenGcHeader*){});",
                                base_c, rhs_tmp
                            ));
                        }
                    }
                    self.indent -= 1;
                    self.line("}");
                }
                TypedAssignTarget::SoaIndex {
                    base, field, index, ..
                } => {
                    let val_s = self.format_expr(value);
                    let idx_s = self.format_soa_index(base, index, stmt.span.line);
                    let lhs = if self.hoisted_soas.contains(base) {
                        format!("_soa_{}_{}[{}]", c_ident(base), c_ident(field), idx_s)
                    } else {
                        format!("{}.{}[{}]", c_ident(base), c_ident(field), idx_s)
                    };
                    self.line(&format!("{} = {};", lhs, val_s));
                }
            },
            TypedStmtKind::If {
                cond,
                then_body,
                elsif_branches,
                else_body,
            } => {
                let c = self.format_expr(cond);
                self.line(&format!("if ({}) {{", c));
                self.indent += 1;
                self.push_sroa_scope();
                self.push_gc_block_scope();
                for s in then_body {
                    self.emit_stmt(s);
                }
                self.pop_gc_block_scope_and_clear();
                self.pop_sroa_scope();
                self.indent -= 1;
                for (ec, eb) in elsif_branches {
                    let ecs = self.format_expr(ec);
                    self.line(&format!("}} else if ({}) {{", ecs));
                    self.indent += 1;
                    self.push_sroa_scope();
                    self.push_gc_block_scope();
                    for s in eb {
                        self.emit_stmt(s);
                    }
                    self.pop_gc_block_scope_and_clear();
                    self.pop_sroa_scope();
                    self.indent -= 1;
                }
                if let Some(eb) = else_body {
                    self.line("} else {");
                    self.indent += 1;
                    self.push_sroa_scope();
                    self.push_gc_block_scope();
                    for s in eb {
                        self.emit_stmt(s);
                    }
                    self.pop_gc_block_scope_and_clear();
                    self.pop_sroa_scope();
                    self.indent -= 1;
                }
                self.line("}");
            }
            TypedStmtKind::While {
                cond,
                invariants,
                body,
            } => {
                for inv in invariants {
                    let ic = self.format_expr(&inv.expr);
                    self.line(&format!(
                        "GEN_CONTRACT(\"invariant\", ({}), \"{}\", {});",
                        ic,
                        c_escape(&inv.text),
                        inv.span.line
                    ));
                }
                let c = self.format_expr(cond);
                self.line(&format!("while ({}) {{", c));
                self.indent += 1;
                self.push_sroa_scope();
                self.push_gc_block_scope();
                self.loop_arena_depths.push(self.active_arenas.len());
                for s in body {
                    self.emit_stmt(s);
                }
                for inv in invariants {
                    let ic = self.format_expr(&inv.expr);
                    self.line(&format!(
                        "GEN_CONTRACT(\"invariant\", ({}), \"{}\", {});",
                        ic,
                        c_escape(&inv.text),
                        inv.span.line
                    ));
                }
                self.loop_arena_depths.pop();
                self.pop_gc_block_scope_and_clear();
                self.pop_sroa_scope();
                self.indent -= 1;
                self.line("}");
            }
            TypedStmtKind::For {
                var,
                var_ty,
                start,
                end,
                invariants,
                body,
            } => {
                let ct = self.c_ty(var_ty);
                let vname = c_ident(var);
                let start_s = self.format_expr(start);
                let end_s = self.format_expr(end);
                let end_tmp = self.next_temp("end");
                self.line("{");
                self.indent += 1;
                self.line(&format!("const {} {} = {};", ct, end_tmp, end_s));
                let omp_par = self.in_kernel
                    && self.loop_arena_depths.is_empty()
                    && matches!(var_ty, Type::I32 | Type::I64)
                    && is_omp_safe_for_body(body);
                if omp_par {
                    self.line(&format!("{} {};", ct, vname));
                    self.line("#if defined(GEN_PARALLEL_KERNELS) && defined(_OPENMP)");
                    self.line("#pragma omp parallel for schedule(dynamic, 4)");
                    self.line("#elif defined(_MSC_VER)");
                    self.line("#pragma loop(ivdep)");
                    self.line("#endif");
                    self.line(&format!(
                        "for ({} = {}; {} < {}; ++{}) {{",
                        vname, start_s, vname, end_tmp, vname
                    ));
                } else {
                    if self.in_kernel {
                        self.line("#if defined(_MSC_VER)");
                        self.line("#pragma loop(ivdep)");
                        self.line("#endif");
                    }
                    self.line(&format!(
                        "for ({} {} = {}; {} < {}; ++{}) {{",
                        ct, vname, start_s, vname, end_tmp, vname
                    ));
                }
                self.indent += 1;
                self.push_sroa_scope();
                self.push_gc_block_scope();
                for inv in invariants {
                    let ic = self.format_expr(&inv.expr);
                    self.line(&format!(
                        "GEN_CONTRACT(\"invariant\", ({}), \"{}\", {});",
                        ic,
                        c_escape(&inv.text),
                        inv.span.line
                    ));
                }
                self.loop_arena_depths.push(self.active_arenas.len());
                for s in body {
                    self.emit_stmt(s);
                }
                self.loop_arena_depths.pop();
                self.pop_gc_block_scope_and_clear();
                self.pop_sroa_scope();
                self.indent -= 1;
                self.line("}");
                self.indent -= 1;
                self.line("}");
            }
            TypedStmtKind::Settle {
                var,
                var_ty,
                start,
                end,
                until,
                invariants,
                body,
            } => {
                let ct = self.c_ty(var_ty);
                let vname = c_ident(var);
                let start_s = self.format_expr(start);
                let end_s = self.format_expr(end);
                let until_s = self.format_expr(until);
                let end_tmp = self.next_temp("settle_end");
                self.line("{");
                self.indent += 1;
                self.line(&format!("const {} {} = {};", ct, end_tmp, end_s));
                self.line(&format!(
                    "for ({} {} = {}; {} < {}; ++{}) {{",
                    ct, vname, start_s, vname, end_tmp, vname
                ));
                self.indent += 1;
                self.push_sroa_scope();
                self.push_gc_block_scope();
                for inv in invariants {
                    let ic = self.format_expr(&inv.expr);
                    self.line(&format!(
                        "GEN_CONTRACT(\"invariant\", ({}), \"{}\", {});",
                        ic,
                        c_escape(&inv.text),
                        inv.span.line
                    ));
                }
                self.loop_arena_depths.push(self.active_arenas.len());
                for s in body {
                    self.emit_stmt(s);
                }
                self.line(&format!("if ({}) break;", until_s));
                self.loop_arena_depths.pop();
                self.pop_gc_block_scope_and_clear();
                self.pop_sroa_scope();
                self.indent -= 1;
                self.line("}");
                self.indent -= 1;
                self.line("}");
            }
            TypedStmtKind::Arena { name, body } => {
                self.line(&format!("{{ /* arena {} */", name));
                self.indent += 1;
                self.line(&format!("GenArena _arena_{};", name));
                self.line(&format!("gen_arena_init(&_arena_{});", name));
                self.active_arenas.push(name.clone());
                self.push_sroa_scope();
                self.push_gc_block_scope();
                for s in body {
                    self.emit_stmt(s);
                }
                self.pop_gc_block_scope_and_clear();
                self.pop_sroa_scope();
                self.active_arenas.pop();
                self.line(&format!("gen_arena_destroy(&_arena_{});", name));
                self.indent -= 1;
                self.line("}");
            }
            TypedStmtKind::UiPanel { style, body } => {
                let ss = self.format_expr(style);
                self.line(&format!("gen_ui_begin({});", ss));
                self.line("{");
                self.indent += 1;
                self.push_sroa_scope();
                self.push_gc_block_scope();
                for s in body {
                    self.emit_stmt(s);
                }
                self.pop_gc_block_scope_and_clear();
                self.pop_sroa_scope();
                self.indent -= 1;
                self.line("}");
                self.line("gen_ui_end();");
            }
            TypedStmtKind::Return { value } => {
                let has_ensures = !self.current_ensures.is_empty();
                let has_arenas = !self.active_arenas.is_empty();
                let has_gc = self.gc_fn_has_frame;
                match value {
                    None => {
                        let ensures = self.current_ensures.clone();
                        for ens in &ensures {
                            let ec = self.format_expr(&ens.expr);
                            self.line(&format!(
                                "GEN_CONTRACT(\"ensures\", ({}), \"{}\", {});",
                                ec,
                                c_escape(&ens.text),
                                ens.span.line
                            ));
                        }
                        self.emit_arena_cleanups_down_to(0);
                        if has_gc {
                            self.line("_gen_gc.root_top = _gc_frame.prev;");
                        }
                        self.line("return;");
                    }
                    Some(expr) => {
                        let val_s = self.format_expr(expr);
                        if !has_ensures && !has_arenas && !has_gc {
                            self.line(&format!("return {};", val_s));
                        } else {
                            let rct = self.c_ty(&self.current_ret_type);
                            self.line("{");
                            self.indent += 1;
                            self.line(&format!("{} {} = {};", rct, c_ident("result"), val_s));
                            let ensures = self.current_ensures.clone();
                            for ens in &ensures {
                                let ec = self.format_expr(&ens.expr);
                                self.line(&format!(
                                    "GEN_CONTRACT(\"ensures\", ({}), \"{}\", {});",
                                    ec,
                                    c_escape(&ens.text),
                                    ens.span.line
                                ));
                            }
                            self.emit_arena_cleanups_down_to(0);
                            if has_gc {
                                self.line("_gen_gc.root_top = _gc_frame.prev;");
                            }
                            self.line(&format!("return {};", c_ident("result")));
                            self.indent -= 1;
                            self.line("}");
                        }
                    }
                }
            }
            TypedStmtKind::Break => {
                let depth = *self.loop_arena_depths.last().unwrap_or(&0);
                self.emit_arena_cleanups_down_to(depth);
                self.line("break;");
            }
            TypedStmtKind::Continue => {
                let depth = *self.loop_arena_depths.last().unwrap_or(&0);
                self.emit_arena_cleanups_down_to(depth);
                self.line("continue;");
            }
            TypedStmtKind::Assert { cond, text } => {
                let cs = self.format_expr(cond);
                self.line(&format!(
                    "GEN_CONTRACT(\"assert\", ({}), \"{}\", {});",
                    cs,
                    c_escape(text),
                    stmt.span.line
                ));
            }
            TypedStmtKind::ExprStmt { expr } => {
                if let TypedExprKind::Call {
                    target: CallTarget::Builtin(bk),
                    args,
                } = &expr.kind
                {
                    match bk {
                        BuiltinKind::Print | BuiltinKind::Println => {
                            self.emit_print_stmt(*bk == BuiltinKind::Println, args);
                            return;
                        }
                        BuiltinKind::BytesPush => {
                            let val_tmp = self.next_temp("bp");
                            let vs = self.format_expr(&args[1]);
                            let bs = self.format_expr(&args[0]);
                            self.line(&format!("{{ uint8_t {} = {}; gen_bytes_push({}, {}); }}", val_tmp, vs, bs, val_tmp));
                            return;
                        }
                        BuiltinKind::ListPush => {
                            let val_tmp = self.next_temp("lp");
                            let vty = self.c_ty(&args[1].ty);
                            let vs = self.format_expr(&args[1]);
                            let ls = self.format_expr(&args[0]);
                            self.line(&format!(
                                "{{ {} {} = {}; gen_list_push({}, &{}); }}",
                                vty, val_tmp, vs, ls, val_tmp
                            ));
                            return;
                        }
                        _ => {}
                    }
                }
                let s = self.format_expr(expr);
                self.line(&format!("{};", s));
            }
        }
    }

    fn emit_print_stmt(&mut self, newline: bool, args: &[TypedExpr]) {
        for arg in args {
            let expr_s = self.format_expr(arg);
            match arg.ty {
                Type::Str => {
                    if self.program.uses_gc {
                        self.line(&format!(
                            "{{ GenStr* _ps = {}; fputs((_ps && _ps->data) ? _ps->data : \"\", stdout); }}",
                            expr_s
                        ));
                    } else {
                        self.line(&format!("fputs({}, stdout);", expr_s));
                    }
                }
                Type::U8 => self.line(&format!("printf(\"%u\", (unsigned int)({}));", expr_s)),
                Type::I32 => self.line(&format!("printf(\"%d\", (int)({}));", expr_s)),
                Type::I64 => self.line(&format!("printf(\"%lld\", (long long)({}));", expr_s)),
                Type::U32 => self.line(&format!("printf(\"%u\", (unsigned int)({}));", expr_s)),
                Type::U64 => self.line(&format!(
                    "printf(\"%llu\", (unsigned long long)({}));",
                    expr_s
                )),
                Type::F32 | Type::F64 => {
                    self.line(&format!("printf(\"%.6f\", (double)({}));", expr_s))
                }
                Type::Bool => {
                    self.line(&format!("fputs(({}) ? \"true\" : \"false\", stdout);", expr_s))
                }
                Type::Vec3 => {
                    self.line(&format!(
                        "{{ GenVec3 _pv = {}; printf(\"(%.6f, %.6f, %.6f)\", (double)_pv.x, (double)_pv.y, (double)_pv.z); }}",
                        expr_s
                    ));
                }
                Type::Ball3 => {
                    self.line(&format!(
                        "{{ GenBall3 _pb = {}; printf(\"ball3(%.6f, %.6f, %.6f)\", (double)_pb.x, (double)_pb.y, (double)_pb.z); }}",
                        expr_s
                    ));
                }
                Type::Rotor3 => {
                    self.line(&format!(
                        "{{ GenRotor3 _pr = {}; printf(\"rotor3(%.6f, %.6f, %.6f)\", (double)_pr.wx, (double)_pr.wy, (double)_pr.wz); }}",
                        expr_s
                    ));
                }
                _ => {}
            }
        }
        if newline {
            self.line("putchar('\\n');");
        }
    }

    fn format_soa_index(&self, base: &str, index: &TypedExpr, line: usize) -> String {
        let raw_idx = self.format_expr(index);
        if self.release {
            raw_idx
        } else {
            format!(
                "gen_bounds_check((int64_t)({}), {}.len, {})",
                raw_idx,
                c_ident(base),
                line
            )
        }
    }

    fn c_ty(&self, ty: &Type) -> String {
        match ty {
            Type::Str if self.program.uses_gc => "GenStr*".to_string(),
            _ => c_type(ty),
        }
    }

    fn format_expr(&self, expr: &TypedExpr) -> String {
        match &expr.kind {
            TypedExprKind::IntLit(v) => match expr.ty {
                Type::U8 => format!("((uint8_t){})", v),
                Type::I32 => {
                    if *v == i32::MIN as i64 {
                        "(-2147483647 - 1)".to_string()
                    } else {
                        format!("{}", v)
                    }
                }
                Type::I64 => format!("{}LL", v),
                Type::U32 => format!("{}u", v),
                Type::U64 => format!("{}ULL", v),
                _ => format!("{}", v),
            },
            TypedExprKind::FloatLit(v) => format_c_float(*v, expr.ty == Type::F32),
            TypedExprKind::BoolLit(b) => if *b { "true" } else { "false" }.to_string(),
            TypedExprKind::StrLit(s) => {
                if self.program.uses_gc {
                    if let Some(id) = self.str_literals.get(s) {
                        return format!("(&{})", id);
                    }
                }
                format!("\"{}\"", c_escape(s))
            }
            TypedExprKind::Nil => "NULL".to_string(),
            TypedExprKind::StyleRef(name) => format!("(&_gen_style_{})", name),
            TypedExprKind::Var { name, is_ref_param } => {
                let cname = self.resolve_var_cname(name);
                if *is_ref_param {
                    format!("(*{})", cname)
                } else if self.is_sroa_vec3(name) {
                    let id = c_ident(name);
                    format!("gen_vec3({}_x, {}_y, {}_z)", id, id, id)
                } else if self.is_sroa_rotor3(name) {
                    let id = c_ident(name);
                    format!("gen_rotor3({}_wx, {}_wy, {}_wz)", id, id, id)
                } else {
                    cname
                }
            }
            TypedExprKind::Unary { op, operand } => {
                if operand.ty == Type::Vec3 && *op == UnaryOp::Neg {
                    return format!("gen_vec3_neg({})", self.format_expr(operand));
                }
                let op_s = match op {
                    UnaryOp::Neg => "-",
                    UnaryOp::Not => "!",
                };
                format!("({}{})", op_s, self.format_expr(operand))
            }
            TypedExprKind::Binary { op, left, right } => {
                let l = self.format_expr(left);
                let r = self.format_expr(right);
                if left.ty == Type::Str && right.ty == Type::Str {
                    return match op {
                        BinaryOp::Eq => format!("gen_str_eq({}, {})", l, r),
                        BinaryOp::Ne => format!("(!gen_str_eq({}, {}))", l, r),
                        _ => "false".to_string(),
                    };
                }
                if left.ty == Type::Vec3 || right.ty == Type::Vec3 {
                    return match (&left.ty, &right.ty, op) {
                        (Type::Vec3, Type::Vec3, BinaryOp::Add) => format!("gen_vec3_add({}, {})", l, r),
                        (Type::Vec3, Type::Vec3, BinaryOp::Sub) => format!("gen_vec3_sub({}, {})", l, r),
                        (Type::Vec3, Type::Vec3, BinaryOp::Mul) => format!("gen_vec3_mul({}, {})", l, r),
                        (Type::Vec3, Type::F32, BinaryOp::Mul) => format!("gen_vec3_scale({}, {})", l, r),
                        (Type::F32, Type::Vec3, BinaryOp::Mul) => format!("gen_vec3_scale({}, {})", r, l),
                        (Type::Vec3, Type::F32, BinaryOp::Div) => format!("gen_vec3_div({}, {})", l, r),
                        (Type::Vec3, Type::Vec3, BinaryOp::Eq) => format!("gen_vec3_eq({}, {})", l, r),
                        (Type::Vec3, Type::Vec3, BinaryOp::Ne) => format!("(!gen_vec3_eq({}, {}))", l, r),
                        _ => format!("({} + {})", l, r),
                    };
                }
                let op_s = match op {
                    BinaryOp::Add => "+",
                    BinaryOp::Sub => "-",
                    BinaryOp::Mul => "*",
                    BinaryOp::Div => "/",
                    BinaryOp::Mod => "%",
                    BinaryOp::BitAnd => "&",
                    BinaryOp::BitOr => "|",
                    BinaryOp::BitXor => "^",
                    BinaryOp::Shl => "<<",
                    BinaryOp::Shr => ">>",
                    BinaryOp::Eq => "==",
                    BinaryOp::Ne => "!=",
                    BinaryOp::Lt => "<",
                    BinaryOp::Le => "<=",
                    BinaryOp::Gt => ">",
                    BinaryOp::Ge => ">=",
                    BinaryOp::And => "&&",
                    BinaryOp::Or => "||",
                };
                if op.is_bitwise() {
                    return format!("(({})(({}) {} ({})))", self.c_ty(&expr.ty), l, op_s, r);
                }
                format!("({} {} {})", l, op_s, r)
            }
            TypedExprKind::Cast { expr: inner, to_ty } => {
                if inner.ty == Type::Ball3 && *to_ty == Type::Vec3 {
                    return format!("gen_ball3_to_vec3({})", self.format_expr(inner));
                }
                format!("(({})({}))", self.c_ty(to_ty), self.format_expr(inner))
            }
            TypedExprKind::SoaAlloc {
                soa_name,
                arena_name,
                count,
            } => {
                format!(
                    "{}_alloc(&_arena_{}, (int32_t)({}))",
                    soa_name,
                    arena_name,
                    self.format_expr(count)
                )
            }
            TypedExprKind::FieldAccess { object, field, .. } => {
                if let TypedExprKind::Var {
                    name,
                    is_ref_param: false,
                } = &object.kind
                {
                    if self.is_sroa_vec3(name) || self.is_sroa_rotor3(name) {
                        return format!("{}_{}", c_ident(name), c_ident(field));
                    }
                }
                format!("({}).{}", self.format_expr(object), c_ident(field))
            }
            TypedExprKind::RefFieldAccess { object, field, .. } => {
                format!("({})->{}", self.format_expr(object), c_ident(field))
            }
            TypedExprKind::CollectionLen { object, .. } => {
                format!("({})->len", self.format_expr(object))
            }
            TypedExprKind::Index {
                object,
                index,
                is_bytes,
            } => {
                let obj_s = self.format_expr(object);
                let idx_s = if self.release {
                    self.format_expr(index)
                } else {
                    format!(
                        "gen_bounds_check((int64_t)({}), ({})->len, {})",
                        self.format_expr(index),
                        obj_s,
                        expr.span.line
                    )
                };
                if *is_bytes {
                    format!("({})->data[{}]", obj_s, idx_s)
                } else {
                    format!("(({}*)(({})->data))[{}]", self.c_ty(&expr.ty), obj_s, idx_s)
                }
            }
            TypedExprKind::SoaLen { object, .. } => {
                format!("({}).len", self.format_expr(object))
            }
            TypedExprKind::SoaColumn { object, field, .. } => {
                if let TypedExprKind::Var { name: base, .. } = &object.kind {
                    if self.hoisted_soas.contains(base) {
                        return format!("_soa_{}_{}", c_ident(base), c_ident(field));
                    }
                    return format!("{}.{}", c_ident(base), c_ident(field));
                }
                format!("({}).{}", self.format_expr(object), c_ident(field))
            }
            TypedExprKind::SoaIndex {
                object,
                field,
                index,
                ..
            } => {
                if let TypedExprKind::Var { name: base, .. } = &object.kind {
                    let idx_s = self.format_soa_index(base, index, expr.span.line);
                    if self.hoisted_soas.contains(base) {
                        return format!("_soa_{}_{}[{}]", c_ident(base), c_ident(field), idx_s);
                    } else {
                        return format!("{}.{}[{}]", c_ident(base), c_ident(field), idx_s);
                    }
                }
                let obj_s = self.format_expr(object);
                let idx_s = self.format_expr(index);
                format!("({}).{}[{}]", obj_s, c_ident(field), idx_s)
            }
            TypedExprKind::Call { target, args } => match target {
                CallTarget::StructCtor(sname) => {
                    let a: Vec<String> = args.iter().map(|e| self.format_expr(e)).collect();
                    format!("gen_ctor_{}({})", sname, a.join(", "))
                }
                CallTarget::RefCtor(rname) => {
                    let a: Vec<String> = args.iter().map(|e| self.format_expr(e)).collect();
                    format!("gen_ref_ctor_{}({})", rname, a.join(", "))
                }
                CallTarget::UserFn(fname) => {
                    let sig = &self.program.fn_sigs[fname];
                    let mut a = Vec::with_capacity(args.len());
                    for (arg, (_, is_mut, param_ty)) in args.iter().zip(sig.params.iter()) {
                        let is_ref_param = *is_mut && !param_ty.is_soa();
                        if is_ref_param {
                            if let TypedExprKind::Var {
                                name,
                                is_ref_param: already_ref,
                            } = &arg.kind
                            {
                                let cname = self.resolve_var_cname(name);
                                if *already_ref {
                                    a.push(cname);
                                } else {
                                    a.push(format!("&{}", cname));
                                }
                            } else {
                                a.push(self.format_expr(arg));
                            }
                        } else {
                            a.push(self.format_expr(arg));
                        }
                    }
                    format!("gen_fn_{}({})", fname, a.join(", "))
                }
                CallTarget::Builtin(bk) => match bk {
                    BuiltinKind::ClockMs => "gen_clock_ms()".to_string(),
                    BuiltinKind::Sqrt => format!("sqrt({})", self.format_expr(&args[0])),
                    BuiltinKind::Sqrtf => format!("sqrtf({})", self.format_expr(&args[0])),
                    BuiltinKind::Abs => {
                        let a = self.format_expr(&args[0]);
                        match args[0].ty {
                            Type::I32 => format!("abs({})", a),
                            Type::I64 => format!("llabs({})", a),
                            Type::F32 => format!("fabsf({})", a),
                            Type::F64 => format!("fabs({})", a),
                            _ => a,
                        }
                    }
                    BuiltinKind::Min => format!(
                        "gen_min_{}({}, {})",
                        type_suffix(&args[0].ty),
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::Max => format!(
                        "gen_max_{}({}, {})",
                        type_suffix(&args[0].ty),
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::Vec3Ctor => format!(
                        "gen_vec3({}, {}, {})",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1]),
                        self.format_expr(&args[2])
                    ),
                    BuiltinKind::Ball3Ctor => format!(
                        "gen_ball3({}, {}, {})",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1]),
                        self.format_expr(&args[2])
                    ),
                    BuiltinKind::Ball3Project => {
                        format!("gen_ball3_project({})", self.format_expr(&args[0]))
                    }
                    BuiltinKind::Rotor3Ctor => format!(
                        "gen_rotor3({}, {}, {})",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1]),
                        self.format_expr(&args[2])
                    ),
                    BuiltinKind::Dot => {
                        if let (
                            TypedExprKind::Var {
                                name: a,
                                is_ref_param: false,
                            },
                            TypedExprKind::Var {
                                name: b,
                                is_ref_param: false,
                            },
                        ) = (&args[0].kind, &args[1].kind)
                        {
                            if self.is_sroa_vec3(a) && self.is_sroa_vec3(b) {
                                let ia = c_ident(a);
                                let ib = c_ident(b);
                                return format!(
                                    "({}_x * {}_x + {}_y * {}_y + {}_z * {}_z)",
                                    ia, ib, ia, ib, ia, ib
                                );
                            }
                        }
                        format!(
                            "gen_dot({}, {})",
                            self.format_expr(&args[0]),
                            self.format_expr(&args[1])
                        )
                    }
                    BuiltinKind::Cross => format!(
                        "gen_cross({}, {})",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::Len3 => {
                        if args[0].ty == Type::Ball3 {
                            format!("gen_ball3_len3({})", self.format_expr(&args[0]))
                        } else if let TypedExprKind::Var {
                            name: a,
                            is_ref_param: false,
                        } = &args[0].kind
                        {
                            if self.is_sroa_vec3(a) {
                                let ia = c_ident(a);
                                return format!(
                                    "sqrtf({}_x * {}_x + {}_y * {}_y + {}_z * {}_z)",
                                    ia, ia, ia, ia, ia, ia
                                );
                            }
                            format!("gen_len3({})", self.format_expr(&args[0]))
                        } else {
                            format!("gen_len3({})", self.format_expr(&args[0]))
                        }
                    }
                    BuiltinKind::Norm3 => format!("gen_norm3({})", self.format_expr(&args[0])),
                    BuiltinKind::Rotate => format!(
                        "gen_rotate({}, {})",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::FastSig => format!("gen_fast_sig({})", self.format_expr(&args[0])),
                    BuiltinKind::FastTanh => format!("gen_fast_tanh({})", self.format_expr(&args[0])),
                    BuiltinKind::FastLn => format!("gen_fast_ln({})", self.format_expr(&args[0])),
                    BuiltinKind::FastRsqrt => format!("gen_fast_rsqrt({})", self.format_expr(&args[0])),
                    BuiltinKind::TopkSelect => {
                        let scores_ptr = self.format_expr(&args[0]);
                        let scores_len = match &args[0].kind {
                            TypedExprKind::SoaColumn { object, .. } => {
                                format!("({}).len", self.format_expr(object))
                            }
                            _ => "0".to_string(),
                        };
                        let n_s = self.format_expr(&args[1]);
                        let k_s = self.format_expr(&args[2]);
                        let out_ptr = self.format_expr(&args[3]);
                        let out_len = match &args[3].kind {
                            TypedExprKind::SoaColumn { object, .. } => {
                                format!("({}).len", self.format_expr(object))
                            }
                            _ => "0".to_string(),
                        };
                        format!(
                            "gen_topk_select_f32({}, {}, {}, {}, {}, {}, {})",
                            scores_ptr, scores_len, n_s, k_s, out_ptr, out_len, expr.span.line
                        )
                    }
                    // v0.3 GC, Strings, Bytes, List, File I/O, CLI Args
                    BuiltinKind::GcCollect => "gen_gc_collect()".to_string(),
                    BuiltinKind::GcLiveBytes => "gen_gc_live_bytes()".to_string(),
                    BuiltinKind::GcTotalAllocs => "gen_gc_total_allocs()".to_string(),
                    BuiltinKind::GcLastPauseUs => "gen_gc_last_pause_us()".to_string(),
                    BuiltinKind::GcCollections => "gen_gc_collections()".to_string(),
                    BuiltinKind::StrLen => format!("gen_str_len({})", self.format_expr(&args[0])),
                    BuiltinKind::StrConcat => format!(
                        "gen_str_concat({}, {})",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::StrEq => format!(
                        "gen_str_eq({}, {})",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::StrSlice => format!(
                        "gen_str_slice({}, (int32_t)({}), (int32_t)({}))",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1]),
                        self.format_expr(&args[2])
                    ),
                    BuiltinKind::StrFromInt => format!(
                        "gen_str_from_int((int64_t)({}))",
                        self.format_expr(&args[0])
                    ),
                    BuiltinKind::StrFromFloat => format!(
                        "gen_str_from_float((double)({}), (int32_t)({}))",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::BytesNew => {
                        format!("gen_bytes_new((int32_t)({}))", self.format_expr(&args[0]))
                    }
                    BuiltinKind::BytesToStr => {
                        format!("gen_bytes_to_str({})", self.format_expr(&args[0]))
                    }
                    BuiltinKind::StrToBytes => {
                        format!("gen_str_to_bytes({})", self.format_expr(&args[0]))
                    }
                    BuiltinKind::ListNew => {
                        let elem = match &expr.ty {
                            Type::List(inner) => inner.as_ref(),
                            _ => &Type::I32,
                        };
                        let is_gc = if elem.is_gc_managed() { 1u8 } else { 0u8 };
                        format!(
                            "gen_list_new((uint32_t)sizeof({}), {}u)",
                            self.c_ty(elem),
                            is_gc
                        )
                    }
                    BuiltinKind::FileReadBytes => {
                        format!("gen_file_read_bytes({})", self.format_expr(&args[0]))
                    }
                    BuiltinKind::FileWriteBytes => format!(
                        "gen_file_write_bytes({}, {})",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::FileSize => format!(
                        "gen_file_size({})",
                        self.format_expr(&args[0])
                    ),
                    BuiltinKind::FileReadRange => format!(
                        "gen_file_read_range({}, (int64_t)({}), (int32_t)({}))",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1]),
                        self.format_expr(&args[2])
                    ),
                    BuiltinKind::ExecCmd => format!(
                        "gen_exec_cmd({})",
                        self.format_expr(&args[0])
                    ),
                    BuiltinKind::ArgCount => "((int32_t)_gen_argc)".to_string(),
                    BuiltinKind::ArgGet => {
                        format!("gen_arg_get((int32_t)({}))", self.format_expr(&args[0]))
                    }
                    // v0.4 First-Class Immediate-Mode Flexbox UI & Native Win32 Renderer
                    BuiltinKind::UiBeginFrame => format!(
                        "gen_ui_begin_frame((float)({}), (float)({}))",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::UiEndFrame => "gen_ui_end_frame()".to_string(),
                    BuiltinKind::UiBegin => format!("gen_ui_begin({})", self.format_expr(&args[0])),
                    BuiltinKind::UiEnd => "gen_ui_end()".to_string(),
                    BuiltinKind::UiText => format!(
                        "gen_ui_text({}, {})",
                        self.format_cstr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::UiButton => format!(
                        "gen_ui_button({}, {}, {})",
                        self.format_cstr(&args[0]),
                        self.format_cstr(&args[1]),
                        self.format_expr(&args[2])
                    ),
                    BuiltinKind::UiProgress => format!(
                        "gen_ui_progress((float)({}), {})",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::UiSpacer => {
                        format!("gen_ui_spacer((float)({}))", self.format_expr(&args[0]))
                    }
                    BuiltinKind::UiBoxCount => "gen_ui_box_count()".to_string(),
                    BuiltinKind::UiLayoutUs => "gen_ui_layout_us()".to_string(),
                    BuiltinKind::UiSetMouse => format!(
                        "gen_ui_set_mouse((float)({}), (float)({}), {}, {})",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1]),
                        self.format_expr(&args[2]),
                        self.format_expr(&args[3])
                    ),
                    BuiltinKind::UiBoxX => format!("gen_ui_box_x((int32_t)({}))", self.format_expr(&args[0])),
                    BuiltinKind::UiBoxY => format!("gen_ui_box_y((int32_t)({}))", self.format_expr(&args[0])),
                    BuiltinKind::UiBoxW => format!("gen_ui_box_w((int32_t)({}))", self.format_expr(&args[0])),
                    BuiltinKind::UiBoxH => format!("gen_ui_box_h((int32_t)({}))", self.format_expr(&args[0])),
                    BuiltinKind::UiWindowOpen => format!(
                        "gen_ui_window_open({}, (int32_t)({}), (int32_t)({}))",
                        self.format_cstr(&args[0]),
                        self.format_expr(&args[1]),
                        self.format_expr(&args[2])
                    ),
                    BuiltinKind::UiWindowPoll => "gen_ui_window_poll()".to_string(),
                    BuiltinKind::UiWindowPresent => "gen_ui_window_present()".to_string(),
                    BuiltinKind::UiWindowWidth => "gen_ui_window_width()".to_string(),
                    BuiltinKind::UiWindowHeight => "gen_ui_window_height()".to_string(),
                    BuiltinKind::UiKeyChar => "gen_ui_key_char()".to_string(),
                    BuiltinKind::UiIcon => format!(
                        "gen_ui_icon({}, (float)({}), (uint32_t)({}))",
                        self.format_cstr(&args[0]),
                        self.format_expr(&args[1]),
                        self.format_expr(&args[2])
                    ),
                    BuiltinKind::UiIconButton => format!(
                        "gen_ui_icon_button({}, {}, (float)({}), {})",
                        self.format_cstr(&args[0]),
                        self.format_cstr(&args[1]),
                        self.format_expr(&args[2]),
                        self.format_expr(&args[3])
                    ),
                    BuiltinKind::UiRenderBmp => {
                        format!("gen_ui_render_bmp({})", self.format_cstr(&args[0]))
                    }
                    BuiltinKind::UiScrollBegin => format!(
                        "gen_ui_scroll_begin({}, {})",
                        self.format_cstr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::UiScrollEnd => "gen_ui_scroll_end()".to_string(),
                    BuiltinKind::UiSetScroll => format!(
                        "gen_ui_set_scroll({}, (float)({}))",
                        self.format_cstr(&args[0]),
                        self.format_expr(&args[1])
                    ),
                    BuiltinKind::UiGetScroll => {
                        format!("gen_ui_get_scroll({})", self.format_cstr(&args[0]))
                    }
                    BuiltinKind::UiSlider => format!(
                        "gen_ui_slider({}, (float)({}), {}, (uint32_t)({}), (uint32_t)({}))",
                        self.format_cstr(&args[0]),
                        self.format_expr(&args[1]),
                        self.format_expr(&args[2]),
                        self.format_expr(&args[3]),
                        self.format_expr(&args[4])
                    ),
                    BuiltinKind::UiMouseX => "gen_ui_mouse_x()".to_string(),
                    BuiltinKind::UiMouseY => "gen_ui_mouse_y()".to_string(),
                    BuiltinKind::UiMouseDown => "gen_ui_mouse_down()".to_string(),
                    BuiltinKind::UiIsHovered => {
                        format!("gen_ui_is_hovered({})", self.format_cstr(&args[0]))
                    }
                    BuiltinKind::UiCanvasBlit => format!(
                        "gen_ui_canvas_blit({}, (int32_t)({}), (int32_t)({}))",
                        self.format_expr(&args[0]),
                        self.format_expr(&args[1]),
                        self.format_expr(&args[2])
                    ),
                    BuiltinKind::UiKeyDown => format!(
                        "gen_ui_key_down((int32_t)({}))",
                        self.format_expr(&args[0])
                    ),
                    BuiltinKind::Print
                    | BuiltinKind::Println
                    | BuiltinKind::BytesPush
                    | BuiltinKind::ListPush => "((void)0)".to_string(),
                },
            },
        }
    }
}

pub fn c_type(ty: &Type) -> String {
    match ty {
        Type::U8 => "uint8_t".to_string(),
        Type::I32 => "int32_t".to_string(),
        Type::I64 => "int64_t".to_string(),
        Type::U32 => "uint32_t".to_string(),
        Type::U64 => "uint64_t".to_string(),
        Type::F32 => "float".to_string(),
        Type::F64 => "double".to_string(),
        Type::Bool => "bool".to_string(),
        Type::Void => "void".to_string(),
        Type::Str => "const char*".to_string(),
        Type::Bytes => "GenBytes*".to_string(),
        Type::Style => "const struct GenStyle*".to_string(),
        Type::List(_) => "GenList*".to_string(),
        Type::Vec3 => "GenVec3".to_string(),
        Type::Ball3 => "GenBall3".to_string(),
        Type::Rotor3 => "GenRotor3".to_string(),
        Type::Struct(n) | Type::Soa(n) => n.clone(),
        Type::Ref(n) => format!("{}*", n),
        Type::SoaColumn(inner) => format!("{}*", c_type(inner)),
        Type::Nil => "void*".to_string(),
    }
}

fn type_suffix(ty: &Type) -> &'static str {
    match ty {
        Type::U8 => "u8",
        Type::I32 => "i32",
        Type::I64 => "i64",
        Type::U32 => "u32",
        Type::U64 => "u64",
        Type::F32 => "f32",
        Type::F64 => "f64",
        _ => "i32",
    }
}

pub fn c_ident(name: &str) -> String {
    match name {
        "auto" | "break" | "case" | "char" | "const" | "continue" | "default" | "do"
        | "double" | "else" | "enum" | "extern" | "float" | "for" | "goto" | "if" | "inline"
        | "int" | "long" | "register" | "restrict" | "return" | "short" | "signed" | "sizeof"
        | "static" | "struct" | "switch" | "typedef" | "union" | "unsigned" | "void"
        | "volatile" | "while" | "main" => format!("_gv_{}", name),
        _ => name.to_string(),
    }
}

pub fn format_c_float(v: f64, is_f32: bool) -> String {
    let mut s = String::new();
    let _ = write!(&mut s, "{}", v);
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        s.push_str(".0");
    }
    if is_f32 {
        s.push('f');
    }
    s
}

pub fn c_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            c => out.push(c),
        }
    }
    out
}

fn format_style_props_c(p: &ResolvedStyleProps) -> String {
    format!(
        "{{ {}u, {}u, {}u, {}u, {}u, {}u, {}u, {}u, {}u, {}u, {}u, {}u, {}u, {}u, {}u, {}u, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, 0x{:08X}u, 0x{:08X}u, 0x{:08X}u, {}, {}, {}, {}, 0x{:08X}u, {}, {}, {}, {}, {}, {}, {}, {}, {}, 0x{:08X}u }}",
        p.layout,
        p.align,
        p.justify,
        if p.bold { 1 } else { 0 },
        if p.mono { 1 } else { 0 },
        p.elevation,
        p.display,
        if p.flex_wrap { 1 } else { 0 },
        p.overflow,
        p.position,
        p.pos_mask,
        p.text_align,
        if p.wrap { 1 } else { 0 },
        p.border_mask,
        p.font_weight,
        p.grid_cols,
        p.z_index,
        format_c_float(p.gap as f64, true),
        format_c_float(p.pad_t as f64, true),
        format_c_float(p.pad_r as f64, true),
        format_c_float(p.pad_b as f64, true),
        format_c_float(p.pad_l as f64, true),
        format_c_float(p.margin_t as f64, true),
        format_c_float(p.margin_r as f64, true),
        format_c_float(p.margin_b as f64, true),
        format_c_float(p.margin_l as f64, true),
        format_c_float(p.width as f64, true),
        format_c_float(p.height as f64, true),
        format_c_float(p.min_w as f64, true),
        format_c_float(p.max_w as f64, true),
        format_c_float(p.min_h as f64, true),
        format_c_float(p.max_h as f64, true),
        format_c_float(p.grow as f64, true),
        format_c_float(p.top as f64, true),
        format_c_float(p.right as f64, true),
        format_c_float(p.bottom as f64, true),
        format_c_float(p.left as f64, true),
        p.bg,
        p.bg2,
        p.color,
        format_c_float(p.border_t as f64, true),
        format_c_float(p.border_r as f64, true),
        format_c_float(p.border_b as f64, true),
        format_c_float(p.border_l as f64, true),
        p.border_color,
        format_c_float(p.radius as f64, true),
        format_c_float(p.font_size as f64, true),
        format_c_float(p.line_height as f64, true),
        format_c_float(p.opacity as f64, true),
        format_c_float(p.gradient_angle as f64, true),
        format_c_float(p.backdrop_blur as f64, true),
        format_c_float(p.shadow_x as f64, true),
        format_c_float(p.shadow_y as f64, true),
        format_c_float(p.shadow_blur as f64, true),
        p.shadow_color,
    )
}

fn collect_gc_lets(
    stmts: &[TypedStmt],
    cursor: &mut usize,
    name_counts: &mut HashMap<String, usize>,
    stmt_to_cname: &mut HashMap<usize, String>,
    out_decls: &mut Vec<(String, Type)>,
) {
    for s in stmts {
        let idx = *cursor;
        *cursor += 1;
        match &s.kind {
            TypedStmtKind::Let { name, ty, .. } => {
                if ty.is_gc_managed() {
                    let count = name_counts.entry(name.clone()).or_insert(0);
                    *count += 1;
                    let cname = if *count == 1 {
                        format!("_gcv_{}", c_ident(name))
                    } else {
                        format!("_gcv_{}_{}", c_ident(name), *count)
                    };
                    stmt_to_cname.insert(idx, cname.clone());
                    out_decls.push((cname, ty.clone()));
                }
            }
            TypedStmtKind::If {
                then_body,
                elsif_branches,
                else_body,
                ..
            } => {
                collect_gc_lets(then_body, cursor, name_counts, stmt_to_cname, out_decls);
                for (_, b) in elsif_branches {
                    collect_gc_lets(b, cursor, name_counts, stmt_to_cname, out_decls);
                }
                if let Some(b) = else_body {
                    collect_gc_lets(b, cursor, name_counts, stmt_to_cname, out_decls);
                }
            }
            TypedStmtKind::While { body, .. }
            | TypedStmtKind::For { body, .. }
            | TypedStmtKind::Settle { body, .. }
            | TypedStmtKind::Arena { body, .. }
            | TypedStmtKind::UiPanel { body, .. } => {
                collect_gc_lets(body, cursor, name_counts, stmt_to_cname, out_decls);
            }
            _ => {}
        }
    }
}

fn collect_address_taken(
    stmts: &[TypedStmt],
    fn_sigs: &HashMap<String, FnSig>,
    out: &mut HashSet<String>,
) {
    for s in stmts {
        match &s.kind {
            TypedStmtKind::Let { value, .. }
            | TypedStmtKind::Assign { value, .. }
            | TypedStmtKind::ExprStmt { expr: value } => {
                collect_addr_expr(value, fn_sigs, out);
            }
            TypedStmtKind::Return { value: Some(e) } => collect_addr_expr(e, fn_sigs, out),
            TypedStmtKind::If {
                cond,
                then_body,
                elsif_branches,
                else_body,
            } => {
                collect_addr_expr(cond, fn_sigs, out);
                collect_address_taken(then_body, fn_sigs, out);
                for (c, b) in elsif_branches {
                    collect_addr_expr(c, fn_sigs, out);
                    collect_address_taken(b, fn_sigs, out);
                }
                if let Some(b) = else_body {
                    collect_address_taken(b, fn_sigs, out);
                }
            }
            TypedStmtKind::While { cond, body, .. } => {
                collect_addr_expr(cond, fn_sigs, out);
                collect_address_taken(body, fn_sigs, out);
            }
            TypedStmtKind::For { body, .. }
            | TypedStmtKind::Settle { body, .. }
            | TypedStmtKind::Arena { body, .. }
            | TypedStmtKind::UiPanel { body, .. } => {
                collect_address_taken(body, fn_sigs, out);
            }
            _ => {}
        }
    }
}

fn collect_addr_expr(
    e: &TypedExpr,
    fn_sigs: &HashMap<String, FnSig>,
    out: &mut HashSet<String>,
) {
    match &e.kind {
        TypedExprKind::Call { target, args } => {
            if let CallTarget::UserFn(fname) = target {
                if let Some(sig) = fn_sigs.get(fname) {
                    for (arg, (_, is_mut, pty)) in args.iter().zip(sig.params.iter()) {
                        if *is_mut && !pty.is_soa() {
                            if let TypedExprKind::Var { name, .. } = &arg.kind {
                                out.insert(name.clone());
                            }
                        }
                    }
                }
            }
            for a in args {
                collect_addr_expr(a, fn_sigs, out);
            }
        }
        TypedExprKind::Unary { operand, .. } => collect_addr_expr(operand, fn_sigs, out),
        TypedExprKind::Binary { left, right, .. } => {
            collect_addr_expr(left, fn_sigs, out);
            collect_addr_expr(right, fn_sigs, out);
        }
        TypedExprKind::Cast { expr, .. }
        | TypedExprKind::FieldAccess { object: expr, .. }
        | TypedExprKind::RefFieldAccess { object: expr, .. }
        | TypedExprKind::CollectionLen { object: expr, .. }
        | TypedExprKind::SoaLen { object: expr, .. }
        | TypedExprKind::SoaColumn { object: expr, .. } => collect_addr_expr(expr, fn_sigs, out),
        TypedExprKind::Index { object, index, .. }
        | TypedExprKind::SoaIndex { object, index, .. } => {
            collect_addr_expr(object, fn_sigs, out);
            collect_addr_expr(index, fn_sigs, out);
        }
        _ => {}
    }
}

fn is_omp_safe_for_body(stmts: &[TypedStmt]) -> bool {
    let mut local_vars: HashSet<String> = HashSet::new();
    is_omp_safe_stmts(stmts, &mut local_vars)
}

fn is_omp_safe_stmts(stmts: &[TypedStmt], locals: &mut HashSet<String>) -> bool {
    for s in stmts {
        match &s.kind {
            TypedStmtKind::Return { .. } | TypedStmtKind::Break => return false,
            TypedStmtKind::Let { name, .. } => {
                locals.insert(name.clone());
            }
            TypedStmtKind::Assign { target, .. } => match target {
                TypedAssignTarget::Var { name, .. } => {
                    if !locals.contains(name) {
                        return false;
                    }
                }
                TypedAssignTarget::Field { base, .. } => {
                    if !locals.contains(base) {
                        return false;
                    }
                }
                TypedAssignTarget::SoaIndex { .. } => {}
                TypedAssignTarget::RefField { .. } | TypedAssignTarget::Index { .. } => {
                    return false;
                }
            },
            TypedStmtKind::If {
                then_body,
                elsif_branches,
                else_body,
                ..
            } => {
                let mut l1 = locals.clone();
                if !is_omp_safe_stmts(then_body, &mut l1) {
                    return false;
                }
                for (_, eb) in elsif_branches {
                    let mut le = locals.clone();
                    if !is_omp_safe_stmts(eb, &mut le) {
                        return false;
                    }
                }
                if let Some(eb) = else_body {
                    let mut le = locals.clone();
                    if !is_omp_safe_stmts(eb, &mut le) {
                        return false;
                    }
                }
            }
            TypedStmtKind::While { body, .. } => {
                let mut lw = locals.clone();
                if !is_omp_safe_stmts(body, &mut lw) {
                    return false;
                }
            }
            TypedStmtKind::For { var, body, .. } | TypedStmtKind::Settle { var, body, .. } => {
                let mut lf = locals.clone();
                lf.insert(var.clone());
                if !is_omp_safe_stmts(body, &mut lf) {
                    return false;
                }
            }
            TypedStmtKind::Arena { .. } | TypedStmtKind::UiPanel { .. } => return false,
            _ => {}
        }
    }
    true
}
