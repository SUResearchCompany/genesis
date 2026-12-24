# `genesis-ui` v0.5 — Modern HTML + CSS Parity Native Desktop UI Package (`std/ui/`)

`genesis-ui` is Genesis's zero-Electron, zero-malloc, compile-time-validated native desktop UI system. Every `style ... end` block (including multi-mixin CSS composition) resolves at compile time to a `static const GenStyle` C17 struct (`0 ns` runtime parsing, `0` heap allocations per frame). Non-UI programs emit **0 bytes** of UI runtime and link **0 GUI libraries**.

---

## Modular Package Structure (`std/ui/`)

| Module | Import | Contents |
| :--- | :--- | :--- |
| **`tokens.gen`** | `import "std/ui/tokens.gen"` | Core Diamond Light / Cosmic Sapphire tokens, spacing/typography primitives, hairlines, primary buttons |
| **`themes.gen`** | `import "std/ui/themes.gen"` | 8 curated Coolors Crystalline light & dark themes (`GenUiTheme` runtime resolver with zero-cost `Style` refs) |
| **`layout.gen`** | `import "std/ui/layout.gen"` | Flexbox stacks (`UiVStack`, `UiHStack`, `UiHStackWrap`), CSS Grid (`UiGrid2`/`3`/`4`, `ui_grid`), `ui_center`, `ui_divider`, `ui_scroll_box`, frosted-glass `ui_overlay_card` |
| **`components.gen`** | `import "std/ui/components.gen"` | 13 semantic HTML-equivalent native widgets: `ui_card`, `ui_badge`, `ui_chip`, `ui_btn`, `ui_toggle_switch`, `ui_checkbox`, `ui_slider_row`, `ui_input_box`, `ui_tab_strip`, `ui_progress_bar`, `ui_code_panel`, `ui_alert`, `ui_avatar` |

---

## HTML + CSS → `genesis-ui` v0.5 Parity Map

| Modern HTML / CSS Concept | `genesis-ui` v0.5 Equivalent | Notes |
| :--- | :--- | :--- |
| Stacking CSS classes (`class="card glass pad-lg"`) | `style CardPrimary : BaseCard, GlassSurface, PaddedLg` | Compile-time multi-mixin composition (left-to-right cascade, cycle-checked); `<` single/multi inheritance also supported |
| `display: flex; flex-direction: row \| column` | `display: flex` + `layout: row \| col` | Default display mode; supports `align`, `justify`, `gap`, `grow` |
| `flex-wrap: wrap` | `flex_wrap: true` | Automatic multi-row wrapping for chip/tag bars |
| `display: grid; grid-template-columns: repeat(N, 1fr)` | `display: grid` + `grid_cols: N` | Equal-width CSS Grid columns with equal-height row stretching & automatic wrapped height reflow |
| `display: block` | `display: block` | Full-width stacked HTML `<div>` flow |
| `min-width / max-width / min-height / max-height` | `min_w`, `max_w`, `min_h`, `max_h` | Enforced across intrinsic, flex, grid, and absolute sizing |
| `padding` / `margin` (shorthand & directional) | `pad`, `pad_x`, `pad_y`, `pad_t/r/b/l`, `margin`, `margin_x/y/t/r/b/l` | Full CSS box model |
| Per-side borders (`border-bottom`, `border-left`) | `border_t`, `border_r`, `border_b`, `border_l` | E.g., `border_b: 2.5 #2563EB` tab underlines & `border_l: 3.5 #10B981` callout alerts (zero wrapper divs!) |
| `overflow: hidden \| scroll` | `overflow: visible \| hidden \| scroll` | Exact clip-rect masking for shapes, icons, and ClearType text + `WM_MOUSEWHEEL` smooth scrolling & native scrollbar thumb (`ui_scroll_begin`/`ui_set_scroll`) |
| `position: absolute; top/right/bottom/left; z-index` | `position: relative \| absolute`, `top`, `right`, `bottom`, `left`, `z_index` | Sorted z-layer rendering pass so floating modals/toasts cleanly overlay & blur lower text |
| `backdrop-filter: blur(14px)` | `backdrop_blur: 14` | Fast O(1) separable 2-pass frosted-glass blur clipped to rounded-rect SDF silhouette |
| `opacity`, `linear-gradient(deg, c1, c2)`, `box-shadow` | `opacity`, `bg` + `bg2` + `gradient_angle`, `shadow_x/y/blur/color` | Full CSS visual controls alongside luminance-adaptive `elevation: flat \| soft \| raised \| lifted \| inset` |
| Automatic paragraph word-wrapping | `wrap: true`, `line_height: 1.5`, `text_align: left \| center \| right` | Real greedy word wrapping with Pass 2b height reflow so auto-height cards expand smoothly |
| Semantic HTML widgets | `ui_card`, `ui_badge`, `ui_chip`, `ui_btn`, `ui_toggle_switch`, `ui_checkbox`, `ui_slider`, `ui_input_box`, `ui_tab_strip`, `ui_progress_bar`, `ui_code_panel`, `ui_alert`, `ui_avatar` | Built in pure Genesis (`std/ui/components.gen`) |
| Zero-asset SVG icons | `ui_icon(name, px, argb)` / `ui_icon_button(...)` | 27 subpixel anti-aliased 2D SDF vector icons (`geodesic`, `sparkle`, `search`, `bell`, `settings`, `close`, `sliders`, `grid`, `info`, `warning`, `check`, `check_circle`, `terminal`, `layers`, `sun`, `moon`, etc.) |

---

## Quick Example

```ruby
import "std/ui/components.gen"

style GlassToast : UiVStack, UiGlassSurfaceLight
  position: absolute
  right: 24
  bottom: 24
  width: 340
  pad: 16 18
  z_index: 100
end

fn main()
  let th = gen_ui_theme(gen_ui_theme_id("diamond"))
  ui_begin_frame(1280.0, 800.0)
  ui_panel(th.canvas) do
    ui_panel(UiGrid3) do
      ui_card(th, "CSS Grid", "3 Columns", "Automatic multi-line wrapped prose inside equal-height cards.")
      ui_card(th, "Zero Malloc", "20k+ FPS", "Every frame resets a pre-allocated flat arena in O(1).")
      ui_card(th, "Frosted Glass", "z_index: 100", "Real separable backdrop blur behind translucent overlays.")
    end
    ui_panel(GlassToast) do
      ui_text("Compiled in 0.08s — Zero Electron.", th.title)
    end
  end
  ui_end_frame()
end
```
