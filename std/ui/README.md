# `genesis-ui` — Modular Native Desktop UI Library (v0.4.2)

`genesis-ui` is Genesis's zero-Electron, zero-malloc immediate-mode native UI package. Every `style ... end` block is validated at compile time and lowered to a `static const GenStyle` C17 struct (`0 ns` runtime parsing). Non-UI programs emit **0 bytes** of UI runtime and link **0 GUI libraries**.

## Quick Import

```ruby
import "std/ui/themes.gen"

fn main()
  let th = gen_ui_theme(gen_ui_theme_id("aurora"))
  ui_begin_frame(1280.0, 800.0)
  ui_panel(th.canvas) do
    ui_panel(th.card) do
      ui_panel(GenUiRow) do
        ui_icon("geodesic", 18.0, th.accent_argb)
        ui_text("Geodesic", th.title)
        ui_text(th.name, th.muted)
      end
      ui_text("Zero-malloc native Flexbox + 2D SDF vector icons.", th.body)
      let sent = ui_icon_button("send", "arrow_up", 14.0, th.send_btn)
    end
  end
  ui_end_frame()
end
```

## Built-in Crystalline 8-Theme Pack (`std/ui/themes.gen`)

`std/ui/themes.gen` exports **8 curated light & dark crystalline palettes** (including 6 Coolors.co trending palettes) with chromatic-adaptive SDF soft-neumorphism and calm 90%-contrast typography:

| ID | Key | Theme | Mode | Signature Accents |
| :-: | :--- | :--- | :--- | :--- |
| `0` | `diamond` | **Diamond Light** | Light | `#F3F7FD`, `#2563EB`, `#7C3AED` |
| `1` | `cosmic` | **Cosmic Sapphire** | Dark | `#0D1528`, `#38BDF8`, `#2563EB` |
| `2` | `aurora` | **Aurora Prism** *(Coolors Bold Hues)* | Dark | `#100B24`, `#F72585`, `#4361EE`, `#4CC9F0` |
| `3` | `glacial` | **Glacial Sapphire** *(Coolors Ocean Breeze)* | Light | `#EAF7FC`, `#03045E`, `#0077B6`, `#00B4D8` |
| `4` | `twilight` | **Twilight Amethyst** *(Coolors Purple Dream)* | Dark | `#17112B`, `#5E548E`, `#9F86C0`, `#E0B1CB` |
| `5` | `opal` | **Iridescent Opal** *(Coolors Pastel Fantasy)* | Light | `#EFF7F6`, `#7BDFF2`, `#B2F7EF`, `#F2B5D4` |
| `6` | `ruby` | **Solar Ruby** *(Coolors Sunset Bliss)* | Dark | `#1B0E17`, `#D81159`, `#FFBC42`, `#73D2DE` |
| `7` | `emerald` | **Emerald Jade** *(Coolors Forest Green)* | Dark | `#121A17`, `#216869`, `#49A078`, `#9CC5A1` |

## v0.4.2 Capabilities

| Feature | Syntax / Builtin | Description |
| :--- | :--- | :--- |
| **Elevation Physics** | `elevation: flat \| soft \| raised \| lifted \| inset` | Luminance-adaptive wide-blur Crystalline Soft-Neumorphism + Dark Obsidian/Cosmic Sapphire rim lighting |
| **Diagonal Gradients** | `bg: #2563EB` + `bg2: #7C3AED` | Smooth top-left → bottom-right linear gradient fill across cards, progress bars, and buttons |
| **Alpha Hairlines** | `border: #0F172A14` / `border: 1 #FFFFFF14` | 8-digit `#RRGGBBAA` translucent borders & `1px` docked pane dividers composited over surface fills |
| **Variable Font Weights** | `weight: regular \| medium \| semibold \| bold` (`400`–`700`) | Windows 11 `Segoe UI Variable Display` / `Segoe UI Variable Text` + `Consolas` (`mono: true`) |
| **2D SDF Vector Icons** | `ui_icon(name, size_px, argb_color)` / `ui_icon_button(id, icon, size_px, style)` | 19 zero-asset subpixel anti-aliased vector icons: `geodesic`, `sparkle`, `arrow_up`, `check`, `check_circle`, `dot`, `spinner`, `plus`, `chevron_down`, `chevron_right`, `file`, `edit`, `terminal`, `diff`, `layers`, `paperclip`, `sun`, `moon`, `sidebar` |
| **Live Keyboard Input** | `ui_key_char() -> i32` | Native Win32 `WM_CHAR` ring buffer for interactive prompt composers & text inputs |
