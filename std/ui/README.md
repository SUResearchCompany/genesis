# `genesis-ui` — Modular Native Desktop UI Library (v0.4.2)

`genesis-ui` is Genesis's zero-Electron, zero-malloc immediate-mode native UI package. Every `style ... end` block is validated at compile time and lowered to a `static const GenStyle` C17 struct (`0 ns` runtime parsing). Non-UI programs emit **0 bytes** of UI runtime and link **0 GUI libraries**.

## Quick Import

```ruby
import "std/ui/tokens.gen"

fn main()
  ui_begin_frame(1280.0, 800.0)
  ui_panel(GenUiDiamondCanvas) do
    ui_panel(GenUiDiamondCard) do
      gen_ui_brand_header("Geodesic", "Local AI Workspace", false)
      ui_text("Zero-malloc native Flexbox + 2D SDF vector icons.", GenUiDiamondBody)
      let sent = ui_icon_button("send", "arrow_up", 14.0, GenUiSendCircle)
    end
  end
  ui_end_frame()
end
```

## v0.4.2 Capabilities

| Feature | Syntax / Builtin | Description |
| :--- | :--- | :--- |
| **Elevation Physics** | `elevation: flat \| soft \| raised \| lifted \| inset` | Luminance-adaptive wide-blur Crystalline Soft-Neumorphism + Dark Obsidian/Cosmic Sapphire rim lighting |
| **Diagonal Gradients** | `bg: #2563EB` + `bg2: #7C3AED` | Smooth top-left → bottom-right linear gradient fill across cards, progress bars, and buttons |
| **Alpha Hairlines** | `border: #0F172A14` / `border: 1 #FFFFFF14` | 8-digit `#RRGGBBAA` translucent borders & `1px` docked pane dividers composited over surface fills |
| **Variable Font Weights** | `weight: regular \| medium \| semibold \| bold` (`400`–`700`) | Windows 11 `Segoe UI Variable Display` / `Segoe UI Variable Text` + `Consolas` (`mono: true`) |
| **2D SDF Vector Icons** | `ui_icon(name, size_px, argb_color)` / `ui_icon_button(id, icon, size_px, style)` | 19 zero-asset subpixel anti-aliased vector icons: `geodesic`, `sparkle`, `arrow_up`, `check`, `check_circle`, `dot`, `spinner`, `plus`, `chevron_down`, `chevron_right`, `file`, `edit`, `terminal`, `diff`, `layers`, `paperclip`, `sun`, `moon`, `sidebar` |
| **Live Keyboard Input** | `ui_key_char() -> i32` | Native Win32 `WM_CHAR` ring buffer for interactive prompt composers & text inputs |
