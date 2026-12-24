# Genesis Language Specification — v0.5 (`genesis-ui` Modern HTML + CSS Parity & Modular `std/ui/`)

Genesis v0.5 expands **`genesis-ui`** into a full, super-modular native desktop UI framework with **modern HTML + CSS layout, box-model, layering, scroll-clipping, word-wrapping, and frosted-glass parity** — while keeping 100% compile-time validation, zero Electron/WebView dependencies, **0 heap allocations per frame**, and **0 bytes emitted on non-UI programs**.

---

## 1. Multi-Mixin Style Composition

Styles can inherit and compose from **1 or more parent styles** left-to-right using either `:` (CSS utility-mixin syntax) or `<` (single/multi inheritance):

```ruby
style BaseCard
  radius: 14
  elevation: soft
end

style GlassSurface
  bg: #FFFFFFBA
  bg2: #EDF4FFB2
  gradient_angle: 145
  backdrop_blur: 14
end

style PaddedLg
  pad: 18 20
end

style CardPrimary : BaseCard, GlassSurface, PaddedLg
  z_index: 100
end
```

- **Left-to-right property cascade:** Only explicitly declared properties from each mixin override earlier mixins (unset properties never clobber earlier mixins).
- **Diamond DAG safe, cycle checked:** Diamond mixin graphs (`D : B, C` where `B` and `C` both compose `A`) are valid; true cycles (`A : B`, `B : A`) fail at compile time.
- **Zero runtime cost:** Flattens completely in `sema.rs` into a single `static const GenStyle` C17 struct (`0 ns` runtime CSS parsing).

---

## 2. Full v0.5 CSS Property Reference (55 Compile-Time Validated Properties)

### 2.1 Layout, CSS Grid, Wrapping & Sizing
- `display: flex | grid | block` (default `flex`)
- `grid_cols: 1..64` (automatically sets `display: grid` with equal-width columns & equal-height row stretch)
- `flex_wrap: true | false` (multi-row wrapping for `layout: row` containers)
- `min_w`, `max_w`, `min_h`, `max_h` (`>= 0`)
- `overflow: visible | hidden | scroll` (exact pixel & GDI `IntersectClipRect` clipping + `WM_MOUSEWHEEL` scrolling + native scrollbar thumb)

### 2.2 Positioning & Stacking Contexts
- `position: relative | absolute`
- `top`, `right`, `bottom`, `left` (tracked via explicit presence bitmask so `0` pins cleanly to edges; setting both `left` + `right` stretches width)
- `z_index: <int>` (sorts draw layers stably and flushes ClearType text per z-layer so elevated frosted-glass modals cover & blur lower content cleanly)

### 2.3 Directional Box Model & Per-Side Borders
- Padding: `pad: <all>` | `pad: <v> <h>`, `pad_x`, `pad_y`, `pad_t`, `pad_r`, `pad_b`, `pad_l`
- Margin: `margin: <all>` | `margin: <v> <h>`, `margin_x`, `margin_y`, `margin_t`, `margin_r`, `margin_b`, `margin_l`
- Per-side borders: `border_t`, `border_r`, `border_b`, `border_l` (`<w> #RRGGBB[AA]` | `#RRGGBB[AA]` | `0`) alongside uniform `border`

### 2.4 Modern Visuals & Multi-Line Typography
- `opacity: 0.0..1.0` (propagates multiplicatively down subtrees)
- `gradient_angle: <deg>` (CSS degrees, default `135` = top-left → bottom-right diagonal)
- `backdrop_blur: <px>` (O(1) sliding-window separable 2-pass frosted-glass blur clipped to rounded SDF silhouette)
- Custom CSS drop shadow: `shadow_x`, `shadow_y`, `shadow_blur`, `shadow_color`
- Typography: `text_align: left | center | right`, `line_height` (`< 8` = multiplier, `>= 8` = px), `wrap: true | false` (real greedy multi-line word wrapping with Pass 2b height reflow!)

---

## 3. New v0.5 Interactive UI Builtins & 27 SDF Vector Icons

- Scroll containers: `ui_scroll_begin(id, style)`, `ui_scroll_end()`, `ui_set_scroll(id, y_px)`, `ui_get_scroll(id) -> f32`
- Interactive slider: `ui_slider(id, val, track_style, fill_argb, thumb_argb) -> f32`
- Pointer/hover queries: `ui_mouse_x() -> f32`, `ui_mouse_y() -> f32`, `ui_mouse_down() -> bool`, `ui_is_hovered(id) -> bool`
- 8 new zero-asset SDF vector icons (`search`, `bell`, `settings`, `close`, `sliders`, `grid`, `info`, `warning`) in addition to all 19 v0.4.2 icons (`27` total!).
- Smart `std/` import resolution: `import "std/ui/components.gen"` resolves automatically from nested subdirectories & examples.

---

## 4. Super-Modular `std/ui/` Standard UI Package

- [`std/ui/tokens.gen`](../std/ui/tokens.gen) — Core Diamond Light & Cosmic Sapphire design tokens
- [`std/ui/themes.gen`](../std/ui/themes.gen) — 8 curated Coolors Crystalline light & dark themes (`GenUiTheme`)
- [`std/ui/layout.gen`](../std/ui/layout.gen) — `ui_vstack`, `ui_hstack`, `ui_grid`, `ui_center`, `ui_divider`, `ui_scroll_box`, `ui_overlay_card`, plus CSS Grid & glass mixins
- [`std/ui/components.gen`](../std/ui/components.gen) — 13 semantic HTML-equivalent native widgets (`ui_card`, `ui_badge`, `ui_chip`, `ui_btn`, `ui_toggle_switch`, `ui_checkbox`, `ui_slider_row`, `ui_input_box`, `ui_tab_strip`, `ui_progress_bar`, `ui_code_panel`, `ui_alert`, `ui_avatar`)
- [`std/ui/README.md`](../std/ui/README.md) — HTML/CSS → `genesis-ui` parity mapping guide

---

## 5. Verified Live v0.5 Performance (Windows x86_64 AVX2)

- **1440×900 Kitchen-Sink HTML+CSS Parity Showcase (`examples/ui_html_css_parity.gen --release`):**
  - **206 nested UI nodes** (3-col CSS Grid, 2-col CSS Grid, flex-wrap chip bar, multi-line wrapped prose, clipped scrollable event feed, 13 `std/ui` controls, and `z_index: 100` `backdrop_blur: 14` frosted-glass overlay) laid out in **`70.0 µs/frame`** (**`14,285 FPS` layout**!).
- **2,002-Widget Flexbox Stress (`examples/ui_layout_bench.gen --release`, `gc=zero-gc`):**
  - Full frame (build + solve + draw buffer, 0 heap allocs/frame): **`132.4 µs/frame` (`7,553 FPS` equivalent)**; 2-pass Flexbox solver alone: **`106.5 µs/frame`**.
