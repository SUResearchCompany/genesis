<p align="center">
  <img src="assets/su_banner.png" alt="Systemic Universe — SU Research Company" width="100%" />
</p>

# Genesis (`genesis-lang`)

**Lua/Ruby readability at bare-metal C++/Rust & CUDA speed, built for humans and AI agents.**

[![Version](https://img.shields.io/badge/version-v0.5.0-3B5BFF.svg)](docs/SPEC_v0.5.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-10B981.svg)](LICENSE)
[![Tests](https://img.shields.io/badge/tests-67%20passing-10B981.svg)](tests/integration_tests.rs)

Genesis (`.gen`) is a statically typed, zero-ceremony systems, simulation, local-AI runtime, and native desktop UI programming language created by **SU Research Company (Systemic Universe)**. It eliminates brace/semicolon/lifetime clutter without giving up deterministic bare-metal control: **first-class Structure-of-Arrays (`soa`)**, **compile-time escape-checked zero-GC `arena` memory regions**, **opt-in sub-millisecond generational GC** (0% tax on kernels), **exact trig-free 3D Cayley `rotor3` rotations**, **unified AVX2 C17 + coalesced GPU CUDA `.cu` `kernel` codegen**, a **canonical 3-address SSA IR**, and **first-class CSS-like `style ... end` native desktop UI (`genesis-ui`)**.

---

## Taste of Genesis

One clean, copy-paste-runnable language from SIMD/GPU physics kernels to sculpted native desktop apps — zero braces, zero semicolons, zero runtime CSS parsing:

```ruby
soa Bodies
  px: f32
  py: f32
  pz: f32
  vx: f32
  vy: f32
  vz: f32
end

kernel step_bodies(b: mut Bodies, w: vec3, dt: f32, n: i32)
  requires dt > 0.0 and n >= 0
  let rot = rotor3(w.x, w.y, w.z) # exact trig-free Cayley SO(3)
  for i in 0..n do
    let v = rotate(rot, vec3(b.vx[i], b.vy[i], b.vz[i]))
    b.px[i] = b.px[i] + v.x * dt
    b.py[i] = b.py[i] + v.y * dt
    b.pz[i] = b.pz[i] + v.z * dt
  end
end

style NeuCard
  layout: col
  gap: 10
  pad: 18 20
  bg: #181D29
  radius: 14
  elevation: raised
  hover do
    elevation: lifted
  end
end

fn main()
  arena frame
    let b = Bodies.alloc(frame, 1_000_000)
    step_bodies(b, vec3(0.0, 0.05, 0.0), 0.016, b.len)
  end # O(1) deterministic arena reset (escape-checked at compile time!)

  ui_begin_frame(1200.0, 760.0)
  ui_panel(NeuCard) do
    ui_text("Genesis v0.4.1 — Zero-Malloc Native UI", NeuCard)
  end
  ui_end_frame()
end
```

---

## Native Desktop UI (`genesis-ui` v0.5) — Modern HTML + CSS Parity, Zero Electron

`genesis-ui` (with the super-modular [`std/ui/`](std/ui/README.md) package: `tokens.gen`, 8-theme Coolors `themes.gen`, `layout.gen`, and 13 semantic HTML widgets in `components.gen`) delivers **modern HTML + CSS parity** at bare-metal speed — **multi-mixin style composition (`style Card : Base, Glass, PaddedLg`)**, **CSS Grid (`display: grid`, `grid_cols`)**, **`flex_wrap`**, **automatic multi-line word wrapping (`wrap: true`)**, **per-side borders (`border_t/r/b/l`)**, **`overflow: scroll` clipping + `WM_MOUSEWHEEL`**, **`position: absolute` + `z_index` layering**, **separable frosted-glass `backdrop_blur`**, **`opacity`**, **`gradient_angle`**, custom **`shadow_*`**, and **27 zero-asset 2D SDF vector icons** — all compiled at build time into `static const GenStyle` C17 structs (`0 ns` CSS parsing, `0` heap allocs/frame). Programs that don't use UI emit **0 bytes** of UI runtime and link **0 GUI libraries**.

### Modern HTML + CSS Parity Showcase (`examples/ui_html_css_parity.gen --release -- --window`, 1440×900, 206 nodes laid out in 69.8 µs!)
<p align="center">
  <img src="assets/genesis_ui_v05_parity.png" alt="Genesis-UI v0.5 Modern HTML+CSS Parity Showcase (CSS Grid, Backdrop Blur, Scroll Clip, Controls)" width="96%" />
</p>

### Crystalline Diamond Light Theme (Built in Genesis)
<p align="center">
  <img src="assets/genesis_ui_crystalline.png" alt="Genesis-UI Crystalline Diamond Native Win32 Desktop App" width="96%" />
</p>

### Dark-Mode Obsidian Neumorphism (`examples/su_dashboard_ui.gen --release -- --window`)
<p align="center">
  <img src="assets/genesis_ui_neumorphic.png" alt="Genesis-UI Dark-Mode Obsidian Neumorphism Native Win32 Dashboard" width="96%" />
</p>

- **0 Electron, 0 WebView, 0 external GUI SDKs** — compiles straight to a tiny native executable linking only standard Win32 `user32.lib` + `gdi32.lib` with ClearType UTF-8 `"Segoe UI"` typography and pure-rational SDF anti-aliased dual-sided shadows.
- **Zero-Malloc Flexbox Layout Stress (`examples/ui_layout_bench.gen --release`, `gc=zero-gc`):**
  - **2,002 nested widgets/frame × 500 frames** (`1,001,000` widget layouts, `0` heap allocs/frame)
  - Full frame (tree build + 2-pass Clay-style Flexbox solve + draw buffer): **`48.26 µs/frame`** (**`20,721 FPS`** equivalent)
  - 2-pass Flexbox solver alone: **`35.48 µs/frame`**
  - 79-box Mission Control dashboard layout: **`7.60 µs/frame`**

---

## Head-to-Head CPU Benchmark: Genesis vs Rust vs C++17

Workload: **1,000,000 3D bodies × 100 steps** of exact trig-free Cayley $SO(3)$ rotation + 3D velocity/position integration (`100,000,000` total body updates, single thread, Windows x86\_64 AVX2, median of 3 trials, **bit-identical `f64` checksum** across every language).

| Implementation | Compiler / Flags | Median Time | Throughput | Binary Size | Source LOC | `f64` Checksum |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| **Genesis v0.4.1 (`soa` + SROA)** | `genesis build --release` (MSVC `/O2 /arch:AVX2`) | **138.40 ms** | **722.54 M/s** | **145.0 KB** | **70** | `253410928.708344` |
| **Rust (hand-written SoA)** | `rustc -C opt-level=3 -C target-cpu=native` | **142.23 ms** | **703.10 M/s** | **161.5 KB** | **136** | `253410928.708344` |
| **C++17 Idiomatic (`struct Vec3` + SoA)** | `cl /std:c++17 /O2 /arch:AVX2` | **373.84 ms** | **267.49 M/s** | **147.5 KB** | **117** | `253410928.708344` |
| **C++17 Hand-Scalarized SoA** | `cl /std:c++17 /O2 /arch:AVX2` | **133.02 ms** | **751.76 M/s** | **149.5 KB** | **102** | `253410928.708344` |
| **C++17 Hand-Scalarized (`/fp:fast`)** | `cl /std:c++17 /O2 /arch:AVX2 /fp:fast` | **127.29 ms** | **785.59 M/s** | **149.5 KB** | **102** | `253410928.708344` |

**Why Genesis beats idiomatic MSVC C++17 by 2.70× and edges out Rust with half the code:** Genesis's compiler automatically performs **Scalar Replacement of Aggregates (SROA)** on `vec3`/`rotor3` values inside `kernel` loops and hoists 64-byte-aligned `soa` columns into local `__restrict` pointers — giving MSVC's AVX2 vectorizer the exact scalar register form that otherwise requires manual scalarization in C++, while keeping strict IEEE-754 float semantics (matching Rust and standard `/O2` C++ bit-for-bit!).

Reproduce on your own Windows machine with one command:
```powershell
.\benchmarks\vs_cpp_rust\run_benchmarks.ps1
```

### Additional Verified Benchmarks (Same Machine, Single Thread)
- **Optional Generational Cycle-Safe GC (`examples/gc_stress_bench.gen --release`):**
  - **219.73 M allocs/sec** (`4.55 ns/alloc` bump-pointer nursery), **`0.10 µs`** minor pause, and **100% tenured 10,000-node cyclic graph reclamation (`320,000 B → 0 B`)** in **`155.8 µs`**.
  - Pure `arena`/`soa`/`kernel` programs compile in `gc=zero-gc` mode (**0 bytes** of GC runtime emitted, **0%** write-barrier tax!).
- **Quantized Q4\_0 4096×4096 MatVec + RMSNorm (`examples/geodesic_q4_matvec.gen --release`, `gc=zero-gc`):**
  - **`5.98 ms / matvec`**, **`1.75 GB/s`** effective weight bandwidth, **`5.61 GFLOP/s`** single-threaded CPU AVX2 — plus **5 coalesced GPU CUDA `__global__` kernels** emitted directly from the same `.gen` file via `genesis emit-cuda`.

---

## Core Language Highlights

- **Zero-GC `arena` Regions + Compile-Time Escape Checking:** Deterministic $O(1)$ bump-pointer arenas (`arena frame ... end`) with static escape analysis in `sema.rs` rejecting returning or storing arena handles outside their lifetime — zero borrow-checker ceremony, zero GC pauses.
- **Hybrid Optional Sub-Millisecond Generational GC (`GenGC`):** Exact shadow-stack root tracking for `ref` cyclic structs, immutable `str`, `Bytes`, and typed `list[T]` — strictly forbidden inside bare-metal `kernel`s and completely elided (`0 bytes`) when unused.
- **Unified CPU AVX2 + GPU CUDA `.cu` `kernel`s:** Write a `kernel` once over 64-byte-aligned `soa` tables; build native AVX2 C17 with `genesis build --release` or emit coalesced `__global__` CUDA kernels + host launchers with `genesis emit-cuda`.
- **First-Class 3D Geometry, Fast Rational Math & Constraint Solvers:** Built-in `vec3`, unit-clamped `ball3` (`ball3_project`), exact trig-free Cayley $SO(3)$ `rotor3` (`rotate`), deterministic `fast_sig`/`fast_tanh`/`fast_ln`/`fast_rsqrt`, fixed-point `settle iter in 0..N until <cond> do ... end` loops, and zero-heap `topk_select`.
- **Built-In Design-by-Contract:** `requires`, `ensures`, `invariant`, and `assert` checked with crisp `file:line` diagnostics in debug builds and elided in `--release`.
- **Systems Foundations:** `u8` byte type, hex literals, bitwise ops (`&`, `|`, `^`, `<<`, `>>`), binary & 64-bit streaming file I/O (`file_size`, `file_read_range`, `file_read_bytes`, `file_write_bytes` for multi-GB GGUF models), CLI args (`arg_count`/`arg_get`), and deduplicated multi-file `import "rel/path.gen"` modules.
- **Canonical 3-Address SSA IR (`genesis ir --opt`):** Clean, human- and tool-readable SSA IR with constant folding, algebraic simplification, local CSE, and dead code elimination.

---

## Quick Start

**Prerequisites:** Rust (`cargo`/`rustc`) plus a C17 compiler — Visual Studio 2022 Build Tools (`cl.exe`, auto-detected via `vswhere` + `vcvars64.bat` on Windows) or `clang`/`gcc` on Linux/macOS.

```powershell
# 1. Build the Genesis compiler & run the full 54-test verification suite
cargo build --release
cargo test

# 2. Run the 1,000,000-particle SoA throughput benchmark (native AVX2 binary)
.\target\release\genesis.exe run examples/particles_soa.gen --release

# 3. Launch the interactive Obsidian Neumorphic native Win32 desktop app!
.\target\release\genesis.exe run examples/su_dashboard_ui.gen --release -- --window

# 4. Or render a deterministic headless 1200x760 BMP screenshot
.\target\release\genesis.exe run examples/su_dashboard_ui.gen --release -- --screenshot out.bmp

# 5. Emit coalesced GPU CUDA (.cu) kernels from a unified Genesis source file
.\target\release\genesis.exe emit-cuda examples/nbody_kernel.gen

# 6. Inspect the optimized canonical 3-address SSA IR
.\target\release\genesis.exe ir examples/particles_soa.gen --opt
```

### CLI Reference

| Command | Description |
| :--- | :--- |
| `genesis check <file.gen>` | Static type-check, arena escape check, style validation, contract check |
| `genesis ir <file.gen> [--opt]` | Emit canonical 3-address SSA IR (optionally optimized) |
| `genesis emit-c <file.gen> [-o out.c] [--release]` | Emit standalone, warning-free C17 source |
| `genesis emit-cuda <file.gen> [-o out.cu]` | Emit coalesced GPU CUDA `.cu` kernels + launch wrappers |
| `genesis build <file.gen> [-o out.exe] [--release]` | Compile directly to a native executable |
| `genesis run <file.gen> [--release] [-- args...]` | Compile and execute immediately |

---

## Repository Layout

```text
genesis-lang/
├── src/
│   ├── lexer.rs          # Tokenizer (spans, numeric underscores, #RRGGBB colors, Lua/Ruby keywords)
│   ├── ast.rs            # AST definitions (soa, arena, kernel, ref, style, settle, contracts)
│   ├── parser.rs         # Recursive-descent + Pratt parser + import loader
│   ├── sema.rs           # Type checker, static arena escape analyzer, style resolver & validator
│   ├── ir.rs             # Canonical 3-address SSA IR + constant fold / CSE / DCE optimizer
│   ├── codegen_c.rs      # C17 + AVX2 SROA + GenArena + optional GenGC code generator
│   ├── codegen_cuda.rs   # Coalesced GPU CUDA (.cu) kernel + launcher code generator
│   ├── ui_runtime.rs     # Zero-malloc Flexbox/CSS Grid solver + SDF + Backdrop Blur + Win32 ClearType
│   └── main.rs           # CLI driver & automatic MSVC / clang / gcc native build orchestration
├── std/ui/               # Super-modular `genesis-ui` v0.5 (`tokens`, `themes`, `layout`, `components`, `README`)
├── examples/             # Particles SoA, N-Body CUDA, Cayley Rotor physics, GC stress, Q4_0 MatVec, UI apps
├── benchmarks/vs_cpp_rust/ # Reproducible Genesis vs Rust vs C++17 CPU benchmark harness
├── docs/                 # Versioned specifications: SPEC_v0.1.md .. SPEC_v0.5.md
├── assets/               # Brand banner & rendered native Win32 UI screenshots
└── tests/integration_tests.rs # 67 end-to-end compiler, safety, GC, CUDA, streaming I/O, and HTML+CSS UI tests
```

---

## Current Status (`v0.5.0`) & Roadmap

**What works today (honestly & verified by 67 automated tests):**
- Complete front-end, static type/escape/style checker, SSA IR optimizer, standalone C17 backend (auto-building with MSVC on Windows and `clang`/`gcc` on POSIX), coalesced CUDA `.cu` emission, optional generational GC, and native Win32 + headless BMP `genesis-ui` v0.5 (CSS Grid, multi-mixin styles, backdrop blur, scroll clipping, word-wrap, z-index, and `std/ui/`).
- **Current limitations:** Native interactive UI windows currently target Win32 (`user32`/`gdi32`) with CPU SDF + ClearType rendering (headless `.bmp` and core C17 programs are portable to POSIX). There is no package manager, generics beyond `list[T]`, closures, or direct LLVM/Cranelift codegen yet.

**Roadmap:**
1. **Native LLVM / Cranelift Backend** — direct object emission alongside the inspectable C17 & CUDA backends.
2. **Cross-Platform GPU UI Backends** — Direct2D/Vulkan/Metal accelerated `genesis-ui` backends for Windows, Linux, and macOS.
3. **Standard Library & Tooling** — `std` math/collections/JSON/sockets, Language Server Protocol (LSP) with inline contract/style diagnostics, and package manifest support.

---

## Documentation & License

- [`docs/SPEC_v0.1.md`](docs/SPEC_v0.1.md) — Core syntax, `soa`, `arena`, contracts, SSA IR, and C17/CUDA codegen
- [`docs/SPEC_v0.2.md`](docs/SPEC_v0.2.md) — `vec3`, `ball3`, Cayley `rotor3`, fast rational math, `settle`, `topk_select`, SROA
- [`docs/SPEC_v0.3.md`](docs/SPEC_v0.3.md) — Hybrid zero-GC arena + sub-ms generational GC, `u8`/bitwise, File I/O, imports
- [`docs/SPEC_v0.4.md`](docs/SPEC_v0.4.md) — `genesis-ui`: `style ... end`, Flexbox, Obsidian Neumorphism `elevation`, Win32 renderer
- [`docs/SPEC_v0.5.md`](docs/SPEC_v0.5.md) — `genesis-ui` v0.5: Modern HTML+CSS parity (CSS Grid, multi-mixin styles, backdrop blur, z-index, scroll clip, word-wrap) & modular `std/ui/`

Licensed under the [MIT License](LICENSE) — Copyright © 2026 **SU Research Company (Systemic Universe)**.
