# Genesis Language Specification — v0.4 / v0.4.1 (`genesis-ui` + Obsidian Neumorphism)

Genesis v0.4 introduces **`genesis-ui`** — first-class, compile-time-validated CSS-like **`style ... end` blocks** (with inheritance, `hover`/`active` state overrides, and **v0.4.1 Dark-Mode Obsidian Neumorphism `elevation` surface physics**), a **zero-malloc frame-arena immediate-mode Flexbox layout engine**, Lua/Ruby **`ui_panel(Style) do ... end`** nested component syntax, and a **native Win32 ClearType + SDF anti-aliased desktop renderer** (plus headless 24-bit `.bmp` screenshot export) with **0% overhead on non-UI programs**.

---

## 1. First-Class Compile-Time-Checked `style ... end` Declarations

```ruby
style Card
  layout: col
  gap: 10
  pad: 16
  bg: #12151E
  border: 1 #1E2430
  radius: 10
  color: #F4F6FA
  font_size: 15
end

style PrimaryBtn < Card
  layout: row
  align: center
  justify: center
  pad: 10 18
  bg: #3B5BFF
  border: 0
  radius: 8
  bold: true
  hover do
    bg: #4E6BFF
  end
  active do
    bg: #2B45CC
  end
end
```

### 1.1 Supported Compile-Time-Validated Properties

| Property | Accepted Values | Notes |
| :--- | :--- | :--- |
| `layout` | `row` \| `col` | Flex main axis (default: `col`) |
| `align` | `start` \| `center` \| `end` \| `stretch` | Flex cross-axis alignment |
| `justify` | `start` \| `center` \| `end` \| `space_between` | Flex main-axis distribution |
| `elevation` | `flat` \| `raised` \| `lifted` \| `inset` | **v0.4.1** Dual-sided SDF Obsidian Neumorphism surface depth (inheritable & overridable in `hover`/`active`!) |
| `gap` | `<number>` ($\ge 0$) | Spacing between children |
| `pad` | `<all>` or `<vertical> <horizontal>` | Inner padding (`pad_x`, `pad_y` also supported) |
| `width`, `height` | `<number>` ($\ge 0$) | Fixed dimension (`0` = intrinsic/auto) |
| `grow` | `<number>` ($\ge 0$) | Flexbox growth factor |
| `bg` | `#RRGGBB` \| `#RRGGBBAA` \| `transparent` | Background fill color (packed ARGB `uint32_t`) |
| `color` | `#RRGGBB` \| `#RRGGBBAA` | Text / progress-bar fill color |
| `border` | `<width> #RRGGBB` \| `0` | Border thickness + color |
| `radius` | `<number>` ($\ge 0$) | Anti-aliased corner radius |
| `font_size` | `<number>` ($> 0$) | Font size in pixels |
| `bold` | `true` \| `false` | Semibold weight toggle |

### 1.2 Static Guarantees & Zero Runtime Cost
- **Compile-time validation (`sema.rs`):** Unknown properties, wrong value types, invalid enums, negative sizes, invalid `#RRGGBB` hex literals, undefined parent styles, and cyclic inheritance (`A < B < A`) are all rejected at compile time.
- **Zero runtime parsing:** Every `style` resolves topologically at compile time and compiles to a single `static const GenStyle` struct in C17 (`0 ns` parsing, `0 B` allocated per frame).
- **First-class `Style` type:** Styles can be passed to reusable Genesis UI component functions (e.g. `fn metric_card(title: str, val: str, bar_style: Style)`).

---

## 2. Zero-Malloc Immediate-Mode Flexbox UI Engine

When a program uses `style` or `ui_*` (`ui=enabled`), Genesis emits the `GenUI` runtime (`src/ui_runtime.rs`). Non-UI programs emit **0 bytes of UI code** and link **0 GUI libraries**.

### 2.1 Core Immediate-Mode API

| API | Signature / Syntax | Description |
| :--- | :--- | :--- |
| Frame lifecycle | `ui_begin_frame(w, h)` / `ui_end_frame()` | $O(1)$ frame arena reset + 2-pass non-recursive Flexbox solve |
| Container block | `ui_panel(style) do ... end` (or `ui_begin(style)` / `ui_end()`) | Nested Flexbox container block |
| Widgets | `ui_text(text, style)`, `ui_button(id, label, style) -> bool`, `ui_progress(val, style)`, `ui_spacer(grow)` | Immediate-mode widgets with automatic `hover`/`active` states & click return |
| Inspection & Input | `ui_box_count() -> i32`, `ui_layout_us() -> f64`, `ui_box_x/y/w/h(idx) -> f32`, `ui_set_mouse(mx, my, down, clicked)` | Telemetry, layout assertions & deterministic input |
| Native Win32 Window | `ui_window_open(title, w, h) -> bool`, `ui_window_poll() -> bool`, `ui_window_present()`, `ui_window_width/height() -> f32` | Interactive native Win32 desktop window (`user32.lib` + `gdi32.lib`, zero external SDKs) |
| Headless Export | `ui_render_bmp(path) -> bool` | Renders SDF anti-aliased rounded rects + ClearType Segoe UI UTF-8 typography to a 24-bit `.bmp` |

### 2.2 Architecture
1. **Zero Per-Frame Heap Allocations:** Pre-allocates flat node, draw-command, text-arena, and hitbox arrays once; `ui_begin_frame` resets counters in $O(1)$.
2. **2-Pass Clay-Style Non-Recursive Flexbox Solver:**
   - Pass 1 (reverse linear sweep `N-1..0`): bottom-up intrinsic sizing.
   - Pass 2 (forward linear sweep `0..N-1`): top-down `row`/`col` flex distribution, `grow`, `justify`, `align`, draw-command emission, and O(1) hashed hitbox updates.
3. **Studio-Grade Obsidian Neumorphic Rendering (v0.4.1):**
   - Pure-rational C1 soft shadow falloff (`(1 - s)^2 / (1 + u^2)` — zero `expf()`, zero cutoff seams) + analytic rounded-rect corner normals for crisp directional bevels.
   - `raised`: Floating matte obsidian surface with soft cool top-left rim glow (`(-4, -4)`), deep bottom-right cast shadow (`(+6, +6)`), subtle dome shading, and hairline top-left specular bevel.
   - `lifted`: Deeper cast shadow (`(+9, +9)`) + brighter top-left rim light (and subtle backlit cobalt aura on `#3B5BFF` primary actions) for hovered cards & tactile pills.
   - `inset`: Sculpted recessed cavity carved into the obsidian surface with inner top-left dark overhang shadow, inner bottom-right soft rim highlight, and outer bottom-right lip catch (ideal for progress troughs, active nav pills, telemetry wells, and pressed buttons).
   - Overlaid with Windows GDI ClearType `DrawTextW` UTF-8 `"Segoe UI"` typography on a 32-bit DIB section.

---

## 3. Verified Live v0.4.1 Benchmarks (Windows x86_64 AVX2)

- **Layout Stress (`examples/ui_layout_bench.gen --release`, `gc=zero-gc`):**
  - **2,002 nested Flexbox widgets/frame × 500 frames** (`1,001,000` widget layouts, **0 heap allocs/frame**)
  - Full frame (tree build + solve + draw buffer): **`45.51 µs/frame`** (**`21,971 FPS` equivalent!**)
  - 2-pass Flexbox solver alone: **`34.99 µs/frame`**
- **Systemic Universe Obsidian Neumorphic Dashboard (`examples/su_dashboard_ui.gen --release`):**
  - **79 UI boxes** laid out in **`7.60 µs`** (`131,500 FPS` layout)
  - Rendered crisp `1200×760` Obsidian Neumorphic desktop preview: [`assets/genesis_ui_neumorphic.png`](../assets/genesis_ui_neumorphic.png) (24-bit ClearType + dual-sided SDF shadows).
