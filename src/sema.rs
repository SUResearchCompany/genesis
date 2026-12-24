use crate::ast::*;
use crate::lexer::Span;
use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    U8,
    I32,
    I64,
    U32,
    U64,
    F32,
    F64,
    Bool,
    Void,
    Str,
    Bytes,
    Style,
    List(Box<Type>),
    Vec3,
    Ball3,
    Rotor3,
    Struct(String),
    Ref(String),
    Soa(String),
    SoaColumn(Box<Type>),
    Nil,
}

impl Type {
    pub fn is_int(&self) -> bool {
        matches!(self, Type::U8 | Type::I32 | Type::I64 | Type::U32 | Type::U64)
    }

    pub fn is_signed_int(&self) -> bool {
        matches!(self, Type::I32 | Type::I64)
    }

    pub fn is_float(&self) -> bool {
        matches!(self, Type::F32 | Type::F64)
    }

    pub fn is_numeric(&self) -> bool {
        self.is_int() || self.is_float()
    }

    pub fn is_soa(&self) -> bool {
        matches!(self, Type::Soa(_))
    }

    pub fn is_soa_column(&self) -> bool {
        matches!(self, Type::SoaColumn(_))
    }

    pub fn is_struct(&self) -> bool {
        matches!(self, Type::Struct(_))
    }

    pub fn is_ref(&self) -> bool {
        matches!(self, Type::Ref(_))
    }

    pub fn is_gc_managed(&self) -> bool {
        matches!(
            self,
            Type::Str | Type::Bytes | Type::Ref(_) | Type::List(_)
        )
    }

    pub fn is_printable(&self) -> bool {
        matches!(
            self,
            Type::U8
                | Type::I32
                | Type::I64
                | Type::U32
                | Type::U64
                | Type::F32
                | Type::F64
                | Type::Bool
                | Type::Str
                | Type::Vec3
                | Type::Ball3
                | Type::Rotor3
        )
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::U8 => write!(f, "u8"),
            Type::I32 => write!(f, "i32"),
            Type::I64 => write!(f, "i64"),
            Type::U32 => write!(f, "u32"),
            Type::U64 => write!(f, "u64"),
            Type::F32 => write!(f, "f32"),
            Type::F64 => write!(f, "f64"),
            Type::Bool => write!(f, "bool"),
            Type::Void => write!(f, "void"),
            Type::Str => write!(f, "str"),
            Type::Bytes => write!(f, "Bytes"),
            Type::Style => write!(f, "Style"),
            Type::List(inner) => write!(f, "list[{}]", inner),
            Type::Vec3 => write!(f, "vec3"),
            Type::Ball3 => write!(f, "ball3"),
            Type::Rotor3 => write!(f, "rotor3"),
            Type::Struct(n) => write!(f, "{}", n),
            Type::Ref(n) => write!(f, "{}", n),
            Type::Soa(n) => write!(f, "{}", n),
            Type::SoaColumn(inner) => write!(f, "soa_col<{}>", inner),
            Type::Nil => write!(f, "nil"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SemaError {
    pub message: String,
    pub span: Span,
}

impl fmt::Display for SemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Type/Semantic error at {}:{}: {}",
            self.span.line, self.span.col, self.message
        )
    }
}

#[derive(Debug, Clone)]
pub struct ArenaOrigin {
    pub arena_id: usize,
    pub arena_name: String,
    pub scope_depth: usize,
}

#[derive(Debug, Clone)]
pub struct TypedField {
    pub name: String,
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TypedContract {
    pub expr: TypedExpr,
    pub text: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TypedStructDef {
    pub name: String,
    pub fields: Vec<TypedField>,
    pub invariants: Vec<TypedContract>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TypedRefDef {
    pub name: String,
    pub fields: Vec<TypedField>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct ResolvedStyleProps {
    pub layout: u8,         // 0 = col, 1 = row
    pub align: u8,          // 0 = start, 1 = center, 2 = end, 3 = stretch
    pub justify: u8,        // 0 = start, 1 = center, 2 = end, 3 = space_between
    pub bold: bool,
    pub mono: bool,
    pub elevation: u8,      // 0 = flat, 1 = raised, 2 = lifted, 3 = inset, 4 = soft
    pub display: u8,        // 0 = flex, 1 = grid, 2 = block
    pub flex_wrap: bool,
    pub overflow: u8,       // 0 = visible, 1 = hidden, 2 = scroll
    pub position: u8,       // 0 = relative, 1 = absolute
    pub pos_mask: u8,       // bit0=top, bit1=right, bit2=bottom, bit3=left
    pub text_align: u8,     // 0 = auto/left, 1 = center, 2 = right
    pub wrap: bool,         // multi-line word wrapping
    pub border_mask: u8,    // bit0=top, bit1=right, bit2=bottom, bit3=left
    pub font_weight: u16,
    pub grid_cols: u16,
    pub z_index: i16,
    pub gap: f32,
    pub pad_t: f32,
    pub pad_r: f32,
    pub pad_b: f32,
    pub pad_l: f32,
    pub margin_t: f32,
    pub margin_r: f32,
    pub margin_b: f32,
    pub margin_l: f32,
    pub width: f32,         // 0 = auto
    pub height: f32,        // 0 = auto
    pub min_w: f32,
    pub max_w: f32,
    pub min_h: f32,
    pub max_h: f32,
    pub grow: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
    pub bg: u32,            // 0xAARRGGBB (0 = transparent)
    pub bg2: u32,           // 0 = solid bg; non-zero = gradient bg -> bg2
    pub color: u32,         // 0xAARRGGBB
    pub border_t: f32,
    pub border_r: f32,
    pub border_b: f32,
    pub border_l: f32,
    pub border_color: u32,
    pub radius: f32,
    pub font_size: f32,
    pub line_height: f32,   // 0 = default (1.40x)
    pub opacity: f32,       // 0.0..1.0
    pub gradient_angle: f32,// degrees (default 135.0)
    pub backdrop_blur: f32, // px (default 0.0)
    pub shadow_x: f32,
    pub shadow_y: f32,
    pub shadow_blur: f32,
    pub shadow_color: u32,
}

impl Default for ResolvedStyleProps {
    fn default() -> Self {
        Self {
            layout: 0,
            align: 0,
            justify: 0,
            bold: false,
            mono: false,
            elevation: 0,
            display: 0,
            flex_wrap: false,
            overflow: 0,
            position: 0,
            pos_mask: 0,
            text_align: 0,
            wrap: false,
            border_mask: 0,
            font_weight: 400,
            grid_cols: 0,
            z_index: 0,
            gap: 0.0,
            pad_t: 0.0,
            pad_r: 0.0,
            pad_b: 0.0,
            pad_l: 0.0,
            margin_t: 0.0,
            margin_r: 0.0,
            margin_b: 0.0,
            margin_l: 0.0,
            width: 0.0,
            height: 0.0,
            min_w: 0.0,
            max_w: 0.0,
            min_h: 0.0,
            max_h: 0.0,
            grow: 0.0,
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
            bg: 0x0000_0000,
            bg2: 0x0000_0000,
            color: 0xFFF4_F6FA,
            border_t: 0.0,
            border_r: 0.0,
            border_b: 0.0,
            border_l: 0.0,
            border_color: 0x0000_0000,
            radius: 0.0,
            font_size: 14.0,
            line_height: 0.0,
            opacity: 1.0,
            gradient_angle: 135.0,
            backdrop_blur: 0.0,
            shadow_x: 0.0,
            shadow_y: 0.0,
            shadow_blur: 0.0,
            shadow_color: 0x0000_0000,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TypedStyleDef {
    pub name: String,
    pub base: ResolvedStyleProps,
    pub hover: ResolvedStyleProps,
    pub active: ResolvedStyleProps,
    pub has_hover: bool,
    pub has_active: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TypedSoaDef {
    pub name: String,
    pub fields: Vec<TypedField>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TypedParam {
    pub name: String,
    pub is_mut: bool,
    pub is_ref: bool, // true when mut non-SoA param (passed by pointer)
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct TypedFnDef {
    pub name: String,
    pub is_kernel: bool,
    pub params: Vec<TypedParam>,
    pub ret_type: Type,
    pub requires: Vec<TypedContract>,
    pub ensures: Vec<TypedContract>,
    pub body: Vec<TypedStmt>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct FnSig {
    pub is_kernel: bool,
    pub params: Vec<(String, bool, Type)>,
    pub ret_type: Type,
}

#[derive(Debug, Clone)]
pub struct TypedProgram {
    pub structs: Vec<TypedStructDef>,
    pub ref_structs: Vec<TypedRefDef>,
    pub soas: Vec<TypedSoaDef>,
    pub styles: Vec<TypedStyleDef>,
    pub functions: Vec<TypedFnDef>,
    pub struct_map: HashMap<String, TypedStructDef>,
    pub ref_map: HashMap<String, TypedRefDef>,
    pub soa_map: HashMap<String, TypedSoaDef>,
    pub style_map: HashMap<String, TypedStyleDef>,
    pub fn_sigs: HashMap<String, FnSig>,
    pub uses_gc: bool,
    pub uses_ui: bool,
}

#[derive(Debug, Clone)]
pub enum TypedAssignTarget {
    Var {
        name: String,
        ty: Type,
        is_ref_param: bool,
    },
    Field {
        base: String,
        struct_name: String,
        field: String,
        field_ty: Type,
        base_is_ref: bool,
    },
    RefField {
        base: String,
        ref_name: String,
        field: String,
        field_ty: Type,
    },
    Index {
        base: String,
        index: TypedExpr,
        elem_ty: Type,
        is_bytes: bool,
    },
    SoaIndex {
        base: String,
        soa_name: String,
        field: String,
        index: TypedExpr,
        elem_ty: Type,
    },
}

#[derive(Debug, Clone)]
pub struct TypedStmt {
    pub kind: TypedStmtKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TypedStmtKind {
    Let {
        name: String,
        ty: Type,
        value: TypedExpr,
        mutable: bool,
    },
    Assign {
        target: TypedAssignTarget,
        value: TypedExpr,
    },
    If {
        cond: TypedExpr,
        then_body: Vec<TypedStmt>,
        elsif_branches: Vec<(TypedExpr, Vec<TypedStmt>)>,
        else_body: Option<Vec<TypedStmt>>,
    },
    While {
        cond: TypedExpr,
        invariants: Vec<TypedContract>,
        body: Vec<TypedStmt>,
    },
    For {
        var: String,
        var_ty: Type,
        start: TypedExpr,
        end: TypedExpr,
        invariants: Vec<TypedContract>,
        body: Vec<TypedStmt>,
    },
    Settle {
        var: String,
        var_ty: Type,
        start: TypedExpr,
        end: TypedExpr,
        until: TypedExpr,
        invariants: Vec<TypedContract>,
        body: Vec<TypedStmt>,
    },
    Arena {
        name: String,
        body: Vec<TypedStmt>,
    },
    UiPanel {
        style: TypedExpr,
        body: Vec<TypedStmt>,
    },
    Return {
        value: Option<TypedExpr>,
    },
    Break,
    Continue,
    Assert {
        cond: TypedExpr,
        text: String,
    },
    ExprStmt {
        expr: TypedExpr,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuiltinKind {
    Print,
    Println,
    ClockMs,
    Sqrt,
    Sqrtf,
    Abs,
    Min,
    Max,
    // v0.2 3D Geometric & Cayley Rotor Primitives
    Vec3Ctor,
    Ball3Ctor,
    Ball3Project,
    Rotor3Ctor,
    Dot,
    Cross,
    Len3,
    Norm3,
    Rotate,
    // v0.2 Deterministic Pure-Rational Fast Math
    FastSig,
    FastTanh,
    FastLn,
    FastRsqrt,
    // v0.2 Zero-Heap Sparse Active-Set Selection
    TopkSelect,
    // v0.3 Optional Generational GC, Dynamic Strings/Bytes/Lists, File I/O & CLI Args
    GcCollect,
    GcLiveBytes,
    GcTotalAllocs,
    GcLastPauseUs,
    GcCollections,
    StrLen,
    StrConcat,
    StrEq,
    StrSlice,
    StrFromInt,
    StrFromFloat,
    BytesToStr,
    StrToBytes,
    FileReadBytes,
    FileWriteBytes,
    FileSize,
    FileReadRange,
    ExecCmd,
    ArgCount,
    ArgGet,
    BytesNew,
    BytesPush,
    ListNew,
    ListPush,
    // v0.4 First-Class Immediate-Mode Flexbox UI & Native Win32 Desktop Renderer
    UiBeginFrame,
    UiEndFrame,
    UiBegin,
    UiEnd,
    UiText,
    UiButton,
    UiProgress,
    UiSpacer,
    UiBoxCount,
    UiLayoutUs,
    UiSetMouse,
    UiBoxX,
    UiBoxY,
    UiBoxW,
    UiBoxH,
    UiWindowOpen,
    UiWindowPoll,
    UiWindowPresent,
    UiWindowWidth,
    UiWindowHeight,
    UiKeyChar,
    UiIcon,
    UiIconButton,
    UiRenderBmp,
    // v0.5 Modern HTML+CSS Parity Builtins (Scroll containers, Slider, Pointer/Hover queries)
    UiScrollBegin,
    UiScrollEnd,
    UiSetScroll,
    UiGetScroll,
    UiSlider,
    UiMouseX,
    UiMouseY,
    UiMouseDown,
    UiIsHovered,
    UiCanvasBlit,
    UiKeyDown,
}

#[derive(Debug, Clone)]
pub enum CallTarget {
    UserFn(String),
    Builtin(BuiltinKind),
    StructCtor(String),
    RefCtor(String),
}

#[derive(Debug, Clone)]
pub struct TypedExpr {
    pub kind: TypedExprKind,
    pub ty: Type,
    pub arena_origin: Option<ArenaOrigin>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TypedExprKind {
    IntLit(i64),
    FloatLit(f64),
    BoolLit(bool),
    StrLit(String),
    Nil,
    StyleRef(String),
    Var {
        name: String,
        is_ref_param: bool,
    },
    Unary {
        op: UnaryOp,
        operand: Box<TypedExpr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<TypedExpr>,
        right: Box<TypedExpr>,
    },
    Call {
        target: CallTarget,
        args: Vec<TypedExpr>,
    },
    SoaAlloc {
        soa_name: String,
        arena_name: String,
        count: Box<TypedExpr>,
    },
    FieldAccess {
        object: Box<TypedExpr>,
        struct_name: String,
        field: String,
    },
    RefFieldAccess {
        object: Box<TypedExpr>,
        ref_name: String,
        field: String,
    },
    CollectionLen {
        object: Box<TypedExpr>,
        is_bytes: bool,
    },
    Index {
        object: Box<TypedExpr>,
        index: Box<TypedExpr>,
        is_bytes: bool,
    },
    SoaLen {
        object: Box<TypedExpr>,
        soa_name: String,
    },
    SoaColumn {
        object: Box<TypedExpr>,
        soa_name: String,
        field: String,
        elem_ty: Type,
        is_mut: bool,
    },
    SoaIndex {
        object: Box<TypedExpr>,
        soa_name: String,
        field: String,
        index: Box<TypedExpr>,
    },
    Cast {
        expr: Box<TypedExpr>,
        to_ty: Type,
    },
}

#[derive(Debug, Clone)]
struct VarInfo {
    ty: Type,
    binding_mutable: bool,
    soa_mutable: bool,
    is_ref_param: bool,
    scope_depth: usize,
    arena_origin: Option<ArenaOrigin>,
}

#[derive(Debug, Clone)]
struct ArenaScope {
    id: usize,
    name: String,
    scope_depth: usize,
}

pub fn check(program: &Program) -> Result<TypedProgram, SemaError> {
    let mut checker = Checker::new();
    checker.check_program(program)
}

struct Checker {
    struct_defs: HashMap<String, Vec<TypedField>>,
    ref_defs: HashMap<String, Vec<TypedField>>,
    soa_defs: HashMap<String, Vec<TypedField>>,
    style_defs: HashMap<String, TypedStyleDef>,
    fn_sigs: HashMap<String, FnSig>,
    scopes: Vec<HashMap<String, VarInfo>>,
    active_arenas: Vec<ArenaScope>,
    next_arena_id: usize,
    loop_depth: usize,
    current_ret_type: Type,
    current_fn_name: String,
    current_is_kernel: bool,
    uses_gc: bool,
    uses_ui: bool,
}

impl Checker {
    fn new() -> Self {
        Self {
            struct_defs: HashMap::new(),
            ref_defs: HashMap::new(),
            soa_defs: HashMap::new(),
            style_defs: HashMap::new(),
            fn_sigs: HashMap::new(),
            scopes: Vec::new(),
            active_arenas: Vec::new(),
            next_arena_id: 1,
            loop_depth: 0,
            current_ret_type: Type::Void,
            current_fn_name: String::new(),
            current_is_kernel: false,
            uses_gc: false,
            uses_ui: false,
        }
    }

    fn require_ui_not_kernel(&mut self, what: &str, span: Span) -> Result<(), SemaError> {
        self.uses_ui = true;
        if self.current_is_kernel {
            return Err(SemaError {
                message: format!(
                    "UI call {} is forbidden inside bare-metal 'kernel' '{}'",
                    what, self.current_fn_name
                ),
                span,
            });
        }
        Ok(())
    }

    fn require_not_kernel(&mut self, what: &str, span: Span) -> Result<(), SemaError> {
        self.uses_gc = true;
        if self.current_is_kernel {
            return Err(SemaError {
                message: format!(
                    "GC-managed {} is forbidden inside bare-metal 'kernel' '{}' (kernels stay 100% zero-GC & GPU-compatible; use 'soa' + 'arena')",
                    what, self.current_fn_name
                ),
                span,
            });
        }
        Ok(())
    }

    fn scope_depth(&self) -> usize {
        self.scopes.len()
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn declare_var(&mut self, name: String, info: VarInfo, span: Span) -> Result<(), SemaError> {
        let top = self.scopes.last_mut().expect("scope stack non-empty");
        if top.contains_key(&name) {
            return Err(SemaError {
                message: format!("duplicate variable '{}' in the same scope", name),
                span,
            });
        }
        top.insert(name, info);
        Ok(())
    }

    fn lookup_var(&self, name: &str) -> Option<&VarInfo> {
        for scope in self.scopes.iter().rev() {
            if let Some(info) = scope.get(name) {
                return Some(info);
            }
        }
        None
    }

    fn lookup_arena(&self, name: &str) -> Option<&ArenaScope> {
        self.active_arenas.iter().rev().find(|a| a.name == name)
    }

    fn resolve_type(&self, ty: &TypeExpr, span: Span) -> Result<Type, SemaError> {
        match ty {
            TypeExpr::U8 => Ok(Type::U8),
            TypeExpr::I32 => Ok(Type::I32),
            TypeExpr::I64 => Ok(Type::I64),
            TypeExpr::U32 => Ok(Type::U32),
            TypeExpr::U64 => Ok(Type::U64),
            TypeExpr::F32 => Ok(Type::F32),
            TypeExpr::F64 => Ok(Type::F64),
            TypeExpr::Bool => Ok(Type::Bool),
            TypeExpr::Void => Ok(Type::Void),
            TypeExpr::Str => Ok(Type::Str),
            TypeExpr::Bytes => Ok(Type::Bytes),
            TypeExpr::Style => Ok(Type::Style),
            TypeExpr::List(inner) => {
                let elem = self.resolve_type(inner, span)?;
                if elem == Type::Void || elem.is_soa() {
                    return Err(SemaError {
                        message: format!("'list[{}]' cannot hold '{}' elements", elem, elem),
                        span,
                    });
                }
                Ok(Type::List(Box::new(elem)))
            }
            TypeExpr::Vec3 => Ok(Type::Vec3),
            TypeExpr::Ball3 => Ok(Type::Ball3),
            TypeExpr::Rotor3 => Ok(Type::Rotor3),
            TypeExpr::Named(name) => {
                if self.struct_defs.contains_key(name) {
                    Ok(Type::Struct(name.clone()))
                } else if self.ref_defs.contains_key(name) {
                    Ok(Type::Ref(name.clone()))
                } else if self.soa_defs.contains_key(name) {
                    Ok(Type::Soa(name.clone()))
                } else {
                    Err(SemaError {
                        message: format!("unknown type '{}'", name),
                        span,
                    })
                }
            }
        }
    }

    fn check_program(&mut self, program: &Program) -> Result<TypedProgram, SemaError> {
        // Pass 1: register all type names and check for duplicates
        let mut type_names: HashSet<String> = HashSet::new();
        for item in &program.items {
            match item {
                Item::Import(_, _) => {}
                Item::Struct(s) => {
                    if !type_names.insert(s.name.clone()) {
                        return Err(SemaError {
                            message: format!("duplicate type definition '{}'", s.name),
                            span: s.span,
                        });
                    }
                    self.struct_defs.insert(s.name.clone(), Vec::new());
                }
                Item::RefStruct(r) => {
                    if !type_names.insert(r.name.clone()) {
                        return Err(SemaError {
                            message: format!("duplicate type definition '{}'", r.name),
                            span: r.span,
                        });
                    }
                    self.ref_defs.insert(r.name.clone(), Vec::new());
                    self.uses_gc = true;
                }
                Item::Soa(s) => {
                    if !type_names.insert(s.name.clone()) {
                        return Err(SemaError {
                            message: format!("duplicate type definition '{}'", s.name),
                            span: s.span,
                        });
                    }
                    self.soa_defs.insert(s.name.clone(), Vec::new());
                }
                Item::Style(st) => {
                    if !type_names.insert(st.name.clone()) {
                        return Err(SemaError {
                            message: format!("duplicate style/type definition '{}'", st.name),
                            span: st.span,
                        });
                    }
                    self.uses_ui = true;
                }
                Item::Function(_) => {}
            }
        }

        // Pass 1b: compile-time validate & topologically resolve all `style` definitions
        let mut raw_styles: HashMap<String, &StyleDef> = HashMap::new();
        let mut style_order: Vec<String> = Vec::new();
        for item in &program.items {
            if let Item::Style(st) = item {
                raw_styles.insert(st.name.clone(), st);
                style_order.push(st.name.clone());
            }
        }
        let mut typed_styles: Vec<TypedStyleDef> = Vec::with_capacity(style_order.len());
        let mut style_prop_cache: HashMap<String, (Vec<StyleProp>, Vec<StyleProp>, Vec<StyleProp>)> =
            HashMap::new();
        for sname in &style_order {
            let mut visiting = HashSet::new();
            let resolved = resolve_style_recursive(
                sname,
                &raw_styles,
                &mut self.style_defs,
                &mut style_prop_cache,
                &mut visiting,
            )?;
            typed_styles.push(resolved);
        }

        // Pass 2: resolve struct, ref, & soa fields
        let mut raw_structs = Vec::new();
        let mut typed_refs = Vec::new();
        let mut typed_soas = Vec::new();

        for item in &program.items {
            match item {
                Item::Import(_, _) => {}
                Item::Struct(s) => {
                    let mut seen_fields = HashSet::new();
                    let mut tfields = Vec::new();
                    for f in &s.fields {
                        if !seen_fields.insert(f.name.clone()) {
                            return Err(SemaError {
                                message: format!(
                                    "duplicate field '{}' in struct '{}'",
                                    f.name, s.name
                                ),
                                span: f.span,
                            });
                        }
                        let ty = self.resolve_type(&f.ty, f.span)?;
                        if ty == Type::Void || ty.is_gc_managed() || ty.is_soa() {
                            return Err(SemaError {
                                message: format!(
                                    "struct '{}' field '{}' cannot have type '{}' (value structs may only hold numeric, bool, 3D geometry, or value struct fields; use 'ref' for GC-managed objects)",
                                    s.name, f.name, ty
                                ),
                                span: f.span,
                            });
                        }
                        tfields.push(TypedField {
                            name: f.name.clone(),
                            ty,
                            span: f.span,
                        });
                    }
                    self.struct_defs.insert(s.name.clone(), tfields.clone());
                    raw_structs.push((s, tfields));
                }
                Item::RefStruct(r) => {
                    let mut seen_fields = HashSet::new();
                    let mut tfields = Vec::new();
                    for f in &r.fields {
                        if !seen_fields.insert(f.name.clone()) {
                            return Err(SemaError {
                                message: format!(
                                    "duplicate field '{}' in ref '{}'",
                                    f.name, r.name
                                ),
                                span: f.span,
                            });
                        }
                        let ty = self.resolve_type(&f.ty, f.span)?;
                        if ty == Type::Void || ty.is_soa() {
                            return Err(SemaError {
                                message: format!(
                                    "ref '{}' field '{}' cannot have type '{}'",
                                    r.name, f.name, ty
                                ),
                                span: f.span,
                            });
                        }
                        tfields.push(TypedField {
                            name: f.name.clone(),
                            ty,
                            span: f.span,
                        });
                    }
                    self.ref_defs.insert(r.name.clone(), tfields.clone());
                    typed_refs.push(TypedRefDef {
                        name: r.name.clone(),
                        fields: tfields,
                        span: r.span,
                    });
                }
                Item::Soa(s) => {
                    let mut seen_fields = HashSet::new();
                    let mut tfields = Vec::new();
                    for f in &s.fields {
                        if f.name == "len" {
                            return Err(SemaError {
                                message: format!(
                                    "SoA '{}' cannot define field named 'len' (reserved for table length)",
                                    s.name
                                ),
                                span: f.span,
                            });
                        }
                        if !seen_fields.insert(f.name.clone()) {
                            return Err(SemaError {
                                message: format!("duplicate field '{}' in soa '{}'", f.name, s.name),
                                span: f.span,
                            });
                        }
                        let ty = self.resolve_type(&f.ty, f.span)?;
                        if !(ty.is_numeric() || ty == Type::Bool) {
                            return Err(SemaError {
                                message: format!(
                                    "soa '{}' field '{}' must have a primitive numeric or bool type for SIMD/GPU layout, found '{}'",
                                    s.name, f.name, ty
                                ),
                                span: f.span,
                            });
                        }
                        tfields.push(TypedField {
                            name: f.name.clone(),
                            ty,
                            span: f.span,
                        });
                    }
                    if tfields.is_empty() {
                        return Err(SemaError {
                            message: format!("soa '{}' must declare at least one field", s.name),
                            span: s.span,
                        });
                    }
                    self.soa_defs.insert(s.name.clone(), tfields.clone());
                    typed_soas.push(TypedSoaDef {
                        name: s.name.clone(),
                        fields: tfields,
                        span: s.span,
                    });
                }
                Item::Style(_) | Item::Function(_) => {}
            }
        }

        // Check for cyclic struct definitions
        for (s, _) in &raw_structs {
            let mut visiting = HashSet::new();
            self.check_struct_cycle(&s.name, &mut visiting, s.span)?;
        }

        // Pass 3: register all function & kernel signatures
        for item in &program.items {
            if let Item::Function(f) = item {
                if self.fn_sigs.contains_key(&f.name) {
                    return Err(SemaError {
                        message: format!("duplicate function definition '{}'", f.name),
                        span: f.span,
                    });
                }
                if type_names.contains(&f.name) {
                    return Err(SemaError {
                        message: format!(
                            "function '{}' conflicts with type of the same name",
                            f.name
                        ),
                        span: f.span,
                    });
                }
                let mut seen_params = HashSet::new();
                let mut params = Vec::new();
                for p in &f.params {
                    if !seen_params.insert(p.name.clone()) {
                        return Err(SemaError {
                            message: format!(
                                "duplicate parameter '{}' in function '{}'",
                                p.name, f.name
                            ),
                            span: p.span,
                        });
                    }
                    let ty = self.resolve_type(&p.ty, p.span)?;
                    if ty == Type::Void {
                        return Err(SemaError {
                            message: format!("parameter '{}' cannot have type 'void'", p.name),
                            span: p.span,
                        });
                    }
                    if ty.is_gc_managed() {
                        if f.is_kernel {
                            return Err(SemaError {
                                message: format!(
                                    "kernel '{}' parameter '{}' cannot have GC-managed type '{}'",
                                    f.name, p.name, ty
                                ),
                                span: p.span,
                            });
                        }
                        self.uses_gc = true;
                    }
                    params.push((p.name.clone(), p.is_mut, ty));
                }
                let ret_type = self.resolve_type(&f.ret_type, f.span)?;
                if ret_type.is_gc_managed() {
                    self.uses_gc = true;
                }
                if f.is_kernel && ret_type != Type::Void {
                    return Err(SemaError {
                        message: format!(
                            "kernel '{}' must return 'void', found '{}'",
                            f.name, ret_type
                        ),
                        span: f.span,
                    });
                }
                if f.name == "main" {
                    if !params.is_empty() {
                        return Err(SemaError {
                            message: "'main' function must take no parameters".to_string(),
                            span: f.span,
                        });
                    }
                    if ret_type != Type::Void && ret_type != Type::I32 {
                        return Err(SemaError {
                            message: format!(
                                "'main' function must return 'void' or 'i32', found '{}'",
                                ret_type
                            ),
                            span: f.span,
                        });
                    }
                }
                self.fn_sigs.insert(
                    f.name.clone(),
                    FnSig {
                        is_kernel: f.is_kernel,
                        params,
                        ret_type,
                    },
                );
            }
        }

        // Pass 4: check struct invariants
        let mut typed_structs = Vec::new();
        for (s, tfields) in raw_structs {
            let mut invariants = Vec::new();
            if !s.invariants.is_empty() {
                self.push_scope();
                let depth = self.scope_depth();
                for f in &tfields {
                    self.declare_var(
                        f.name.clone(),
                        VarInfo {
                            ty: f.ty.clone(),
                            binding_mutable: false,
                            soa_mutable: false,
                            is_ref_param: false,
                            scope_depth: depth,
                            arena_origin: None,
                        },
                        f.span,
                    )?;
                }
                for inv in &s.invariants {
                    let expr = self.check_expr(&inv.expr, Some(&Type::Bool))?;
                    if expr.ty != Type::Bool {
                        return Err(SemaError {
                            message: format!(
                                "struct invariant must evaluate to 'bool', found '{}'",
                                expr.ty
                            ),
                            span: inv.span,
                        });
                    }
                    invariants.push(TypedContract {
                        expr,
                        text: inv.text.clone(),
                        span: inv.span,
                    });
                }
                self.pop_scope();
            }
            typed_structs.push(TypedStructDef {
                name: s.name.clone(),
                fields: tfields,
                invariants,
                span: s.span,
            });
        }

        // Pass 5: check function & kernel bodies
        let mut typed_functions = Vec::new();
        for item in &program.items {
            if let Item::Function(f) = item {
                typed_functions.push(self.check_function(f)?);
            }
        }

        let struct_map = typed_structs
            .iter()
            .map(|s| (s.name.clone(), s.clone()))
            .collect();
        let ref_map = typed_refs
            .iter()
            .map(|r| (r.name.clone(), r.clone()))
            .collect();
        let soa_map = typed_soas
            .iter()
            .map(|s| (s.name.clone(), s.clone()))
            .collect();

        let style_map = typed_styles
            .iter()
            .map(|s| (s.name.clone(), s.clone()))
            .collect();

        Ok(TypedProgram {
            structs: typed_structs,
            ref_structs: typed_refs,
            soas: typed_soas,
            styles: typed_styles,
            functions: typed_functions,
            struct_map,
            ref_map,
            soa_map,
            style_map,
            fn_sigs: self.fn_sigs.clone(),
            uses_gc: self.uses_gc,
            uses_ui: self.uses_ui,
        })
    }

    fn check_struct_cycle(
        &self,
        name: &str,
        visiting: &mut HashSet<String>,
        span: Span,
    ) -> Result<(), SemaError> {
        if !visiting.insert(name.to_string()) {
            return Err(SemaError {
                message: format!("cyclic struct definition involving '{}'", name),
                span,
            });
        }
        if let Some(fields) = self.struct_defs.get(name) {
            for f in fields {
                if let Type::Struct(ref nested) = f.ty {
                    self.check_struct_cycle(nested, visiting, f.span)?;
                }
            }
        }
        visiting.remove(name);
        Ok(())
    }

    fn check_function(&mut self, f: &FnDef) -> Result<TypedFnDef, SemaError> {
        let sig = self.fn_sigs[&f.name].clone();
        self.current_ret_type = sig.ret_type.clone();
        self.current_fn_name = f.name.clone();
        self.current_is_kernel = f.is_kernel;
        self.loop_depth = 0;
        self.active_arenas.clear();

        self.push_scope();
        let param_depth = self.scope_depth();

        let mut typed_params = Vec::new();
        for (p, (_, is_mut, ty)) in f.params.iter().zip(sig.params.iter()) {
            let is_ref = *is_mut && !ty.is_soa();
            let info = VarInfo {
                ty: ty.clone(),
                binding_mutable: *is_mut && !ty.is_soa(),
                soa_mutable: *is_mut && ty.is_soa(),
                is_ref_param: is_ref,
                scope_depth: param_depth,
                arena_origin: None,
            };
            self.declare_var(p.name.clone(), info, p.span)?;
            typed_params.push(TypedParam {
                name: p.name.clone(),
                is_mut: *is_mut,
                is_ref,
                ty: ty.clone(),
                span: p.span,
            });
        }

        // Check requires clauses (with parameters in scope)
        let mut typed_requires = Vec::new();
        for req in &f.requires {
            let expr = self.check_expr(&req.expr, Some(&Type::Bool))?;
            if expr.ty != Type::Bool {
                return Err(SemaError {
                    message: format!(
                        "'requires' contract must have type 'bool', found '{}'",
                        expr.ty
                    ),
                    span: req.span,
                });
            }
            typed_requires.push(TypedContract {
                expr,
                text: req.text.clone(),
                span: req.span,
            });
        }

        // Check ensures clauses (with parameters + optional 'result' in scope)
        let mut typed_ensures = Vec::new();
        if !f.ensures.is_empty() {
            self.push_scope();
            if sig.ret_type != Type::Void {
                let d = self.scope_depth();
                self.declare_var(
                    "result".to_string(),
                    VarInfo {
                        ty: sig.ret_type.clone(),
                        binding_mutable: false,
                        soa_mutable: false,
                        is_ref_param: false,
                        scope_depth: d,
                        arena_origin: None,
                    },
                    f.span,
                )?;
            }
            for ens in &f.ensures {
                let expr = self.check_expr(&ens.expr, Some(&Type::Bool))?;
                if expr.ty != Type::Bool {
                    return Err(SemaError {
                        message: format!(
                            "'ensures' contract must have type 'bool', found '{}'",
                            expr.ty
                        ),
                        span: ens.span,
                    });
                }
                typed_ensures.push(TypedContract {
                    expr,
                    text: ens.text.clone(),
                    span: ens.span,
                });
            }
            self.pop_scope();
        }

        // Check function body
        let mut typed_body = Vec::new();
        for stmt in &f.body {
            typed_body.push(self.check_stmt(stmt)?);
        }

        self.pop_scope();

        if sig.ret_type != Type::Void && !stmts_always_return(&typed_body) {
            return Err(SemaError {
                message: format!(
                    "function '{}' with return type '{}' does not return a value on all paths",
                    f.name, sig.ret_type
                ),
                span: f.span,
            });
        }

        Ok(TypedFnDef {
            name: f.name.clone(),
            is_kernel: f.is_kernel,
            params: typed_params,
            ret_type: sig.ret_type,
            requires: typed_requires,
            ensures: typed_ensures,
            body: typed_body,
            span: f.span,
        })
    }

    fn check_stmt(&mut self, stmt: &Stmt) -> Result<TypedStmt, SemaError> {
        let kind = match &stmt.kind {
            StmtKind::Let {
                name,
                ty,
                value,
                mutable,
            } => {
                let expected = match ty {
                    Some(te) => Some(self.resolve_type(te, stmt.span)?),
                    None => None,
                };
                let tval = self.check_expr(value, expected.as_ref())?;
                if tval.ty == Type::Void {
                    return Err(SemaError {
                        message: format!("cannot bind variable '{}' to a 'void' expression", name),
                        span: stmt.span,
                    });
                }
                if tval.ty.is_soa_column() {
                    return Err(SemaError {
                        message: format!(
                            "cannot bind SoA column slice to '{}' (index it with '[i]' or pass directly to 'topk_select')",
                            name
                        ),
                        span: stmt.span,
                    });
                }
                if tval.ty == Type::Nil {
                    return Err(SemaError {
                        message: format!(
                            "cannot infer concrete 'ref' type for '{}' = nil (add a type annotation like 'var {}: Node = nil')",
                            name, name
                        ),
                        span: stmt.span,
                    });
                }
                if tval.ty.is_gc_managed() {
                    self.require_not_kernel(&format!("binding of type '{}'", tval.ty), stmt.span)?;
                }
                if let Some(ref exp) = expected {
                    if &tval.ty != exp {
                        return Err(SemaError {
                            message: format!(
                                "type mismatch in '{}' binding: expected '{}', found '{}'",
                                name, exp, tval.ty
                            ),
                            span: value.span,
                        });
                    }
                }
                // Determine SoA mutability:
                // - Fresh SoaAlloc is mutable
                // - Copying an existing SoA var inherits its soa_mutable
                let soa_mutable = if tval.ty.is_soa() {
                    match &tval.kind {
                        TypedExprKind::SoaAlloc { .. } => true,
                        TypedExprKind::Var { name: src, .. } => self
                            .lookup_var(src)
                            .map(|v| v.soa_mutable)
                            .unwrap_or(false),
                        _ => true,
                    }
                } else {
                    false
                };
                let depth = self.scope_depth();
                let ty_resolved = tval.ty.clone();
                let info = VarInfo {
                    ty: ty_resolved.clone(),
                    binding_mutable: *mutable,
                    soa_mutable,
                    is_ref_param: false,
                    scope_depth: depth,
                    arena_origin: tval.arena_origin.clone(),
                };
                self.declare_var(name.clone(), info, stmt.span)?;
                TypedStmtKind::Let {
                    name: name.clone(),
                    ty: ty_resolved,
                    value: tval,
                    mutable: *mutable,
                }
            }
            StmtKind::Assign { target, value } => match target {
                AssignTarget::Var(name) => {
                    let info = self.lookup_var(name).cloned().ok_or_else(|| SemaError {
                        message: format!("cannot assign to undefined variable '{}'", name),
                        span: stmt.span,
                    })?;
                    if !info.binding_mutable {
                        return Err(SemaError {
                            message: format!(
                                "cannot assign to immutable binding '{}' (declare with 'var' to allow reassignment)",
                                name
                            ),
                            span: stmt.span,
                        });
                    }
                    let tval = self.check_expr(value, Some(&info.ty))?;
                    if tval.ty != info.ty {
                        return Err(SemaError {
                            message: format!(
                                "assignment type mismatch for '{}': expected '{}', found '{}'",
                                name, info.ty, tval.ty
                            ),
                            span: value.span,
                        });
                    }
                    // Static arena escape check: cannot assign inner-arena handle to outer-scope var
                    if let Some(ref origin) = tval.arena_origin {
                        if info.scope_depth < origin.scope_depth {
                            return Err(SemaError {
                                message: format!(
                                    "Arena escape error: cannot assign value allocated in arena '{}' to outer variable '{}' that outlives the arena",
                                    origin.arena_name, name
                                ),
                                span: stmt.span,
                            });
                        }
                    }
                    TypedStmtKind::Assign {
                        target: TypedAssignTarget::Var {
                            name: name.clone(),
                            ty: info.ty,
                            is_ref_param: info.is_ref_param,
                        },
                        value: tval,
                    }
                }
                AssignTarget::Field { base, field } => {
                    let info = self.lookup_var(base).cloned().ok_or_else(|| SemaError {
                        message: format!("undefined variable '{}'", base),
                        span: stmt.span,
                    })?;
                    match &info.ty {
                        Type::Soa(_) if field == "len" => {
                            return Err(SemaError {
                                message: format!("cannot assign to read-only SoA length '{}.len'", base),
                                span: stmt.span,
                            });
                        }
                        Type::Ball3 => {
                            return Err(SemaError {
                                message: format!(
                                    "cannot directly mutate field '{}.{}' on 'ball3' (use 'ball3(x, y, z)' or 'ball3_project(v)' to preserve unit-ball invariant ||b|| <= 1)",
                                    base, field
                                ),
                                span: stmt.span,
                            });
                        }
                        Type::Vec3 => {
                            if !info.binding_mutable {
                                return Err(SemaError {
                                    message: format!(
                                        "cannot mutate field '{}.{}' of immutable vec3 '{}' (use 'var' or 'mut')",
                                        base, field, base
                                    ),
                                    span: stmt.span,
                                });
                            }
                            if !matches!(field.as_str(), "x" | "y" | "z") {
                                return Err(SemaError {
                                    message: format!("'vec3' has no field '{}' (expected 'x', 'y', or 'z')", field),
                                    span: stmt.span,
                                });
                            }
                            let tval = self.check_expr(value, Some(&Type::F32))?;
                            if tval.ty != Type::F32 {
                                return Err(SemaError {
                                    message: format!(
                                        "type mismatch assigning to '{}.{}': expected 'f32', found '{}'",
                                        base, field, tval.ty
                                    ),
                                    span: value.span,
                                });
                            }
                            TypedStmtKind::Assign {
                                target: TypedAssignTarget::Field {
                                    base: base.clone(),
                                    struct_name: "vec3".to_string(),
                                    field: field.clone(),
                                    field_ty: Type::F32,
                                    base_is_ref: info.is_ref_param,
                                },
                                value: tval,
                            }
                        }
                        Type::Ref(rname) => {
                            let fields = &self.ref_defs[rname];
                            let fdef = fields.iter().find(|f| f.name == *field).ok_or_else(|| {
                                SemaError {
                                    message: format!("ref '{}' has no field '{}'", rname, field),
                                    span: stmt.span,
                                }
                            })?;
                            let fty = fdef.ty.clone();
                            let tval = self.check_expr(value, Some(&fty))?;
                            if tval.ty != fty {
                                return Err(SemaError {
                                    message: format!(
                                        "type mismatch assigning to '{}.{}': expected '{}', found '{}'",
                                        base, field, fty, tval.ty
                                    ),
                                    span: value.span,
                                });
                            }
                            TypedStmtKind::Assign {
                                target: TypedAssignTarget::RefField {
                                    base: base.clone(),
                                    ref_name: rname.clone(),
                                    field: field.clone(),
                                    field_ty: fty,
                                },
                                value: tval,
                            }
                        }
                        Type::Struct(sname) => {
                            if !info.binding_mutable {
                                return Err(SemaError {
                                    message: format!(
                                        "cannot mutate field '{}.{}' of immutable binding '{}' (use 'var' or 'mut')",
                                        base, field, base
                                    ),
                                    span: stmt.span,
                                });
                            }
                            let fields = &self.struct_defs[sname];
                            let fdef = fields.iter().find(|f| f.name == *field).ok_or_else(|| {
                                SemaError {
                                    message: format!("struct '{}' has no field '{}'", sname, field),
                                    span: stmt.span,
                                }
                            })?;
                            let fty = fdef.ty.clone();
                            let tval = self.check_expr(value, Some(&fty))?;
                            if tval.ty != fty {
                                return Err(SemaError {
                                    message: format!(
                                        "type mismatch assigning to '{}.{}': expected '{}', found '{}'",
                                        base, field, fty, tval.ty
                                    ),
                                    span: value.span,
                                });
                            }
                            TypedStmtKind::Assign {
                                target: TypedAssignTarget::Field {
                                    base: base.clone(),
                                    struct_name: sname.clone(),
                                    field: field.clone(),
                                    field_ty: fty,
                                    base_is_ref: info.is_ref_param,
                                },
                                value: tval,
                            }
                        }
                        other => {
                            return Err(SemaError {
                                message: format!(
                                    "cannot assign to field '{}' on value of type '{}'",
                                    field, other
                                ),
                                span: stmt.span,
                            });
                        }
                    }
                }
                AssignTarget::Index { base, index } => {
                    let info = self.lookup_var(base).cloned().ok_or_else(|| SemaError {
                        message: format!("undefined variable '{}'", base),
                        span: stmt.span,
                    })?;
                    let (elem_ty, is_bytes) = match &info.ty {
                        Type::Bytes => (Type::U8, true),
                        Type::List(inner) => ((**inner).clone(), false),
                        other => {
                            return Err(SemaError {
                                message: format!(
                                    "indexed assignment '{}[...]' requires 'Bytes' or 'list[T]', found '{}'",
                                    base, other
                                ),
                                span: stmt.span,
                            });
                        }
                    };
                    let tidx = self.check_expr(index, Some(&Type::I32))?;
                    if !tidx.ty.is_int() {
                        return Err(SemaError {
                            message: format!("index must be an integer, found '{}'", tidx.ty),
                            span: index.span,
                        });
                    }
                    let tval = self.check_expr(value, Some(&elem_ty))?;
                    if tval.ty != elem_ty {
                        return Err(SemaError {
                            message: format!(
                                "type mismatch assigning to '{}[...]': expected '{}', found '{}'",
                                base, elem_ty, tval.ty
                            ),
                            span: value.span,
                        });
                    }
                    TypedStmtKind::Assign {
                        target: TypedAssignTarget::Index {
                            base: base.clone(),
                            index: tidx,
                            elem_ty,
                            is_bytes,
                        },
                        value: tval,
                    }
                }
                AssignTarget::SoaIndex { base, field, index } => {
                    let info = self.lookup_var(base).cloned().ok_or_else(|| SemaError {
                        message: format!("undefined variable '{}'", base),
                        span: stmt.span,
                    })?;
                    let soa_name = match &info.ty {
                        Type::Soa(n) => n.clone(),
                        other => {
                            return Err(SemaError {
                                message: format!(
                                    "indexed field assignment '{}.{}[...]' requires an 'soa' type, found '{}'",
                                    base, field, other
                                ),
                                span: stmt.span,
                            });
                        }
                    };
                    if !info.soa_mutable {
                        return Err(SemaError {
                            message: format!(
                                "cannot mutate SoA table '{}.{}[...]' through immutable parameter '{}' (mark parameter as 'mut {}')",
                                base, field, base, soa_name
                            ),
                            span: stmt.span,
                        });
                    }
                    let elem_ty = self.soa_defs[&soa_name]
                        .iter()
                        .find(|f| f.name == *field)
                        .map(|f| f.ty.clone())
                        .ok_or_else(|| SemaError {
                            message: format!("soa '{}' has no field '{}'", soa_name, field),
                            span: stmt.span,
                        })?;
                    let tidx = self.check_expr(index, Some(&Type::I32))?;
                    if !tidx.ty.is_int() {
                        return Err(SemaError {
                            message: format!(
                                "SoA index must be an integer, found '{}'",
                                tidx.ty
                            ),
                            span: index.span,
                        });
                    }
                    let tval = self.check_expr(value, Some(&elem_ty))?;
                    if tval.ty != elem_ty {
                        return Err(SemaError {
                            message: format!(
                                "type mismatch assigning to '{}.{}[...]': expected '{}', found '{}'",
                                base, field, elem_ty, tval.ty
                            ),
                            span: value.span,
                        });
                    }
                    TypedStmtKind::Assign {
                        target: TypedAssignTarget::SoaIndex {
                            base: base.clone(),
                            soa_name,
                            field: field.clone(),
                            index: tidx,
                            elem_ty,
                        },
                        value: tval,
                    }
                }
            },
            StmtKind::If {
                cond,
                then_body,
                elsif_branches,
                else_body,
            } => {
                let tcond = self.check_expr(cond, Some(&Type::Bool))?;
                if tcond.ty != Type::Bool {
                    return Err(SemaError {
                        message: format!("'if' condition must be 'bool', found '{}'", tcond.ty),
                        span: cond.span,
                    });
                }
                let tthen = self.check_block(then_body)?;
                let mut telsifs = Vec::new();
                for (ec, eb) in elsif_branches {
                    let tec = self.check_expr(ec, Some(&Type::Bool))?;
                    if tec.ty != Type::Bool {
                        return Err(SemaError {
                            message: format!(
                                "'elsif' condition must be 'bool', found '{}'",
                                tec.ty
                            ),
                            span: ec.span,
                        });
                    }
                    let teb = self.check_block(eb)?;
                    telsifs.push((tec, teb));
                }
                let telse = match else_body {
                    Some(eb) => Some(self.check_block(eb)?),
                    None => None,
                };
                TypedStmtKind::If {
                    cond: tcond,
                    then_body: tthen,
                    elsif_branches: telsifs,
                    else_body: telse,
                }
            }
            StmtKind::While {
                cond,
                invariants,
                body,
            } => {
                let tcond = self.check_expr(cond, Some(&Type::Bool))?;
                if tcond.ty != Type::Bool {
                    return Err(SemaError {
                        message: format!(
                            "'while' condition must be 'bool', found '{}'",
                            tcond.ty
                        ),
                        span: cond.span,
                    });
                }
                let mut tinvs = Vec::new();
                for inv in invariants {
                    let e = self.check_expr(&inv.expr, Some(&Type::Bool))?;
                    if e.ty != Type::Bool {
                        return Err(SemaError {
                            message: format!(
                                "loop 'invariant' must be 'bool', found '{}'",
                                e.ty
                            ),
                            span: inv.span,
                        });
                    }
                    tinvs.push(TypedContract {
                        expr: e,
                        text: inv.text.clone(),
                        span: inv.span,
                    });
                }
                self.loop_depth += 1;
                let tbody = self.check_block(body)?;
                self.loop_depth -= 1;
                TypedStmtKind::While {
                    cond: tcond,
                    invariants: tinvs,
                    body: tbody,
                }
            }
            StmtKind::For {
                var,
                start,
                end,
                invariants,
                body,
            } => {
                // Infer range integer type bidirectionally (e.g. `0..n` matches `n`'s int type)
                let (tstart, tend) = if is_untyped_int_lit(start) && !is_untyped_int_lit(end) {
                    let te = self.check_expr(end, None)?;
                    let ts = self.check_expr(start, Some(&te.ty))?;
                    (ts, te)
                } else {
                    let ts = self.check_expr(start, None)?;
                    let te = self.check_expr(end, Some(&ts.ty))?;
                    (ts, te)
                };
                if !tstart.ty.is_int() {
                    return Err(SemaError {
                        message: format!(
                            "'for' range start must be an integer, found '{}'",
                            tstart.ty
                        ),
                        span: start.span,
                    });
                }
                if tend.ty != tstart.ty {
                    return Err(SemaError {
                        message: format!(
                            "'for' range bounds must have matching integer types, found '{}' and '{}'",
                            tstart.ty, tend.ty
                        ),
                        span: end.span,
                    });
                }
                let var_ty = tstart.ty.clone();
                self.push_scope();
                let depth = self.scope_depth();
                self.declare_var(
                    var.clone(),
                    VarInfo {
                        ty: var_ty.clone(),
                        binding_mutable: false,
                        soa_mutable: false,
                        is_ref_param: false,
                        scope_depth: depth,
                        arena_origin: None,
                    },
                    stmt.span,
                )?;
                let mut tinvs = Vec::new();
                for inv in invariants {
                    let e = self.check_expr(&inv.expr, Some(&Type::Bool))?;
                    if e.ty != Type::Bool {
                        return Err(SemaError {
                            message: format!(
                                "loop 'invariant' must be 'bool', found '{}'",
                                e.ty
                            ),
                            span: inv.span,
                        });
                    }
                    tinvs.push(TypedContract {
                        expr: e,
                        text: inv.text.clone(),
                        span: inv.span,
                    });
                }
                self.loop_depth += 1;
                let mut tbody = Vec::new();
                for s in body {
                    tbody.push(self.check_stmt(s)?);
                }
                self.loop_depth -= 1;
                self.pop_scope();
                TypedStmtKind::For {
                    var: var.clone(),
                    var_ty,
                    start: tstart,
                    end: tend,
                    invariants: tinvs,
                    body: tbody,
                }
            }
            StmtKind::Settle {
                var,
                start,
                end,
                until,
                invariants,
                body,
            } => {
                let (tstart, tend) = if is_untyped_int_lit(start) && !is_untyped_int_lit(end) {
                    let te = self.check_expr(end, None)?;
                    let ts = self.check_expr(start, Some(&te.ty))?;
                    (ts, te)
                } else {
                    let ts = self.check_expr(start, None)?;
                    let te = self.check_expr(end, Some(&ts.ty))?;
                    (ts, te)
                };
                if !tstart.ty.is_int() {
                    return Err(SemaError {
                        message: format!(
                            "'settle' range start must be an integer, found '{}'",
                            tstart.ty
                        ),
                        span: start.span,
                    });
                }
                if tend.ty != tstart.ty {
                    return Err(SemaError {
                        message: format!(
                            "'settle' range bounds must have matching integer types, found '{}' and '{}'",
                            tstart.ty, tend.ty
                        ),
                        span: end.span,
                    });
                }
                let var_ty = tstart.ty.clone();
                self.push_scope();
                let depth = self.scope_depth();
                self.declare_var(
                    var.clone(),
                    VarInfo {
                        ty: var_ty.clone(),
                        binding_mutable: false,
                        soa_mutable: false,
                        is_ref_param: false,
                        scope_depth: depth,
                        arena_origin: None,
                    },
                    stmt.span,
                )?;
                let tuntil = self.check_expr(until, Some(&Type::Bool))?;
                if tuntil.ty != Type::Bool {
                    return Err(SemaError {
                        message: format!(
                            "'settle' until condition must be 'bool', found '{}'",
                            tuntil.ty
                        ),
                        span: until.span,
                    });
                }
                let mut tinvs = Vec::new();
                for inv in invariants {
                    let e = self.check_expr(&inv.expr, Some(&Type::Bool))?;
                    if e.ty != Type::Bool {
                        return Err(SemaError {
                            message: format!(
                                "loop 'invariant' must be 'bool', found '{}'",
                                e.ty
                            ),
                            span: inv.span,
                        });
                    }
                    tinvs.push(TypedContract {
                        expr: e,
                        text: inv.text.clone(),
                        span: inv.span,
                    });
                }
                self.loop_depth += 1;
                let mut tbody = Vec::new();
                for s in body {
                    tbody.push(self.check_stmt(s)?);
                }
                self.loop_depth -= 1;
                self.pop_scope();
                TypedStmtKind::Settle {
                    var: var.clone(),
                    var_ty,
                    start: tstart,
                    end: tend,
                    until: tuntil,
                    invariants: tinvs,
                    body: tbody,
                }
            }
            StmtKind::Arena { name, body } => {
                if self.lookup_arena(name).is_some() {
                    return Err(SemaError {
                        message: format!(
                            "arena '{}' shadows an already-active arena of the same name",
                            name
                        ),
                        span: stmt.span,
                    });
                }
                self.push_scope();
                let depth = self.scope_depth();
                let arena_id = self.next_arena_id;
                self.next_arena_id += 1;
                self.active_arenas.push(ArenaScope {
                    id: arena_id,
                    name: name.clone(),
                    scope_depth: depth,
                });

                let mut tbody = Vec::new();
                for s in body {
                    tbody.push(self.check_stmt(s)?);
                }

                self.active_arenas.pop();
                self.pop_scope();
                TypedStmtKind::Arena {
                    name: name.clone(),
                    body: tbody,
                }
            }
            StmtKind::UiPanel { style, body } => {
                self.require_ui_not_kernel("'ui_panel(...) do ... end'", stmt.span)?;
                let tstyle = self.check_expr(style, Some(&Type::Style))?;
                if tstyle.ty != Type::Style {
                    return Err(SemaError {
                        message: format!(
                            "'ui_panel' expects a 'Style' argument, found '{}'",
                            tstyle.ty
                        ),
                        span: style.span,
                    });
                }
                let tbody = self.check_block(body)?;
                TypedStmtKind::UiPanel {
                    style: tstyle,
                    body: tbody,
                }
            }
            StmtKind::Return { value } => match value {
                None => {
                    if self.current_ret_type != Type::Void {
                        return Err(SemaError {
                            message: format!(
                                "function '{}' expects return value of type '{}'",
                                self.current_fn_name, self.current_ret_type
                            ),
                            span: stmt.span,
                        });
                    }
                    TypedStmtKind::Return { value: None }
                }
                Some(expr) => {
                    if self.current_ret_type == Type::Void {
                        return Err(SemaError {
                            message: format!(
                                "void function '{}' cannot return a value",
                                self.current_fn_name
                            ),
                            span: stmt.span,
                        });
                    }
                    let expected = self.current_ret_type.clone();
                    let tval = self.check_expr(expr, Some(&expected))?;
                    if tval.ty != expected {
                        return Err(SemaError {
                            message: format!(
                                "return type mismatch in '{}': expected '{}', found '{}'",
                                self.current_fn_name, expected, tval.ty
                            ),
                            span: expr.span,
                        });
                    }
                    // Static arena escape check!
                    if let Some(ref origin) = tval.arena_origin {
                        return Err(SemaError {
                            message: format!(
                                "Arena escape error: cannot return value allocated in arena '{}' outside its arena block (arena memory is deterministically freed at 'end')",
                                origin.arena_name
                            ),
                            span: stmt.span,
                        });
                    }
                    TypedStmtKind::Return { value: Some(tval) }
                }
            },
            StmtKind::Break => {
                if self.loop_depth == 0 {
                    return Err(SemaError {
                        message: "'break' used outside of a loop".to_string(),
                        span: stmt.span,
                    });
                }
                TypedStmtKind::Break
            }
            StmtKind::Continue => {
                if self.loop_depth == 0 {
                    return Err(SemaError {
                        message: "'continue' used outside of a loop".to_string(),
                        span: stmt.span,
                    });
                }
                TypedStmtKind::Continue
            }
            StmtKind::Assert { cond, text } => {
                let tcond = self.check_expr(cond, Some(&Type::Bool))?;
                if tcond.ty != Type::Bool {
                    return Err(SemaError {
                        message: format!("'assert' condition must be 'bool', found '{}'", tcond.ty),
                        span: cond.span,
                    });
                }
                TypedStmtKind::Assert {
                    cond: tcond,
                    text: text.clone(),
                }
            }
            StmtKind::ExprStmt { expr } => {
                let texpr = self.check_expr(expr, None)?;
                TypedStmtKind::ExprStmt { expr: texpr }
            }
        };

        Ok(TypedStmt {
            kind,
            span: stmt.span,
        })
    }

    fn check_block(&mut self, stmts: &[Stmt]) -> Result<Vec<TypedStmt>, SemaError> {
        self.push_scope();
        let mut out = Vec::with_capacity(stmts.len());
        for s in stmts {
            out.push(self.check_stmt(s)?);
        }
        self.pop_scope();
        Ok(out)
    }

    fn check_expr(&mut self, expr: &Expr, expected: Option<&Type>) -> Result<TypedExpr, SemaError> {
        match &expr.kind {
            ExprKind::IntLit(v) => {
                let ty = match expected {
                    Some(t) if t.is_int() => t.clone(),
                    _ => {
                        if *v >= i32::MIN as i64 && *v <= i32::MAX as i64 {
                            Type::I32
                        } else {
                            Type::I64
                        }
                    }
                };
                Ok(TypedExpr {
                    kind: TypedExprKind::IntLit(*v),
                    ty,
                    arena_origin: None,
                    span: expr.span,
                })
            }
            ExprKind::FloatLit(v) => {
                let ty = match expected {
                    Some(Type::F32) => Type::F32,
                    Some(Type::F64) => Type::F64,
                    _ => Type::F64,
                };
                Ok(TypedExpr {
                    kind: TypedExprKind::FloatLit(*v),
                    ty,
                    arena_origin: None,
                    span: expr.span,
                })
            }
            ExprKind::BoolLit(b) => Ok(TypedExpr {
                kind: TypedExprKind::BoolLit(*b),
                ty: Type::Bool,
                arena_origin: None,
                span: expr.span,
            }),
            ExprKind::StrLit(s) => Ok(TypedExpr {
                kind: TypedExprKind::StrLit(s.clone()),
                ty: Type::Str,
                arena_origin: None,
                span: expr.span,
            }),
            ExprKind::Nil => {
                self.require_not_kernel("'nil' reference", expr.span)?;
                let ty = match expected {
                    Some(t @ Type::Ref(_)) => t.clone(),
                    _ => Type::Nil,
                };
                Ok(TypedExpr {
                    kind: TypedExprKind::Nil,
                    ty,
                    arena_origin: None,
                    span: expr.span,
                })
            }
            ExprKind::BytesNew { len } => {
                self.require_not_kernel("'Bytes.new(...)' allocation", expr.span)?;
                let tlen = self.check_expr(len, Some(&Type::I32))?;
                if !tlen.ty.is_int() {
                    return Err(SemaError {
                        message: format!(
                            "'Bytes.new(n)' length must be an integer, found '{}'",
                            tlen.ty
                        ),
                        span: len.span,
                    });
                }
                Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::BytesNew),
                        args: vec![tlen],
                    },
                    ty: Type::Bytes,
                    arena_origin: None,
                    span: expr.span,
                })
            }
            ExprKind::ListNew { elem_ty } => {
                self.require_not_kernel("'list[T].new()' allocation", expr.span)?;
                let elem = match elem_ty {
                    Some(te) => self.resolve_type(te, expr.span)?,
                    None => match expected {
                        Some(Type::List(inner)) => (**inner).clone(),
                        _ => {
                            return Err(SemaError {
                                message: "cannot infer element type for 'List.new()' (use 'list[i32].new()' or annotate binding like 'var xs: list[i32] = List.new()')".to_string(),
                                span: expr.span,
                            });
                        }
                    },
                };
                if elem == Type::Void || elem.is_soa() {
                    return Err(SemaError {
                        message: format!("'list[{}]' cannot hold '{}' elements", elem, elem),
                        span: expr.span,
                    });
                }
                Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::ListNew),
                        args: Vec::new(),
                    },
                    ty: Type::List(Box::new(elem)),
                    arena_origin: None,
                    span: expr.span,
                })
            }
            ExprKind::Index { object, index } => {
                let tobj = self.check_expr(object, None)?;
                let (elem_ty, is_bytes) = match &tobj.ty {
                    Type::Bytes => (Type::U8, true),
                    Type::List(inner) => ((**inner).clone(), false),
                    other => {
                        return Err(SemaError {
                            message: format!(
                                "indexing '[...]' requires 'Bytes' or 'list[T]', found '{}'",
                                other
                            ),
                            span: expr.span,
                        });
                    }
                };
                let tidx = self.check_expr(index, Some(&Type::I32))?;
                if !tidx.ty.is_int() {
                    return Err(SemaError {
                        message: format!("index must be an integer, found '{}'", tidx.ty),
                        span: index.span,
                    });
                }
                Ok(TypedExpr {
                    kind: TypedExprKind::Index {
                        object: Box::new(tobj),
                        index: Box::new(tidx),
                        is_bytes,
                    },
                    ty: elem_ty,
                    arena_origin: None,
                    span: expr.span,
                })
            }
            ExprKind::MethodCall {
                object,
                method,
                args,
            } => {
                let tobj = self.check_expr(object, None)?;
                if method == "push" {
                    if args.len() != 1 {
                        return Err(SemaError {
                            message: format!("'.push(val)' expects 1 argument, found {}", args.len()),
                            span: expr.span,
                        });
                    }
                    match tobj.ty.clone() {
                        Type::Bytes => {
                            self.require_not_kernel("'Bytes.push'", expr.span)?;
                            let tv = self.check_expr(&args[0], Some(&Type::U8))?;
                            if tv.ty != Type::U8 {
                                return Err(SemaError {
                                    message: format!("'Bytes.push' expects 'u8', found '{}'", tv.ty),
                                    span: args[0].span,
                                });
                            }
                            return Ok(TypedExpr {
                                kind: TypedExprKind::Call {
                                    target: CallTarget::Builtin(BuiltinKind::BytesPush),
                                    args: vec![tobj, tv],
                                },
                                ty: Type::Void,
                                arena_origin: None,
                                span: expr.span,
                            });
                        }
                        Type::List(inner) => {
                            self.require_not_kernel("'list.push'", expr.span)?;
                            let tv = self.check_expr(&args[0], Some(&inner))?;
                            if tv.ty != *inner {
                                return Err(SemaError {
                                    message: format!(
                                        "'list[{}].push' expects '{}', found '{}'",
                                        inner, inner, tv.ty
                                    ),
                                    span: args[0].span,
                                });
                            }
                            return Ok(TypedExpr {
                                kind: TypedExprKind::Call {
                                    target: CallTarget::Builtin(BuiltinKind::ListPush),
                                    args: vec![tobj, tv],
                                },
                                ty: Type::Void,
                                arena_origin: None,
                                span: expr.span,
                            });
                        }
                        other => {
                            return Err(SemaError {
                                message: format!("type '{}' has no method 'push'", other),
                                span: expr.span,
                            });
                        }
                    }
                }
                Err(SemaError {
                    message: format!("type '{}' has no method '{}'", tobj.ty, method),
                    span: expr.span,
                })
            }
            ExprKind::Var(name) => {
                if let Some(info) = self.lookup_var(name).cloned() {
                    Ok(TypedExpr {
                        kind: TypedExprKind::Var {
                            name: name.clone(),
                            is_ref_param: info.is_ref_param,
                        },
                        ty: info.ty,
                        arena_origin: info.arena_origin,
                        span: expr.span,
                    })
                } else if self.style_defs.contains_key(name) {
                    self.uses_ui = true;
                    Ok(TypedExpr {
                        kind: TypedExprKind::StyleRef(name.clone()),
                        ty: Type::Style,
                        arena_origin: None,
                        span: expr.span,
                    })
                } else {
                    Err(SemaError {
                        message: format!("undefined variable or style '{}'", name),
                        span: expr.span,
                    })
                }
            }
            ExprKind::Unary { op, operand } => match op {
                UnaryOp::Neg => {
                    let top = self.check_expr(operand, expected)?;
                    if !(top.ty.is_signed_int() || top.ty.is_float() || top.ty == Type::Vec3) {
                        return Err(SemaError {
                            message: format!(
                                "unary '-' requires signed numeric or 'vec3' type, found '{}'",
                                top.ty
                            ),
                            span: expr.span,
                        });
                    }
                    let ty = top.ty.clone();
                    Ok(TypedExpr {
                        kind: TypedExprKind::Unary {
                            op: UnaryOp::Neg,
                            operand: Box::new(top),
                        },
                        ty,
                        arena_origin: None,
                        span: expr.span,
                    })
                }
                UnaryOp::Not => {
                    let top = self.check_expr(operand, Some(&Type::Bool))?;
                    if top.ty != Type::Bool {
                        return Err(SemaError {
                            message: format!("'not' requires 'bool' operand, found '{}'", top.ty),
                            span: expr.span,
                        });
                    }
                    Ok(TypedExpr {
                        kind: TypedExprKind::Unary {
                            op: UnaryOp::Not,
                            operand: Box::new(top),
                        },
                        ty: Type::Bool,
                        arena_origin: None,
                        span: expr.span,
                    })
                }
            },
            ExprKind::Binary { op, left, right } => {
                if op.is_logical() {
                    let tl = self.check_expr(left, Some(&Type::Bool))?;
                    let tr = self.check_expr(right, Some(&Type::Bool))?;
                    if tl.ty != Type::Bool || tr.ty != Type::Bool {
                        return Err(SemaError {
                            message: format!(
                                "logical '{}' requires 'bool' operands, found '{}' and '{}'",
                                op, tl.ty, tr.ty
                            ),
                            span: expr.span,
                        });
                    }
                    return Ok(TypedExpr {
                        kind: TypedExprKind::Binary {
                            op: *op,
                            left: Box::new(tl),
                            right: Box::new(tr),
                        },
                        ty: Type::Bool,
                        arena_origin: None,
                        span: expr.span,
                    });
                }

                // Bitwise shifts (allow integer shift count of any integer type)
                if matches!(op, BinaryOp::Shl | BinaryOp::Shr) {
                    let tl = self.check_expr(left, expected.filter(|t| t.is_int()))?;
                    if !tl.ty.is_int() {
                        return Err(SemaError {
                            message: format!(
                                "bitwise shift '{}' requires integer left operand, found '{}'",
                                op, tl.ty
                            ),
                            span: left.span,
                        });
                    }
                    let tr = self.check_expr(right, Some(&Type::I32))?;
                    if !tr.ty.is_int() {
                        return Err(SemaError {
                            message: format!(
                                "bitwise shift '{}' requires integer shift amount, found '{}'",
                                op, tr.ty
                            ),
                            span: right.span,
                        });
                    }
                    let ty = tl.ty.clone();
                    return Ok(TypedExpr {
                        kind: TypedExprKind::Binary {
                            op: *op,
                            left: Box::new(tl),
                            right: Box::new(tr),
                        },
                        ty,
                        arena_origin: None,
                        span: expr.span,
                    });
                }

                // Bidirectional typing for arithmetic, bitwise (& | ^), & comparison (including vec3 & ref/nil)
                let hint = if op.is_arithmetic() || op.is_bitwise() { expected } else { None };
                let (tl, tr) = if let Some(h) = hint.filter(|t| t.is_numeric()) {
                    let tl = self.check_expr(left, Some(h))?;
                    let tr = self.check_expr(right, Some(&tl.ty))?;
                    (tl, tr)
                } else if matches!(left.kind, ExprKind::Nil) && !matches!(right.kind, ExprKind::Nil) {
                    let tr = self.check_expr(right, None)?;
                    let tl = self.check_expr(left, Some(&tr.ty))?;
                    (tl, tr)
                } else if is_untyped_numeric_lit(left) && !is_untyped_numeric_lit(right) {
                    let tr = self.check_expr(right, None)?;
                    let l_hint = if tr.ty == Type::Vec3 { &Type::F32 } else { &tr.ty };
                    let tl = self.check_expr(left, Some(l_hint))?;
                    (tl, tr)
                } else {
                    let tl = self.check_expr(left, None)?;
                    let r_hint = if tl.ty == Type::Vec3 { &Type::F32 } else { &tl.ty };
                    let tr = self.check_expr(right, Some(r_hint))?;
                    (tl, tr)
                };

                // Bitwise AND / OR / XOR on matching integers
                if matches!(op, BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor) {
                    if !tl.ty.is_int() || tl.ty != tr.ty {
                        return Err(SemaError {
                            message: format!(
                                "bitwise '{}' requires matching integer operands, found '{}' and '{}'",
                                op, tl.ty, tr.ty
                            ),
                            span: expr.span,
                        });
                    }
                    let ty = tl.ty.clone();
                    return Ok(TypedExpr {
                        kind: TypedExprKind::Binary {
                            op: *op,
                            left: Box::new(tl),
                            right: Box::new(tr),
                        },
                        ty,
                        arena_origin: None,
                        span: expr.span,
                    });
                }

                // First-class vec3 operators: +, -, *, vec3*f32, f32*vec3, vec3/f32, ==, !=
                if tl.ty == Type::Vec3 || tr.ty == Type::Vec3 {
                    let res_ty = match (&tl.ty, &tr.ty, op) {
                        (Type::Vec3, Type::Vec3, BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul) => {
                            Type::Vec3
                        }
                        (Type::Vec3, Type::F32, BinaryOp::Mul | BinaryOp::Div)
                        | (Type::F32, Type::Vec3, BinaryOp::Mul) => Type::Vec3,
                        (Type::Vec3, Type::Vec3, BinaryOp::Eq | BinaryOp::Ne) => Type::Bool,
                        _ => {
                            return Err(SemaError {
                                message: format!(
                                    "unsupported operator '{}' for '{}' and '{}'",
                                    op, tl.ty, tr.ty
                                ),
                                span: expr.span,
                            });
                        }
                    };
                    return Ok(TypedExpr {
                        kind: TypedExprKind::Binary {
                            op: *op,
                            left: Box::new(tl),
                            right: Box::new(tr),
                        },
                        ty: res_ty,
                        arena_origin: None,
                        span: expr.span,
                    });
                }

                if tl.ty != tr.ty {
                    return Err(SemaError {
                        message: format!(
                            "type mismatch for '{}': left is '{}', right is '{}' (use explicit cast like 'as {}')",
                            op, tl.ty, tr.ty, tl.ty
                        ),
                        span: expr.span,
                    });
                }

                if op.is_arithmetic() {
                    if !tl.ty.is_numeric() {
                        return Err(SemaError {
                            message: format!(
                                "arithmetic operator '{}' requires numeric operands, found '{}'",
                                op, tl.ty
                            ),
                            span: expr.span,
                        });
                    }
                    if *op == BinaryOp::Mod && !tl.ty.is_int() {
                        return Err(SemaError {
                            message: format!(
                                "modulo operator '%' requires integer operands, found '{}'",
                                tl.ty
                            ),
                            span: expr.span,
                        });
                    }
                    let ty = tl.ty.clone();
                    Ok(TypedExpr {
                        kind: TypedExprKind::Binary {
                            op: *op,
                            left: Box::new(tl),
                            right: Box::new(tr),
                        },
                        ty,
                        arena_origin: None,
                        span: expr.span,
                    })
                } else {
                    // Comparison
                    match op {
                        BinaryOp::Eq | BinaryOp::Ne => {
                            if tl.ty == Type::Str {
                                self.uses_gc = true;
                            }
                            if !(tl.ty.is_numeric()
                                || tl.ty == Type::Bool
                                || tl.ty == Type::Str
                                || tl.ty.is_ref())
                            {
                                return Err(SemaError {
                                    message: format!(
                                        "operator '{}' cannot compare values of type '{}'",
                                        op, tl.ty
                                    ),
                                    span: expr.span,
                                });
                            }
                        }
                        BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                            if !tl.ty.is_numeric() {
                                return Err(SemaError {
                                    message: format!(
                                        "ordering operator '{}' requires numeric operands, found '{}'",
                                        op, tl.ty
                                    ),
                                    span: expr.span,
                                });
                            }
                        }
                        _ => unreachable!(),
                    }
                    Ok(TypedExpr {
                        kind: TypedExprKind::Binary {
                            op: *op,
                            left: Box::new(tl),
                            right: Box::new(tr),
                        },
                        ty: Type::Bool,
                        arena_origin: None,
                        span: expr.span,
                    })
                }
            }
            ExprKind::Cast { expr: inner, ty } => {
                let to_ty = self.resolve_type(ty, expr.span)?;
                let tinner = self.check_expr(inner, None)?;
                if !is_valid_cast(&tinner.ty, &to_ty) {
                    return Err(SemaError {
                        message: format!("cannot cast from '{}' to '{}'", tinner.ty, to_ty),
                        span: expr.span,
                    });
                }
                Ok(TypedExpr {
                    kind: TypedExprKind::Cast {
                        expr: Box::new(tinner),
                        to_ty: to_ty.clone(),
                    },
                    ty: to_ty,
                    arena_origin: None,
                    span: expr.span,
                })
            }
            ExprKind::SoaAlloc {
                soa_name,
                arena_name,
                count,
            } => {
                if !self.soa_defs.contains_key(soa_name) {
                    return Err(SemaError {
                        message: format!("'{}' is not a declared 'soa' table type", soa_name),
                        span: expr.span,
                    });
                }
                let arena = self.lookup_arena(arena_name).cloned().ok_or_else(|| SemaError {
                    message: format!(
                        "unknown arena '{}' (allocate inside an 'arena {} ... end' block)",
                        arena_name, arena_name
                    ),
                    span: expr.span,
                })?;
                let tcount = self.check_expr(count, Some(&Type::I32))?;
                if !tcount.ty.is_int() {
                    return Err(SemaError {
                        message: format!(
                            "SoA allocation count must be an integer, found '{}'",
                            tcount.ty
                        ),
                        span: count.span,
                    });
                }
                Ok(TypedExpr {
                    kind: TypedExprKind::SoaAlloc {
                        soa_name: soa_name.clone(),
                        arena_name: arena_name.clone(),
                        count: Box::new(tcount),
                    },
                    ty: Type::Soa(soa_name.clone()),
                    arena_origin: Some(ArenaOrigin {
                        arena_id: arena.id,
                        arena_name: arena.name,
                        scope_depth: arena.scope_depth,
                    }),
                    span: expr.span,
                })
            }
            ExprKind::FieldAccess { object, field } => {
                let tobj = self.check_expr(object, None)?;
                let obj_origin = tobj.arena_origin.clone();
                match tobj.ty.clone() {
                    Type::Soa(sname) => {
                        if field == "len" {
                            Ok(TypedExpr {
                                kind: TypedExprKind::SoaLen {
                                    object: Box::new(tobj),
                                    soa_name: sname,
                                },
                                ty: Type::I32,
                                arena_origin: None,
                                span: expr.span,
                            })
                        } else if let Some(fdef) = self.soa_defs[&sname]
                            .iter()
                            .find(|f| f.name == *field)
                            .cloned()
                        {
                            let is_mut = match &tobj.kind {
                                TypedExprKind::Var { name, .. } => self
                                    .lookup_var(name)
                                    .map(|v| v.soa_mutable)
                                    .unwrap_or(false),
                                _ => false,
                            };
                            Ok(TypedExpr {
                                kind: TypedExprKind::SoaColumn {
                                    object: Box::new(tobj),
                                    soa_name: sname,
                                    field: field.clone(),
                                    elem_ty: fdef.ty.clone(),
                                    is_mut,
                                },
                                ty: Type::SoaColumn(Box::new(fdef.ty)),
                                arena_origin: obj_origin,
                                span: expr.span,
                            })
                        } else {
                            Err(SemaError {
                                message: format!("soa '{}' has no field '{}'", sname, field),
                                span: expr.span,
                            })
                        }
                    }
                    Type::Vec3 => {
                        if matches!(field.as_str(), "x" | "y" | "z") {
                            Ok(TypedExpr {
                                kind: TypedExprKind::FieldAccess {
                                    object: Box::new(tobj),
                                    struct_name: "vec3".to_string(),
                                    field: field.clone(),
                                },
                                ty: Type::F32,
                                arena_origin: None,
                                span: expr.span,
                            })
                        } else {
                            Err(SemaError {
                                message: format!("'vec3' has no field '{}' (expected 'x', 'y', or 'z')", field),
                                span: expr.span,
                            })
                        }
                    }
                    Type::Ball3 => {
                        if matches!(field.as_str(), "x" | "y" | "z") {
                            Ok(TypedExpr {
                                kind: TypedExprKind::FieldAccess {
                                    object: Box::new(tobj),
                                    struct_name: "ball3".to_string(),
                                    field: field.clone(),
                                },
                                ty: Type::F32,
                                arena_origin: None,
                                span: expr.span,
                            })
                        } else {
                            Err(SemaError {
                                message: format!("'ball3' has no field '{}' (expected 'x', 'y', or 'z')", field),
                                span: expr.span,
                            })
                        }
                    }
                    Type::Rotor3 => {
                        if matches!(field.as_str(), "wx" | "wy" | "wz") {
                            Ok(TypedExpr {
                                kind: TypedExprKind::FieldAccess {
                                    object: Box::new(tobj),
                                    struct_name: "rotor3".to_string(),
                                    field: field.clone(),
                                },
                                ty: Type::F32,
                                arena_origin: None,
                                span: expr.span,
                            })
                        } else {
                            Err(SemaError {
                                message: format!("'rotor3' has no field '{}' (expected 'wx', 'wy', or 'wz')", field),
                                span: expr.span,
                            })
                        }
                    }
                    Type::Bytes | Type::List(_) => {
                        if field == "len" {
                            let is_bytes = tobj.ty == Type::Bytes;
                            Ok(TypedExpr {
                                kind: TypedExprKind::CollectionLen {
                                    object: Box::new(tobj),
                                    is_bytes,
                                },
                                ty: Type::I32,
                                arena_origin: None,
                                span: expr.span,
                            })
                        } else {
                            Err(SemaError {
                                message: format!("'{}' has no field '{}' (use '.len' or '[i]')", tobj.ty, field),
                                span: expr.span,
                            })
                        }
                    }
                    Type::Ref(rname) => {
                        let fty = self.ref_defs[&rname]
                            .iter()
                            .find(|f| f.name == *field)
                            .map(|f| f.ty.clone())
                            .ok_or_else(|| SemaError {
                                message: format!("ref '{}' has no field '{}'", rname, field),
                                span: expr.span,
                            })?;
                        Ok(TypedExpr {
                            kind: TypedExprKind::RefFieldAccess {
                                object: Box::new(tobj),
                                ref_name: rname,
                                field: field.clone(),
                            },
                            ty: fty,
                            arena_origin: None,
                            span: expr.span,
                        })
                    }
                    Type::Struct(sname) => {
                        let fty = self.struct_defs[&sname]
                            .iter()
                            .find(|f| f.name == *field)
                            .map(|f| f.ty.clone())
                            .ok_or_else(|| SemaError {
                                message: format!("struct '{}' has no field '{}'", sname, field),
                                span: expr.span,
                            })?;
                        Ok(TypedExpr {
                            kind: TypedExprKind::FieldAccess {
                                object: Box::new(tobj),
                                struct_name: sname,
                                field: field.clone(),
                            },
                            ty: fty,
                            arena_origin: None,
                            span: expr.span,
                        })
                    }
                    other => Err(SemaError {
                        message: format!(
                            "cannot access field '{}' on value of type '{}'",
                            field, other
                        ),
                        span: expr.span,
                    }),
                }
            }
            ExprKind::SoaIndex {
                object,
                field,
                index,
            } => {
                let tobj = self.check_expr(object, None)?;
                let soa_name = match &tobj.ty {
                    Type::Soa(n) => n.clone(),
                    other => {
                        return Err(SemaError {
                            message: format!(
                                "SoA field indexing '.{}[...]' requires an 'soa' type, found '{}'",
                                field, other
                            ),
                            span: expr.span,
                        });
                    }
                };
                let elem_ty = self.soa_defs[&soa_name]
                    .iter()
                    .find(|f| f.name == *field)
                    .map(|f| f.ty.clone())
                    .ok_or_else(|| SemaError {
                        message: format!("soa '{}' has no field '{}'", soa_name, field),
                        span: expr.span,
                    })?;
                let tidx = self.check_expr(index, Some(&Type::I32))?;
                if !tidx.ty.is_int() {
                    return Err(SemaError {
                        message: format!("SoA index must be an integer, found '{}'", tidx.ty),
                        span: index.span,
                    });
                }
                Ok(TypedExpr {
                    kind: TypedExprKind::SoaIndex {
                        object: Box::new(tobj),
                        soa_name,
                        field: field.clone(),
                        index: Box::new(tidx),
                    },
                    ty: elem_ty,
                    arena_origin: None,
                    span: expr.span,
                })
            }
            ExprKind::StructLit { name, fields } => {
                let (is_ref, sfields) = if let Some(sf) = self.struct_defs.get(name).cloned() {
                    (false, sf)
                } else if let Some(rf) = self.ref_defs.get(name).cloned() {
                    self.require_not_kernel(&format!("'{}' ref allocation", name), expr.span)?;
                    (true, rf)
                } else {
                    return Err(SemaError {
                        message: format!("unknown struct or ref type '{}'", name),
                        span: expr.span,
                    });
                };
                let mut provided: HashMap<String, TypedExpr> = HashMap::new();
                for (fname, fexpr) in fields {
                    let fdef = sfields.iter().find(|f| f.name == *fname).ok_or_else(|| {
                        SemaError {
                            message: format!("type '{}' has no field '{}'", name, fname),
                            span: fexpr.span,
                        }
                    })?;
                    if provided.contains_key(fname) {
                        return Err(SemaError {
                            message: format!(
                                "duplicate field '{}' in '{}' literal",
                                fname, name
                            ),
                            span: fexpr.span,
                        });
                    }
                    let tval = self.check_expr(fexpr, Some(&fdef.ty))?;
                    if tval.ty != fdef.ty {
                        return Err(SemaError {
                            message: format!(
                                "field '{}' in '{}' expects '{}', found '{}'",
                                fname, name, fdef.ty, tval.ty
                            ),
                            span: fexpr.span,
                        });
                    }
                    provided.insert(fname.clone(), tval);
                }
                let mut ordered_args = Vec::with_capacity(sfields.len());
                for fdef in &sfields {
                    let val = provided.remove(&fdef.name).ok_or_else(|| SemaError {
                        message: format!("missing field '{}' in '{}' literal", fdef.name, name),
                        span: expr.span,
                    })?;
                    ordered_args.push(val);
                }
                let (target, res_ty) = if is_ref {
                    (CallTarget::RefCtor(name.clone()), Type::Ref(name.clone()))
                } else {
                    (CallTarget::StructCtor(name.clone()), Type::Struct(name.clone()))
                };
                Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target,
                        args: ordered_args,
                    },
                    ty: res_ty,
                    arena_origin: None,
                    span: expr.span,
                })
            }
            ExprKind::Call { callee, args } => self.check_call(callee, args, expr.span),
        }
    }

    fn check_call(
        &mut self,
        callee: &str,
        args: &[Expr],
        span: Span,
    ) -> Result<TypedExpr, SemaError> {
        // 1. Primitive type conversion functions: u8(x), i32(x), f32(x), f64(x), etc.
        let primitive_cast = match callee {
            "u8" => Some(Type::U8),
            "i32" => Some(Type::I32),
            "i64" => Some(Type::I64),
            "u32" => Some(Type::U32),
            "u64" => Some(Type::U64),
            "f32" => Some(Type::F32),
            "f64" => Some(Type::F64),
            _ => None,
        };
        if let Some(to_ty) = primitive_cast {
            if args.len() != 1 {
                return Err(SemaError {
                    message: format!("cast '{}(...)' expects 1 argument, found {}", callee, args.len()),
                    span,
                });
            }
            let inner = self.check_expr(&args[0], None)?;
            if !is_valid_cast(&inner.ty, &to_ty) {
                return Err(SemaError {
                    message: format!("cannot cast '{}' to '{}'", inner.ty, to_ty),
                    span,
                });
            }
            return Ok(TypedExpr {
                kind: TypedExprKind::Cast {
                    expr: Box::new(inner),
                    to_ty: to_ty.clone(),
                },
                ty: to_ty,
                arena_origin: None,
                span,
            });
        }

        // 2. Built-in functions
        match callee {
            "print" | "println" => {
                let mut targs = Vec::with_capacity(args.len());
                for a in args {
                    let ta = self.check_expr(a, None)?;
                    if !ta.ty.is_printable() {
                        return Err(SemaError {
                            message: format!(
                                "'{}' cannot format value of type '{}'",
                                callee, ta.ty
                            ),
                            span: a.span,
                        });
                    }
                    targs.push(ta);
                }
                let kind = if callee == "println" {
                    BuiltinKind::Println
                } else {
                    BuiltinKind::Print
                };
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(kind),
                        args: targs,
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "clock_ms" => {
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'clock_ms()' takes 0 arguments, found {}", args.len()),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::ClockMs),
                        args: Vec::new(),
                    },
                    ty: Type::F64,
                    arena_origin: None,
                    span,
                });
            }
            "sqrt" => {
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'sqrt(x)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let ta = self.check_expr(&args[0], Some(&Type::F64))?;
                if ta.ty != Type::F64 {
                    return Err(SemaError {
                        message: format!(
                            "'sqrt(x)' expects 'f64', found '{}' (use 'sqrtf' for 'f32')",
                            ta.ty
                        ),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::Sqrt),
                        args: vec![ta],
                    },
                    ty: Type::F64,
                    arena_origin: None,
                    span,
                });
            }
            "sqrtf" => {
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'sqrtf(x)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let ta = self.check_expr(&args[0], Some(&Type::F32))?;
                if ta.ty != Type::F32 {
                    return Err(SemaError {
                        message: format!("'sqrtf(x)' expects 'f32', found '{}'", ta.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::Sqrtf),
                        args: vec![ta],
                    },
                    ty: Type::F32,
                    arena_origin: None,
                    span,
                });
            }
            "abs" => {
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'abs(x)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let ta = self.check_expr(&args[0], None)?;
                if !(ta.ty.is_signed_int() || ta.ty.is_float()) {
                    return Err(SemaError {
                        message: format!(
                            "'abs(x)' requires signed numeric type, found '{}'",
                            ta.ty
                        ),
                        span: args[0].span,
                    });
                }
                let ty = ta.ty.clone();
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::Abs),
                        args: vec![ta],
                    },
                    ty,
                    arena_origin: None,
                    span,
                });
            }
            "min" | "max" => {
                if args.len() != 2 {
                    return Err(SemaError {
                        message: format!("'{}(a, b)' takes 2 arguments, found {}", callee, args.len()),
                        span,
                    });
                }
                let (ta, tb) = if is_untyped_numeric_lit(&args[0]) && !is_untyped_numeric_lit(&args[1]) {
                    let tb = self.check_expr(&args[1], None)?;
                    let ta = self.check_expr(&args[0], Some(&tb.ty))?;
                    (ta, tb)
                } else {
                    let ta = self.check_expr(&args[0], None)?;
                    let tb = self.check_expr(&args[1], Some(&ta.ty))?;
                    (ta, tb)
                };
                if !ta.ty.is_numeric() || ta.ty != tb.ty {
                    return Err(SemaError {
                        message: format!(
                            "'{}(a, b)' requires matching numeric arguments, found '{}' and '{}'",
                            callee, ta.ty, tb.ty
                        ),
                        span,
                    });
                }
                let ty = ta.ty.clone();
                let bk = if callee == "min" {
                    BuiltinKind::Min
                } else {
                    BuiltinKind::Max
                };
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(bk),
                        args: vec![ta, tb],
                    },
                    ty,
                    arena_origin: None,
                    span,
                });
            }
            // ---- v0.2 3D Geometric & Cayley Rotor Built-ins ----
            "vec3" | "ball3" | "rotor3" => {
                if args.len() != 3 {
                    return Err(SemaError {
                        message: format!("'{}(...)' takes 3 f32 arguments, found {}", callee, args.len()),
                        span,
                    });
                }
                let mut targs = Vec::with_capacity(3);
                for a in args {
                    let ta = self.check_expr(a, Some(&Type::F32))?;
                    if ta.ty != Type::F32 {
                        return Err(SemaError {
                            message: format!("'{}(...)' expects 'f32' arguments, found '{}'", callee, ta.ty),
                            span: a.span,
                        });
                    }
                    targs.push(ta);
                }
                let (bk, ret_ty) = match callee {
                    "vec3" => (BuiltinKind::Vec3Ctor, Type::Vec3),
                    "ball3" => (BuiltinKind::Ball3Ctor, Type::Ball3),
                    "rotor3" => (BuiltinKind::Rotor3Ctor, Type::Rotor3),
                    _ => unreachable!(),
                };
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(bk),
                        args: targs,
                    },
                    ty: ret_ty,
                    arena_origin: None,
                    span,
                });
            }
            "ball3_project" => {
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'ball3_project(v)' takes 1 vec3 argument, found {}", args.len()),
                        span,
                    });
                }
                let tv = self.check_expr(&args[0], Some(&Type::Vec3))?;
                if tv.ty != Type::Vec3 {
                    return Err(SemaError {
                        message: format!("'ball3_project(v)' expects 'vec3', found '{}'", tv.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::Ball3Project),
                        args: vec![tv],
                    },
                    ty: Type::Ball3,
                    arena_origin: None,
                    span,
                });
            }
            "dot" | "cross" => {
                if args.len() != 2 {
                    return Err(SemaError {
                        message: format!("'{}(a, b)' takes 2 vec3 arguments, found {}", callee, args.len()),
                        span,
                    });
                }
                let ta = self.check_expr(&args[0], Some(&Type::Vec3))?;
                let tb = self.check_expr(&args[1], Some(&Type::Vec3))?;
                if ta.ty != Type::Vec3 || tb.ty != Type::Vec3 {
                    return Err(SemaError {
                        message: format!(
                            "'{}(a, b)' expects ('vec3', 'vec3'), found ('{}', '{}')",
                            callee, ta.ty, tb.ty
                        ),
                        span,
                    });
                }
                let (bk, ret_ty) = if callee == "dot" {
                    (BuiltinKind::Dot, Type::F32)
                } else {
                    (BuiltinKind::Cross, Type::Vec3)
                };
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(bk),
                        args: vec![ta, tb],
                    },
                    ty: ret_ty,
                    arena_origin: None,
                    span,
                });
            }
            "len3" => {
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'len3(v)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let tv = self.check_expr(&args[0], None)?;
                if tv.ty != Type::Vec3 && tv.ty != Type::Ball3 {
                    return Err(SemaError {
                        message: format!("'len3(v)' expects 'vec3' or 'ball3', found '{}'", tv.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::Len3),
                        args: vec![tv],
                    },
                    ty: Type::F32,
                    arena_origin: None,
                    span,
                });
            }
            "norm3" => {
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'norm3(v)' takes 1 vec3 argument, found {}", args.len()),
                        span,
                    });
                }
                let tv = self.check_expr(&args[0], Some(&Type::Vec3))?;
                if tv.ty != Type::Vec3 {
                    return Err(SemaError {
                        message: format!("'norm3(v)' expects 'vec3', found '{}'", tv.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::Norm3),
                        args: vec![tv],
                    },
                    ty: Type::Vec3,
                    arena_origin: None,
                    span,
                });
            }
            "rotate" => {
                if args.len() != 2 {
                    return Err(SemaError {
                        message: format!("'rotate(r, v)' takes 2 arguments (rotor3, vec3), found {}", args.len()),
                        span,
                    });
                }
                let tr = self.check_expr(&args[0], Some(&Type::Rotor3))?;
                let tv = self.check_expr(&args[1], Some(&Type::Vec3))?;
                if tr.ty != Type::Rotor3 || tv.ty != Type::Vec3 {
                    return Err(SemaError {
                        message: format!(
                            "'rotate(r, v)' expects ('rotor3', 'vec3'), found ('{}', '{}')",
                            tr.ty, tv.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::Rotate),
                        args: vec![tr, tv],
                    },
                    ty: Type::Vec3,
                    arena_origin: None,
                    span,
                });
            }
            // ---- v0.2 Deterministic Pure-Rational Fast Math ----
            "fast_sig" | "fast_tanh" | "fast_ln" | "fast_rsqrt" => {
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'{}(x)' takes 1 f32 argument, found {}", callee, args.len()),
                        span,
                    });
                }
                let tx = self.check_expr(&args[0], Some(&Type::F32))?;
                if tx.ty != Type::F32 {
                    return Err(SemaError {
                        message: format!("'{}(x)' expects 'f32', found '{}'", callee, tx.ty),
                        span: args[0].span,
                    });
                }
                let bk = match callee {
                    "fast_sig" => BuiltinKind::FastSig,
                    "fast_tanh" => BuiltinKind::FastTanh,
                    "fast_ln" => BuiltinKind::FastLn,
                    "fast_rsqrt" => BuiltinKind::FastRsqrt,
                    _ => unreachable!(),
                };
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(bk),
                        args: vec![tx],
                    },
                    ty: Type::F32,
                    arena_origin: None,
                    span,
                });
            }
            // ---- v0.2 Zero-Heap Sparse Active-Set Top-K Selection ----
            "topk_select" => {
                if args.len() != 4 {
                    return Err(SemaError {
                        message: format!(
                            "'topk_select(scores_col, n, k, out_idx_col)' takes 4 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tscores = self.check_expr(&args[0], None)?;
                let tn = self.check_expr(&args[1], Some(&Type::I32))?;
                let tk = self.check_expr(&args[2], Some(&Type::I32))?;
                let tout = self.check_expr(&args[3], None)?;

                match &tscores.kind {
                    TypedExprKind::SoaColumn { elem_ty, .. } if *elem_ty == Type::F32 => {}
                    _ => {
                        return Err(SemaError {
                            message: format!(
                                "'topk_select' arg 1 (scores) must be an 'f32' SoA column (e.g. 'items.score'), found '{}'",
                                tscores.ty
                            ),
                            span: args[0].span,
                        });
                    }
                }
                if tn.ty != Type::I32 {
                    return Err(SemaError {
                        message: format!("'topk_select' arg 2 (n) expects 'i32', found '{}'", tn.ty),
                        span: args[1].span,
                    });
                }
                if tk.ty != Type::I32 {
                    return Err(SemaError {
                        message: format!("'topk_select' arg 3 (k) expects 'i32', found '{}'", tk.ty),
                        span: args[2].span,
                    });
                }
                match &tout.kind {
                    TypedExprKind::SoaColumn {
                        elem_ty, is_mut, ..
                    } if *elem_ty == Type::I32 => {
                        if !*is_mut {
                            return Err(SemaError {
                                message: "'topk_select' arg 4 (out_idx) must be a mutable SoA column (mark SoA param as 'mut')".to_string(),
                                span: args[3].span,
                            });
                        }
                    }
                    _ => {
                        return Err(SemaError {
                            message: format!(
                                "'topk_select' arg 4 (out_idx) must be a mutable 'i32' SoA column (e.g. 'active.idx'), found '{}'",
                                tout.ty
                            ),
                            span: args[3].span,
                        });
                    }
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::TopkSelect),
                        args: vec![tscores, tn, tk, tout],
                    },
                    ty: Type::I32,
                    arena_origin: None,
                    span,
                });
            }
            // ---- v0.3 Optional GC Telemetry, Dynamic Strings, Bytes, File I/O & CLI Args ----
            "gc_collect" => {
                self.require_not_kernel("'gc_collect()'", span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'gc_collect()' takes 0 arguments, found {}", args.len()),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::GcCollect),
                        args: Vec::new(),
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "gc_live_bytes" | "gc_total_allocs" | "gc_collections" => {
                self.require_not_kernel(&format!("'{}()'", callee), span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'{}()' takes 0 arguments, found {}", callee, args.len()),
                        span,
                    });
                }
                let bk = match callee {
                    "gc_live_bytes" => BuiltinKind::GcLiveBytes,
                    "gc_total_allocs" => BuiltinKind::GcTotalAllocs,
                    "gc_collections" => BuiltinKind::GcCollections,
                    _ => unreachable!(),
                };
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(bk),
                        args: Vec::new(),
                    },
                    ty: Type::I64,
                    arena_origin: None,
                    span,
                });
            }
            "gc_last_pause_us" => {
                self.require_not_kernel("'gc_last_pause_us()'", span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'gc_last_pause_us()' takes 0 arguments, found {}", args.len()),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::GcLastPauseUs),
                        args: Vec::new(),
                    },
                    ty: Type::F64,
                    arena_origin: None,
                    span,
                });
            }
            "str_len" => {
                self.require_not_kernel("'str_len(s)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'str_len(s)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let ts = self.check_expr(&args[0], Some(&Type::Str))?;
                if ts.ty != Type::Str {
                    return Err(SemaError {
                        message: format!("'str_len(s)' expects 'str', found '{}'", ts.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::StrLen),
                        args: vec![ts],
                    },
                    ty: Type::I32,
                    arena_origin: None,
                    span,
                });
            }
            "str_concat" | "str_eq" => {
                self.require_not_kernel(&format!("'{}(a, b)'", callee), span)?;
                if args.len() != 2 {
                    return Err(SemaError {
                        message: format!("'{}(a, b)' takes 2 arguments, found {}", callee, args.len()),
                        span,
                    });
                }
                let ta = self.check_expr(&args[0], Some(&Type::Str))?;
                let tb = self.check_expr(&args[1], Some(&Type::Str))?;
                if ta.ty != Type::Str || tb.ty != Type::Str {
                    return Err(SemaError {
                        message: format!(
                            "'{}(a, b)' expects ('str', 'str'), found ('{}', '{}')",
                            callee, ta.ty, tb.ty
                        ),
                        span,
                    });
                }
                let (bk, rty) = if callee == "str_concat" {
                    (BuiltinKind::StrConcat, Type::Str)
                } else {
                    (BuiltinKind::StrEq, Type::Bool)
                };
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(bk),
                        args: vec![ta, tb],
                    },
                    ty: rty,
                    arena_origin: None,
                    span,
                });
            }
            "str_slice" => {
                self.require_not_kernel("'str_slice(s, lo, hi)'", span)?;
                if args.len() != 3 {
                    return Err(SemaError {
                        message: format!("'str_slice(s, lo, hi)' takes 3 arguments, found {}", args.len()),
                        span,
                    });
                }
                let ts = self.check_expr(&args[0], Some(&Type::Str))?;
                let tlo = self.check_expr(&args[1], Some(&Type::I32))?;
                let thi = self.check_expr(&args[2], Some(&Type::I32))?;
                if ts.ty != Type::Str || !tlo.ty.is_int() || !thi.ty.is_int() {
                    return Err(SemaError {
                        message: format!(
                            "'str_slice' expects (str, int, int), found ({}, {}, {})",
                            ts.ty, tlo.ty, thi.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::StrSlice),
                        args: vec![ts, tlo, thi],
                    },
                    ty: Type::Str,
                    arena_origin: None,
                    span,
                });
            }
            "str_from_int" => {
                self.require_not_kernel("'str_from_int(v)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'str_from_int(v)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let tv = self.check_expr(&args[0], Some(&Type::I64))?;
                if !tv.ty.is_int() {
                    return Err(SemaError {
                        message: format!("'str_from_int' expects integer, found '{}'", tv.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::StrFromInt),
                        args: vec![tv],
                    },
                    ty: Type::Str,
                    arena_origin: None,
                    span,
                });
            }
            "str_from_float" => {
                self.require_not_kernel("'str_from_float(v, decimals)'", span)?;
                if args.len() != 2 {
                    return Err(SemaError {
                        message: format!(
                            "'str_from_float(v, decimals)' takes 2 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tv = self.check_expr(&args[0], Some(&Type::F64))?;
                let td = self.check_expr(&args[1], Some(&Type::I32))?;
                if !tv.ty.is_numeric() || !td.ty.is_int() {
                    return Err(SemaError {
                        message: format!(
                            "'str_from_float' expects (numeric, int), found ({}, {})",
                            tv.ty, td.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::StrFromFloat),
                        args: vec![tv, td],
                    },
                    ty: Type::Str,
                    arena_origin: None,
                    span,
                });
            }
            "bytes_new" | "gc_buf" => {
                self.require_not_kernel(&format!("'{}(n)'", callee), span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'{}(n)' takes 1 integer length argument, found {}", callee, args.len()),
                        span,
                    });
                }
                let tn = self.check_expr(&args[0], Some(&Type::I32))?;
                if !tn.ty.is_int() {
                    return Err(SemaError {
                        message: format!("'{}(n)' expects integer length, found '{}'", callee, tn.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::BytesNew),
                        args: vec![tn],
                    },
                    ty: Type::Bytes,
                    arena_origin: None,
                    span,
                });
            }
            "bytes_to_str" => {
                self.require_not_kernel("'bytes_to_str(buf)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'bytes_to_str(buf)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let tb = self.check_expr(&args[0], Some(&Type::Bytes))?;
                if tb.ty != Type::Bytes {
                    return Err(SemaError {
                        message: format!("'bytes_to_str(buf)' expects 'Bytes', found '{}'", tb.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::BytesToStr),
                        args: vec![tb],
                    },
                    ty: Type::Str,
                    arena_origin: None,
                    span,
                });
            }
            "str_to_bytes" => {
                self.require_not_kernel("'str_to_bytes(s)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'str_to_bytes(s)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let ts = self.check_expr(&args[0], Some(&Type::Str))?;
                if ts.ty != Type::Str {
                    return Err(SemaError {
                        message: format!("'str_to_bytes(s)' expects 'str', found '{}'", ts.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::StrToBytes),
                        args: vec![ts],
                    },
                    ty: Type::Bytes,
                    arena_origin: None,
                    span,
                });
            }
            "file_read_bytes" => {
                self.require_not_kernel("'file_read_bytes(path)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'file_read_bytes(path)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let tp = self.check_expr(&args[0], Some(&Type::Str))?;
                if tp.ty != Type::Str {
                    return Err(SemaError {
                        message: format!("'file_read_bytes(path)' expects 'str', found '{}'", tp.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::FileReadBytes),
                        args: vec![tp],
                    },
                    ty: Type::Bytes,
                    arena_origin: None,
                    span,
                });
            }
            "file_write_bytes" => {
                self.require_not_kernel("'file_write_bytes(path, buf)'", span)?;
                if args.len() != 2 {
                    return Err(SemaError {
                        message: format!(
                            "'file_write_bytes(path, buf)' takes 2 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tp = self.check_expr(&args[0], Some(&Type::Str))?;
                let tb = self.check_expr(&args[1], Some(&Type::Bytes))?;
                if tp.ty != Type::Str || tb.ty != Type::Bytes {
                    return Err(SemaError {
                        message: format!(
                            "'file_write_bytes(path, buf)' expects ('str', 'Bytes'), found ('{}', '{}')",
                            tp.ty, tb.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::FileWriteBytes),
                        args: vec![tp, tb],
                    },
                    ty: Type::Bool,
                    arena_origin: None,
                    span,
                });
            }
            "exec_cmd" => {
                self.require_not_kernel("'exec_cmd(cmd)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'exec_cmd(cmd)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let tc = self.check_expr(&args[0], Some(&Type::Str))?;
                if tc.ty != Type::Str {
                    return Err(SemaError {
                        message: format!("'exec_cmd(cmd)' expects 'str', found '{}'", tc.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::ExecCmd),
                        args: vec![tc],
                    },
                    ty: Type::I32,
                    arena_origin: None,
                    span,
                });
            }
            "file_size" => {
                self.require_not_kernel("'file_size(path)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'file_size(path)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let tp = self.check_expr(&args[0], Some(&Type::Str))?;
                if tp.ty != Type::Str {
                    return Err(SemaError {
                        message: format!("'file_size(path)' expects 'str', found '{}'", tp.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::FileSize),
                        args: vec![tp],
                    },
                    ty: Type::I64,
                    arena_origin: None,
                    span,
                });
            }
            "file_read_range" => {
                self.require_not_kernel("'file_read_range(path, offset, len)'", span)?;
                if args.len() != 3 {
                    return Err(SemaError {
                        message: format!(
                            "'file_read_range(path, offset, len)' takes 3 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tp = self.check_expr(&args[0], Some(&Type::Str))?;
                let toff = self.check_expr(&args[1], Some(&Type::I64))?;
                let tlen = self.check_expr(&args[2], Some(&Type::I32))?;
                if tp.ty != Type::Str || !toff.ty.is_int() || !tlen.ty.is_int() {
                    return Err(SemaError {
                        message: format!(
                            "'file_read_range' expects (str, int, int), found ({}, {}, {})",
                            tp.ty, toff.ty, tlen.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::FileReadRange),
                        args: vec![tp, toff, tlen],
                    },
                    ty: Type::Bytes,
                    arena_origin: None,
                    span,
                });
            }
            "arg_count" => {
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'arg_count()' takes 0 arguments, found {}", args.len()),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::ArgCount),
                        args: Vec::new(),
                    },
                    ty: Type::I32,
                    arena_origin: None,
                    span,
                });
            }
            "arg_get" => {
                self.require_not_kernel("'arg_get(idx)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'arg_get(idx)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let ti = self.check_expr(&args[0], Some(&Type::I32))?;
                if !ti.ty.is_int() {
                    return Err(SemaError {
                        message: format!("'arg_get(idx)' expects integer index, found '{}'", ti.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::ArgGet),
                        args: vec![ti],
                    },
                    ty: Type::Str,
                    arena_origin: None,
                    span,
                });
            }
            _ => {}
        }
        self.check_call_ui_or_user(callee, args, span)
    }

    #[inline(never)]
    fn check_call_ui_or_user(
        &mut self,
        callee: &str,
        args: &[Expr],
        span: Span,
    ) -> Result<TypedExpr, SemaError> {
        match callee {
            // ---- v0.4 First-Class Immediate-Mode Flexbox UI & Native Win32 Renderer ----
            "ui_begin_frame" => {
                self.require_ui_not_kernel("'ui_begin_frame(w, h)'", span)?;
                if args.len() != 2 {
                    return Err(SemaError {
                        message: format!("'ui_begin_frame(w, h)' takes 2 arguments, found {}", args.len()),
                        span,
                    });
                }
                let tw = self.check_expr(&args[0], Some(&Type::F32))?;
                let th = self.check_expr(&args[1], Some(&Type::F32))?;
                if !tw.ty.is_numeric() || !th.ty.is_numeric() {
                    return Err(SemaError {
                        message: format!(
                            "'ui_begin_frame(w, h)' expects numeric dimensions, found ('{}', '{}')",
                            tw.ty, th.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiBeginFrame),
                        args: vec![tw, th],
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_end_frame" | "ui_end" | "ui_window_present" => {
                self.require_ui_not_kernel(&format!("'{}()'", callee), span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'{}()' takes 0 arguments, found {}", callee, args.len()),
                        span,
                    });
                }
                let bk = match callee {
                    "ui_end_frame" => BuiltinKind::UiEndFrame,
                    "ui_end" => BuiltinKind::UiEnd,
                    "ui_window_present" => BuiltinKind::UiWindowPresent,
                    _ => unreachable!(),
                };
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(bk),
                        args: Vec::new(),
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_begin" => {
                self.require_ui_not_kernel("'ui_begin(style)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'ui_begin(style)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let ts = self.check_expr(&args[0], Some(&Type::Style))?;
                if ts.ty != Type::Style {
                    return Err(SemaError {
                        message: format!("'ui_begin' expects 'Style', found '{}'", ts.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiBegin),
                        args: vec![ts],
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_text" => {
                self.require_ui_not_kernel("'ui_text(text, style)'", span)?;
                if args.len() != 2 {
                    return Err(SemaError {
                        message: format!("'ui_text(text, style)' takes 2 arguments, found {}", args.len()),
                        span,
                    });
                }
                let tt = self.check_expr(&args[0], Some(&Type::Str))?;
                let ts = self.check_expr(&args[1], Some(&Type::Style))?;
                if tt.ty != Type::Str || ts.ty != Type::Style {
                    return Err(SemaError {
                        message: format!(
                            "'ui_text(text, style)' expects ('str', 'Style'), found ('{}', '{}')",
                            tt.ty, ts.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiText),
                        args: vec![tt, ts],
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_button" => {
                self.require_ui_not_kernel("'ui_button(id, label, style)'", span)?;
                if args.len() != 3 {
                    return Err(SemaError {
                        message: format!(
                            "'ui_button(id, label, style)' takes 3 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tid = self.check_expr(&args[0], Some(&Type::Str))?;
                let tlbl = self.check_expr(&args[1], Some(&Type::Str))?;
                let ts = self.check_expr(&args[2], Some(&Type::Style))?;
                if tid.ty != Type::Str || tlbl.ty != Type::Str || ts.ty != Type::Style {
                    return Err(SemaError {
                        message: format!(
                            "'ui_button(id, label, style)' expects ('str', 'str', 'Style'), found ('{}', '{}', '{}')",
                            tid.ty, tlbl.ty, ts.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiButton),
                        args: vec![tid, tlbl, ts],
                    },
                    ty: Type::Bool,
                    arena_origin: None,
                    span,
                });
            }
            "ui_progress" => {
                self.require_ui_not_kernel("'ui_progress(value, style)'", span)?;
                if args.len() != 2 {
                    return Err(SemaError {
                        message: format!("'ui_progress(value, style)' takes 2 arguments, found {}", args.len()),
                        span,
                    });
                }
                let tv = self.check_expr(&args[0], Some(&Type::F32))?;
                let ts = self.check_expr(&args[1], Some(&Type::Style))?;
                if !tv.ty.is_numeric() || ts.ty != Type::Style {
                    return Err(SemaError {
                        message: format!(
                            "'ui_progress(value, style)' expects (numeric, 'Style'), found ('{}', '{}')",
                            tv.ty, ts.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiProgress),
                        args: vec![tv, ts],
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_spacer" => {
                self.require_ui_not_kernel("'ui_spacer(grow)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'ui_spacer(grow)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let tg = self.check_expr(&args[0], Some(&Type::F32))?;
                if !tg.ty.is_numeric() {
                    return Err(SemaError {
                        message: format!("'ui_spacer(grow)' expects numeric grow weight, found '{}'", tg.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiSpacer),
                        args: vec![tg],
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_box_count" => {
                self.require_ui_not_kernel("'ui_box_count()'", span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'ui_box_count()' takes 0 arguments, found {}", args.len()),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiBoxCount),
                        args: Vec::new(),
                    },
                    ty: Type::I32,
                    arena_origin: None,
                    span,
                });
            }
            "ui_layout_us" => {
                self.require_ui_not_kernel("'ui_layout_us()'", span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'ui_layout_us()' takes 0 arguments, found {}", args.len()),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiLayoutUs),
                        args: Vec::new(),
                    },
                    ty: Type::F64,
                    arena_origin: None,
                    span,
                });
            }
            "ui_set_mouse" => {
                self.require_ui_not_kernel("'ui_set_mouse(mx, my, down, clicked)'", span)?;
                if args.len() != 4 {
                    return Err(SemaError {
                        message: format!(
                            "'ui_set_mouse(mx, my, down, clicked)' takes 4 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tmx = self.check_expr(&args[0], Some(&Type::F32))?;
                let tmy = self.check_expr(&args[1], Some(&Type::F32))?;
                let td = self.check_expr(&args[2], Some(&Type::Bool))?;
                let tc = self.check_expr(&args[3], Some(&Type::Bool))?;
                if !tmx.ty.is_numeric() || !tmy.ty.is_numeric() || td.ty != Type::Bool || tc.ty != Type::Bool {
                    return Err(SemaError {
                        message: "'ui_set_mouse' expects (numeric, numeric, bool, bool)".to_string(),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiSetMouse),
                        args: vec![tmx, tmy, td, tc],
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_box_x" | "ui_box_y" | "ui_box_w" | "ui_box_h" => {
                self.require_ui_not_kernel(&format!("'{}(idx)'", callee), span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'{}(idx)' takes 1 argument, found {}", callee, args.len()),
                        span,
                    });
                }
                let ti = self.check_expr(&args[0], Some(&Type::I32))?;
                if !ti.ty.is_int() {
                    return Err(SemaError {
                        message: format!("'{}(idx)' expects integer box index, found '{}'", callee, ti.ty),
                        span: args[0].span,
                    });
                }
                let bk = match callee {
                    "ui_box_x" => BuiltinKind::UiBoxX,
                    "ui_box_y" => BuiltinKind::UiBoxY,
                    "ui_box_w" => BuiltinKind::UiBoxW,
                    "ui_box_h" => BuiltinKind::UiBoxH,
                    _ => unreachable!(),
                };
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(bk),
                        args: vec![ti],
                    },
                    ty: Type::F32,
                    arena_origin: None,
                    span,
                });
            }
            "ui_window_open" => {
                self.require_ui_not_kernel("'ui_window_open(title, w, h)'", span)?;
                if args.len() != 3 {
                    return Err(SemaError {
                        message: format!("'ui_window_open(title, w, h)' takes 3 arguments, found {}", args.len()),
                        span,
                    });
                }
                let tt = self.check_expr(&args[0], Some(&Type::Str))?;
                let tw = self.check_expr(&args[1], Some(&Type::I32))?;
                let th = self.check_expr(&args[2], Some(&Type::I32))?;
                if tt.ty != Type::Str || !tw.ty.is_int() || !th.ty.is_int() {
                    return Err(SemaError {
                        message: "'ui_window_open' expects (str, int, int)".to_string(),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiWindowOpen),
                        args: vec![tt, tw, th],
                    },
                    ty: Type::Bool,
                    arena_origin: None,
                    span,
                });
            }
            "ui_window_poll" => {
                self.require_ui_not_kernel("'ui_window_poll()'", span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'ui_window_poll()' takes 0 arguments, found {}", args.len()),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiWindowPoll),
                        args: Vec::new(),
                    },
                    ty: Type::Bool,
                    arena_origin: None,
                    span,
                });
            }
            "ui_window_width" | "ui_window_height" => {
                self.require_ui_not_kernel(&format!("'{}()'", callee), span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'{}()' takes 0 arguments, found {}", callee, args.len()),
                        span,
                    });
                }
                let bk = if callee == "ui_window_width" {
                    BuiltinKind::UiWindowWidth
                } else {
                    BuiltinKind::UiWindowHeight
                };
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(bk),
                        args: Vec::new(),
                    },
                    ty: Type::F32,
                    arena_origin: None,
                    span,
                });
            }
            "ui_key_char" => {
                self.require_ui_not_kernel("'ui_key_char()'", span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'ui_key_char()' takes 0 arguments, found {}", args.len()),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiKeyChar),
                        args: Vec::new(),
                    },
                    ty: Type::I32,
                    arena_origin: None,
                    span,
                });
            }
            "ui_icon" => {
                self.require_ui_not_kernel("'ui_icon(name, size_px, argb_color)'", span)?;
                if args.len() != 3 {
                    return Err(SemaError {
                        message: format!(
                            "'ui_icon(name, size_px, argb_color)' takes 3 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tname = self.check_expr(&args[0], Some(&Type::Str))?;
                let tsz = self.check_expr(&args[1], Some(&Type::F32))?;
                let tcol = self.check_expr(&args[2], Some(&Type::U32))?;
                if tname.ty != Type::Str || !tsz.ty.is_numeric() || !tcol.ty.is_int() {
                    return Err(SemaError {
                        message: format!(
                            "'ui_icon' expects (str, numeric, int color), found ({}, {}, {})",
                            tname.ty, tsz.ty, tcol.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiIcon),
                        args: vec![tname, tsz, tcol],
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_icon_button" => {
                self.require_ui_not_kernel("'ui_icon_button(id, icon, size_px, style)'", span)?;
                if args.len() != 4 {
                    return Err(SemaError {
                        message: format!(
                            "'ui_icon_button(id, icon, size_px, style)' takes 4 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tid = self.check_expr(&args[0], Some(&Type::Str))?;
                let ticon = self.check_expr(&args[1], Some(&Type::Str))?;
                let tsz = self.check_expr(&args[2], Some(&Type::F32))?;
                let ts = self.check_expr(&args[3], Some(&Type::Style))?;
                if tid.ty != Type::Str || ticon.ty != Type::Str || !tsz.ty.is_numeric() || ts.ty != Type::Style {
                    return Err(SemaError {
                        message: format!(
                            "'ui_icon_button' expects (str, str, numeric, Style), found ({}, {}, {}, {})",
                            tid.ty, ticon.ty, tsz.ty, ts.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiIconButton),
                        args: vec![tid, ticon, tsz, ts],
                    },
                    ty: Type::Bool,
                    arena_origin: None,
                    span,
                });
            }
            "ui_render_bmp" => {
                self.require_ui_not_kernel("'ui_render_bmp(path)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'ui_render_bmp(path)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let tp = self.check_expr(&args[0], Some(&Type::Str))?;
                if tp.ty != Type::Str {
                    return Err(SemaError {
                        message: format!("'ui_render_bmp(path)' expects 'str', found '{}'", tp.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiRenderBmp),
                        args: vec![tp],
                    },
                    ty: Type::Bool,
                    arena_origin: None,
                    span,
                });
            }
            "ui_scroll_begin" => {
                self.require_ui_not_kernel("'ui_scroll_begin(id, style)'", span)?;
                if args.len() != 2 {
                    return Err(SemaError {
                        message: format!(
                            "'ui_scroll_begin(id, style)' takes 2 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tid = self.check_expr(&args[0], Some(&Type::Str))?;
                let ts = self.check_expr(&args[1], Some(&Type::Style))?;
                if tid.ty != Type::Str || ts.ty != Type::Style {
                    return Err(SemaError {
                        message: format!(
                            "'ui_scroll_begin(id, style)' expects ('str', 'Style'), found ('{}', '{}')",
                            tid.ty, ts.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiScrollBegin),
                        args: vec![tid, ts],
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_scroll_end" => {
                self.require_ui_not_kernel("'ui_scroll_end()'", span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'ui_scroll_end()' takes 0 arguments, found {}", args.len()),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiScrollEnd),
                        args: Vec::new(),
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_set_scroll" => {
                self.require_ui_not_kernel("'ui_set_scroll(id, y_px)'", span)?;
                if args.len() != 2 {
                    return Err(SemaError {
                        message: format!(
                            "'ui_set_scroll(id, y_px)' takes 2 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tid = self.check_expr(&args[0], Some(&Type::Str))?;
                let ty_px = self.check_expr(&args[1], Some(&Type::F32))?;
                if tid.ty != Type::Str || !ty_px.ty.is_numeric() {
                    return Err(SemaError {
                        message: format!(
                            "'ui_set_scroll' expects (str, numeric), found ({}, {})",
                            tid.ty, ty_px.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiSetScroll),
                        args: vec![tid, ty_px],
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_get_scroll" => {
                self.require_ui_not_kernel("'ui_get_scroll(id)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'ui_get_scroll(id)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let tid = self.check_expr(&args[0], Some(&Type::Str))?;
                if tid.ty != Type::Str {
                    return Err(SemaError {
                        message: format!("'ui_get_scroll' expects 'str', found '{}'", tid.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiGetScroll),
                        args: vec![tid],
                    },
                    ty: Type::F32,
                    arena_origin: None,
                    span,
                });
            }
            "ui_slider" => {
                self.require_ui_not_kernel("'ui_slider(id, val, track_style, fill_col, thumb_col)'", span)?;
                if args.len() != 5 {
                    return Err(SemaError {
                        message: format!(
                            "'ui_slider(id, val, track_style, fill_col, thumb_col)' takes 5 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tid = self.check_expr(&args[0], Some(&Type::Str))?;
                let tval = self.check_expr(&args[1], Some(&Type::F32))?;
                let ts = self.check_expr(&args[2], Some(&Type::Style))?;
                let tfill = self.check_expr(&args[3], Some(&Type::U32))?;
                let tthumb = self.check_expr(&args[4], Some(&Type::U32))?;
                if tid.ty != Type::Str
                    || !tval.ty.is_numeric()
                    || ts.ty != Type::Style
                    || !tfill.ty.is_int()
                    || !tthumb.ty.is_int()
                {
                    return Err(SemaError {
                        message: format!(
                            "'ui_slider' expects (str, numeric, Style, u32, u32), found ({}, {}, {}, {}, {})",
                            tid.ty, tval.ty, ts.ty, tfill.ty, tthumb.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiSlider),
                        args: vec![tid, tval, ts, tfill, tthumb],
                    },
                    ty: Type::F32,
                    arena_origin: None,
                    span,
                });
            }
            "ui_mouse_x" | "ui_mouse_y" => {
                self.require_ui_not_kernel(&format!("'{}()'", callee), span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'{}()' takes 0 arguments, found {}", callee, args.len()),
                        span,
                    });
                }
                let bk = if callee == "ui_mouse_x" {
                    BuiltinKind::UiMouseX
                } else {
                    BuiltinKind::UiMouseY
                };
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(bk),
                        args: Vec::new(),
                    },
                    ty: Type::F32,
                    arena_origin: None,
                    span,
                });
            }
            "ui_mouse_down" => {
                self.require_ui_not_kernel("'ui_mouse_down()'", span)?;
                if !args.is_empty() {
                    return Err(SemaError {
                        message: format!("'ui_mouse_down()' takes 0 arguments, found {}", args.len()),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiMouseDown),
                        args: Vec::new(),
                    },
                    ty: Type::Bool,
                    arena_origin: None,
                    span,
                });
            }
            "ui_is_hovered" => {
                self.require_ui_not_kernel("'ui_is_hovered(id)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'ui_is_hovered(id)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let tid = self.check_expr(&args[0], Some(&Type::Str))?;
                if tid.ty != Type::Str {
                    return Err(SemaError {
                        message: format!("'ui_is_hovered' expects 'str', found '{}'", tid.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiIsHovered),
                        args: vec![tid],
                    },
                    ty: Type::Bool,
                    arena_origin: None,
                    span,
                });
            }
            "ui_canvas_blit" => {
                self.require_ui_not_kernel("'ui_canvas_blit(pixels_col, src_w, src_h)'", span)?;
                if args.len() != 3 {
                    return Err(SemaError {
                        message: format!(
                            "'ui_canvas_blit(pixels_col, src_w, src_h)' takes 3 arguments, found {}",
                            args.len()
                        ),
                        span,
                    });
                }
                let tpx = self.check_expr(&args[0], None)?;
                let tw = self.check_expr(&args[1], Some(&Type::I32))?;
                let th = self.check_expr(&args[2], Some(&Type::I32))?;
                match &tpx.kind {
                    TypedExprKind::SoaColumn { elem_ty, .. } if *elem_ty == Type::U32 => {}
                    _ => {
                        return Err(SemaError {
                            message: format!(
                                "'ui_canvas_blit' arg 1 must be a 'u32' SoA column (e.g. 'fb.px'), found '{}'",
                                tpx.ty
                            ),
                            span: args[0].span,
                        });
                    }
                }
                if !tw.ty.is_int() || !th.ty.is_int() {
                    return Err(SemaError {
                        message: format!(
                            "'ui_canvas_blit' width/height must be integers, found ({}, {})",
                            tw.ty, th.ty
                        ),
                        span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiCanvasBlit),
                        args: vec![tpx, tw, th],
                    },
                    ty: Type::Void,
                    arena_origin: None,
                    span,
                });
            }
            "ui_key_down" => {
                self.require_ui_not_kernel("'ui_key_down(vk)'", span)?;
                if args.len() != 1 {
                    return Err(SemaError {
                        message: format!("'ui_key_down(vk)' takes 1 argument, found {}", args.len()),
                        span,
                    });
                }
                let tvk = self.check_expr(&args[0], Some(&Type::I32))?;
                if !tvk.ty.is_int() {
                    return Err(SemaError {
                        message: format!("'ui_key_down' expects integer virtual-key code, found '{}'", tvk.ty),
                        span: args[0].span,
                    });
                }
                return Ok(TypedExpr {
                    kind: TypedExprKind::Call {
                        target: CallTarget::Builtin(BuiltinKind::UiKeyDown),
                        args: vec![tvk],
                    },
                    ty: Type::Bool,
                    arena_origin: None,
                    span,
                });
            }
            _ => {}
        }
        self.check_call_ctor_or_user(callee, args, span)
    }

    #[inline(never)]
    fn check_call_ctor_or_user(
        &mut self,
        callee: &str,
        args: &[Expr],
        span: Span,
    ) -> Result<TypedExpr, SemaError> {
        // 3. Positional struct constructor: Vec3(1.0, 2.0, 3.0)
        if let Some(sfields) = self.struct_defs.get(callee).cloned() {
            if args.len() != sfields.len() {
                return Err(SemaError {
                    message: format!(
                        "struct '{}' constructor expects {} arguments, found {}",
                        callee,
                        sfields.len(),
                        args.len()
                    ),
                    span,
                });
            }
            let mut targs = Vec::with_capacity(args.len());
            for (arg, fdef) in args.iter().zip(sfields.iter()) {
                let ta = self.check_expr(arg, Some(&fdef.ty))?;
                if ta.ty != fdef.ty {
                    return Err(SemaError {
                        message: format!(
                            "argument for field '{}' of struct '{}' expects '{}', found '{}'",
                            fdef.name, callee, fdef.ty, ta.ty
                        ),
                        span: arg.span,
                    });
                }
                targs.push(ta);
            }
            return Ok(TypedExpr {
                kind: TypedExprKind::Call {
                    target: CallTarget::StructCtor(callee.to_string()),
                    args: targs,
                },
                ty: Type::Struct(callee.to_string()),
                arena_origin: None,
                span,
            });
        }

        // 3b. Positional GC ref struct constructor: Node(1, 2.5, nil)
        if let Some(rfields) = self.ref_defs.get(callee).cloned() {
            self.require_not_kernel(&format!("'{}' ref allocation", callee), span)?;
            if args.len() != rfields.len() {
                return Err(SemaError {
                    message: format!(
                        "ref '{}' constructor expects {} arguments, found {}",
                        callee,
                        rfields.len(),
                        args.len()
                    ),
                    span,
                });
            }
            let mut targs = Vec::with_capacity(args.len());
            for (arg, fdef) in args.iter().zip(rfields.iter()) {
                let ta = self.check_expr(arg, Some(&fdef.ty))?;
                if ta.ty != fdef.ty {
                    return Err(SemaError {
                        message: format!(
                            "argument for field '{}' of ref '{}' expects '{}', found '{}'",
                            fdef.name, callee, fdef.ty, ta.ty
                        ),
                        span: arg.span,
                    });
                }
                targs.push(ta);
            }
            return Ok(TypedExpr {
                kind: TypedExprKind::Call {
                    target: CallTarget::RefCtor(callee.to_string()),
                    args: targs,
                },
                ty: Type::Ref(callee.to_string()),
                arena_origin: None,
                span,
            });
        }

        // 4. User-defined function or kernel call
        let sig = self.fn_sigs.get(callee).cloned().ok_or_else(|| SemaError {
            message: format!("undefined function '{}'", callee),
            span,
        })?;
        if args.len() != sig.params.len() {
            return Err(SemaError {
                message: format!(
                    "function '{}' expects {} arguments, found {}",
                    callee,
                    sig.params.len(),
                    args.len()
                ),
                span,
            });
        }
        let mut targs = Vec::with_capacity(args.len());
        for (arg, (pname, param_is_mut, param_ty)) in args.iter().zip(sig.params.iter()) {
            let ta = self.check_expr(arg, Some(param_ty))?;
            if &ta.ty != param_ty {
                return Err(SemaError {
                    message: format!(
                        "argument for parameter '{}' of '{}' expects '{}', found '{}'",
                        pname, callee, param_ty, ta.ty
                    ),
                    span: arg.span,
                });
            }
            if *param_is_mut {
                if param_ty.is_soa() {
                    // Must be a mutable SoA handle (not a non-mut SoA parameter)
                    match &ta.kind {
                        TypedExprKind::Var { name: vname, .. } => {
                            let vinfo = self.lookup_var(vname).unwrap();
                            if !vinfo.soa_mutable {
                                return Err(SemaError {
                                    message: format!(
                                        "cannot pass immutable SoA '{}' to 'mut {}' parameter '{}' of '{}'",
                                        vname, param_ty, pname, callee
                                    ),
                                    span: arg.span,
                                });
                            }
                        }
                        TypedExprKind::SoaAlloc { .. } => {}
                        _ => {
                            return Err(SemaError {
                                message: format!(
                                    "parameter '{}' of '{}' expects a mutable SoA handle",
                                    pname, callee
                                ),
                                span: arg.span,
                            });
                        }
                    }
                } else {
                    // Non-SoA mut param: requires mutable variable lvalue
                    match &ta.kind {
                        TypedExprKind::Var { name: vname, .. } => {
                            let vinfo = self.lookup_var(vname).unwrap();
                            if !vinfo.binding_mutable {
                                return Err(SemaError {
                                    message: format!(
                                        "cannot pass immutable variable '{}' to 'mut {}' parameter '{}' of '{}'",
                                        vname, param_ty, pname, callee
                                    ),
                                    span: arg.span,
                                });
                            }
                        }
                        _ => {
                            return Err(SemaError {
                                message: format!(
                                    "parameter '{}' of '{}' requires a mutable variable ('var')",
                                    pname, callee
                                ),
                                span: arg.span,
                            });
                        }
                    }
                }
            }
            targs.push(ta);
        }

        Ok(TypedExpr {
            kind: TypedExprKind::Call {
                target: CallTarget::UserFn(callee.to_string()),
                args: targs,
            },
            ty: sig.ret_type,
            arena_origin: None,
            span,
        })
    }
}

fn resolve_style_recursive(
    name: &str,
    raw_styles: &HashMap<String, &StyleDef>,
    resolved_map: &mut HashMap<String, TypedStyleDef>,
    prop_cache: &mut HashMap<String, (Vec<StyleProp>, Vec<StyleProp>, Vec<StyleProp>)>,
    visiting: &mut HashSet<String>,
) -> Result<TypedStyleDef, SemaError> {
    if let Some(existing) = resolved_map.get(name) {
        return Ok(existing.clone());
    }
    let def = raw_styles[name];
    if !visiting.insert(name.to_string()) {
        return Err(SemaError {
            message: format!("cyclic style inheritance involving '{}'", name),
            span: def.span,
        });
    }

    let mut eff_props: Vec<StyleProp> = Vec::new();
    let mut eff_hover_props: Vec<StyleProp> = Vec::new();
    let mut eff_active_props: Vec<StyleProp> = Vec::new();
    let mut parent_has_hover = false;
    let mut parent_has_active = false;

    for parent_name in &def.parents {
        if !raw_styles.contains_key(parent_name) {
            return Err(SemaError {
                message: format!(
                    "style '{}' inherits from undefined parent style '{}'",
                    name, parent_name
                ),
                span: def.span,
            });
        }
        let p = resolve_style_recursive(parent_name, raw_styles, resolved_map, prop_cache, visiting)?;
        if p.has_hover {
            parent_has_hover = true;
        }
        if p.has_active {
            parent_has_active = true;
        }
        if let Some((pb, ph, pa)) = prop_cache.get(parent_name) {
            eff_props.extend(pb.iter().cloned());
            eff_hover_props.extend(ph.iter().cloned());
            eff_active_props.extend(pa.iter().cloned());
        }
    }

    eff_props.extend(def.props.iter().cloned());
    eff_hover_props.extend(def.hover_props.iter().cloned());
    eff_active_props.extend(def.active_props.iter().cloned());

    let mut base = ResolvedStyleProps::default();
    for prop in &eff_props {
        apply_style_prop(&mut base, prop, name)?;
    }

    let has_hover = parent_has_hover || !def.hover_props.is_empty();
    let mut hover = base.clone();
    for prop in &eff_hover_props {
        apply_style_prop(&mut hover, prop, name)?;
    }

    let has_active = parent_has_active || !def.active_props.is_empty();
    let mut active = base.clone();
    for prop in &eff_active_props {
        apply_style_prop(&mut active, prop, name)?;
    }

    visiting.remove(name);
    prop_cache.insert(name.to_string(), (eff_props, eff_hover_props, eff_active_props));
    let typed = TypedStyleDef {
        name: name.to_string(),
        base,
        hover,
        active,
        has_hover,
        has_active,
        span: def.span,
    };
    resolved_map.insert(name.to_string(), typed.clone());
    Ok(typed)
}

fn apply_style_prop(
    out: &mut ResolvedStyleProps,
    prop: &StyleProp,
    style_name: &str,
) -> Result<(), SemaError> {
    let check_nonneg = |v: f32, pname: &str, span: Span| -> Result<f32, SemaError> {
        if v < 0.0 {
            return Err(SemaError {
                message: format!(
                    "style '{}' property '{}' cannot be negative (found {})",
                    style_name, pname, v
                ),
                span,
            });
        }
        Ok(v)
    };
    let apply_border_side = |side_w: &mut f32, bit: u8, bmask: &mut u8, bcol: &mut u32, pname: &str| -> Result<(), SemaError> {
        match prop.value {
            StyleValue::Border(w, c) => {
                let w = check_nonneg(w, pname, prop.span)?;
                *side_w = w;
                if w > 0.0 {
                    *bmask |= bit;
                    *bcol = c;
                } else {
                    *bmask &= !bit;
                }
                Ok(())
            }
            StyleValue::Color(c) => {
                *side_w = 1.0;
                *bmask |= bit;
                *bcol = c;
                Ok(())
            }
            StyleValue::Number(w) if w == 0.0 => {
                *side_w = 0.0;
                *bmask &= !bit;
                Ok(())
            }
            _ => Err(SemaError {
                message: format!(
                    "style '{}' property '{}' expects '<width> #RRGGBB[AA]', '#RRGGBB[AA]', or '0'",
                    style_name, pname
                ),
                span: prop.span,
            }),
        }
    };
    match prop.name.as_str() {
        "display" => match &prop.value {
            StyleValue::Ident(s) if s == "flex" => out.display = 0,
            StyleValue::Ident(s) if s == "grid" => out.display = 1,
            StyleValue::Ident(s) if s == "block" => out.display = 2,
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' invalid 'display' value (expected 'flex', 'grid', or 'block')",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "grid_cols" => match prop.value {
            StyleValue::Number(v) if v >= 1.0 && v <= 64.0 => {
                out.grid_cols = v.round() as u16;
                out.display = 1;
            }
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' property 'grid_cols' expects an integer in 1..64",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "flex_wrap" => match prop.value {
            StyleValue::Bool(b) => out.flex_wrap = b,
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' property 'flex_wrap' expects 'true' or 'false'",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "overflow" => match &prop.value {
            StyleValue::Ident(s) if s == "visible" => out.overflow = 0,
            StyleValue::Ident(s) if s == "hidden" => out.overflow = 1,
            StyleValue::Ident(s) if s == "scroll" => out.overflow = 2,
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' invalid 'overflow' value (expected 'visible', 'hidden', or 'scroll')",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "position" => match &prop.value {
            StyleValue::Ident(s) if s == "relative" => out.position = 0,
            StyleValue::Ident(s) if s == "absolute" => out.position = 1,
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' invalid 'position' value (expected 'relative' or 'absolute')",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "top" => match prop.value {
            StyleValue::Number(v) => { out.top = v; out.pos_mask |= 1; }
            _ => return Err(SemaError { message: format!("style '{}' property 'top' expects a number", style_name), span: prop.span }),
        },
        "right" => match prop.value {
            StyleValue::Number(v) => { out.right = v; out.pos_mask |= 2; }
            _ => return Err(SemaError { message: format!("style '{}' property 'right' expects a number", style_name), span: prop.span }),
        },
        "bottom" => match prop.value {
            StyleValue::Number(v) => { out.bottom = v; out.pos_mask |= 4; }
            _ => return Err(SemaError { message: format!("style '{}' property 'bottom' expects a number", style_name), span: prop.span }),
        },
        "left" => match prop.value {
            StyleValue::Number(v) => { out.left = v; out.pos_mask |= 8; }
            _ => return Err(SemaError { message: format!("style '{}' property 'left' expects a number", style_name), span: prop.span }),
        },
        "z_index" => match prop.value {
            StyleValue::Number(v) if v >= -32000.0 && v <= 32000.0 => out.z_index = v.round() as i16,
            _ => return Err(SemaError { message: format!("style '{}' property 'z_index' expects an integer", style_name), span: prop.span }),
        },
        "layout" => match &prop.value {
            StyleValue::Ident(s) if s == "col" => out.layout = 0,
            StyleValue::Ident(s) if s == "row" => out.layout = 1,
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' invalid 'layout' value (expected 'row' or 'col')",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "align" => match &prop.value {
            StyleValue::Ident(s) if s == "start" => out.align = 0,
            StyleValue::Ident(s) if s == "center" => out.align = 1,
            StyleValue::Ident(s) if s == "end" => out.align = 2,
            StyleValue::Ident(s) if s == "stretch" => out.align = 3,
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' invalid 'align' value (expected 'start', 'center', 'end', or 'stretch')",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "justify" => match &prop.value {
            StyleValue::Ident(s) if s == "start" => out.justify = 0,
            StyleValue::Ident(s) if s == "center" => out.justify = 1,
            StyleValue::Ident(s) if s == "end" => out.justify = 2,
            StyleValue::Ident(s) if s == "space_between" => out.justify = 3,
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' invalid 'justify' value (expected 'start', 'center', 'end', or 'space_between')",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "gap" => match prop.value {
            StyleValue::Number(v) => out.gap = check_nonneg(v, "gap", prop.span)?,
            _ => {
                return Err(SemaError {
                    message: format!("style '{}' property 'gap' expects a number", style_name),
                    span: prop.span,
                });
            }
        },
        "pad" => match prop.value {
            StyleValue::Number(v) => {
                let n = check_nonneg(v, "pad", prop.span)?;
                out.pad_t = n;
                out.pad_r = n;
                out.pad_b = n;
                out.pad_l = n;
            }
            StyleValue::NumberPair(vy, vx) => {
                let py = check_nonneg(vy, "pad", prop.span)?;
                let px = check_nonneg(vx, "pad", prop.span)?;
                out.pad_t = py;
                out.pad_b = py;
                out.pad_l = px;
                out.pad_r = px;
            }
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' property 'pad' expects <all> or <v> <h> numbers",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "pad_x" => match prop.value {
            StyleValue::Number(v) => {
                let n = check_nonneg(v, "pad_x", prop.span)?;
                out.pad_l = n;
                out.pad_r = n;
            }
            _ => return Err(SemaError { message: format!("style '{}' property 'pad_x' expects a number", style_name), span: prop.span }),
        },
        "pad_y" => match prop.value {
            StyleValue::Number(v) => {
                let n = check_nonneg(v, "pad_y", prop.span)?;
                out.pad_t = n;
                out.pad_b = n;
            }
            _ => return Err(SemaError { message: format!("style '{}' property 'pad_y' expects a number", style_name), span: prop.span }),
        },
        "pad_t" => match prop.value {
            StyleValue::Number(v) => out.pad_t = check_nonneg(v, "pad_t", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'pad_t' expects a number", style_name), span: prop.span }),
        },
        "pad_r" => match prop.value {
            StyleValue::Number(v) => out.pad_r = check_nonneg(v, "pad_r", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'pad_r' expects a number", style_name), span: prop.span }),
        },
        "pad_b" => match prop.value {
            StyleValue::Number(v) => out.pad_b = check_nonneg(v, "pad_b", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'pad_b' expects a number", style_name), span: prop.span }),
        },
        "pad_l" => match prop.value {
            StyleValue::Number(v) => out.pad_l = check_nonneg(v, "pad_l", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'pad_l' expects a number", style_name), span: prop.span }),
        },
        "margin" => match prop.value {
            StyleValue::Number(v) => {
                let n = check_nonneg(v, "margin", prop.span)?;
                out.margin_t = n;
                out.margin_r = n;
                out.margin_b = n;
                out.margin_l = n;
            }
            StyleValue::NumberPair(vy, vx) => {
                let my = check_nonneg(vy, "margin", prop.span)?;
                let mx = check_nonneg(vx, "margin", prop.span)?;
                out.margin_t = my;
                out.margin_b = my;
                out.margin_l = mx;
                out.margin_r = mx;
            }
            _ => return Err(SemaError { message: format!("style '{}' property 'margin' expects <all> or <v> <h> numbers", style_name), span: prop.span }),
        },
        "margin_x" => match prop.value {
            StyleValue::Number(v) => {
                let n = check_nonneg(v, "margin_x", prop.span)?;
                out.margin_l = n;
                out.margin_r = n;
            }
            _ => return Err(SemaError { message: format!("style '{}' property 'margin_x' expects a number", style_name), span: prop.span }),
        },
        "margin_y" => match prop.value {
            StyleValue::Number(v) => {
                let n = check_nonneg(v, "margin_y", prop.span)?;
                out.margin_t = n;
                out.margin_b = n;
            }
            _ => return Err(SemaError { message: format!("style '{}' property 'margin_y' expects a number", style_name), span: prop.span }),
        },
        "margin_t" => match prop.value {
            StyleValue::Number(v) => out.margin_t = check_nonneg(v, "margin_t", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'margin_t' expects a number", style_name), span: prop.span }),
        },
        "margin_r" => match prop.value {
            StyleValue::Number(v) => out.margin_r = check_nonneg(v, "margin_r", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'margin_r' expects a number", style_name), span: prop.span }),
        },
        "margin_b" => match prop.value {
            StyleValue::Number(v) => out.margin_b = check_nonneg(v, "margin_b", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'margin_b' expects a number", style_name), span: prop.span }),
        },
        "margin_l" => match prop.value {
            StyleValue::Number(v) => out.margin_l = check_nonneg(v, "margin_l", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'margin_l' expects a number", style_name), span: prop.span }),
        },
        "width" => match prop.value {
            StyleValue::Number(v) => out.width = check_nonneg(v, "width", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'width' expects a number", style_name), span: prop.span }),
        },
        "height" => match prop.value {
            StyleValue::Number(v) => out.height = check_nonneg(v, "height", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'height' expects a number", style_name), span: prop.span }),
        },
        "min_w" => match prop.value {
            StyleValue::Number(v) => out.min_w = check_nonneg(v, "min_w", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'min_w' expects a number", style_name), span: prop.span }),
        },
        "max_w" => match prop.value {
            StyleValue::Number(v) => out.max_w = check_nonneg(v, "max_w", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'max_w' expects a number", style_name), span: prop.span }),
        },
        "min_h" => match prop.value {
            StyleValue::Number(v) => out.min_h = check_nonneg(v, "min_h", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'min_h' expects a number", style_name), span: prop.span }),
        },
        "max_h" => match prop.value {
            StyleValue::Number(v) => out.max_h = check_nonneg(v, "max_h", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'max_h' expects a number", style_name), span: prop.span }),
        },
        "grow" => match prop.value {
            StyleValue::Number(v) => out.grow = check_nonneg(v, "grow", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'grow' expects a number", style_name), span: prop.span }),
        },
        "bg" => match prop.value {
            StyleValue::Color(c) => out.bg = c,
            StyleValue::Ident(ref s) if s == "transparent" || s == "none" => out.bg = 0,
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' property 'bg' expects a #RRGGBB color or 'transparent'",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "bg2" => match prop.value {
            StyleValue::Color(c) => out.bg2 = c,
            StyleValue::Ident(ref s) if s == "transparent" || s == "none" => out.bg2 = 0,
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' property 'bg2' expects a #RRGGBB color or 'transparent'",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "color" => match prop.value {
            StyleValue::Color(c) => out.color = c,
            _ => {
                return Err(SemaError {
                    message: format!("style '{}' property 'color' expects a #RRGGBB color", style_name),
                    span: prop.span,
                });
            }
        },
        "border" => match prop.value {
            StyleValue::Border(w, c) => {
                let w = check_nonneg(w, "border", prop.span)?;
                out.border_t = w;
                out.border_r = w;
                out.border_b = w;
                out.border_l = w;
                out.border_mask = if w > 0.0 { 0x0F } else { 0 };
                out.border_color = if w > 0.0 { c } else { 0 };
            }
            StyleValue::Color(c) => {
                out.border_t = 1.0;
                out.border_r = 1.0;
                out.border_b = 1.0;
                out.border_l = 1.0;
                out.border_mask = 0x0F;
                out.border_color = c;
            }
            StyleValue::Number(w) if w == 0.0 => {
                out.border_t = 0.0;
                out.border_r = 0.0;
                out.border_b = 0.0;
                out.border_l = 0.0;
                out.border_mask = 0;
                out.border_color = 0;
            }
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' property 'border' expects '<width> #RRGGBB[AA]' (or '0')",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "border_t" => apply_border_side(&mut out.border_t, 1, &mut out.border_mask, &mut out.border_color, "border_t")?,
        "border_r" => apply_border_side(&mut out.border_r, 2, &mut out.border_mask, &mut out.border_color, "border_r")?,
        "border_b" => apply_border_side(&mut out.border_b, 4, &mut out.border_mask, &mut out.border_color, "border_b")?,
        "border_l" => apply_border_side(&mut out.border_l, 8, &mut out.border_mask, &mut out.border_color, "border_l")?,
        "radius" => match prop.value {
            StyleValue::Number(v) => out.radius = check_nonneg(v, "radius", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'radius' expects a number", style_name), span: prop.span }),
        },
        "font_size" => match prop.value {
            StyleValue::Number(v) if v > 0.0 => out.font_size = v,
            _ => return Err(SemaError { message: format!("style '{}' property 'font_size' expects a positive number", style_name), span: prop.span }),
        },
        "line_height" => match prop.value {
            StyleValue::Number(v) if v > 0.0 => out.line_height = v,
            _ => return Err(SemaError { message: format!("style '{}' property 'line_height' expects a positive number", style_name), span: prop.span }),
        },
        "text_align" => match &prop.value {
            StyleValue::Ident(s) if s == "left" => out.text_align = 0,
            StyleValue::Ident(s) if s == "center" => out.text_align = 1,
            StyleValue::Ident(s) if s == "right" => out.text_align = 2,
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' invalid 'text_align' value (expected 'left', 'center', or 'right')",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "wrap" => match prop.value {
            StyleValue::Bool(b) => out.wrap = b,
            _ => return Err(SemaError { message: format!("style '{}' property 'wrap' expects 'true' or 'false'", style_name), span: prop.span }),
        },
        "opacity" => match prop.value {
            StyleValue::Number(v) if (0.0..=1.0).contains(&v) => out.opacity = v,
            _ => return Err(SemaError { message: format!("style '{}' property 'opacity' expects a number in 0.0..1.0", style_name), span: prop.span }),
        },
        "gradient_angle" => match prop.value {
            StyleValue::Number(v) => out.gradient_angle = v,
            _ => return Err(SemaError { message: format!("style '{}' property 'gradient_angle' expects degrees", style_name), span: prop.span }),
        },
        "backdrop_blur" => match prop.value {
            StyleValue::Number(v) => out.backdrop_blur = check_nonneg(v, "backdrop_blur", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'backdrop_blur' expects a non-negative pixel radius", style_name), span: prop.span }),
        },
        "shadow_x" => match prop.value {
            StyleValue::Number(v) => out.shadow_x = v,
            _ => return Err(SemaError { message: format!("style '{}' property 'shadow_x' expects a number", style_name), span: prop.span }),
        },
        "shadow_y" => match prop.value {
            StyleValue::Number(v) => out.shadow_y = v,
            _ => return Err(SemaError { message: format!("style '{}' property 'shadow_y' expects a number", style_name), span: prop.span }),
        },
        "shadow_blur" => match prop.value {
            StyleValue::Number(v) => out.shadow_blur = check_nonneg(v, "shadow_blur", prop.span)?,
            _ => return Err(SemaError { message: format!("style '{}' property 'shadow_blur' expects a non-negative number", style_name), span: prop.span }),
        },
        "shadow_color" => match prop.value {
            StyleValue::Color(c) => out.shadow_color = c,
            StyleValue::Ident(ref s) if s == "transparent" || s == "none" => out.shadow_color = 0,
            _ => return Err(SemaError { message: format!("style '{}' property 'shadow_color' expects #RRGGBB[AA] or 'transparent'", style_name), span: prop.span }),
        },
        "bold" => match prop.value {
            StyleValue::Bool(b) => {
                out.bold = b;
                out.font_weight = if b { 600 } else { 400 };
            }
            _ => {
                return Err(SemaError {
                    message: format!("style '{}' property 'bold' expects 'true' or 'false'", style_name),
                    span: prop.span,
                });
            }
        },
        "weight" => match &prop.value {
            StyleValue::Ident(s) => match s.as_str() {
                "regular" | "normal" => { out.font_weight = 400; out.bold = false; }
                "medium" => { out.font_weight = 500; out.bold = false; }
                "semibold" => { out.font_weight = 600; out.bold = true; }
                "bold" => { out.font_weight = 700; out.bold = true; }
                other => {
                    return Err(SemaError {
                        message: format!(
                            "style '{}' invalid 'weight' value '{}' (expected regular|medium|semibold|bold or 400..700)",
                            style_name, other
                        ),
                        span: prop.span,
                    });
                }
            },
            StyleValue::Number(v) => {
                let w = *v as i32;
                if w == 400 || w == 500 || w == 600 || w == 700 {
                    out.font_weight = w as u16;
                    out.bold = w >= 600;
                } else {
                    return Err(SemaError {
                        message: format!(
                            "style '{}' numeric 'weight' must be 400, 500, 600, or 700",
                            style_name
                        ),
                        span: prop.span,
                    });
                }
            }
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' property 'weight' expects regular|medium|semibold|bold or 400|500|600|700",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        "mono" => match prop.value {
            StyleValue::Bool(b) => out.mono = b,
            _ => {
                return Err(SemaError {
                    message: format!("style '{}' property 'mono' expects 'true' or 'false'", style_name),
                    span: prop.span,
                });
            }
        },
        "elevation" => match &prop.value {
            StyleValue::Ident(s) => match s.as_str() {
                "flat" => out.elevation = 0,
                "raised" => out.elevation = 1,
                "lifted" => out.elevation = 2,
                "inset" => out.elevation = 3,
                "soft" => out.elevation = 4,
                other => {
                    return Err(SemaError {
                        message: format!(
                            "style '{}' invalid 'elevation' value '{}' (expected 'flat', 'soft', 'raised', 'lifted', or 'inset')",
                            style_name, other
                        ),
                        span: prop.span,
                    });
                }
            },
            _ => {
                return Err(SemaError {
                    message: format!(
                        "style '{}' property 'elevation' expects 'flat', 'soft', 'raised', 'lifted', or 'inset'",
                        style_name
                    ),
                    span: prop.span,
                });
            }
        },
        other => {
            return Err(SemaError {
                message: format!(
                    "unknown style property '{}' in style '{}' (valid CSS properties: display, grid_cols, flex_wrap, overflow, position, top/right/bottom/left, z_index, layout, align, justify, gap, pad/pad_x/pad_y/pad_t/r/b/l, margin/margin_x/y/t/r/b/l, width/height/min_w/max_w/min_h/max_h, grow, bg/bg2/gradient_angle, color, border/border_t/r/b/l, radius, elevation, opacity, backdrop_blur, shadow_x/y/blur/color, font_size, line_height, text_align, wrap, bold, weight, mono)",
                    other, style_name
                ),
                span: prop.span,
            });
        }
    }
    Ok(())
}

fn is_untyped_int_lit(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::IntLit(_) => true,
        ExprKind::Unary {
            op: UnaryOp::Neg,
            operand,
        } => is_untyped_int_lit(operand),
        _ => false,
    }
}

fn is_untyped_numeric_lit(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::IntLit(_) | ExprKind::FloatLit(_) => true,
        ExprKind::Unary {
            op: UnaryOp::Neg,
            operand,
        } => is_untyped_numeric_lit(operand),
        _ => false,
    }
}

fn is_valid_cast(from: &Type, to: &Type) -> bool {
    if from == to {
        return true;
    }
    if from.is_numeric() && to.is_numeric() {
        return true;
    }
    if *from == Type::Bool && to.is_int() {
        return true;
    }
    if *from == Type::Ball3 && *to == Type::Vec3 {
        return true;
    }
    false
}

fn stmts_always_return(stmts: &[TypedStmt]) -> bool {
    for s in stmts {
        match &s.kind {
            TypedStmtKind::Return { .. } => return true,
            TypedStmtKind::Arena { body, .. } | TypedStmtKind::UiPanel { body, .. } => {
                if stmts_always_return(body) {
                    return true;
                }
            }
            TypedStmtKind::If {
                then_body,
                elsif_branches,
                else_body: Some(eb),
                ..
            } => {
                if stmts_always_return(then_body)
                    && elsif_branches.iter().all(|(_, b)| stmts_always_return(b))
                    && stmts_always_return(eb)
                {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}
