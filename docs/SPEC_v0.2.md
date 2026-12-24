# Genesis Language Specification — v0.2

Genesis v0.2 builds on v0.1's readable Lua/Ruby-inspired syntax, first-class Structure-of-Arrays (`soa`), zero-GC `arena` memory regions with compile-time escape safety, built-in design-by-contract (`requires`/`ensures`/`invariant`/`assert`), canonical 3-address SSA IR (`GenesisIR`), and unified CPU C17 + GPU CUDA codegen — adding **first-class 3D geometric & trig-free Cayley rotation primitives**, **deterministic pure-rational fast math**, **fixed-point `settle` constraint loops**, **zero-heap sparse active-set `topk_select`**, and **compiler-level Scalar Replacement of Aggregates (SROA)** for AVX2 auto-vectorization.

---

## 1. New in v0.2: First-Class 3D Geometric & Rotation Primitives

### 1.1 `vec3`
Value type representing a 3D single-precision vector `(x: f32, y: f32, z: f32)`.

- **Construction:** `vec3(x, y, z)` (bidirectional `f32` literal inference: `vec3(1.0, 2.0, 3.0)`).
- **Field access:** `v.x`, `v.y`, `v.z` (`f32`). Mutable bindings (`var v = vec3(...)` or `v: mut vec3`) support direct component assignment (`v.x = ...`).
- **Operators:**
  - Unary negation: `-v -> vec3`
  - Vector arithmetic: `a + b`, `a - b`, `a * b` (component-wise) `-> vec3`
  - Scalar scaling/division: `v * s`, `s * v`, `v / s` (`s: f32`) `-> vec3`
  - Equality: `a == b`, `a != b` `-> bool`
- **Built-ins:**
  - `dot(a: vec3, b: vec3) -> f32`
  - `cross(a: vec3, b: vec3) -> vec3`
  - `len3(v: vec3) -> f32`
  - `norm3(v: vec3) -> vec3` (safe zero-guard for `||v||^2 <= 1e-12`)

### 1.2 `ball3` (Unit-Clamped 3D Solid Ball, $\|b\| \le 1$)
Value type enforcing the closed unit-ball invariant $\|b\| \le 1.0$ by construction.

- **Constructors:**
  - `ball3(x, y, z) -> ball3`: clamps `(x, y, z)` to unit sphere if $x^2 + y^2 + z^2 > 1.0$.
  - `ball3_project(v: vec3) -> ball3`: smooth, overflow-free projection $\frac{v}{\sqrt{1 + \|v\|^2}}$ (guaranteed $\|b\| < 1.0$ for all finite `v`).
- **Field access & conversions:**
  - Read-only `.x`, `.y`, `.z` (`f32`). Direct mutation (`b.x = ...`) is a **compile-time error** to preserve the unit-ball invariant.
  - `len3(b: ball3) -> f32`
  - Explicit conversion to unconstrained vector: `b as vec3`.

### 1.3 `rotor3` (Exact Trig-Free Cayley $SO(3)$ 3D Rotation)
Value type representing a 3D rotation via its Cayley/Rodrigues vector $w = (w_x, w_y, w_z)$.

- **Constructor:** `rotor3(wx, wy, wz) -> rotor3`
- **Field access:** `r.wx`, `r.wy`, `r.wz` (`f32`)
- **Action:** `rotate(r: rotor3, v: vec3) -> vec3` evaluates the exact Rodrigues/Cayley map:
  $$t = w \times v, \qquad u = w \times t, \qquad s = \frac{2}{1 + \|w\|^2}, \qquad R(w)\,v = v + s \cdot (t + u)$$
  - **Zero `sin`, zero `cos`, zero `sqrt`** (1 division + 15 multiply-adds).
  - **Exact isometry:** $\|R(w)\,v\| = \|v\|$ to floating-point precision, with $\det(R) = +1$.
  - **Automatic SROA:** Genesis's C17 backend performs Scalar Replacement of Aggregates (SROA) on local `vec3` and `rotor3` values inside loops, unlocking full 8-wide AVX2 vectorization even on compilers (such as MSVC) that fail to vectorize struct-returning inline helpers.

---

## 2. Deterministic Pure-Rational Fast Math

Bit-identical pure-rational `f32` math across CPU (C17) and GPU (CUDA), avoiding cross-vendor transcendental library divergence:

| Built-in | Signature | Formula / Semantics |
| :--- | :--- | :--- |
| `fast_sig(x)` | `(f32) -> f32` | $0.5 + \frac{0.5 x}{1 + |x|}$ (smooth sigmoid in $(0, 1)$) |
| `fast_tanh(x)` | `(f32) -> f32` | $\frac{x}{1 + |x|}$ (odd activation in $(-1, 1)$) |
| `fast_ln(x)` | `(f32) -> f32` | IEEE-754 mantissa/exponent split + `[3/3]` Padé rational $\ln(m) \approx 2u\frac{15 - 4u^2}{15 - 9u^2}$ ($< 2\times 10^{-5}$ error on $[1, \infty)$) |
| `fast_rsqrt(x)` | `(f32) -> f32` | IEEE-754 bit-magic seed (`0x5f3759df`) + 2 Newton-Raphson iterations ($< 10^{-6}$ relative error) |

---

## 3. First-Class `settle` Fixed-Point Constraint Loop

```ruby
settle iter in 0..12 until err < 0.0005 do
  invariant err >= 0.0
  # Relax constraints and update residual `err`
  ...
end
```

- Executes up to `end - start` iterations with immutable integer induction variable `iter`.
- Evaluates the `until <bool>` termination predicate after each iteration body and exits early immediately upon convergence.
- Supports `break`, `continue`, optional `invariant` contracts, canonical SSA `phi` lowering in `GenesisIR`, and native emission in both C17 and CUDA `kernel` functions.

---

## 4. Zero-Heap Sparse Active-Set `topk_select`

```ruby
soa RigidBodies
  score: f32
end

soa ActiveSet
  idx: i32
end

arena frame
  let bodies = RigidBodies.alloc(frame, 16_384)
  let active = ActiveSet.alloc(frame, 64)
  let selected = topk_select(bodies.score, bodies.len, 64, active.idx)
end
```

- **Signature:** `topk_select(scores_col: soa_col<f32>, n: i32, k: i32, out_idx_col: mut soa_col<i32>) -> i32`
- **Static safety:**
  - Raw SoA column slices (`bodies.score`) cannot be bound to variables or returned (preventing arena escape).
  - `out_idx_col` must originate from a mutable SoA handle (passing a non-`mut` SoA parameter is a compile-time error).
  - Bounds (`0 <= n <= scores.len`, `0 <= k <= out.len`) are verified in debug builds.
- **Zero-allocation algorithm:** Uses an in-place binary min-heap stored directly inside `out_idx[0..k]` (**0 bytes heap allocation, 0 VLAs**), streaming all `n` scores in $O(n \log k)$ worst-case ($O(n)$ expected for $k \ll n$) and returning the top `m = min(n, k)` indices sorted in **descending score order**. Works identically on CPU C17 and CUDA device code.

---

## 5. Compiler Optimizations & Backends

- **Canonical 3-Address SSA IR (`GenesisIR v0.2`):** Full SSA lowering for `for`, `while`, `settle`, `soa.col`, `vadd`/`vsub`/`vmul`/`vdiv`/`vneg`, and fixed-point optimization pipeline (`--opt`: constant folding, algebraic simplification, CFG pruning, local CSE, DCE).
- **C17 Backend (`src/codegen_c.rs`):** 64-byte SIMD-aligned chunked `GenArena`, hoisted local `GEN_RESTRICT` SoA pointers, automatic **SROA** for `vec3`/`rotor3` locals (respecting address-taken `mut` references), and `#pragma loop(ivdep)` on data-parallel `kernel` loops.
- **CUDA Backend (`src/codegen_cuda.rs`):** Coalesced `__global__` kernels with matching `launch_<name>` host wrappers, `__host__ __device__` geometric/fast-math/top-K runtime helpers, and device-compatible `settle` loops.

---

## 6. Head-to-Head CPU Benchmark Summary (v0.2)

Workload: **1,000,000 3D bodies × 100 Cayley `SO(3)` rotor + position integration steps** (`100M` updates, identical math & `f64` checksum across all 1M bodies, median of 3 trials on Windows x86_64 AVX2):

| Target | Median Time (ms) | Throughput (M/s) | Binary Size | Source LOC | Checksum (`f64`) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| **Genesis v0.2 (`--release`, SROA + 64B SoA)** | **138.40 ms** | **722.54 M/s** | **145.0 KB** | **70** | `253410928.708344` |
| **Rust (`rustc -C opt-level=3 -C target-cpu=native`)** | **142.23 ms** | **703.10 M/s** | **161.5 KB** | **136** | `253410928.708344` |
| **C++17 Idiomatic (`MSVC /O2 /arch:AVX2`)** | **373.84 ms** | **267.49 M/s** | **147.5 KB** | **117** | `253410928.708344` |
| **C++17 Idiomatic (`MSVC /O2 /arch:AVX2 /fp:fast`)** | **364.65 ms** | **274.23 M/s** | **147.5 KB** | **117** | `253410928.799161` |
| **C++17 Hand-Scalarized (`MSVC /O2 /arch:AVX2`)** | **133.02 ms** | **751.76 M/s** | **149.5 KB** | **102** | `253410928.708344` |
| **C++17 Hand-Scalarized (`MSVC /O2 /arch:AVX2 /fp:fast`)** | **127.29 ms** | **785.59 M/s** | **149.5 KB** | **102** | `253410928.708344` |

See [`benchmarks/vs_cpp_rust/run_benchmarks.ps1`](../benchmarks/vs_cpp_rust/run_benchmarks.ps1) to reproduce on your machine.
