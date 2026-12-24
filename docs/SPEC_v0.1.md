# Genesis Language Specification — v0.1

## 1. Design Philosophy

Genesis is built for real-time simulations, games, physics engines, and compute-heavy systems software where three goals matter simultaneously:

1. **Human Clarity:** Readable, indentation-friendly Lua/Ruby-inspired syntax with explicit `end` delimiters, zero brace/semicolon noise, and readable `and`/`or`/`not` boolean operators.
2. **Mechanical Sympathy:** First-class `soa` (Structure-of-Arrays) tables, 64-byte SIMD-aligned contiguous column buffers, `__restrict` pointer hoisting, and `kernel` functions that target both CPU SIMD (via C17) and GPU compute (via CUDA `.cu`).
3. **Deterministic Safety Without GC or Borrow-Checker Friction:** Scoped `arena` regions provide O(1) deterministic deallocation with compile-time escape analysis, paired with built-in `requires`/`ensures`/`invariant`/`assert` safety contracts.

---

## 2. Lexical Structure

- **Comments:** `#` begins a single-line comment extending to end of line.
- **Identifiers:** `[A-Za-z_][A-Za-z0-9_]*`
- **Numeric Literals:**
  - Integers: `42`, `1_000_000` (underscore separators ignored). Default type `i32` (or `i64` if out of 32-bit range); adapts bidirectionally to expected integer type (`i32`, `i64`, `u32`, `u64`).
  - Floats: `3.14`, `0.016`, `1.5e-3`, `1_000.25`. Default type `f64`; adapts bidirectionally to `f32` or `f64` from context.
- **Strings:** Double-quoted `"..."` supporting `\n`, `\t`, `\r`, `\\`, `\"`, `\0` (used for diagnostics with `print`/`println`).
- **Keywords:**
  `fn`, `kernel`, `struct`, `soa`, `arena`, `let`, `var`, `mut`, `if`, `then`, `elsif`, `else`, `while`, `for`, `in`, `do`, `end`, `return`, `break`, `continue`, `requires`, `ensures`, `invariant`, `assert`, `and`, `or`, `not`, `true`, `false`, `as`.

---

## 3. Type System

### Primitive Types
| Genesis Type | C17 / CUDA Type | Description |
| :--- | :--- | :--- |
| `i32`, `i64` | `int32_t`, `int64_t` | Signed 32/64-bit integers |
| `u32`, `u64` | `uint32_t`, `uint64_t` | Unsigned 32/64-bit integers |
| `f32`, `f64` | `float`, `double` | IEEE-754 single/double floats |
| `bool` | `bool` | Boolean (`true` / `false`) |
| `void` | `void` | Empty return type |
| `str` | `const char*` | String literal for `print`/`println` |

### Explicit Conversions
Numeric conversions are always explicit to avoid silent precision loss:
- Postfix cast: `expr as f32`, `count as f64`, `i as i64`
- Functional cast: `f32(expr)`, `f64(expr)`, `i32(expr)`, `i64(expr)`, `u32(expr)`, `u64(expr)`

### Value Structs (`struct`)
```ruby
struct Vec3
  x: f32
  y: f32
  z: f32
  invariant x == x
end
```
- Value semantics (passed by value unless parameter is marked `mut`).
- Constructed via positional `Vec3(1.0, 2.0, 3.0)`, `Vec3.new(1.0, 2.0, 3.0)`, or named `Vec3 { x: 1.0, y: 2.0, z: 3.0 }`.
- Optional `invariant` clauses are checked upon construction in debug builds.
- Structs cannot embed `soa` tables (preserving airtight arena lifetime soundness).

### First-Class Structure-of-Arrays (`soa`)
```ruby
soa Particles
  px: f32
  py: f32
  vx: f32
  vy: f32
  life: f32
end
```
- Each field must be a primitive numeric or `bool` type.
- Allocated inside an active `arena`: `let p = Particles.alloc(frame, 1_000_000)`.
- Indexed per column: `p.px[i]`, `p.vx[i] = 1.5`.
- Read-only length property: `p.len` (`i32`).
- Backing memory layout: parallel 64-byte aligned contiguous buffers (`float* __restrict px; float* __restrict py; ...; int32_t len;`).
- Zero-initialized on allocation; bounds-checked in debug builds, zero-overhead raw indexing in `--release`.

---

## 4. Bindings, Mutability & Control Flow

- **Immutable binding:** `let x = 10` or `let x: f32 = 1.0`. Reassignment is a compile-time error.
- **Mutable binding:** `var y = 0` or `var y: f64 = 0.0`.
- **Parameters:**
  - `p: Particles` — immutable read-only SoA view (cannot write `p.px[i] = ...` or pass `p` to a `mut Particles` parameter).
  - `p: mut Particles` — mutable SoA handle.
  - `v: mut Vec3` — mutable reference parameter (mutates caller's `var` in place).
- **Control Flow:**
  ```ruby
  if cond then
    ...
  elsif other_cond then
    ...
  else
    ...
  end

  while cond do
    invariant ... # optional loop invariant
    ...
  end

  for i in start..end_exclusive do
    invariant ... # optional loop invariant
    ...
  end
  ```
- Supports `break`, `continue`, and `return`.

---

## 5. Explicit Zero-GC Arena Memory Model

```ruby
arena frame
  let p = Particles.alloc(frame, 1_000_000)
  step_particles(p, 0.016, p.len)
end
```

- Every `arena <name> ... end` initializes a chunked 64-byte-aligned bump-pointer allocator and deterministically releases all chunks at `end` (including on early `return`, `break`, or `continue`).
- **Compile-Time Arena Escape Analysis:**
  - Every `SoaType.alloc(arena_name, count)` tracks its `ArenaOrigin` (arena ID and lexical scope depth).
  - Aliasing (`let q = p`) propagates the arena origin.
  - Returning an arena-allocated handle from a function is a **compile-time error**.
  - Assigning an inner-arena handle to an outer-scope variable is a **compile-time error**.
  - Passing handles downward to functions/kernels inside the arena block is always safe because callees execute strictly within the arena's dynamic extent and cannot persist handles.

---

## 6. Design-by-Contract Safety (`requires` / `ensures` / `invariant` / `assert`)

```ruby
fn fib(n: i32) -> i64
  requires n >= 0
  ensures result >= 0
  ...
end
```

- `requires <bool>` — checked upon entering a `fn` or `kernel`.
- `ensures <bool>` — checked before every `return` (with `result` bound to the return value for non-void functions).
- `invariant <bool>` — checked on `struct` construction and on `while`/`for` loop iterations.
- `assert <bool>` — inline runtime assertion.
- In default/debug builds, violations print `[Genesis <kind> failed] line <N>: <expr>` to `stderr` and terminate with exit code `1`.
- In `--release` builds (`GEN_RELEASE`), contracts and bounds checks are compiled out for maximum throughput.

---

## 7. Unified Compute `kernel` Functions & CUDA Emission

```ruby
kernel step_particles(p: mut Particles, dt: f32, n: i32)
  requires dt > 0.0 and n >= 0 and n <= p.len
  for i in 0..n do
    p.px[i] = p.px[i] + p.vx[i] * dt
    p.py[i] = p.py[i] + p.vy[i] * dt
    p.life[i] = p.life[i] - dt
  end
end
```

- `kernel` functions must return `void`.
- **CPU C17 backend (`genesis build` / `genesis emit-c`):** Hoists every SoA parameter's column pointers into local `T* __restrict` variables before the loop, enabling MSVC/Clang/GCC AVX2 auto-vectorization.
- **GPU CUDA backend (`genesis emit-cuda`):** Lowers the top-level `for i in start..end do ... end` (preserving any leading setup `let` bindings and any nested inner `for` loops) into:
  1. A coalesced `__global__ void <name>_kernel(...)` computing `int32_t i = (int32_t)(blockIdx.x * blockDim.x + threadIdx.x); if (i < end) { ... }`.
  2. A matching `static inline cudaError_t launch_<name>(..., cudaStream_t stream = 0)` host launcher that validates `requires` contracts and calculates grid/block dimensions (`256` threads/block).

---

## 8. Built-in Primitives

| Builtin | Signature | Description |
| :--- | :--- | :--- |
| `print(...)` | variadic primitives -> `void` | Print values to `stdout` |
| `println(...)` | variadic primitives -> `void` | Print values followed by newline |
| `clock_ms()` | `() -> f64` | High-resolution monotonic clock in milliseconds |
| `sqrt(x)` | `(f64) -> f64` | Double-precision square root |
| `sqrtf(x)` | `(f32) -> f32` | Single-precision square root |
| `abs(x)` | `(T) -> T` (`i32`/`i64`/`f32`/`f64`) | Polymorphic absolute value |
| `min(a, b)` | `(T, T) -> T` | Polymorphic minimum |
| `max(a, b)` | `(T, T) -> T` | Polymorphic maximum |

---

## 9. Canonical 3-Address SSA IR (`GenesisIR`)

Running `genesis ir <file.gen>` emits canonical 3-address register SSA with explicit basic blocks (`bb0`, `bb1`, ...) and `phi` nodes:

- Typed SSA registers `%0, %1, ...`
- Explicit operations: `const.<ty>`, `iadd`/`isub`/`imul`/`idiv`/`irem`, `fadd`/`fsub`/`fmul`/`fdiv`, `cmp.<op>`, `and`/`or`/`not`, `cast`, `struct.init`, `field.get`/`field.set`, `arena.enter`/`arena.exit`, `soa.alloc`, `soa.len`, `soa.load`, `soa.store`, `contract.<kind>`, `call`, `phi`, `br`, `cbr`, `ret`.
- Optimizer (`--opt`) iterates to a fixed point over:
  1. Constant Folding & Algebraic Simplification (`x + 0 -> x`, `x * 1 -> x`, `x * 0 -> 0`, `x * 2 -> x + x`, `x - x -> 0`, boolean identities)
  2. Constant Branch Simplification, Unreachable Block Pruning & Trivial `phi` Elimination
  3. Local Common Subexpression Elimination (CSE) with commutative normalization
  4. Iterated Dead Code Elimination (DCE)
