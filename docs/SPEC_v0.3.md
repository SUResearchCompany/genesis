# Genesis Language Specification — v0.3

Genesis v0.3 introduces a **hybrid dual-memory architecture** — pairing Genesis's existing **100% zero-GC, zero-barrier `arena`/`soa`/`kernel` hot path** with an **opt-in sub-millisecond generational Garbage Collector (`GenGC`)** for dynamic application state, strings, byte buffers, typed lists, and cyclic object graphs — alongside the core systems primitives (`u8`, bitwise operators, binary file I/O, CLI arguments, and multi-file `import` modules) needed to build production CLI tools and quantized local AI runtimes such as **Geodesic**.

---

## 1. Hybrid Memory Model: Zero-GC Arena + Opt-In Sub-ms Generational GC

### 1.1 The Zero-Tax Law
- Programs that do not use GC-managed types (`ref`, `Bytes`, `list[T]`, dynamic `str`, or `gc_*`) emit **zero GC runtime code, zero root frames, and zero write barriers** (`genesis check` reports `gc=zero-gc`).
- Even inside hybrid programs (`gc=enabled`), **`kernel` functions are statically forbidden from allocating or touching GC-managed objects**, guaranteeing bare-metal CPU AVX2 auto-vectorization and unified GPU CUDA `.cu` lowering.

### 1.2 Generational GC Architecture (`GenGC`)
When a program uses GC-managed types, Genesis emits a self-contained C17 generational collector:
1. **Young Generation (4 MB 64-byte-aligned Bump-Pointer Nursery):**
   - Inline fast-path allocation: `1` pointer add, `1` bounds compare, `1` pointer store (~4.5 ns/alloc, **>219M allocs/sec** measured).
   - Evacuating Cheney minor GC copies only live survivors into tenured memory, updates forwarding pointers in place, and resets the entire 4 MB nursery in $O(1)$ (**sub-microsecond pauses** when young objects die quickly).
2. **Old / Tenured Generation (Exact Iterative Mark-Sweep):**
   - Exact compile-time `offsetof` pointer trace tables (`GenGcTypeDesc`) generated automatically for every `ref` type, plus exact tracing for `GenList` when holding GC elements.
   - Single-branch generational write barrier (`gen_gc_write_barrier`) tracks tenured-to-nursery references in a remembered set.
   - Iterative worklist mark-sweep reclaims **100% of unreachable tenured cyclic object graphs** without stack overflow (**~40–156 µs pauses** on 1k–10k live/cyclic nodes).
3. **Exact Shadow-Stack Roots (`GenGcFrame`):**
   - Functions with GC locals register exact root slots once at function entry and deterministically clear out-of-scope block slots upon exiting lexical scopes (`for`, `while`, `settle`, `if`, `arena`), preventing false retention and avoiding conservative stack-scanning UB.

### 1.3 GC-Managed Types & Built-ins

| Feature | Syntax / Signature | Notes |
| :--- | :--- | :--- |
| **GC Reference Structs** | `ref Node ... end` | Supports self/mutually-recursive fields, `nil`, `==`/`!=`, cycles, `Node(...)` |
| **Dynamic Strings (`str`)** | `str_concat(a, b)`, `str_slice(s, lo, hi)`, `str_len(s)`, `str_eq(a, b)`, `a == b` | Literals are static zero-alloc `GenStr` constants; ops allocate in nursery |
| **Dynamic Byte Buffers (`Bytes`)** | `Bytes.new(n)` / `bytes_new(n)` / `gc_buf(n)`, `b.len`, `b[i]`, `b[i] = v`, `b.push(u8)` | Plus `bytes_to_str(b) -> str`, `str_to_bytes(s) -> Bytes` |
| **Typed Dynamic Lists (`list[T]`)** | `list[T].new()` / `var xs: list[T] = List.new()`, `xs.len`, `xs[i]`, `xs[i] = v`, `xs.push(v)` | Exact GC element tracing when `T` is GC-managed (`Node`, `str`, `Bytes`, `list[...]`) |
| **GC Telemetry** | `gc_collect()`, `gc_live_bytes() -> i64`, `gc_total_allocs() -> i64`, `gc_collections() -> i64`, `gc_last_pause_us() -> f64` | Real-time heap & pause inspection |

---

## 2. Systems & Binary Format Primitives

### 2.1 `u8` Byte Type, Hex Literals & Bitwise Operators
- Primitive unsigned 8-bit integer `u8` (valid in `soa` tables as `uint8_t* __restrict` for CPU AVX2 & GPU CUDA, structs, `Bytes`, and explicit casts `x as u8` / `u8(x)`).
- Hexadecimal integer literals with optional underscores: `0x0F`, `0xFF_FF`.
- Bitwise operators (folded in `GenesisIR --opt` and lowered cleanly to C17 & CUDA):
  - `&` (bitwise AND), `|` (bitwise OR), `^` (bitwise XOR), `<<` (left shift), `>>` (right shift).

### 2.2 Binary File I/O & CLI Arguments
- `file_read_bytes(path: str) -> Bytes`
- `file_write_bytes(path: str, buf: Bytes) -> bool`
- `arg_count() -> i32`
- `arg_get(idx: i32) -> str`
- CLI pass-through: `genesis run app.gen --release -- arg1 arg2`

### 2.3 Multi-File Module Imports
```ruby
import "bitpack.gen"
import "sub/quant.gen"
```
- Resolved relative to the importing `.gen` file's directory.
- Recursively loaded and deduplicated by canonical path before semantic analysis (diamond & duplicate imports work cleanly with zero duplicate-definition errors).

---

## 3. Verified Live v0.3 Benchmarks (Windows x86_64 AVX2, Single Thread)

### 3.1 Generational GC Stress & Cycle Collection (`examples/gc_stress_bench.gen --release`)
- **1,000,000 short-lived `Node` allocations:** `4.55 ms` (**219.73 M allocs/sec**, ~4.55 ns/alloc)
- **Minor GC pause (7 collections):** `0.10 µs`
- **250,000 young cyclic rings (500,000 nodes):** `1,862,656 B -> 0 B`
- **10,000-node tenured cyclic ring:** `320,000 B -> 0 B` (**100% cycles reclaimed**), major sweep pause **`155.8 µs`** (`0.156 ms`)
- **Retained 1,000-node `list[Node]` + dynamic strings across `gc_collect()`:** `32,208 B` live, pause **`40.3 µs`**

### 3.2 Geodesic Q4_0 4096×4096 MatVec + RMSNorm (`examples/geodesic_q4_matvec.gen --release`)
- **Mode:** Verified `gc=zero-gc` (0 bytes of GC runtime emitted)
- **Matrix:** `4096 × 4096` block-32 Q4_0 (`524,288` blocks, `10.0 MiB` — 6.4× smaller than FP32)
- **CPU Native (`--release`):** **`5.98 ms / matvec`**, **`1.75 GB/s`** effective bandwidth, **`5.61 GFLOP/s`** (single thread)
- **GPU CUDA (`genesis emit-cuda`):** Emits coalesced `__global__ void q4_matvec_kernel` & `__global__ void rmsnorm_scale_kernel` with `uint8_t* __restrict__` and host `launch_*` wrappers.
