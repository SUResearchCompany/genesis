/// Genesis v0.5 Zero-Malloc Frame-Arena Modern HTML+CSS Parity Native UI Engine (`genesis-ui`)
/// - Flexbox + CSS Grid (`display: grid`, `grid_cols`) + `flex_wrap` + `display: block`
/// - Full CSS Box Model (`pad_t/r/b/l`, `margin_t/r/b/l`, `min/max_w/h`, per-side borders)
/// - Positioning & Stacking Contexts (`position: relative | absolute`, `top/right/bottom/left`, `z_index`)
/// - Clipping & Smooth Vertical Scrolling (`overflow: visible | hidden | scroll` + Win32 `WM_MOUSEWHEEL`)
/// - Real Multi-Line Word Wrapping (`wrap: true`, `line_height`, `text_align: left | center | right`)
/// - Modern Visuals (`opacity`, `gradient_angle`, separable `backdrop_blur`, custom CSS `shadow_*`,
///   plush adaptive soft-neumorphism, 27 zero-asset 2D SDF vector icons, interactive `ui_slider`)
/// - Native Win32 ClearType (`Segoe UI Variable` + `Consolas`) + Headless 24-bit BMP Exporter
///
/// Emitted ONLY when a Genesis program uses `style` or `ui_*` (0% overhead on non-UI programs!).
pub const GEN_UI_RUNTIME_C: &str = r#"
/* ============================================================
 * Genesis v0.5 Immediate-Mode HTML+CSS Parity Native UI Engine
 *   - 0 heap allocations per frame (pre-allocated frame arena)
 *   - Clay-style Flexbox + CSS Grid + flex_wrap + word-wrap reflow
 *   - z_index layered rendering + separable frosted-glass backdrop_blur
 *   - Scroll containers with clip rects, scrollbar thumb & WM_MOUSEWHEEL
 *   - Sub-pixel SDF rounded rects, per-side borders, neumorphism & 27 SDF icons
 *   - Native Win32 ClearType Segoe UI Variable / Consolas + 24-bit BMP export
 * ============================================================ */
#if defined(_MSC_VER)
#pragma comment(lib, "user32.lib")
#pragma comment(lib, "gdi32.lib")
#endif

#define GEN_UI_COL           0u
#define GEN_UI_ROW           1u
#define GEN_UI_ALIGN_START   0u
#define GEN_UI_ALIGN_CENTER  1u
#define GEN_UI_ALIGN_END     2u
#define GEN_UI_ALIGN_STRETCH 3u
#define GEN_UI_JUST_START    0u
#define GEN_UI_JUST_CENTER   1u
#define GEN_UI_JUST_END      2u
#define GEN_UI_JUST_BETWEEN  3u

#define GEN_UI_ELEV_FLAT     0u
#define GEN_UI_ELEV_RAISED   1u
#define GEN_UI_ELEV_LIFTED   2u
#define GEN_UI_ELEV_INSET    3u
#define GEN_UI_ELEV_SOFT     4u

#define GEN_UI_DISP_FLEX     0u
#define GEN_UI_DISP_GRID     1u
#define GEN_UI_DISP_BLOCK    2u

#define GEN_UI_OVF_VISIBLE   0u
#define GEN_UI_OVF_HIDDEN    1u
#define GEN_UI_OVF_SCROLL    2u

#define GEN_UI_POS_REL       0u
#define GEN_UI_POS_ABS       1u

#define GEN_UI_TALIGN_LEFT   0u
#define GEN_UI_TALIGN_CENTER 1u
#define GEN_UI_TALIGN_RIGHT  2u

#define GEN_UI_NODE_PANEL    0u
#define GEN_UI_NODE_TEXT     1u
#define GEN_UI_NODE_BUTTON   2u
#define GEN_UI_NODE_PROGRESS 3u
#define GEN_UI_NODE_SPACER   4u
#define GEN_UI_NODE_ICON     5u
#define GEN_UI_NODE_ICON_BTN 6u
#define GEN_UI_NODE_SLIDER   7u

#define GEN_DRAW_RECT        0u
#define GEN_DRAW_PROGRESS    1u
#define GEN_DRAW_TEXT        2u
#define GEN_DRAW_ICON        3u
#define GEN_DRAW_SLIDER      4u

#define GEN_ICON_NONE          0u
#define GEN_ICON_SPARKLE       1u
#define GEN_ICON_ARROW_UP      2u
#define GEN_ICON_CHECK         3u
#define GEN_ICON_CHECK_CIRCLE  4u
#define GEN_ICON_DOT           5u
#define GEN_ICON_SPINNER       6u
#define GEN_ICON_PLUS          7u
#define GEN_ICON_CHEVRON_DOWN  8u
#define GEN_ICON_CHEVRON_RIGHT 9u
#define GEN_ICON_FILE          10u
#define GEN_ICON_EDIT          11u
#define GEN_ICON_TERMINAL      12u
#define GEN_ICON_DIFF          13u
#define GEN_ICON_LAYERS        14u
#define GEN_ICON_PAPERCLIP     15u
#define GEN_ICON_SUN           16u
#define GEN_ICON_MOON          17u
#define GEN_ICON_SIDEBAR       18u
#define GEN_ICON_GEODESIC      19u
#define GEN_ICON_SEARCH        20u
#define GEN_ICON_BELL          21u
#define GEN_ICON_SETTINGS      22u
#define GEN_ICON_CLOSE         23u
#define GEN_ICON_SLIDERS       24u
#define GEN_ICON_GRID          25u
#define GEN_ICON_INFO          26u
#define GEN_ICON_WARNING       27u

#define GEN_UI_MAX_NODES     16384
#define GEN_UI_MAX_DRAWS     32768
#define GEN_UI_MAX_STACK     256
#define GEN_UI_TEXT_CAP      262144
#define GEN_UI_HIT_CAP       4096
#define GEN_UI_SCROLL_CAP    512

typedef struct GenStyleProps {
    uint8_t layout;
    uint8_t align;
    uint8_t justify;
    uint8_t bold;
    uint8_t mono;
    uint8_t elevation;
    uint8_t display;
    uint8_t flex_wrap;
    uint8_t overflow;
    uint8_t position;
    uint8_t pos_mask;
    uint8_t text_align;
    uint8_t wrap;
    uint8_t border_mask;
    uint16_t font_weight;
    uint16_t grid_cols;
    int16_t z_index;
    float gap;
    float pad_t;
    float pad_r;
    float pad_b;
    float pad_l;
    float margin_t;
    float margin_r;
    float margin_b;
    float margin_l;
    float width;
    float height;
    float min_w;
    float max_w;
    float min_h;
    float max_h;
    float grow;
    float top;
    float right;
    float bottom;
    float left;
    uint32_t bg;
    uint32_t bg2;
    uint32_t color;
    float border_t;
    float border_r;
    float border_b;
    float border_l;
    uint32_t border_color;
    float radius;
    float font_size;
    float line_height;
    float opacity;
    float gradient_angle;
    float backdrop_blur;
    float shadow_x;
    float shadow_y;
    float shadow_blur;
    uint32_t shadow_color;
} GenStyleProps;

typedef struct GenStyle {
    GenStyleProps base;
    GenStyleProps hover;
    GenStyleProps active;
    uint8_t has_hover;
    uint8_t has_active;
} GenStyle;

typedef struct GenUiNode {
    uint8_t kind;
    uint8_t state; /* 0=base, 1=hover, 2=active */
    uint8_t icon_id;
    int16_t eff_z;
    const GenStyle* style;
    int32_t parent;
    int32_t first_child;
    int32_t last_child;
    int32_t next_sibling;
    int32_t child_count;
    float x, y, w, h;
    float content_h;
    float clip_x0, clip_y0, clip_x1, clip_y1;
    float eff_opacity;
    float param_f;   /* progress/slider value, spacer grow, or icon size */
    uint32_t id_hash;
    uint32_t icon_color;
    uint32_t thumb_color;
    int32_t text_off;
    int32_t text_len;
} GenUiNode;

typedef struct GenUiDrawCmd {
    uint8_t kind;
    uint8_t bold;
    uint8_t mono;
    uint8_t centered;
    uint8_t elevation;
    uint8_t icon_id;
    uint8_t text_align;
    uint8_t wrap;
    uint8_t border_mask;
    uint16_t font_weight;
    int16_t z_index;
    int32_t order_idx;
    float x, y, w, h;
    float clip_x0, clip_y0, clip_x1, clip_y1;
    float radius;
    float border_t, border_r, border_b, border_l;
    float font_size;
    float line_height;
    float progress_val;
    float opacity;
    float gradient_angle;
    float backdrop_blur;
    float shadow_x, shadow_y, shadow_blur;
    uint32_t bg;
    uint32_t bg2;
    uint32_t color;
    uint32_t border_color;
    uint32_t shadow_color;
    uint32_t thumb_color;
    int32_t text_off;
    int32_t text_len;
} GenUiDrawCmd;

typedef struct GenUiHitEntry {
    uint32_t hash;
    uint32_t frame_gen;
    float x, y, w, h;
} GenUiHitEntry;

typedef struct GenUiScrollEntry {
    uint32_t hash;
    uint32_t frame_gen;
    float scroll_y;
    float content_h;
    float view_h;
    float x, y, w, h;
} GenUiScrollEntry;

typedef struct GenUiContext {
    bool initialized;
    GenUiNode* nodes;
    GenUiDrawCmd* draws;
    int32_t* draw_order;
    char* text_buf;
    GenUiHitEntry* hits;
    GenUiScrollEntry* scrolls;
    int32_t stack[GEN_UI_MAX_STACK];
    int32_t stack_top;
    int32_t node_count;
    int32_t draw_count;
    int32_t text_len;
    uint32_t frame_gen;
    bool has_z_layers;
    float frame_w;
    float frame_h;
    float mouse_x;
    float mouse_y;
    bool mouse_down;
    bool mouse_clicked;
    float wheel_delta;
    uint32_t active_slider_hash;
    int32_t key_queue[64];
    int32_t key_head;
    int32_t key_tail;
    double last_layout_us;
    /* Offscreen DIB / framebuffer + reusable blur scratch + zero-copy SoA canvas blit */
    int32_t fb_w;
    int32_t fb_h;
    uint32_t* fb_pixels;
    const uint32_t* blit_src;
    int32_t blit_w;
    int32_t blit_h;
    uint32_t* blur_tmp_a;
    uint32_t* blur_tmp_b;
    size_t blur_cap;
#ifdef _WIN32
    HWND hwnd;
    HDC mem_dc;
    HBITMAP dib_bmp;
    bool win_open;
    bool win_should_close;
#endif
} GenUiContext;

static GenUiContext _gen_ui;

static const GenStyle _gen_ui_root_style = {
    { GEN_UI_COL, GEN_UI_ALIGN_STRETCH, GEN_UI_JUST_START, 0u, 0u, GEN_UI_ELEV_FLAT, GEN_UI_DISP_FLEX, 0u, GEN_UI_OVF_VISIBLE, GEN_UI_POS_REL, 0u, GEN_UI_TALIGN_LEFT, 0u, 0u, 400u, 0u, 0,
      0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f,
      0x00000000u, 0x00000000u, 0xFFF4F6FAu, 0.0f, 0.0f, 0.0f, 0.0f, 0u, 0.0f, 14.0f, 0.0f, 1.0f, 135.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0u },
    { GEN_UI_COL, GEN_UI_ALIGN_STRETCH, GEN_UI_JUST_START, 0u, 0u, GEN_UI_ELEV_FLAT, GEN_UI_DISP_FLEX, 0u, GEN_UI_OVF_VISIBLE, GEN_UI_POS_REL, 0u, GEN_UI_TALIGN_LEFT, 0u, 0u, 400u, 0u, 0,
      0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f,
      0x00000000u, 0x00000000u, 0xFFF4F6FAu, 0.0f, 0.0f, 0.0f, 0.0f, 0u, 0.0f, 14.0f, 0.0f, 1.0f, 135.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0u },
    { GEN_UI_COL, GEN_UI_ALIGN_STRETCH, GEN_UI_JUST_START, 0u, 0u, GEN_UI_ELEV_FLAT, GEN_UI_DISP_FLEX, 0u, GEN_UI_OVF_VISIBLE, GEN_UI_POS_REL, 0u, GEN_UI_TALIGN_LEFT, 0u, 0u, 400u, 0u, 0,
      0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f,
      0x00000000u, 0x00000000u, 0xFFF4F6FAu, 0.0f, 0.0f, 0.0f, 0.0f, 0u, 0.0f, 14.0f, 0.0f, 1.0f, 135.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0u },
    0u, 0u
};

static uint8_t gen_ui_icon_from_name(const char* name) {
    if (!name) return GEN_ICON_NONE;
    if (strcmp(name, "sparkle") == 0) return GEN_ICON_SPARKLE;
    if (strcmp(name, "arrow_up") == 0) return GEN_ICON_ARROW_UP;
    if (strcmp(name, "check") == 0) return GEN_ICON_CHECK;
    if (strcmp(name, "check_circle") == 0) return GEN_ICON_CHECK_CIRCLE;
    if (strcmp(name, "dot") == 0) return GEN_ICON_DOT;
    if (strcmp(name, "spinner") == 0) return GEN_ICON_SPINNER;
    if (strcmp(name, "plus") == 0) return GEN_ICON_PLUS;
    if (strcmp(name, "chevron_down") == 0) return GEN_ICON_CHEVRON_DOWN;
    if (strcmp(name, "chevron_right") == 0) return GEN_ICON_CHEVRON_RIGHT;
    if (strcmp(name, "file") == 0) return GEN_ICON_FILE;
    if (strcmp(name, "edit") == 0) return GEN_ICON_EDIT;
    if (strcmp(name, "terminal") == 0) return GEN_ICON_TERMINAL;
    if (strcmp(name, "diff") == 0) return GEN_ICON_DIFF;
    if (strcmp(name, "layers") == 0) return GEN_ICON_LAYERS;
    if (strcmp(name, "paperclip") == 0) return GEN_ICON_PAPERCLIP;
    if (strcmp(name, "sun") == 0) return GEN_ICON_SUN;
    if (strcmp(name, "moon") == 0) return GEN_ICON_MOON;
    if (strcmp(name, "sidebar") == 0) return GEN_ICON_SIDEBAR;
    if (strcmp(name, "geodesic") == 0) return GEN_ICON_GEODESIC;
    if (strcmp(name, "search") == 0) return GEN_ICON_SEARCH;
    if (strcmp(name, "bell") == 0) return GEN_ICON_BELL;
    if (strcmp(name, "settings") == 0) return GEN_ICON_SETTINGS;
    if (strcmp(name, "close") == 0) return GEN_ICON_CLOSE;
    if (strcmp(name, "sliders") == 0) return GEN_ICON_SLIDERS;
    if (strcmp(name, "grid") == 0) return GEN_ICON_GRID;
    if (strcmp(name, "info") == 0) return GEN_ICON_INFO;
    if (strcmp(name, "warning") == 0) return GEN_ICON_WARNING;
    return GEN_ICON_DOT;
}

static void gen_ui_ensure_init(void) {
    if (_gen_ui.initialized) return;
    memset(&_gen_ui, 0, sizeof(_gen_ui));
    _gen_ui.nodes = (GenUiNode*)malloc(sizeof(GenUiNode) * GEN_UI_MAX_NODES);
    _gen_ui.draws = (GenUiDrawCmd*)malloc(sizeof(GenUiDrawCmd) * GEN_UI_MAX_DRAWS);
    _gen_ui.draw_order = (int32_t*)malloc(sizeof(int32_t) * GEN_UI_MAX_DRAWS);
    _gen_ui.text_buf = (char*)malloc(GEN_UI_TEXT_CAP);
    _gen_ui.hits = (GenUiHitEntry*)calloc(GEN_UI_HIT_CAP, sizeof(GenUiHitEntry));
    _gen_ui.scrolls = (GenUiScrollEntry*)calloc(GEN_UI_SCROLL_CAP, sizeof(GenUiScrollEntry));
    if (!_gen_ui.nodes || !_gen_ui.draws || !_gen_ui.draw_order || !_gen_ui.text_buf || !_gen_ui.hits || !_gen_ui.scrolls) {
        fprintf(stderr, "[Genesis UI error] Failed to allocate UI frame arena\n");
        exit(1);
    }
    _gen_ui.initialized = true;
}

GEN_INLINE uint32_t gen_ui_hash_str(const char* s) {
    uint32_t h = 2166136261u;
    if (!s) return h;
    while (*s) {
        h ^= (uint8_t)(*s++);
        h *= 16777619u;
    }
    return h == 0u ? 1u : h;
}

GEN_INLINE float gen_ui_clamp_dim(float v, float mn, float mx) {
    if (mn > 0.0f && v < mn) v = mn;
    if (mx > 0.0f && v > mx) v = mx;
    return v;
}

GEN_INLINE float gen_ui_line_h(const GenStyleProps* p) {
    if (p->line_height <= 0.0f) return p->font_size * 1.40f;
    return p->line_height >= 8.0f ? p->line_height : (p->font_size * p->line_height);
}

GEN_INLINE const GenStyleProps* gen_ui_node_props(const GenUiNode* n) {
    if (n->state == 2u && n->style->has_active) return &n->style->active;
    if (n->state >= 1u && n->style->has_hover) return &n->style->hover;
    return &n->style->base;
}

static int32_t gen_ui_copy_text(const char* s, int32_t* out_len) {
    if (!s) { *out_len = 0; return 0; }
    int32_t len = (int32_t)strlen(s);
    if (_gen_ui.text_len + len + 1 >= GEN_UI_TEXT_CAP) {
        *out_len = 0;
        return 0;
    }
    int32_t off = _gen_ui.text_len;
    memcpy(_gen_ui.text_buf + off, s, (size_t)len);
    _gen_ui.text_buf[off + len] = '\0';
    _gen_ui.text_len += len + 1;
    *out_len = len;
    return off;
}

static float gen_ui_measure_run_w(const char* s, int32_t len, float font_size, uint16_t weight, uint8_t mono) {
    if (!s || len <= 0) return 0.0f;
    if (mono) {
        int32_t glyphs = 0;
        for (int32_t i = 0; i < len; ++i) {
            uint8_t b = (uint8_t)s[i];
            if ((b & 0xC0u) != 0x80u) glyphs += 1;
        }
        return (float)glyphs * (font_size * 0.62f);
    }
    float w = 0.0f;
    float mult = (weight >= 600u) ? 0.68f : ((weight >= 500u) ? 0.65f : 0.63f);
    float scale = font_size * mult;
    for (int32_t i = 0; i < len; ++i) {
        uint8_t b = (uint8_t)s[i];
        if ((b & 0xC0u) == 0x80u) continue;
        if (b >= 0xC0u) {
            w += scale * 1.12f;
            continue;
        }
        char c = (char)b;
        if (c == ' ' || c == '.' || c == ',' || c == ':' || c == ';' || c == '!' || c == 'i' || c == 'l' || c == 'I' || c == '|' || c == 't' || c == 'f' || c == 'r' || c == '/' || c == '`') {
            w += scale * 0.60f;
        } else if (c == 'm' || c == 'w' || c == 'M' || c == 'W' || c == '%') {
            w += scale * 1.40f;
        } else if (c >= 'A' && c <= 'Z') {
            w += scale * 1.18f;
        } else {
            w += scale;
        }
    }
    return w;
}

static float gen_ui_measure_text_w(const char* s, int32_t len, float font_size, uint16_t weight, uint8_t mono) {
    if (!s || len <= 0) return 0.0f;
    return gen_ui_measure_run_w(s, len, font_size, weight, mono) + (mono ? 2.0f : 7.0f);
}

/* Greedy word-wrap line counter (matches DrawTextW line-by-line renderer 1-to-1!) */
static int32_t gen_ui_wrap_lines(
    const char* s, int32_t len, float max_w, float font_size, uint16_t weight, uint8_t mono,
    int32_t* out_starts, int32_t* out_lens, int32_t max_lines
) {
    if (!s || len <= 0) return 0;
    max_w -= 6.0f;
    if (max_w <= 8.0f) max_w = 8.0f;
    float space_w = gen_ui_measure_run_w(" ", 1, font_size, weight, mono);
    int32_t lines = 0;
    int32_t i = 0;
    while (i < len && lines < max_lines) {
        if (s[i] == '\n') {
            if (out_starts) { out_starts[lines] = i; out_lens[lines] = 0; }
            lines++;
            i++;
            continue;
        }
        while (i < len && s[i] == ' ') i++;
        if (i >= len) break;
        int32_t line_start = i;
        int32_t line_end = i;
        float line_w = 0.0f;
        while (i < len && s[i] != '\n') {
            int32_t ws = i;
            while (i < len && s[i] == ' ') i++;
            int32_t sp_count = i - ws;
            if (i >= len || s[i] == '\n') break;
            int32_t w_start = i;
            while (i < len && s[i] != ' ' && s[i] != '\n') i++;
            int32_t w_len = i - w_start;
            float ww = gen_ui_measure_run_w(s + w_start, w_len, font_size, weight, mono);
            float add_w = (line_end > line_start ? (space_w * (float)sp_count) : 0.0f) + ww;
            if (line_end > line_start && (line_w + add_w) > max_w) {
                i = w_start; /* push word to next line */
                break;
            }
            line_w += add_w;
            line_end = i;
        }
        if (line_end == line_start) {
            /* Single word longer than max_w -> take whole word so we never stall */
            while (i < len && s[i] != ' ' && s[i] != '\n') i++;
            line_end = i;
        }
        if (out_starts) { out_starts[lines] = line_start; out_lens[lines] = line_end - line_start; }
        lines++;
        if (i < len && s[i] == '\n') i++;
    }
    return lines > 0 ? lines : 1;
}

static GenUiScrollEntry* gen_ui_scroll_slot(uint32_t hash, bool create) {
    if (hash == 0u) return NULL;
    uint32_t mask = GEN_UI_SCROLL_CAP - 1u;
    uint32_t slot = hash & mask;
    for (uint32_t step = 0u; step < 32u; ++step) {
        GenUiScrollEntry* e = &_gen_ui.scrolls[(slot + step) & mask];
        if (e->hash == hash) return e;
        if (e->hash == 0u) {
            if (!create) return NULL;
            memset(e, 0, sizeof(*e));
            e->hash = hash;
            return e;
        }
    }
    return NULL;
}

static void gen_ui_set_scroll(const char* id, float y_px) {
    gen_ui_ensure_init();
    GenUiScrollEntry* e = gen_ui_scroll_slot(gen_ui_hash_str(id), true);
    if (e) {
        e->scroll_y = y_px < 0.0f ? 0.0f : y_px;
    }
}

static float gen_ui_get_scroll(const char* id) {
    gen_ui_ensure_init();
    GenUiScrollEntry* e = gen_ui_scroll_slot(gen_ui_hash_str(id), false);
    return e ? e->scroll_y : 0.0f;
}

static int32_t gen_ui_add_node(uint8_t kind, const GenStyle* style) {
    if (_gen_ui.node_count >= GEN_UI_MAX_NODES) return -1;
    int32_t idx = _gen_ui.node_count++;
    GenUiNode* n = &_gen_ui.nodes[idx];
    n->kind = kind;
    n->state = 0u;
    n->icon_id = 0u;
    n->eff_z = 0;
    n->style = style ? style : &_gen_ui_root_style;
    n->parent = _gen_ui.stack_top > 0 ? _gen_ui.stack[_gen_ui.stack_top - 1] : -1;
    n->first_child = -1;
    n->last_child = -1;
    n->next_sibling = -1;
    n->child_count = 0;
    n->x = 0.0f; n->y = 0.0f; n->w = 0.0f; n->h = 0.0f;
    n->content_h = 0.0f;
    n->clip_x0 = 0.0f; n->clip_y0 = 0.0f; n->clip_x1 = 0.0f; n->clip_y1 = 0.0f;
    n->eff_opacity = 1.0f;
    n->param_f = 0.0f;
    n->id_hash = 0u;
    n->icon_color = 0u;
    n->thumb_color = 0u;
    n->text_off = 0;
    n->text_len = 0;
    if (n->parent >= 0) {
        GenUiNode* p = &_gen_ui.nodes[n->parent];
        if (p->first_child < 0) {
            p->first_child = idx;
            p->last_child = idx;
        } else {
            _gen_ui.nodes[p->last_child].next_sibling = idx;
            p->last_child = idx;
        }
        p->child_count += 1;
    }
    return idx;
}

static void gen_ui_hit_put(uint32_t hash, float x, float y, float w, float h) {
    if (hash == 0u || w <= 0.0f || h <= 0.0f) return;
    uint32_t mask = GEN_UI_HIT_CAP - 1u;
    uint32_t slot = hash & mask;
    for (uint32_t step = 0u; step < 32u; ++step) {
        GenUiHitEntry* e = &_gen_ui.hits[(slot + step) & mask];
        if (e->hash == 0u || e->hash == hash || e->frame_gen + 2u < _gen_ui.frame_gen) {
            e->hash = hash;
            e->frame_gen = _gen_ui.frame_gen;
            e->x = x; e->y = y; e->w = w; e->h = h;
            return;
        }
    }
}

static const GenUiHitEntry* gen_ui_hit_get(uint32_t hash) {
    if (hash == 0u) return NULL;
    uint32_t mask = GEN_UI_HIT_CAP - 1u;
    uint32_t slot = hash & mask;
    for (uint32_t step = 0u; step < 32u; ++step) {
        const GenUiHitEntry* e = &_gen_ui.hits[(slot + step) & mask];
        if (e->hash == 0u) return NULL;
        if (e->hash == hash && e->frame_gen + 1u >= _gen_ui.frame_gen) return e;
    }
    return NULL;
}

static bool gen_ui_hit_test(uint32_t hash, float mx, float my) {
    const GenUiHitEntry* e = gen_ui_hit_get(hash);
    if (!e) return false;
    return mx >= e->x && mx <= e->x + e->w && my >= e->y && my <= e->y + e->h;
}

static void gen_ui_begin_frame(float w, float h) {
    gen_ui_ensure_init();
    _gen_ui.frame_gen += 1u;
    _gen_ui.node_count = 0;
    _gen_ui.draw_count = 0;
    _gen_ui.stack_top = 0;
    _gen_ui.text_len = 0;
    _gen_ui.has_z_layers = false;
    _gen_ui.blit_src = NULL;
    _gen_ui.blit_w = 0;
    _gen_ui.blit_h = 0;
    _gen_ui.frame_w = w;
    _gen_ui.frame_h = h;
    if (!_gen_ui.mouse_down) _gen_ui.active_slider_hash = 0u;
    int32_t root = gen_ui_add_node(GEN_UI_NODE_PANEL, &_gen_ui_root_style);
    _gen_ui.stack[_gen_ui.stack_top++] = root;
}

static void gen_ui_begin(const GenStyle* style) {
    int32_t idx = gen_ui_add_node(GEN_UI_NODE_PANEL, style);
    if (idx >= 0 && _gen_ui.stack_top < GEN_UI_MAX_STACK) {
        _gen_ui.stack[_gen_ui.stack_top++] = idx;
    }
}

static void gen_ui_end(void) {
    if (_gen_ui.stack_top > 1) {
        _gen_ui.stack_top -= 1;
    }
}

static void gen_ui_scroll_begin(const char* id, const GenStyle* style) {
    int32_t idx = gen_ui_add_node(GEN_UI_NODE_PANEL, style);
    if (idx >= 0) {
        _gen_ui.nodes[idx].id_hash = gen_ui_hash_str(id);
        if (_gen_ui.stack_top < GEN_UI_MAX_STACK) {
            _gen_ui.stack[_gen_ui.stack_top++] = idx;
        }
    }
}

static void gen_ui_scroll_end(void) {
    gen_ui_end();
}

static void gen_ui_text(const char* text, const GenStyle* style) {
    int32_t idx = gen_ui_add_node(GEN_UI_NODE_TEXT, style);
    if (idx >= 0) {
        int32_t tlen = 0;
        _gen_ui.nodes[idx].text_off = gen_ui_copy_text(text, &tlen);
        _gen_ui.nodes[idx].text_len = tlen;
    }
}

static bool gen_ui_button(const char* id, const char* label, const GenStyle* style) {
    int32_t idx = gen_ui_add_node(GEN_UI_NODE_BUTTON, style);
    uint32_t h = gen_ui_hash_str(id);
    bool hovered = gen_ui_hit_test(h, _gen_ui.mouse_x, _gen_ui.mouse_y);
    bool active = hovered && _gen_ui.mouse_down;
    bool clicked = hovered && _gen_ui.mouse_clicked;
    if (idx >= 0) {
        int32_t tlen = 0;
        _gen_ui.nodes[idx].id_hash = h;
        _gen_ui.nodes[idx].state = active ? 2u : (hovered ? 1u : 0u);
        _gen_ui.nodes[idx].text_off = gen_ui_copy_text(label, &tlen);
        _gen_ui.nodes[idx].text_len = tlen;
    }
    return clicked;
}

static void gen_ui_progress(float val, const GenStyle* style) {
    int32_t idx = gen_ui_add_node(GEN_UI_NODE_PROGRESS, style);
    if (idx >= 0) {
        if (val < 0.0f) val = 0.0f;
        if (val > 1.0f) val = 1.0f;
        _gen_ui.nodes[idx].param_f = val;
    }
}

static float gen_ui_slider(const char* id, float val, const GenStyle* style, uint32_t fill_col, uint32_t thumb_col) {
    if (val < 0.0f) val = 0.0f;
    if (val > 1.0f) val = 1.0f;
    uint32_t h = gen_ui_hash_str(id);
    const GenUiHitEntry* hit = gen_ui_hit_get(h);
    bool hovered = hit && _gen_ui.mouse_x >= hit->x && _gen_ui.mouse_x <= hit->x + hit->w
                       && _gen_ui.mouse_y >= hit->y && _gen_ui.mouse_y <= hit->y + hit->h;
    if (hovered && _gen_ui.mouse_clicked) {
        _gen_ui.active_slider_hash = h;
    }
    if ((_gen_ui.active_slider_hash == h && _gen_ui.mouse_down) || (hovered && _gen_ui.mouse_down)) {
        if (hit && hit->w > 12.0f) {
            float t = (_gen_ui.mouse_x - (hit->x + 8.0f)) / (hit->w - 16.0f);
            if (t < 0.0f) t = 0.0f;
            if (t > 1.0f) t = 1.0f;
            val = t;
        }
    }
    int32_t idx = gen_ui_add_node(GEN_UI_NODE_SLIDER, style);
    if (idx >= 0) {
        _gen_ui.nodes[idx].id_hash = h;
        _gen_ui.nodes[idx].state = (_gen_ui.active_slider_hash == h) ? 2u : (hovered ? 1u : 0u);
        _gen_ui.nodes[idx].param_f = val;
        _gen_ui.nodes[idx].icon_color = fill_col;
        _gen_ui.nodes[idx].thumb_color = thumb_col;
    }
    return val;
}

static void gen_ui_spacer(float grow) {
    int32_t idx = gen_ui_add_node(GEN_UI_NODE_SPACER, &_gen_ui_root_style);
    if (idx >= 0) {
        _gen_ui.nodes[idx].param_f = grow > 0.0f ? grow : 1.0f;
    }
}

static void gen_ui_icon(const char* name, float size_px, uint32_t argb_color) {
    int32_t idx = gen_ui_add_node(GEN_UI_NODE_ICON, &_gen_ui_root_style);
    if (idx >= 0) {
        _gen_ui.nodes[idx].icon_id = gen_ui_icon_from_name(name);
        _gen_ui.nodes[idx].param_f = size_px > 4.0f ? size_px : 14.0f;
        _gen_ui.nodes[idx].icon_color = argb_color;
    }
}

static bool gen_ui_icon_button(const char* id, const char* icon, float size_px, const GenStyle* style) {
    int32_t idx = gen_ui_add_node(GEN_UI_NODE_ICON_BTN, style);
    uint32_t h = gen_ui_hash_str(id);
    bool hovered = gen_ui_hit_test(h, _gen_ui.mouse_x, _gen_ui.mouse_y);
    bool active = hovered && _gen_ui.mouse_down;
    bool clicked = hovered && _gen_ui.mouse_clicked;
    if (idx >= 0) {
        _gen_ui.nodes[idx].id_hash = h;
        _gen_ui.nodes[idx].state = active ? 2u : (hovered ? 1u : 0u);
        _gen_ui.nodes[idx].icon_id = gen_ui_icon_from_name(icon);
        _gen_ui.nodes[idx].param_f = size_px > 4.0f ? size_px : 14.0f;
    }
    return clicked;
}

static void gen_ui_set_mouse(float mx, float my, bool down, bool clicked) {
    gen_ui_ensure_init();
    _gen_ui.mouse_x = mx;
    _gen_ui.mouse_y = my;
    _gen_ui.mouse_down = down;
    _gen_ui.mouse_clicked = clicked;
}

static float gen_ui_mouse_x(void) { return _gen_ui.mouse_x; }
static float gen_ui_mouse_y(void) { return _gen_ui.mouse_y; }
static bool gen_ui_mouse_down(void) { return _gen_ui.mouse_down; }
static bool gen_ui_is_hovered(const char* id) {
    return gen_ui_hit_test(gen_ui_hash_str(id), _gen_ui.mouse_x, _gen_ui.mouse_y);
}

static void gen_ui_canvas_blit(const uint32_t* pixels, int32_t sw, int32_t sh) {
    gen_ui_ensure_init();
    _gen_ui.blit_src = pixels;
    _gen_ui.blit_w = sw;
    _gen_ui.blit_h = sh;
}

static bool gen_ui_key_down(int32_t vk) {
#ifdef _WIN32
    if (!_gen_ui.win_open || !_gen_ui.hwnd) return false;
    if (GetForegroundWindow() != _gen_ui.hwnd) return false;
    return (GetAsyncKeyState((int)vk) & 0x8000) != 0;
#else
    (void)vk;
    return false;
#endif
}

/* Compute intrinsic height of a container after child widths are resolved (Pass 2b reflow) */
static float gen_ui_compute_container_h(GenUiNode* nodes, int32_t idx) {
    GenUiNode* n = &nodes[idx];
    const GenStyleProps* p = gen_ui_node_props(n);
    float iw = n->w - p->pad_l - p->pad_r;
    if (iw < 0.0f) iw = 0.0f;
    float ch = 0.0f;

    if (p->display == GEN_UI_DISP_GRID) {
        int32_t cols = p->grid_cols > 0u ? (int32_t)p->grid_cols : 1;
        int32_t col_i = 0;
        float row_h = 0.0f;
        int32_t rows = 0;
        for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
            const GenUiNode* c = &nodes[cidx];
            const GenStyleProps* cp = gen_ui_node_props(c);
            if (cp->position == GEN_UI_POS_ABS) continue;
            float item_h = c->h + cp->margin_t + cp->margin_b;
            if (item_h > row_h) row_h = item_h;
            col_i++;
            if (col_i >= cols) {
                ch += row_h;
                rows++;
                row_h = 0.0f;
                col_i = 0;
            }
        }
        if (col_i > 0) { ch += row_h; rows++; }
        if (rows > 1) ch += p->gap * (float)(rows - 1);
    } else if (p->display == GEN_UI_DISP_FLEX && p->layout == GEN_UI_ROW && p->flex_wrap) {
        float line_x = 0.0f;
        float line_h = 0.0f;
        int32_t lines = 0;
        for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
            const GenUiNode* c = &nodes[cidx];
            const GenStyleProps* cp = gen_ui_node_props(c);
            if (cp->position == GEN_UI_POS_ABS) continue;
            float item_w = c->w + cp->margin_l + cp->margin_r;
            float item_h = c->h + cp->margin_t + cp->margin_b;
            float need = (line_x > 0.0f ? p->gap : 0.0f) + item_w;
            if (line_x > 0.0f && line_x + need > iw + 0.5f) {
                ch += line_h;
                lines++;
                line_x = item_w;
                line_h = item_h;
            } else {
                line_x += need;
                if (item_h > line_h) line_h = item_h;
            }
        }
        if (line_x > 0.0f || line_h > 0.0f) { ch += line_h; lines++; }
        if (lines > 1) ch += p->gap * (float)(lines - 1);
    } else if (p->display == GEN_UI_DISP_FLEX && p->layout == GEN_UI_ROW) {
        for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
            const GenUiNode* c = &nodes[cidx];
            const GenStyleProps* cp = gen_ui_node_props(c);
            if (cp->position == GEN_UI_POS_ABS) continue;
            float item_h = c->h + cp->margin_t + cp->margin_b;
            if (item_h > ch) ch = item_h;
        }
    } else {
        int32_t seen = 0;
        for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
            const GenUiNode* c = &nodes[cidx];
            const GenStyleProps* cp = gen_ui_node_props(c);
            if (cp->position == GEN_UI_POS_ABS) continue;
            ch += c->h + cp->margin_t + cp->margin_b;
            seen++;
        }
        if (seen > 1) ch += p->gap * (float)(seen - 1);
    }
    return ch + p->pad_t + p->pad_b;
}

static void gen_ui_end_frame(void) {
    double t0 = gen_clock_ms() * 1000.0;
    int32_t count = _gen_ui.node_count;
    GenUiNode* nodes = _gen_ui.nodes;
    bool needs_reflow = false;

    /* Pass 1: Bottom-up intrinsic sizing (zero recursion!) */
    for (int32_t i = count - 1; i >= 0; --i) {
        GenUiNode* n = &nodes[i];
        const GenStyleProps* p = gen_ui_node_props(n);
        if (p->z_index != 0) _gen_ui.has_z_layers = true;
        if (p->wrap || p->display == GEN_UI_DISP_GRID || p->flex_wrap) needs_reflow = true;

        if (n->kind == GEN_UI_NODE_SPACER) {
            n->w = 0.0f;
            n->h = 0.0f;
        } else if (n->kind == GEN_UI_NODE_PROGRESS) {
            n->w = p->width > 0.0f ? p->width : 120.0f;
            n->h = p->height > 0.0f ? p->height : 10.0f;
        } else if (n->kind == GEN_UI_NODE_SLIDER) {
            n->w = p->width > 0.0f ? p->width : 180.0f;
            n->h = p->height > 0.0f ? p->height : 22.0f;
        } else if (n->kind == GEN_UI_NODE_ICON) {
            n->w = n->param_f;
            n->h = n->param_f;
        } else if (n->kind == GEN_UI_NODE_ICON_BTN) {
            n->w = p->width > 0.0f ? p->width : (n->param_f + p->pad_l + p->pad_r);
            n->h = p->height > 0.0f ? p->height : (n->param_f + p->pad_t + p->pad_b);
        } else if (n->kind == GEN_UI_NODE_TEXT || n->kind == GEN_UI_NODE_BUTTON) {
            uint16_t fw = p->font_weight ? p->font_weight : (p->bold ? 600u : 400u);
            float lh = gen_ui_line_h(p);
            float tw = gen_ui_measure_text_w(_gen_ui.text_buf + n->text_off, n->text_len, p->font_size, fw, p->mono);
            float w_auto = tw + p->pad_l + p->pad_r;
            n->w = p->width > 0.0f ? p->width : w_auto;
            n->w = gen_ui_clamp_dim(n->w, p->min_w, p->max_w);
            if (p->wrap && (p->width > 0.0f || p->max_w > 0.0f)) {
                float avail = n->w - p->pad_l - p->pad_r;
                int32_t lines = gen_ui_wrap_lines(_gen_ui.text_buf + n->text_off, n->text_len, avail, p->font_size, fw, p->mono, NULL, NULL, 256);
                n->h = p->height > 0.0f ? p->height : ((float)lines * lh + p->pad_t + p->pad_b);
            } else {
                n->h = p->height > 0.0f ? p->height : (lh + p->pad_t + p->pad_b);
            }
        } else {
            float cw = 0.0f;
            float ch = 0.0f;
            int32_t seen = 0;
            bool is_row = (p->display == GEN_UI_DISP_FLEX && p->layout == GEN_UI_ROW);
            for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
                const GenUiNode* c = &nodes[cidx];
                const GenStyleProps* cp = gen_ui_node_props(c);
                if (cp->position == GEN_UI_POS_ABS) continue;
                float mw = c->w + cp->margin_l + cp->margin_r;
                float mh = c->h + cp->margin_t + cp->margin_b;
                if (is_row) {
                    cw += mw;
                    if (mh > ch) ch = mh;
                } else {
                    if (mw > cw) cw = mw;
                    ch += mh;
                }
                seen += 1;
            }
            if (seen > 1) {
                if (is_row) cw += p->gap * (float)(seen - 1);
                else ch += p->gap * (float)(seen - 1);
            }
            n->content_h = ch + p->pad_t + p->pad_b;
            n->w = p->width > 0.0f ? p->width : (cw + p->pad_l + p->pad_r);
            n->h = p->height > 0.0f ? p->height : n->content_h;
        }
        n->w = gen_ui_clamp_dim(n->w, p->min_w, p->max_w);
        n->h = gen_ui_clamp_dim(n->h, p->min_h, p->max_h);
    }

    /* Root fills viewport */
    if (count > 0) {
        nodes[0].x = 0.0f;
        nodes[0].y = 0.0f;
        nodes[0].w = _gen_ui.frame_w;
        nodes[0].h = _gen_ui.frame_h;
        nodes[0].clip_x0 = 0.0f;
        nodes[0].clip_y0 = 0.0f;
        nodes[0].clip_x1 = _gen_ui.frame_w;
        nodes[0].clip_y1 = _gen_ui.frame_h;
        nodes[0].eff_z = 0;
        nodes[0].eff_opacity = 1.0f;
    }

    /* Pass 2a + 2b (ONLY when Grid, flex_wrap, or wrap:true text exists -> 0% tax on pure Flexbox!) */
    if (needs_reflow) {
        /* Pass 2a: Top-down width resolution */
        for (int32_t i = 0; i < count; ++i) {
            GenUiNode* n = &nodes[i];
            if (n->first_child < 0) continue;
            const GenStyleProps* p = gen_ui_node_props(n);
            float iw = n->w - p->pad_l - p->pad_r;
            if (iw < 0.0f) iw = 0.0f;

            bool flex_finalized = false;
        if (p->display == GEN_UI_DISP_GRID) {
                int32_t cols = p->grid_cols > 0u ? (int32_t)p->grid_cols : 1;
                float col_w = (iw - p->gap * (float)(cols - 1)) / (float)cols;
                if (col_w < 0.0f) col_w = 0.0f;
                for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
                    GenUiNode* c = &nodes[cidx];
                    const GenStyleProps* cp = gen_ui_node_props(c);
                    if (cp->position == GEN_UI_POS_ABS) {
                        if ((cp->pos_mask & 8u) && (cp->pos_mask & 2u)) {
                            float aw = n->w - cp->left - cp->right;
                            c->w = gen_ui_clamp_dim(aw > 0.0f ? aw : 0.0f, cp->min_w, cp->max_w);
                        }
                        continue;
                    }
                    if (cp->width <= 0.0f) {
                        float cw_avail = col_w - cp->margin_l - cp->margin_r;
                        c->w = gen_ui_clamp_dim(cw_avail > 0.0f ? cw_avail : 0.0f, cp->min_w, cp->max_w);
                    }
                }
            } else if (p->display == GEN_UI_DISP_FLEX && p->layout == GEN_UI_ROW && !p->flex_wrap) {
                float fixed_w = 0.0f;
                float total_grow = 0.0f;
                int32_t flow_n = 0;
                for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
                    GenUiNode* c = &nodes[cidx];
                    const GenStyleProps* cp = gen_ui_node_props(c);
                    if (cp->position == GEN_UI_POS_ABS) continue;
                    flow_n++;
                    float cg = c->kind == GEN_UI_NODE_SPACER ? c->param_f : cp->grow;
                    if (cg > 0.0f) {
                        total_grow += cg;
                        fixed_w += cp->width + cp->margin_l + cp->margin_r;
                    } else {
                        fixed_w += c->w + cp->margin_l + cp->margin_r;
                    }
                }
                float gap_w = flow_n > 1 ? p->gap * (float)(flow_n - 1) : 0.0f;
                float rem = iw - fixed_w - gap_w;
                if (rem < 0.0f) rem = 0.0f;
                for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
                    GenUiNode* c = &nodes[cidx];
                    const GenStyleProps* cp = gen_ui_node_props(c);
                    if (cp->position == GEN_UI_POS_ABS) {
                        if ((cp->pos_mask & 8u) && (cp->pos_mask & 2u)) {
                            float aw = n->w - cp->left - cp->right;
                            c->w = gen_ui_clamp_dim(aw > 0.0f ? aw : 0.0f, cp->min_w, cp->max_w);
                        }
                        continue;
                    }
                    float cg = c->kind == GEN_UI_NODE_SPACER ? c->param_f : cp->grow;
                    if (cg > 0.0f && total_grow > 0.0f) {
                        float share = rem * (cg / total_grow);
                        c->w = gen_ui_clamp_dim((cp->width > 0.0f ? cp->width : 0.0f) + share, cp->min_w, cp->max_w);
                    }
                }
            } else {
                /* Column Flex, Block, or flex_wrap Row */
                bool stretch_w = (p->display == GEN_UI_DISP_BLOCK) || (p->layout == GEN_UI_COL && p->align == GEN_UI_ALIGN_STRETCH);
                for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
                    GenUiNode* c = &nodes[cidx];
                    const GenStyleProps* cp = gen_ui_node_props(c);
                    if (cp->position == GEN_UI_POS_ABS) {
                        if ((cp->pos_mask & 8u) && (cp->pos_mask & 2u)) {
                            float aw = n->w - cp->left - cp->right;
                            c->w = gen_ui_clamp_dim(aw > 0.0f ? aw : 0.0f, cp->min_w, cp->max_w);
                        }
                        continue;
                    }
                    float max_child_w = iw - cp->margin_l - cp->margin_r;
                    if (max_child_w < 0.0f) max_child_w = 0.0f;
                    if (cp->width <= 0.0f && (stretch_w || (c->kind == GEN_UI_NODE_TEXT && cp->wrap))) {
                        float target_w = (c->kind == GEN_UI_NODE_TEXT && cp->wrap && !stretch_w && c->w < max_child_w)
                            ? c->w : max_child_w;
                        c->w = gen_ui_clamp_dim(target_w, cp->min_w, cp->max_w);
                    }
                }
            }
        }

        /* Pass 2b: Bottom-up height refinement after final widths are known */
        for (int32_t i = count - 1; i >= 1; --i) {
            GenUiNode* n = &nodes[i];
            const GenStyleProps* p = gen_ui_node_props(n);
            if (n->kind == GEN_UI_NODE_TEXT && p->wrap) {
                uint16_t fw = p->font_weight ? p->font_weight : (p->bold ? 600u : 400u);
                float lh = gen_ui_line_h(p);
                float avail = n->w - p->pad_l - p->pad_r;
                int32_t lines = gen_ui_wrap_lines(_gen_ui.text_buf + n->text_off, n->text_len, avail, p->font_size, fw, p->mono, NULL, NULL, 256);
                if (p->height <= 0.0f) {
                    n->h = gen_ui_clamp_dim((float)lines * lh + p->pad_t + p->pad_b, p->min_h, p->max_h);
                }
            } else if (n->kind == GEN_UI_NODE_PANEL && n->first_child >= 0) {
                float ch = gen_ui_compute_container_h(nodes, i);
                n->content_h = ch;
                if (p->height <= 0.0f) {
                    n->h = gen_ui_clamp_dim(ch, p->min_h, p->max_h);
                }
            }
        }
    }

    /* Pass 3: Top-down final placement, grow/align/justify, Grid, flex_wrap, absolute, scroll & clipping */
    for (int32_t i = 0; i < count; ++i) {
        GenUiNode* n = &nodes[i];
        const GenStyleProps* p = gen_ui_node_props(n);
        if (n->first_child < 0) continue;

        float ix = n->x + p->pad_l;
        float iy = n->y + p->pad_t;
        float iw = n->w - p->pad_l - p->pad_r;
        float ih = n->h - p->pad_t - p->pad_b;
        if (iw < 0.0f) iw = 0.0f;
        if (ih < 0.0f) ih = 0.0f;

        /* Child clip rectangle (intersected when overflow is hidden or scroll) */
        float c_x0 = n->clip_x0, c_y0 = n->clip_y0, c_x1 = n->clip_x1, c_y1 = n->clip_y1;
        if (p->overflow != GEN_UI_OVF_VISIBLE) {
            if (n->x > c_x0) c_x0 = n->x;
            if (n->y > c_y0) c_y0 = n->y;
            if (n->x + n->w < c_x1) c_x1 = n->x + n->w;
            if (n->y + n->h < c_y1) c_y1 = n->y + n->h;
        }

        bool flex_finalized = false;
        if (p->display == GEN_UI_DISP_GRID) {
            int32_t cols = p->grid_cols > 0u ? (int32_t)p->grid_cols : 1;
            float col_w = (iw - p->gap * (float)(cols - 1)) / (float)cols;
            if (col_w < 0.0f) col_w = 0.0f;
            float row_y = 0.0f;
            int32_t cidx = n->first_child;
            int32_t rows = 0;
            while (cidx >= 0) {
                /* Gather one row of flow items */
                int32_t row_nodes[64];
                int32_t rcnt = 0;
                float row_h = 0.0f;
                while (cidx >= 0 && rcnt < cols && rcnt < 64) {
                    GenUiNode* c = &nodes[cidx];
                    const GenStyleProps* cp = gen_ui_node_props(c);
                    if (cp->position != GEN_UI_POS_ABS) {
                        if (cp->width <= 0.0f) {
                            float cw_a = col_w - cp->margin_l - cp->margin_r;
                            c->w = gen_ui_clamp_dim(cw_a > 0.0f ? cw_a : 0.0f, cp->min_w, cp->max_w);
                        }
                        float ih_c = c->h + cp->margin_t + cp->margin_b;
                        if (ih_c > row_h) row_h = ih_c;
                        row_nodes[rcnt++] = cidx;
                    }
                    cidx = nodes[cidx].next_sibling;
                }
                for (int32_t col_i = 0; col_i < rcnt; ++col_i) {
                    GenUiNode* c = &nodes[row_nodes[col_i]];
                    const GenStyleProps* cp = gen_ui_node_props(c);
                    if (cp->height <= 0.0f && (p->align == GEN_UI_ALIGN_STRETCH || p->align == GEN_UI_ALIGN_START)) {
                        /* Default CSS Grid stretches cells to equal row height unless explicit height set */
                        if (p->align == GEN_UI_ALIGN_STRETCH || c->kind == GEN_UI_NODE_PANEL) {
                            float target_h = row_h - cp->margin_t - cp->margin_b;
                            c->h = gen_ui_clamp_dim(target_h > 0.0f ? target_h : 0.0f, cp->min_h, cp->max_h);
                        }
                    }
                    float cell_x = ix + (float)col_i * (col_w + p->gap);
                    c->x = cell_x + cp->margin_l;
                    c->y = iy + row_y + cp->margin_t;
                }
                if (rcnt > 0) {
                    row_y += row_h + p->gap;
                    rows++;
                }
            }
            n->content_h = row_y - (rows > 0 ? p->gap : 0.0f) + p->pad_t + p->pad_b;
        } else if (p->display == GEN_UI_DISP_FLEX && p->layout == GEN_UI_ROW && p->flex_wrap) {
            float line_x = 0.0f;
            float line_y = 0.0f;
            float line_h = 0.0f;
            for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
                GenUiNode* c = &nodes[cidx];
                const GenStyleProps* cp = gen_ui_node_props(c);
                if (cp->position == GEN_UI_POS_ABS) continue;
                float item_w = c->w + cp->margin_l + cp->margin_r;
                float item_h = c->h + cp->margin_t + cp->margin_b;
                float need = (line_x > 0.0f ? p->gap : 0.0f) + item_w;
                if (line_x > 0.0f && line_x + need > iw + 0.5f) {
                    line_y += line_h + p->gap;
                    line_x = 0.0f;
                    line_h = 0.0f;
                }
                if (line_x > 0.0f) line_x += p->gap;
                c->x = ix + line_x + cp->margin_l;
                c->y = iy + line_y + cp->margin_t;
                line_x += item_w;
                if (item_h > line_h) line_h = item_h;
            }
            n->content_h = line_y + line_h + p->pad_t + p->pad_b;
        } else if (p->display == GEN_UI_DISP_BLOCK) {
            float cursor = 0.0f;
            int32_t seen = 0;
            for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
                GenUiNode* c = &nodes[cidx];
                const GenStyleProps* cp = gen_ui_node_props(c);
                if (cp->position == GEN_UI_POS_ABS) continue;
                if (cp->width <= 0.0f) {
                    float cw_a = iw - cp->margin_l - cp->margin_r;
                    c->w = gen_ui_clamp_dim(cw_a > 0.0f ? cw_a : 0.0f, cp->min_w, cp->max_w);
                }
                c->x = ix + cp->margin_l;
                c->y = iy + cursor + cp->margin_t;
                cursor += c->h + cp->margin_t + cp->margin_b + p->gap;
                seen++;
            }
            n->content_h = cursor - (seen > 0 ? p->gap : 0.0f) + p->pad_t + p->pad_b;
        } else {
            /* Standard Flexbox (row or col) */
            bool is_row = (p->layout == GEN_UI_ROW);
            float main_avail = is_row ? iw : ih;
            float cross_avail = is_row ? ih : iw;

            int32_t flow_count = 0;
            bool has_abs_child = false;
            float fixed_main = 0.0f;
            float total_grow = 0.0f;
            for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
                GenUiNode* c = &nodes[cidx];
                const GenStyleProps* cp = gen_ui_node_props(c);
                if (cp->position == GEN_UI_POS_ABS) { has_abs_child = true; continue; }
                flow_count++;
                float cg = c->kind == GEN_UI_NODE_SPACER ? c->param_f : cp->grow;
                float m_main = is_row ? (cp->margin_l + cp->margin_r) : (cp->margin_t + cp->margin_b);
                if (cg > 0.0f) {
                    total_grow += cg;
                    float explicit_main = is_row ? cp->width : cp->height;
                    fixed_main += explicit_main + m_main;
                } else {
                    fixed_main += (is_row ? c->w : c->h) + m_main;
                }
            }
            float total_gap = flow_count > 1 ? p->gap * (float)(flow_count - 1) : 0.0f;
            float rem = main_avail - fixed_main - total_gap;
            if (rem < 0.0f) rem = 0.0f;

            if (total_grow > 0.0f && rem > 0.0f) {
                for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
                    GenUiNode* c = &nodes[cidx];
                    const GenStyleProps* cp = gen_ui_node_props(c);
                    if (cp->position == GEN_UI_POS_ABS) continue;
                    float cg = c->kind == GEN_UI_NODE_SPACER ? c->param_f : cp->grow;
                    if (cg > 0.0f) {
                        float share = rem * (cg / total_grow);
                        if (is_row) c->w = gen_ui_clamp_dim((cp->width > 0.0f ? cp->width : 0.0f) + share, cp->min_w, cp->max_w);
                        else c->h = gen_ui_clamp_dim((cp->height > 0.0f ? cp->height : 0.0f) + share, cp->min_h, cp->max_h);
                    }
                }
                rem = 0.0f;
            }

            float cursor = 0.0f;
            float extra_gap = 0.0f;
            if (p->justify == GEN_UI_JUST_CENTER) cursor = rem * 0.5f;
            else if (p->justify == GEN_UI_JUST_END) cursor = rem;
            else if (p->justify == GEN_UI_JUST_BETWEEN && flow_count > 1) extra_gap = rem / (float)(flow_count - 1);

            bool fast_fin = (!has_abs_child && p->overflow != GEN_UI_OVF_SCROLL);
            float max_y_end = 0.0f;
            for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
                GenUiNode* c = &nodes[cidx];
                const GenStyleProps* cp = gen_ui_node_props(c);
                if (cp->position == GEN_UI_POS_ABS) continue;
                float m_cross = is_row ? (cp->margin_t + cp->margin_b) : (cp->margin_l + cp->margin_r);
                float cross_sz = (is_row ? c->h : c->w) + m_cross;
                float explicit_cross = is_row ? cp->height : cp->width;
                if (p->align == GEN_UI_ALIGN_STRETCH && explicit_cross <= 0.0f) {
                    float avail_c = cross_avail - m_cross;
                    if (avail_c < 0.0f) avail_c = 0.0f;
                    if (is_row) {
                        c->h = gen_ui_clamp_dim(avail_c, cp->min_h, cp->max_h);
                        cross_sz = c->h + m_cross;
                    } else {
                        c->w = gen_ui_clamp_dim(avail_c, cp->min_w, cp->max_w);
                        cross_sz = c->w + m_cross;
                    }
                }
                float cross_off = 0.0f;
                if (p->align == GEN_UI_ALIGN_CENTER) cross_off = (cross_avail - cross_sz) * 0.5f;
                else if (p->align == GEN_UI_ALIGN_END) cross_off = cross_avail - cross_sz;

                if (is_row) {
                    c->x = ix + cursor + cp->margin_l;
                    c->y = iy + cross_off + cp->margin_t;
                    cursor += c->w + cp->margin_l + cp->margin_r + p->gap + extra_gap;
                    float y_end = cross_off + c->h + cp->margin_t + cp->margin_b;
                    if (y_end > max_y_end) max_y_end = y_end;
                } else {
                    c->x = ix + cross_off + cp->margin_l;
                    c->y = iy + cursor + cp->margin_t;
                    cursor += c->h + cp->margin_t + cp->margin_b + p->gap + extra_gap;
                    max_y_end = cursor - p->gap - extra_gap;
                }
                if (fast_fin) {
                    c->eff_z = cp->z_index != 0 ? cp->z_index : n->eff_z;
                    c->eff_opacity = n->eff_opacity * cp->opacity;
                    c->clip_x0 = c_x0; c->clip_y0 = c_y0;
                    c->clip_x1 = c_x1; c->clip_y1 = c_y1;
                }
            }
            n->content_h = max_y_end + p->pad_t + p->pad_b;
            flex_finalized = fast_fin;
        }

        if (flex_finalized) continue;

        /* Apply vertical scroll offset for `overflow: scroll` containers */
        float scroll_y = 0.0f;
        if (p->overflow == GEN_UI_OVF_SCROLL) {
            uint32_t sh = n->id_hash != 0u ? n->id_hash : (0x9E3779B9u ^ (uint32_t)i);
            n->id_hash = sh;
            GenUiScrollEntry* se = gen_ui_scroll_slot(sh, true);
            if (se) {
                se->frame_gen = _gen_ui.frame_gen;
                se->x = n->x; se->y = n->y; se->w = n->w; se->h = n->h;
                se->view_h = n->h;
                se->content_h = n->content_h;
                if (_gen_ui.wheel_delta != 0.0f &&
                    _gen_ui.mouse_x >= n->x && _gen_ui.mouse_x <= n->x + n->w &&
                    _gen_ui.mouse_y >= n->y && _gen_ui.mouse_y <= n->y + n->h) {
                    se->scroll_y -= _gen_ui.wheel_delta * 42.0f;
                }
                float max_scroll = se->content_h - se->view_h;
                if (max_scroll < 0.0f) max_scroll = 0.0f;
                if (se->scroll_y < 0.0f) se->scroll_y = 0.0f;
                if (se->scroll_y > max_scroll) se->scroll_y = max_scroll;
                scroll_y = se->scroll_y;
            }
        }

        /* Finalize absolute children, scroll shift, clip rect, eff_z & eff_opacity */
        for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
            GenUiNode* c = &nodes[cidx];
            const GenStyleProps* cp = gen_ui_node_props(c);
            c->eff_z = cp->z_index != 0 ? cp->z_index : n->eff_z;
            c->eff_opacity = n->eff_opacity * cp->opacity;

            if (cp->position == GEN_UI_POS_ABS) {
                /* Position relative to parent box */
                if ((cp->pos_mask & 8u) && (cp->pos_mask & 2u)) {
                    c->x = n->x + cp->left;
                    float aw = n->w - cp->left - cp->right;
                    c->w = gen_ui_clamp_dim(aw > 0.0f ? aw : 0.0f, cp->min_w, cp->max_w);
                } else if (cp->pos_mask & 8u) {
                    c->x = n->x + cp->left;
                } else if (cp->pos_mask & 2u) {
                    c->x = n->x + n->w - cp->right - c->w;
                } else {
                    c->x = n->x + p->pad_l;
                }
                if ((cp->pos_mask & 1u) && (cp->pos_mask & 4u)) {
                    c->y = n->y + cp->top;
                    float ah = n->h - cp->top - cp->bottom;
                    c->h = gen_ui_clamp_dim(ah > 0.0f ? ah : 0.0f, cp->min_h, cp->max_h);
                } else if (cp->pos_mask & 1u) {
                    c->y = n->y + cp->top;
                } else if (cp->pos_mask & 4u) {
                    c->y = n->y + n->h - cp->bottom - c->h;
                } else {
                    c->y = n->y + p->pad_t;
                }
                /* Elevated stacking-context overlays escape ancestor scroll clips */
                if (c->eff_z > n->eff_z) {
                    c->clip_x0 = 0.0f; c->clip_y0 = 0.0f;
                    c->clip_x1 = _gen_ui.frame_w; c->clip_y1 = _gen_ui.frame_h;
                } else {
                    c->clip_x0 = c_x0; c->clip_y0 = c_y0;
                    c->clip_x1 = c_x1; c->clip_y1 = c_y1;
                }
            } else {
                if (scroll_y != 0.0f) c->y -= scroll_y;
                c->clip_x0 = c_x0; c->clip_y0 = c_y0;
                c->clip_x1 = c_x1; c->clip_y1 = c_y1;
            }
        }
    }
    _gen_ui.wheel_delta = 0.0f;

    /* Emit flat draw command buffer + clipped interactive hitboxes */
    _gen_ui.draw_count = 0;
    for (int32_t i = 0; i < count; ++i) {
        const GenUiNode* n = &nodes[i];
        const GenStyleProps* p = gen_ui_node_props(n);
        if (n->eff_opacity <= 0.002f) continue;

        if (n->kind == GEN_UI_NODE_BUTTON || n->kind == GEN_UI_NODE_ICON_BTN || n->kind == GEN_UI_NODE_SLIDER) {
            float hx0 = n->x > n->clip_x0 ? n->x : n->clip_x0;
            float hy0 = n->y > n->clip_y0 ? n->y : n->clip_y0;
            float hx1 = (n->x + n->w) < n->clip_x1 ? (n->x + n->w) : n->clip_x1;
            float hy1 = (n->y + n->h) < n->clip_y1 ? (n->y + n->h) : n->clip_y1;
            if (hx1 > hx0 && hy1 > hy0) {
                gen_ui_hit_put(n->id_hash, hx0, hy0, hx1 - hx0, hy1 - hy0);
            }
        }
        if (n->kind == GEN_UI_NODE_SPACER) continue;

        /* Skip completely clipped-out subtrees */
        if (n->x + n->w + 40.0f < n->clip_x0 || n->x - 40.0f > n->clip_x1 ||
            n->y + n->h + 40.0f < n->clip_y0 || n->y - 40.0f > n->clip_y1) {
            continue;
        }

        if (n->kind == GEN_UI_NODE_ICON) {
            if (_gen_ui.draw_count < GEN_UI_MAX_DRAWS) {
                GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_count];
                memset(cmd, 0, sizeof(*cmd));
                cmd->kind = GEN_DRAW_ICON;
                cmd->centered = 1u;
                cmd->icon_id = n->icon_id;
                cmd->font_weight = 400u;
                cmd->z_index = n->eff_z;
                cmd->order_idx = _gen_ui.draw_count;
                cmd->x = n->x; cmd->y = n->y; cmd->w = n->w; cmd->h = n->h;
                cmd->clip_x0 = n->clip_x0; cmd->clip_y0 = n->clip_y0;
                cmd->clip_x1 = n->clip_x1; cmd->clip_y1 = n->clip_y1;
                cmd->font_size = n->param_f;
                cmd->opacity = n->eff_opacity;
                cmd->color = n->icon_color;
                _gen_ui.draw_count++;
            }
            continue;
        }

        if (n->kind == GEN_UI_NODE_PROGRESS) {
            if (_gen_ui.draw_count < GEN_UI_MAX_DRAWS) {
                GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_count];
                memset(cmd, 0, sizeof(*cmd));
                cmd->kind = GEN_DRAW_PROGRESS;
                cmd->elevation = p->elevation;
                cmd->border_mask = p->border_mask;
                cmd->font_weight = 400u;
                cmd->z_index = n->eff_z;
                cmd->order_idx = _gen_ui.draw_count;
                cmd->x = n->x; cmd->y = n->y; cmd->w = n->w; cmd->h = n->h;
                cmd->clip_x0 = n->clip_x0; cmd->clip_y0 = n->clip_y0;
                cmd->clip_x1 = n->clip_x1; cmd->clip_y1 = n->clip_y1;
                cmd->radius = p->radius;
                cmd->border_t = p->border_t; cmd->border_r = p->border_r;
                cmd->border_b = p->border_b; cmd->border_l = p->border_l;
                cmd->font_size = p->font_size;
                cmd->progress_val = n->param_f;
                cmd->opacity = n->eff_opacity;
                cmd->gradient_angle = p->gradient_angle;
                cmd->bg = p->bg;
                cmd->bg2 = p->bg2;
                cmd->color = p->color;
                cmd->border_color = p->border_color;
                _gen_ui.draw_count++;
            }
            continue;
        }

        if (n->kind == GEN_UI_NODE_SLIDER) {
            if (_gen_ui.draw_count < GEN_UI_MAX_DRAWS) {
                GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_count];
                memset(cmd, 0, sizeof(*cmd));
                cmd->kind = GEN_DRAW_SLIDER;
                cmd->elevation = p->elevation;
                cmd->z_index = n->eff_z;
                cmd->order_idx = _gen_ui.draw_count;
                cmd->x = n->x; cmd->y = n->y; cmd->w = n->w; cmd->h = n->h;
                cmd->clip_x0 = n->clip_x0; cmd->clip_y0 = n->clip_y0;
                cmd->clip_x1 = n->clip_x1; cmd->clip_y1 = n->clip_y1;
                cmd->radius = p->radius > 0.0f ? p->radius : 4.0f;
                cmd->progress_val = n->param_f;
                cmd->opacity = n->eff_opacity;
                cmd->bg = p->bg;
                cmd->bg2 = p->bg2;
                cmd->color = n->icon_color;
                cmd->thumb_color = n->thumb_color;
                _gen_ui.draw_count++;
            }
            continue;
        }

        bool has_visual_box = ((p->bg & 0xFF000000u) != 0u || p->border_mask != 0u ||
            p->elevation != GEN_UI_ELEV_FLAT || p->backdrop_blur > 0.5f ||
            (p->shadow_blur > 0.5f && (p->shadow_color & 0xFF000000u) != 0u));
        if (has_visual_box) {
            if (_gen_ui.draw_count < GEN_UI_MAX_DRAWS) {
                GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_count];
                cmd->kind = GEN_DRAW_RECT;
                cmd->bold = 0u; cmd->mono = 0u; cmd->centered = 0u;
                cmd->elevation = p->elevation;
                cmd->icon_id = 0u; cmd->text_align = 0u; cmd->wrap = 0u;
                cmd->border_mask = p->border_mask;
                cmd->font_weight = 400u;
                cmd->z_index = n->eff_z;
                cmd->order_idx = _gen_ui.draw_count;
                cmd->x = n->x; cmd->y = n->y; cmd->w = n->w; cmd->h = n->h;
                cmd->clip_x0 = n->clip_x0; cmd->clip_y0 = n->clip_y0;
                cmd->clip_x1 = n->clip_x1; cmd->clip_y1 = n->clip_y1;
                cmd->radius = p->radius;
                cmd->border_t = p->border_t; cmd->border_r = p->border_r;
                cmd->border_b = p->border_b; cmd->border_l = p->border_l;
                cmd->font_size = p->font_size;
                cmd->line_height = 0.0f; cmd->progress_val = 0.0f;
                cmd->opacity = n->eff_opacity;
                cmd->gradient_angle = p->gradient_angle;
                cmd->backdrop_blur = p->backdrop_blur;
                cmd->shadow_x = p->shadow_x; cmd->shadow_y = p->shadow_y;
                cmd->shadow_blur = p->shadow_blur; cmd->shadow_color = p->shadow_color;
                cmd->bg = p->bg;
                cmd->bg2 = p->bg2;
                cmd->color = p->color;
                cmd->border_color = p->border_color;
                cmd->thumb_color = 0u;
                cmd->text_off = 0; cmd->text_len = 0;
                _gen_ui.draw_count++;
            }
        }

        /* Sleek native scrollbar thumb for overflowing `overflow: scroll` panels */
        if (n->kind == GEN_UI_NODE_PANEL && p->overflow == GEN_UI_OVF_SCROLL && n->content_h > n->h + 2.0f) {
            const GenUiScrollEntry* se = gen_ui_scroll_slot(n->id_hash, false);
            float sy = se ? se->scroll_y : 0.0f;
            float track_h = n->h - 12.0f;
            if (track_h > 16.0f && _gen_ui.draw_count + 2 <= GEN_UI_MAX_DRAWS) {
                float thumb_h = track_h * (n->h / n->content_h);
                if (thumb_h < 24.0f) thumb_h = 24.0f;
                if (thumb_h > track_h) thumb_h = track_h;
                float max_s = n->content_h - n->h;
                float frac = max_s > 0.0f ? (sy / max_s) : 0.0f;
                float thumb_y = n->y + 6.0f + frac * (track_h - thumb_h);
                GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_count];
                memset(cmd, 0, sizeof(*cmd));
                cmd->kind = GEN_DRAW_RECT;
                cmd->elevation = GEN_UI_ELEV_FLAT;
                cmd->z_index = n->eff_z + 1;
                _gen_ui.has_z_layers = true;
                cmd->order_idx = _gen_ui.draw_count;
                cmd->x = n->x + n->w - 8.0f;
                cmd->y = thumb_y;
                cmd->w = 4.5f;
                cmd->h = thumb_h;
                cmd->clip_x0 = n->clip_x0; cmd->clip_y0 = n->clip_y0;
                cmd->clip_x1 = n->clip_x1; cmd->clip_y1 = n->clip_y1;
                cmd->radius = 2.25f;
                cmd->opacity = n->eff_opacity;
                cmd->gradient_angle = 135.0f;
                cmd->bg = 0x5564748Bu;
                _gen_ui.draw_count++;
            }
        }

        if (n->kind == GEN_UI_NODE_ICON_BTN) {
            if (_gen_ui.draw_count < GEN_UI_MAX_DRAWS) {
                float press_off = (n->state == 2u && p->elevation == GEN_UI_ELEV_INSET) ? 1.0f : 0.0f;
                float isz = n->param_f;
                GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_count];
                memset(cmd, 0, sizeof(*cmd));
                cmd->kind = GEN_DRAW_ICON;
                cmd->centered = 1u;
                cmd->icon_id = n->icon_id;
                cmd->font_weight = 400u;
                cmd->z_index = n->eff_z;
                cmd->order_idx = _gen_ui.draw_count;
                cmd->x = n->x + (n->w - isz) * 0.5f + press_off;
                cmd->y = n->y + (n->h - isz) * 0.5f + press_off;
                cmd->w = isz; cmd->h = isz;
                cmd->clip_x0 = n->clip_x0; cmd->clip_y0 = n->clip_y0;
                cmd->clip_x1 = n->clip_x1; cmd->clip_y1 = n->clip_y1;
                cmd->font_size = isz;
                cmd->opacity = n->eff_opacity;
                cmd->color = p->color;
                _gen_ui.draw_count++;
            }
            continue;
        }

        if ((n->kind == GEN_UI_NODE_TEXT || n->kind == GEN_UI_NODE_BUTTON) && n->text_len > 0) {
            if (_gen_ui.draw_count < GEN_UI_MAX_DRAWS) {
                float press_off = (n->kind == GEN_UI_NODE_BUTTON && n->state == 2u && p->elevation == GEN_UI_ELEV_INSET) ? 1.0f : 0.0f;
                uint8_t talign = p->text_align;
                if (talign == GEN_UI_TALIGN_LEFT && p->justify == GEN_UI_JUST_CENTER) {
                    talign = GEN_UI_TALIGN_CENTER;
                }
                GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_count];
                cmd->kind = GEN_DRAW_TEXT;
                cmd->bold = p->bold;
                cmd->mono = p->mono;
                cmd->centered = (talign == GEN_UI_TALIGN_CENTER) ? 1u : 0u;
                cmd->elevation = 0u; cmd->icon_id = 0u;
                cmd->text_align = talign;
                cmd->wrap = p->wrap;
                cmd->border_mask = 0u;
                cmd->font_weight = p->font_weight ? p->font_weight : (p->bold ? 600u : 400u);
                cmd->z_index = n->eff_z;
                cmd->order_idx = _gen_ui.draw_count;
                cmd->x = n->x + p->pad_l + press_off;
                cmd->y = n->y + p->pad_t + press_off;
                cmd->w = n->w - p->pad_l - p->pad_r;
                cmd->h = n->h - p->pad_t - p->pad_b;
                cmd->clip_x0 = n->clip_x0; cmd->clip_y0 = n->clip_y0;
                cmd->clip_x1 = n->clip_x1; cmd->clip_y1 = n->clip_y1;
                cmd->radius = 0.0f;
                cmd->border_t = 0.0f; cmd->border_r = 0.0f; cmd->border_b = 0.0f; cmd->border_l = 0.0f;
                cmd->font_size = p->font_size;
                cmd->line_height = gen_ui_line_h(p);
                cmd->progress_val = 0.0f;
                cmd->opacity = n->eff_opacity;
                cmd->gradient_angle = 135.0f; cmd->backdrop_blur = 0.0f;
                cmd->shadow_x = 0.0f; cmd->shadow_y = 0.0f; cmd->shadow_blur = 0.0f;
                cmd->bg = 0u; cmd->bg2 = 0u;
                cmd->color = p->color;
                cmd->border_color = 0u; cmd->shadow_color = 0u; cmd->thumb_color = 0u;
                cmd->text_off = n->text_off;
                cmd->text_len = n->text_len;
                _gen_ui.draw_count++;
            }
        }
    }

    _gen_ui.last_layout_us = (gen_clock_ms() * 1000.0) - t0;
}

static int32_t gen_ui_box_count(void) { return _gen_ui.node_count; }
static double gen_ui_layout_us(void) { return _gen_ui.last_layout_us; }
static float gen_ui_box_x(int32_t i) { return (i >= 0 && i < _gen_ui.node_count) ? _gen_ui.nodes[i].x : 0.0f; }
static float gen_ui_box_y(int32_t i) { return (i >= 0 && i < _gen_ui.node_count) ? _gen_ui.nodes[i].y : 0.0f; }
static float gen_ui_box_w(int32_t i) { return (i >= 0 && i < _gen_ui.node_count) ? _gen_ui.nodes[i].w : 0.0f; }
static float gen_ui_box_h(int32_t i) { return (i >= 0 && i < _gen_ui.node_count) ? _gen_ui.nodes[i].h : 0.0f; }

/* ---- Sub-Pixel SDF Anti-Aliased Rasterizer, Frosted-Glass Blur & Modern Visuals ---- */
GEN_INLINE uint32_t gen_ui_apply_opacity(uint32_t col, float op) {
    if (op >= 0.999f) return col;
    if (op <= 0.001f) return col & 0x00FFFFFFu;
    uint32_t a = (uint32_t)((float)((col >> 24u) & 0xFFu) * op + 0.5f);
    if (a > 255u) a = 255u;
    return (a << 24u) | (col & 0x00FFFFFFu);
}

GEN_INLINE uint32_t gen_ui_blend_px(uint32_t dst, uint32_t src_argb, float cov) {
    float sa = ((float)((src_argb >> 24u) & 0xFFu) / 255.0f) * cov;
    if (sa <= 0.001f) return dst;
    if (sa >= 0.999f) return 0xFF000000u | (src_argb & 0x00FFFFFFu);
    float inv = 1.0f - sa;
    uint32_t sr = (src_argb >> 16u) & 0xFFu;
    uint32_t sg = (src_argb >> 8u) & 0xFFu;
    uint32_t sb = src_argb & 0xFFu;
    uint32_t dr = (dst >> 16u) & 0xFFu;
    uint32_t dg = (dst >> 8u) & 0xFFu;
    uint32_t db = dst & 0xFFu;
    uint32_t or_ = (uint32_t)((float)sr * sa + (float)dr * inv + 0.5f);
    uint32_t og_ = (uint32_t)((float)sg * sa + (float)dg * inv + 0.5f);
    uint32_t ob_ = (uint32_t)((float)sb * sa + (float)db * inv + 0.5f);
    return 0xFF000000u | (or_ << 16u) | (og_ << 8u) | ob_;
}

GEN_INLINE uint32_t gen_ui_shade_rgb(uint32_t col, float delta) {
    int32_t a = (int32_t)((col >> 24u) & 0xFFu);
    int32_t r = (int32_t)((col >> 16u) & 0xFFu) + (int32_t)delta;
    int32_t g = (int32_t)((col >> 8u) & 0xFFu) + (int32_t)delta;
    int32_t b = (int32_t)(col & 0xFFu) + (int32_t)delta;
    if (r < 0) r = 0; else if (r > 255) r = 255;
    if (g < 0) g = 0; else if (g > 255) g = 255;
    if (b < 0) b = 0; else if (b > 255) b = 255;
    return ((uint32_t)a << 24u) | ((uint32_t)r << 16u) | ((uint32_t)g << 8u) | (uint32_t)b;
}

GEN_INLINE float gen_ui_sdf_rrect(float px, float py, float cx, float cy, float hx, float hy, float r) {
    float dx = fabsf(px - cx) - hx;
    float dy = fabsf(py - cy) - hy;
    float qx = dx > 0.0f ? dx : 0.0f;
    float qy = dy > 0.0f ? dy : 0.0f;
    float m = dx > dy ? dx : dy;
    return sqrtf(qx * qx + qy * qy) + (m < 0.0f ? m : 0.0f) - r;
}

GEN_INLINE float gen_ui_soft_falloff(float d, float blur) {
    float s = (d + blur * 0.35f) / (blur * 1.65f);
    if (s <= 0.0f) return 1.0f;
    if (s >= 1.0f) return 0.0f;
    float inv = 1.0f - s;
    float u = s * 2.5f;
    return (inv * inv) / (1.0f + u * u);
}

GEN_INLINE float gen_ui_inset_falloff(float t) {
    if (t <= 0.0f) return 1.0f;
    if (t >= 1.0f) return 0.0f;
    float inv = 1.0f - t;
    float u = t * 1.75f;
    return (inv * inv) / (1.0f + u * u);
}

GEN_INLINE float gen_ui_edge_light_dot(float px, float py, float cx, float cy, float hx, float hy) {
    float ax = px - cx;
    float ay = py - cy;
    float clx = ax < -hx ? -hx : (ax > hx ? hx : ax);
    float cly = ay < -hy ? -hy : (ay > hy ? hy : ay);
    float vx = ax - clx;
    float vy = ay - cly;
    float len2 = vx * vx + vy * vy;
    float nx, ny;
    if (len2 > 1e-6f) {
        float inv_l = 1.0f / sqrtf(len2);
        nx = vx * inv_l;
        ny = vy * inv_l;
    } else {
        float dx = fabsf(ax) - hx;
        float dy = fabsf(ay) - hy;
        if (dx > dy) { nx = ax >= 0.0f ? 1.0f : -1.0f; ny = 0.0f; }
        else         { nx = 0.0f; ny = ay >= 0.0f ? 1.0f : -1.0f; }
    }
    return -(nx + ny) * 0.70710678f;
}

GEN_INLINE uint32_t gen_ui_mul_rgb(uint32_t col, float mr, float mg, float mb) {
    int32_t a = (int32_t)((col >> 24u) & 0xFFu);
    int32_t r = (int32_t)((float)((col >> 16u) & 0xFFu) * mr + 0.5f);
    int32_t g = (int32_t)((float)((col >> 8u) & 0xFFu) * mg + 0.5f);
    int32_t b = (int32_t)((float)(col & 0xFFu) * mb + 0.5f);
    if (r < 0) r = 0; else if (r > 255) r = 255;
    if (g < 0) g = 0; else if (g > 255) g = 255;
    if (b < 0) b = 0; else if (b > 255) b = 255;
    return ((uint32_t)a << 24u) | ((uint32_t)r << 16u) | ((uint32_t)g << 8u) | (uint32_t)b;
}

GEN_INLINE uint32_t gen_ui_lerp_rgb(uint32_t c0, uint32_t c1, float t) {
    if (t <= 0.0f) return c0;
    if (t >= 1.0f) return c1;
    float inv = 1.0f - t;
    uint32_t a = (uint32_t)((float)((c0 >> 24u) & 0xFFu) * inv + (float)((c1 >> 24u) & 0xFFu) * t + 0.5f);
    uint32_t r = (uint32_t)((float)((c0 >> 16u) & 0xFFu) * inv + (float)((c1 >> 16u) & 0xFFu) * t + 0.5f);
    uint32_t g = (uint32_t)((float)((c0 >> 8u) & 0xFFu) * inv + (float)((c1 >> 8u) & 0xFFu) * t + 0.5f);
    uint32_t b = (uint32_t)((float)(c0 & 0xFFu) * inv + (float)(c1 & 0xFFu) * t + 0.5f);
    return (a << 24u) | (r << 16u) | (g << 8u) | b;
}

/* CSS linear-gradient parameter t in [0,1] for angle in degrees (135 = TL->BR diagonal) */
GEN_INLINE void gen_ui_grad_dir(float angle_deg, float* out_gx, float* out_gy) {
    float rad = angle_deg * 0.0174532925f;
    *out_gx = sinf(rad);
    *out_gy = -cosf(rad);
}

GEN_INLINE float gen_ui_grad_t(float fx, float fy, float cx, float cy, float inv_w, float inv_h, float gx, float gy) {
    float nx = (fx - cx) * inv_w; /* -0.5 .. +0.5 */
    float ny = (fy - cy) * inv_h; /* -0.5 .. +0.5 */
    float span = fabsf(gx) + fabsf(gy);
    if (span < 0.001f) span = 1.0f;
    float t = 0.5f + (nx * gx + ny * gy) / span;
    if (t < 0.0f) t = 0.0f;
    if (t > 1.0f) t = 1.0f;
    return t;
}

/* Fast O(1) sliding-window separable 2-pass box blur behind translucent frosted-glass panels */
static void gen_ui_apply_backdrop_blur(
    uint32_t* pixels, int32_t fbw, int32_t fbh,
    float x, float y, float w, float h, float radius,
    float blur_px, float clip_x0, float clip_y0, float clip_x1, float clip_y1
) {
    int32_t rad = (int32_t)(blur_px + 0.5f);
    if (rad < 1) return;
    if (rad > 22) rad = 22;

    int32_t x0 = (int32_t)floorf(x);
    int32_t y0 = (int32_t)floorf(y);
    int32_t x1 = (int32_t)ceilf(x + w);
    int32_t y1 = (int32_t)ceilf(y + h);
    int32_t cx0 = (int32_t)floorf(clip_x0);
    int32_t cy0 = (int32_t)floorf(clip_y0);
    int32_t cx1 = (int32_t)ceilf(clip_x1);
    int32_t cy1 = (int32_t)ceilf(clip_y1);
    if (x0 < cx0) x0 = cx0; if (y0 < cy0) y0 = cy0;
    if (x1 > cx1) x1 = cx1; if (y1 > cy1) y1 = cy1;
    if (x0 < 0) x0 = 0; if (y0 < 0) y0 = 0;
    if (x1 > fbw) x1 = fbw; if (y1 > fbh) y1 = fbh;
    int32_t bw = x1 - x0;
    int32_t bh = y1 - y0;
    if (bw <= 1 || bh <= 1) return;

    size_t need = (size_t)bw * (size_t)bh;
    if (need > _gen_ui.blur_cap) {
        free(_gen_ui.blur_tmp_a);
        free(_gen_ui.blur_tmp_b);
        _gen_ui.blur_tmp_a = (uint32_t*)malloc(need * sizeof(uint32_t));
        _gen_ui.blur_tmp_b = (uint32_t*)malloc(need * sizeof(uint32_t));
        _gen_ui.blur_cap = (_gen_ui.blur_tmp_a && _gen_ui.blur_tmp_b) ? need : 0u;
    }
    if (_gen_ui.blur_cap < need) return;

    uint32_t* bufA = _gen_ui.blur_tmp_a;
    uint32_t* bufB = _gen_ui.blur_tmp_b;
    for (int32_t ry = 0; ry < bh; ++ry) {
        memcpy(bufA + (size_t)ry * (size_t)bw, pixels + (size_t)(y0 + ry) * (size_t)fbw + (size_t)x0, (size_t)bw * sizeof(uint32_t));
    }

    int32_t win = rad * 2 + 1;
    for (int pass = 0; pass < 2; ++pass) {
        /* Horizontal pass: bufA -> bufB */
        for (int32_t ry = 0; ry < bh; ++ry) {
            const uint32_t* src = bufA + (size_t)ry * (size_t)bw;
            uint32_t* dst = bufB + (size_t)ry * (size_t)bw;
            int32_t sr = 0, sg = 0, sb = 0;
            for (int32_t k = -rad; k <= rad; ++k) {
                int32_t sx = k < 0 ? 0 : (k >= bw ? bw - 1 : k);
                uint32_t p = src[sx];
                sr += (int32_t)((p >> 16u) & 0xFFu);
                sg += (int32_t)((p >> 8u) & 0xFFu);
                sb += (int32_t)(p & 0xFFu);
            }
            for (int32_t rx = 0; rx < bw; ++rx) {
                dst[rx] = 0xFF000000u | ((uint32_t)(sr / win) << 16u) | ((uint32_t)(sg / win) << 8u) | (uint32_t)(sb / win);
                int32_t ox = rx - rad; if (ox < 0) ox = 0;
                int32_t nx = rx + rad + 1; if (nx >= bw) nx = bw - 1;
                uint32_t po = src[ox], pn = src[nx];
                sr += (int32_t)((pn >> 16u) & 0xFFu) - (int32_t)((po >> 16u) & 0xFFu);
                sg += (int32_t)((pn >> 8u) & 0xFFu) - (int32_t)((po >> 8u) & 0xFFu);
                sb += (int32_t)(pn & 0xFFu) - (int32_t)(po & 0xFFu);
            }
        }
        /* Vertical pass: bufB -> bufA */
        for (int32_t rx = 0; rx < bw; ++rx) {
            int32_t sr = 0, sg = 0, sb = 0;
            for (int32_t k = -rad; k <= rad; ++k) {
                int32_t sy = k < 0 ? 0 : (k >= bh ? bh - 1 : k);
                uint32_t p = bufB[(size_t)sy * (size_t)bw + (size_t)rx];
                sr += (int32_t)((p >> 16u) & 0xFFu);
                sg += (int32_t)((p >> 8u) & 0xFFu);
                sb += (int32_t)(p & 0xFFu);
            }
            for (int32_t ry = 0; ry < bh; ++ry) {
                bufA[(size_t)ry * (size_t)bw + (size_t)rx] =
                    0xFF000000u | ((uint32_t)(sr / win) << 16u) | ((uint32_t)(sg / win) << 8u) | (uint32_t)(sb / win);
                int32_t oy = ry - rad; if (oy < 0) oy = 0;
                int32_t ny = ry + rad + 1; if (ny >= bh) ny = bh - 1;
                uint32_t po = bufB[(size_t)oy * (size_t)bw + (size_t)rx];
                uint32_t pn = bufB[(size_t)ny * (size_t)bw + (size_t)rx];
                sr += (int32_t)((pn >> 16u) & 0xFFu) - (int32_t)((po >> 16u) & 0xFFu);
                sg += (int32_t)((pn >> 8u) & 0xFFu) - (int32_t)((po >> 8u) & 0xFFu);
                sb += (int32_t)(pn & 0xFFu) - (int32_t)(po & 0xFFu);
            }
        }
    }

    /* Composite blurred backdrop strictly inside rounded-rect SDF silhouette */
    float max_r = (w < h ? w : h) * 0.5f;
    if (radius > max_r) radius = max_r;
    if (radius < 0.0f) radius = 0.0f;
    float cx = x + w * 0.5f, cy = y + h * 0.5f;
    float hx = w * 0.5f - radius, hy = h * 0.5f - radius;
    for (int32_t ry = 0; ry < bh; ++ry) {
        uint32_t* dst = pixels + (size_t)(y0 + ry) * (size_t)fbw + (size_t)x0;
        const uint32_t* src = bufA + (size_t)ry * (size_t)bw;
        float fy = (float)(y0 + ry) + 0.5f;
        for (int32_t rx = 0; rx < bw; ++rx) {
            float fx = (float)(x0 + rx) + 0.5f;
            float dist = gen_ui_sdf_rrect(fx, fy, cx, cy, hx, hy, radius);
            float cov = 0.5f - dist;
            if (cov <= 0.0f) continue;
            if (cov >= 1.0f) dst[rx] = src[rx];
            else dst[rx] = gen_ui_blend_px(dst[rx], src[rx], cov);
        }
    }
}

/* Custom CSS box-shadow pass (`shadow_x`, `shadow_y`, `shadow_blur`, `shadow_color`) */
static void gen_ui_raster_custom_shadow(
    uint32_t* pixels, int32_t fbw, int32_t fbh,
    float x, float y, float w, float h, float radius,
    float sx, float sy, float sblur, uint32_t scol, float opacity,
    float clip_x0, float clip_y0, float clip_x1, float clip_y1
) {
    if (sblur <= 0.5f || (scol & 0xFF000000u) == 0u || opacity <= 0.002f) return;
    float max_r = (w < h ? w : h) * 0.5f;
    if (radius > max_r) radius = max_r;
    if (radius < 0.0f) radius = 0.0f;

    float cx = x + w * 0.5f, cy = y + h * 0.5f;
    float hx = w * 0.5f - radius, hy = h * 0.5f - radius;
    int32_t pad = (int32_t)ceilf(sblur * 1.4f) + 2;
    int32_t x0 = (int32_t)floorf(x + (sx < 0.0f ? sx : 0.0f)) - pad;
    int32_t y0 = (int32_t)floorf(y + (sy < 0.0f ? sy : 0.0f)) - pad;
    int32_t x1 = (int32_t)ceilf(x + w + (sx > 0.0f ? sx : 0.0f)) + pad;
    int32_t y1 = (int32_t)ceilf(y + h + (sy > 0.0f ? sy : 0.0f)) + pad;
    int32_t cx0 = (int32_t)floorf(clip_x0), cy0 = (int32_t)floorf(clip_y0);
    int32_t cx1 = (int32_t)ceilf(clip_x1), cy1 = (int32_t)ceilf(clip_y1);
    if (x0 < cx0) x0 = cx0; if (y0 < cy0) y0 = cy0;
    if (x1 > cx1) x1 = cx1; if (y1 > cy1) y1 = cy1;
    if (x0 < 0) x0 = 0; if (y0 < 0) y0 = 0;
    if (x1 > fbw) x1 = fbw; if (y1 > fbh) y1 = fbh;
    if (x0 >= x1 || y0 >= y1) return;

    uint32_t eff_scol = gen_ui_apply_opacity(scol, opacity);
    for (int32_t py = y0; py < y1; ++py) {
        uint32_t* row = pixels + (size_t)py * (size_t)fbw;
        float fy = (float)py + 0.5f;
        for (int32_t px = x0; px < x1; ++px) {
            float fx = (float)px + 0.5f;
            float dist = gen_ui_sdf_rrect(fx, fy, cx, cy, hx, hy, radius);
            float body_cov = 0.5f - dist;
            if (body_cov >= 1.0f) continue;
            float out_w = body_cov > 0.0f ? (1.0f - body_cov) : 1.0f;
            float d_sh = gen_ui_sdf_rrect(fx, fy, cx + sx, cy + sy, hx, hy, radius);
            float a = gen_ui_soft_falloff(d_sh, sblur) * out_w;
            if (a > 0.002f) row[px] = gen_ui_blend_px(row[px], eff_scol, a);
        }
    }
}

/* Per-side border helper (used when border_t/r/b/l differ or only specific sides are enabled) */
GEN_INLINE uint32_t gen_ui_apply_side_borders(
    uint32_t cur, float fx, float fy, float x, float y, float w, float h,
    float outer_cov, uint8_t bmask, float bt, float br, float bb, float bl, uint32_t bcol
) {
    float max_cov = 0.0f;
    if ((bmask & 1u) && bt > 0.0f) {
        float c = 0.5f + bt - (fy - y);
        if (c > max_cov) max_cov = c;
    }
    if ((bmask & 2u) && br > 0.0f) {
        float c = 0.5f + br - ((x + w) - fx);
        if (c > max_cov) max_cov = c;
    }
    if ((bmask & 4u) && bb > 0.0f) {
        float c = 0.5f + bb - ((y + h) - fy);
        if (c > max_cov) max_cov = c;
    }
    if ((bmask & 8u) && bl > 0.0f) {
        float c = 0.5f + bl - (fx - x);
        if (c > max_cov) max_cov = c;
    }
    if (max_cov > 0.0f) {
        if (max_cov > 1.0f) max_cov = 1.0f;
        cur = gen_ui_blend_px(cur, bcol, max_cov * outer_cov);
    }
    return cur;
}

static void gen_ui_raster_rounded_rect_clipped(
    uint32_t* pixels, int32_t fbw, int32_t fbh,
    float x, float y, float w, float h,
    float radius, uint32_t bg, uint32_t bg2, float grad_angle,
    uint8_t bmask, float bt, float br, float bb, float bl, uint32_t bcol, float opacity,
    float clip_x0, float clip_y0, float clip_x1, float clip_y1
) {
    if (w <= 0.5f || h <= 0.5f || opacity <= 0.002f) return;
    float max_r = (w < h ? w : h) * 0.5f;
    if (radius > max_r) radius = max_r;
    if (radius < 0.0f) radius = 0.0f;

    int32_t x0 = (int32_t)floorf(x), y0 = (int32_t)floorf(y);
    int32_t x1 = (int32_t)ceilf(x + w), y1 = (int32_t)ceilf(y + h);
    int32_t cx0 = (int32_t)floorf(clip_x0), cy0 = (int32_t)floorf(clip_y0);
    int32_t cx1 = (int32_t)ceilf(clip_x1), cy1 = (int32_t)ceilf(clip_y1);
    if (x0 < cx0) x0 = cx0; if (y0 < cy0) y0 = cy0;
    if (x1 > cx1) x1 = cx1; if (y1 > cy1) y1 = cy1;
    if (x0 < 0) x0 = 0; if (y0 < 0) y0 = 0;
    if (x1 > fbw) x1 = fbw; if (y1 > fbh) y1 = fbh;
    if (x0 >= x1 || y0 >= y1) return;

    bg = gen_ui_apply_opacity(bg, opacity);
    bg2 = gen_ui_apply_opacity(bg2, opacity);
    bcol = gen_ui_apply_opacity(bcol, opacity);

    float cx = x + w * 0.5f, cy = y + h * 0.5f;
    float hx = w * 0.5f - radius, hy = h * 0.5f - radius;
    bool has_bg = (bg & 0xFF000000u) != 0u;
    bool has_grad = has_bg && ((bg2 & 0xFF000000u) != 0u) && (bg2 != bg);
    bool opaque_bg = ((bg >> 24u) & 0xFFu) == 0xFFu && !has_grad;
    bool has_border = (bmask != 0u) && ((bcol & 0xFF000000u) != 0u);
    bool uniform_border = has_border && (bmask == 0x0Fu) && (bt > 0.0f) && (bt == br) && (bt == bb) && (bt == bl);
    float max_bw = bt > br ? bt : br;
    if (bb > max_bw) max_bw = bb;
    if (bl > max_bw) max_bw = bl;
    int32_t pad_in = (int32_t)ceilf(radius + max_bw) + 2;
    int32_t ix0 = (int32_t)floorf(x) + pad_in;
    int32_t ix1 = (int32_t)ceilf(x + w) - pad_in;
    int32_t iy0 = (int32_t)floorf(y) + pad_in;
    int32_t iy1 = (int32_t)ceilf(y + h) - pad_in;
    if (ix0 < x0) ix0 = x0; if (ix1 > x1) ix1 = x1;
    if (iy0 < y0) iy0 = y0; if (iy1 > y1) iy1 = y1;
    uint32_t solid_bg = 0xFF000000u | (bg & 0x00FFFFFFu);
    float inv_w = 1.0f / (w > 1.0f ? w : 1.0f);
    float inv_h = 1.0f / (h > 1.0f ? h : 1.0f);
    float gx = 0.7071f, gy = 0.7071f;
    if (has_grad) gen_ui_grad_dir(grad_angle, &gx, &gy);

    for (int32_t py = y0; py < y1; ++py) {
        uint32_t* row = pixels + (size_t)py * (size_t)fbw;
        bool in_mid_y = (py >= iy0 && py < iy1);
        float fy = (float)py + 0.5f;
        float dy_c = fabsf(fy - cy) - hy;
        float qy_pos = dy_c > 0.0f ? dy_c : 0.0f;

        for (int32_t px = x0; px < x1; ++px) {
            if (in_mid_y && px == ix0 && ix0 < ix1 && opaque_bg) {
                for (int32_t k = ix0; k < ix1; ++k) row[k] = solid_bg;
                px = ix1 - 1;
                continue;
            }
            float fx = (float)px + 0.5f;
            float dx_c = fabsf(fx - cx) - hx;
            float qx_pos = dx_c > 0.0f ? dx_c : 0.0f;
            float out_d = sqrtf(qx_pos * qx_pos + qy_pos * qy_pos);
            float max_q = dx_c > dy_c ? dx_c : dy_c;
            float in_d = max_q < 0.0f ? max_q : 0.0f;
            float dist = out_d + in_d - radius;

            float outer_cov = 0.5f - dist;
            if (outer_cov <= 0.0f) continue;
            if (outer_cov > 1.0f) outer_cov = 1.0f;

            uint32_t cur = row[px];
            uint32_t fill_c = bg;
            if (has_grad) {
                float gt = gen_ui_grad_t(fx, fy, cx, cy, inv_w, inv_h, gx, gy);
                fill_c = gen_ui_lerp_rgb(bg, bg2, gt);
            }
            if (has_bg) cur = gen_ui_blend_px(cur, fill_c, outer_cov);
            if (uniform_border) {
                float inner_cov = 0.5f - (dist + bt);
                if (inner_cov < 0.0f) inner_cov = 0.0f;
                if (inner_cov > 1.0f) inner_cov = 1.0f;
                float ring_cov = outer_cov - inner_cov;
                if (ring_cov > 0.0f) cur = gen_ui_blend_px(cur, bcol, ring_cov);
            } else if (has_border) {
                cur = gen_ui_apply_side_borders(cur, fx, fy, x, y, w, h, outer_cov, bmask, bt, br, bb, bl, bcol);
            }
            row[px] = cur;
        }
    }
}

/* ---- Subpixel Anti-Aliased 2D SDF Vector Icon Rasterizer (27 Zero-Asset Icons!) ---- */
GEN_INLINE float gen_ui_sdf_seg(float px, float py, float ax, float ay, float bx, float by) {
    float pax = px - ax, pay = py - ay;
    float bax = bx - ax, bay = by - ay;
    float den = bax * bax + bay * bay;
    float h = den > 1e-6f ? (pax * bax + pay * bay) / den : 0.0f;
    if (h < 0.0f) h = 0.0f;
    if (h > 1.0f) h = 1.0f;
    float dx = pax - bax * h;
    float dy = pay - bay * h;
    return sqrtf(dx * dx + dy * dy);
}

GEN_INLINE float gen_ui_minf(float a, float b) { return a < b ? a : b; }
GEN_INLINE float gen_ui_maxf(float a, float b) { return a > b ? a : b; }

static void gen_ui_raster_icon(
    uint32_t* pixels, int32_t fbw, int32_t fbh,
    float x, float y, float sz, uint8_t icon_id, uint32_t col, float opacity,
    float clip_x0, float clip_y0, float clip_x1, float clip_y1
) {
    col = gen_ui_apply_opacity(col, opacity);
    if (icon_id == GEN_ICON_NONE || sz <= 3.0f || (col & 0xFF000000u) == 0u) return;
    int32_t x0 = (int32_t)floorf(x - 1.5f), y0 = (int32_t)floorf(y - 1.5f);
    int32_t x1 = (int32_t)ceilf(x + sz + 1.5f), y1 = (int32_t)ceilf(y + sz + 1.5f);
    int32_t cx0 = (int32_t)floorf(clip_x0), cy0 = (int32_t)floorf(clip_y0);
    int32_t cx1 = (int32_t)ceilf(clip_x1), cy1 = (int32_t)ceilf(clip_y1);
    if (x0 < cx0) x0 = cx0; if (y0 < cy0) y0 = cy0;
    if (x1 > cx1) x1 = cx1; if (y1 > cy1) y1 = cy1;
    if (x0 < 0) x0 = 0; if (y0 < 0) y0 = 0;
    if (x1 > fbw) x1 = fbw; if (y1 > fbh) y1 = fbh;
    if (x0 >= x1 || y0 >= y1) return;

    float inv_sz = 1.0f / sz;
    float sw = (sz <= 14.0f ? 1.35f : 1.55f) * 0.5f;

    for (int32_t py = y0; py < y1; ++py) {
        uint32_t* row = pixels + (size_t)py * (size_t)fbw;
        float v = ((float)py + 0.5f - y) * inv_sz;
        for (int32_t px = x0; px < x1; ++px) {
            float u = ((float)px + 0.5f - x) * inv_sz;
            float d = 1e6f;

            if (icon_id == GEN_ICON_SPARKLE) {
                float ax = fabsf(u - 0.46f), ay = fabsf(v - 0.50f);
                float cd = sqrtf((ax - 0.42f) * (ax - 0.42f) + (ay - 0.42f) * (ay - 0.42f));
                float star_in = gen_ui_maxf(gen_ui_maxf(ax, ay) - 0.42f, 0.34f - cd);
                float bx = fabsf(u - 0.84f), by = fabsf(v - 0.22f);
                float tiny = (bx + by) - 0.13f;
                d = gen_ui_minf(star_in, tiny) * sz;
            } else if (icon_id == GEN_ICON_ARROW_UP) {
                float s1 = gen_ui_sdf_seg(u, v, 0.50f, 0.80f, 0.50f, 0.22f);
                float s2 = gen_ui_sdf_seg(u, v, 0.26f, 0.46f, 0.50f, 0.22f);
                float s3 = gen_ui_sdf_seg(u, v, 0.74f, 0.46f, 0.50f, 0.22f);
                d = gen_ui_minf(s1, gen_ui_minf(s2, s3)) * sz - (sw * 1.15f);
            } else if (icon_id == GEN_ICON_CHECK) {
                float s1 = gen_ui_sdf_seg(u, v, 0.18f, 0.53f, 0.41f, 0.76f);
                float s2 = gen_ui_sdf_seg(u, v, 0.41f, 0.76f, 0.83f, 0.28f);
                d = gen_ui_minf(s1, s2) * sz - (sw * 1.05f);
            } else if (icon_id == GEN_ICON_CHECK_CIRCLE) {
                float dx = u - 0.50f, dy = v - 0.50f;
                float ring = fabsf(sqrtf(dx * dx + dy * dy) - 0.41f) * sz - sw;
                float s1 = gen_ui_sdf_seg(u, v, 0.31f, 0.51f, 0.45f, 0.65f);
                float s2 = gen_ui_sdf_seg(u, v, 0.45f, 0.65f, 0.71f, 0.36f);
                d = gen_ui_minf(ring, gen_ui_minf(s1, s2) * sz - sw);
            } else if (icon_id == GEN_ICON_DOT) {
                float dx = u - 0.50f, dy = v - 0.50f;
                d = (sqrtf(dx * dx + dy * dy) - 0.28f) * sz;
            } else if (icon_id == GEN_ICON_SPINNER) {
                float dx = u - 0.50f, dy = v - 0.50f;
                float r = sqrtf(dx * dx + dy * dy);
                float ring = fabsf(r - 0.38f) * sz - sw;
                if (dx > 0.06f && dy < -0.06f) ring = 1e6f;
                float cap = (sqrtf((u - 0.50f) * (u - 0.50f) + (v - 0.12f) * (v - 0.12f)) - 0.08f) * sz;
                d = gen_ui_minf(ring, cap);
            } else if (icon_id == GEN_ICON_PLUS) {
                float s1 = gen_ui_sdf_seg(u, v, 0.50f, 0.20f, 0.50f, 0.80f);
                float s2 = gen_ui_sdf_seg(u, v, 0.20f, 0.50f, 0.80f, 0.50f);
                d = gen_ui_minf(s1, s2) * sz - sw;
            } else if (icon_id == GEN_ICON_CHEVRON_DOWN) {
                float s1 = gen_ui_sdf_seg(u, v, 0.24f, 0.38f, 0.50f, 0.64f);
                float s2 = gen_ui_sdf_seg(u, v, 0.50f, 0.64f, 0.76f, 0.38f);
                d = gen_ui_minf(s1, s2) * sz - sw;
            } else if (icon_id == GEN_ICON_CHEVRON_RIGHT) {
                float s1 = gen_ui_sdf_seg(u, v, 0.38f, 0.24f, 0.64f, 0.50f);
                float s2 = gen_ui_sdf_seg(u, v, 0.64f, 0.50f, 0.38f, 0.76f);
                d = gen_ui_minf(s1, s2) * sz - sw;
            } else if (icon_id == GEN_ICON_FILE) {
                float s1 = gen_ui_sdf_seg(u, v, 0.22f, 0.14f, 0.58f, 0.14f);
                float s2 = gen_ui_sdf_seg(u, v, 0.58f, 0.14f, 0.78f, 0.34f);
                float s3 = gen_ui_sdf_seg(u, v, 0.78f, 0.34f, 0.78f, 0.86f);
                float s4 = gen_ui_sdf_seg(u, v, 0.78f, 0.86f, 0.22f, 0.86f);
                float s5 = gen_ui_sdf_seg(u, v, 0.22f, 0.86f, 0.22f, 0.14f);
                float s6 = gen_ui_sdf_seg(u, v, 0.58f, 0.14f, 0.58f, 0.34f);
                float s7 = gen_ui_sdf_seg(u, v, 0.58f, 0.34f, 0.78f, 0.34f);
                float m = gen_ui_minf(gen_ui_minf(s1, s2), gen_ui_minf(s3, s4));
                m = gen_ui_minf(m, gen_ui_minf(s5, gen_ui_minf(s6, s7)));
                d = m * sz - sw;
            } else if (icon_id == GEN_ICON_EDIT) {
                float s1 = gen_ui_sdf_seg(u, v, 0.20f, 0.80f, 0.72f, 0.28f);
                float s2 = gen_ui_sdf_seg(u, v, 0.62f, 0.18f, 0.82f, 0.38f);
                float s3 = gen_ui_sdf_seg(u, v, 0.18f, 0.82f, 0.36f, 0.80f);
                float s4 = gen_ui_sdf_seg(u, v, 0.18f, 0.82f, 0.20f, 0.64f);
                d = gen_ui_minf(gen_ui_minf(s1, s2), gen_ui_minf(s3, s4)) * sz - sw;
            } else if (icon_id == GEN_ICON_TERMINAL) {
                float box = fabsf(gen_ui_sdf_rrect(u * sz, v * sz, 0.5f * sz, 0.5f * sz, 0.32f * sz, 0.26f * sz, 0.12f * sz)) - sw;
                float p1 = gen_ui_sdf_seg(u, v, 0.28f, 0.38f, 0.44f, 0.50f);
                float p2 = gen_ui_sdf_seg(u, v, 0.44f, 0.50f, 0.28f, 0.62f);
                float p3 = gen_ui_sdf_seg(u, v, 0.52f, 0.62f, 0.72f, 0.62f);
                d = gen_ui_minf(box, gen_ui_minf(p1, gen_ui_minf(p2, p3)) * sz - sw);
            } else if (icon_id == GEN_ICON_DIFF) {
                float p1 = gen_ui_sdf_seg(u, v, 0.50f, 0.18f, 0.50f, 0.54f);
                float p2 = gen_ui_sdf_seg(u, v, 0.30f, 0.36f, 0.70f, 0.36f);
                float p3 = gen_ui_sdf_seg(u, v, 0.30f, 0.76f, 0.70f, 0.76f);
                d = gen_ui_minf(p1, gen_ui_minf(p2, p3)) * sz - sw;
            } else if (icon_id == GEN_ICON_LAYERS) {
                float a1 = gen_ui_sdf_seg(u, v, 0.50f, 0.16f, 0.84f, 0.36f);
                float a2 = gen_ui_sdf_seg(u, v, 0.84f, 0.36f, 0.50f, 0.56f);
                float a3 = gen_ui_sdf_seg(u, v, 0.50f, 0.56f, 0.16f, 0.36f);
                float a4 = gen_ui_sdf_seg(u, v, 0.16f, 0.36f, 0.50f, 0.16f);
                float b1 = gen_ui_sdf_seg(u, v, 0.16f, 0.60f, 0.50f, 0.80f);
                float b2 = gen_ui_sdf_seg(u, v, 0.50f, 0.80f, 0.84f, 0.60f);
                float m = gen_ui_minf(gen_ui_minf(a1, a2), gen_ui_minf(a3, a4));
                d = gen_ui_minf(m, gen_ui_minf(b1, b2)) * sz - sw;
            } else if (icon_id == GEN_ICON_PAPERCLIP) {
                float l1 = gen_ui_sdf_seg(u, v, 0.34f, 0.28f, 0.34f, 0.68f);
                float l2 = gen_ui_sdf_seg(u, v, 0.66f, 0.24f, 0.66f, 0.68f);
                float l3 = gen_ui_sdf_seg(u, v, 0.46f, 0.30f, 0.46f, 0.62f);
                float l4 = gen_ui_sdf_seg(u, v, 0.56f, 0.30f, 0.56f, 0.60f);
                float b_arc = 1e6f, t_arc = 1e6f, i_arc = 1e6f;
                if (v >= 0.68f) { float dx = u - 0.50f, dy = v - 0.68f; b_arc = fabsf(sqrtf(dx * dx + dy * dy) - 0.16f); }
                if (v <= 0.26f) { float dx = u - 0.50f, dy = v - 0.26f; t_arc = fabsf(sqrtf(dx * dx + dy * dy) - 0.16f); }
                if (v >= 0.60f) { float dx = u - 0.51f, dy = v - 0.60f; i_arc = fabsf(sqrtf(dx * dx + dy * dy) - 0.05f); }
                float m = gen_ui_minf(gen_ui_minf(l1, l2), gen_ui_minf(l3, l4));
                m = gen_ui_minf(m, gen_ui_minf(b_arc, gen_ui_minf(t_arc, i_arc)));
                d = m * sz - sw;
            } else if (icon_id == GEN_ICON_SUN) {
                float dx = u - 0.50f, dy = v - 0.50f;
                float c = fabsf(sqrtf(dx * dx + dy * dy) - 0.20f) * sz - sw;
                float r1 = gen_ui_sdf_seg(u, v, 0.50f, 0.10f, 0.50f, 0.18f);
                float r2 = gen_ui_sdf_seg(u, v, 0.50f, 0.82f, 0.50f, 0.90f);
                float r3 = gen_ui_sdf_seg(u, v, 0.10f, 0.50f, 0.18f, 0.50f);
                float r4 = gen_ui_sdf_seg(u, v, 0.82f, 0.50f, 0.90f, 0.50f);
                float r5 = gen_ui_sdf_seg(u, v, 0.22f, 0.22f, 0.28f, 0.28f);
                float r6 = gen_ui_sdf_seg(u, v, 0.72f, 0.72f, 0.78f, 0.78f);
                float r7 = gen_ui_sdf_seg(u, v, 0.78f, 0.22f, 0.72f, 0.28f);
                float r8 = gen_ui_sdf_seg(u, v, 0.28f, 0.72f, 0.22f, 0.78f);
                float m1 = gen_ui_minf(gen_ui_minf(r1, r2), gen_ui_minf(r3, r4));
                float m2 = gen_ui_minf(gen_ui_minf(r5, r6), gen_ui_minf(r7, r8));
                d = gen_ui_minf(c, gen_ui_minf(m1, m2) * sz - sw);
            } else if (icon_id == GEN_ICON_MOON) {
                float c1 = (sqrtf((u - 0.52f) * (u - 0.52f) + (v - 0.52f) * (v - 0.52f)) - 0.34f);
                float c2 = (sqrtf((u - 0.65f) * (u - 0.65f) + (v - 0.40f) * (v - 0.40f)) - 0.28f);
                d = gen_ui_maxf(c1, -c2) * sz;
            } else if (icon_id == GEN_ICON_SIDEBAR) {
                float box = fabsf(gen_ui_sdf_rrect(u * sz, v * sz, 0.5f * sz, 0.5f * sz, 0.30f * sz, 0.26f * sz, 0.12f * sz)) - sw;
                float div = gen_ui_sdf_seg(u, v, 0.64f, 0.18f, 0.64f, 0.82f) * sz - sw;
                d = gen_ui_minf(box, div);
            } else if (icon_id == GEN_ICON_GEODESIC) {
                float e0 = gen_ui_sdf_seg(u, v, 0.500f, 0.090f, 0.855f, 0.295f);
                float e1 = gen_ui_sdf_seg(u, v, 0.855f, 0.295f, 0.855f, 0.705f);
                float e2 = gen_ui_sdf_seg(u, v, 0.855f, 0.705f, 0.500f, 0.910f);
                float e3 = gen_ui_sdf_seg(u, v, 0.500f, 0.910f, 0.145f, 0.705f);
                float e4 = gen_ui_sdf_seg(u, v, 0.145f, 0.705f, 0.145f, 0.295f);
                float e5 = gen_ui_sdf_seg(u, v, 0.145f, 0.295f, 0.500f, 0.090f);
                float t0 = gen_ui_sdf_seg(u, v, 0.500f, 0.265f, 0.705f, 0.620f);
                float t1 = gen_ui_sdf_seg(u, v, 0.705f, 0.620f, 0.295f, 0.620f);
                float t2 = gen_ui_sdf_seg(u, v, 0.295f, 0.620f, 0.500f, 0.265f);
                float s0 = gen_ui_sdf_seg(u, v, 0.500f, 0.090f, 0.500f, 0.265f);
                float s1 = gen_ui_sdf_seg(u, v, 0.855f, 0.705f, 0.705f, 0.620f);
                float s2 = gen_ui_sdf_seg(u, v, 0.145f, 0.705f, 0.295f, 0.620f);
                float m_hex = gen_ui_minf(gen_ui_minf(gen_ui_minf(e0, e1), gen_ui_minf(e2, e3)), gen_ui_minf(e4, e5));
                float m_tri = gen_ui_minf(t0, gen_ui_minf(t1, t2));
                float m_str = gen_ui_minf(s0, gen_ui_minf(s1, s2));
                float wire = gen_ui_minf(m_hex, gen_ui_minf(m_tri, m_str)) * sz - (sw * 0.92f);
                float cx_d = u - 0.500f, cy_d = v - 0.500f;
                float core = (sqrtf(cx_d * cx_d + cy_d * cy_d) - 0.088f) * sz;
                d = gen_ui_minf(wire, core);
            } else if (icon_id == GEN_ICON_SEARCH) {
                float dx = u - 0.43f, dy = v - 0.43f;
                float ring = fabsf(sqrtf(dx * dx + dy * dy) - 0.27f) * sz - sw;
                float handle = gen_ui_sdf_seg(u, v, 0.63f, 0.63f, 0.84f, 0.84f) * sz - (sw * 1.15f);
                d = gen_ui_minf(ring, handle);
            } else if (icon_id == GEN_ICON_BELL) {
                float dx = u - 0.50f, dy = v - 0.44f;
                float dome = (v <= 0.66f) ? (fabsf(sqrtf(dx * dx + dy * dy) - 0.24f)) : 1e6f;
                float base = gen_ui_sdf_seg(u, v, 0.20f, 0.68f, 0.80f, 0.68f);
                float lside = gen_ui_sdf_seg(u, v, 0.26f, 0.44f, 0.22f, 0.68f);
                float rside = gen_ui_sdf_seg(u, v, 0.74f, 0.44f, 0.78f, 0.68f);
                float clapper = sqrtf((u - 0.50f) * (u - 0.50f) + (v - 0.80f) * (v - 0.80f)) - 0.06f;
                d = gen_ui_minf(gen_ui_minf(gen_ui_minf(dome, base), gen_ui_minf(lside, rside)) * sz - sw, clapper * sz);
            } else if (icon_id == GEN_ICON_SETTINGS) {
                float dx = u - 0.50f, dy = v - 0.50f;
                float r = sqrtf(dx * dx + dy * dy);
                float inner = fabsf(r - 0.16f) * sz - sw;
                float outer = fabsf(r - 0.34f) * sz - sw;
                float r1 = gen_ui_sdf_seg(u, v, 0.50f, 0.08f, 0.50f, 0.16f);
                float r2 = gen_ui_sdf_seg(u, v, 0.50f, 0.84f, 0.50f, 0.92f);
                float r3 = gen_ui_sdf_seg(u, v, 0.08f, 0.50f, 0.16f, 0.50f);
                float r4 = gen_ui_sdf_seg(u, v, 0.84f, 0.50f, 0.92f, 0.50f);
                d = gen_ui_minf(gen_ui_minf(inner, outer), gen_ui_minf(gen_ui_minf(r1, r2), gen_ui_minf(r3, r4)) * sz - sw);
            } else if (icon_id == GEN_ICON_CLOSE) {
                float s1 = gen_ui_sdf_seg(u, v, 0.24f, 0.24f, 0.76f, 0.76f);
                float s2 = gen_ui_sdf_seg(u, v, 0.76f, 0.24f, 0.24f, 0.76f);
                d = gen_ui_minf(s1, s2) * sz - sw;
            } else if (icon_id == GEN_ICON_SLIDERS) {
                float l1 = gen_ui_sdf_seg(u, v, 0.16f, 0.28f, 0.84f, 0.28f);
                float l2 = gen_ui_sdf_seg(u, v, 0.16f, 0.52f, 0.84f, 0.52f);
                float l3 = gen_ui_sdf_seg(u, v, 0.16f, 0.76f, 0.84f, 0.76f);
                float k1 = sqrtf((u - 0.36f) * (u - 0.36f) + (v - 0.28f) * (v - 0.28f)) - 0.09f;
                float k2 = sqrtf((u - 0.66f) * (u - 0.66f) + (v - 0.52f) * (v - 0.52f)) - 0.09f;
                float k3 = sqrtf((u - 0.44f) * (u - 0.44f) + (v - 0.76f) * (v - 0.76f)) - 0.09f;
                d = gen_ui_minf(gen_ui_minf(l1, gen_ui_minf(l2, l3)) * sz - sw, gen_ui_minf(k1, gen_ui_minf(k2, k3)) * sz);
            } else if (icon_id == GEN_ICON_GRID) {
                float b1 = fabsf(gen_ui_sdf_rrect(u * sz, v * sz, 0.30f * sz, 0.30f * sz, 0.10f * sz, 0.10f * sz, 0.05f * sz)) - sw;
                float b2 = fabsf(gen_ui_sdf_rrect(u * sz, v * sz, 0.70f * sz, 0.30f * sz, 0.10f * sz, 0.10f * sz, 0.05f * sz)) - sw;
                float b3 = fabsf(gen_ui_sdf_rrect(u * sz, v * sz, 0.30f * sz, 0.70f * sz, 0.10f * sz, 0.10f * sz, 0.05f * sz)) - sw;
                float b4 = fabsf(gen_ui_sdf_rrect(u * sz, v * sz, 0.70f * sz, 0.70f * sz, 0.10f * sz, 0.10f * sz, 0.05f * sz)) - sw;
                d = gen_ui_minf(gen_ui_minf(b1, b2), gen_ui_minf(b3, b4));
            } else if (icon_id == GEN_ICON_INFO) {
                float dx = u - 0.50f, dy = v - 0.50f;
                float ring = fabsf(sqrtf(dx * dx + dy * dy) - 0.40f) * sz - sw;
                float dot = (sqrtf((u - 0.50f) * (u - 0.50f) + (v - 0.31f) * (v - 0.31f)) - 0.06f) * sz;
                float stem = gen_ui_sdf_seg(u, v, 0.50f, 0.46f, 0.50f, 0.71f) * sz - sw;
                d = gen_ui_minf(ring, gen_ui_minf(dot, stem));
            } else if (icon_id == GEN_ICON_WARNING) {
                float e1 = gen_ui_sdf_seg(u, v, 0.50f, 0.14f, 0.86f, 0.82f);
                float e2 = gen_ui_sdf_seg(u, v, 0.86f, 0.82f, 0.14f, 0.82f);
                float e3 = gen_ui_sdf_seg(u, v, 0.14f, 0.82f, 0.50f, 0.14f);
                float stem = gen_ui_sdf_seg(u, v, 0.50f, 0.38f, 0.50f, 0.58f);
                float dot = (sqrtf((u - 0.50f) * (u - 0.50f) + (v - 0.70f) * (v - 0.70f)) - 0.055f) * sz;
                d = gen_ui_minf(gen_ui_minf(gen_ui_minf(e1, e2), gen_ui_minf(e3, stem)) * sz - sw, dot);
            }

            float cov = 0.5f - d;
            if (cov > 0.0f) {
                if (cov > 1.0f) cov = 1.0f;
                row[px] = gen_ui_blend_px(row[px], col, cov);
            }
        }
    }
}

/* Adaptive Plush Crystalline Soft-Neumorphic / Dark Obsidian SDF Surface Rasterizer */
static void gen_ui_raster_neumorphic_rect(
    uint32_t* pixels, int32_t fbw, int32_t fbh,
    float x, float y, float w, float h,
    float radius, uint32_t bg, uint32_t bg2, float grad_angle,
    uint8_t bmask, float bt, float br, float bb, float bl, uint32_t bcol,
    uint8_t elevation, float opacity,
    float clip_x0, float clip_y0, float clip_x1, float clip_y1
) {
    if (elevation == GEN_UI_ELEV_FLAT) {
        gen_ui_raster_rounded_rect_clipped(
            pixels, fbw, fbh, x, y, w, h, radius, bg, bg2, grad_angle,
            bmask, bt, br, bb, bl, bcol, opacity, clip_x0, clip_y0, clip_x1, clip_y1
        );
        return;
    }
    if (w <= 0.5f || h <= 0.5f || opacity <= 0.002f) return;
    float max_r = (w < h ? w : h) * 0.5f;
    if (radius > max_r) radius = max_r;
    if (radius < 0.0f) radius = 0.0f;

    bg = gen_ui_apply_opacity(bg, opacity);
    bg2 = gen_ui_apply_opacity(bg2, opacity);
    bcol = gen_ui_apply_opacity(bcol, opacity);

    float cx = x + w * 0.5f, cy = y + h * 0.5f;
    float hx = w * 0.5f - radius, hy = h * 0.5f - radius;
    bool has_bg = (bg & 0xFF000000u) != 0u;
    bool has_grad = has_bg && ((bg2 & 0xFF000000u) != 0u) && (bg2 != bg);
    bool has_border = (bmask != 0u) && ((bcol & 0xFF000000u) != 0u);
    bool uniform_border = has_border && (bmask == 0x0Fu) && (bt > 0.0f) && (bt == br) && (bt == bb) && (bt == bl);
    float inv_hw = 1.0f / (w * 0.5f + 1.0f);
    float inv_hh = 1.0f / (h * 0.5f + 1.0f);
    float inv_w = 1.0f / (w > 1.0f ? w : 1.0f);
    float inv_h = 1.0f / (h > 1.0f ? h : 1.0f);
    float gx = 0.7071f, gy = 0.7071f;
    if (has_grad) gen_ui_grad_dir(grad_angle, &gx, &gy);

    int32_t cx0_i = (int32_t)floorf(clip_x0), cy0_i = (int32_t)floorf(clip_y0);
    int32_t cx1_i = (int32_t)ceilf(clip_x1), cy1_i = (int32_t)ceilf(clip_y1);

    /* Sample surrounding parent canvas luminance so shadows & highlights adapt seamlessly */
    int32_t sx = (int32_t)cx, sy = (int32_t)cy;
    if (sx < 0) sx = 0; else if (sx >= fbw) sx = fbw - 1;
    if (sy < 0) sy = 0; else if (sy >= fbh) sy = fbh - 1;
    uint32_t env_col = pixels[(size_t)sy * (size_t)fbw + (size_t)sx];
    float env_r = (float)((env_col >> 16u) & 0xFFu) / 255.0f;
    float env_g = (float)((env_col >> 8u) & 0xFFu) / 255.0f;
    float env_b = (float)(env_col & 0xFFu) / 255.0f;
    float env_luma = 0.2126f * env_r + 0.7152f * env_g + 0.0722f * env_b;
    float light_t = (env_luma - 0.38f) / 0.28f;
    if (light_t < 0.0f) light_t = 0.0f;
    if (light_t > 1.0f) light_t = 1.0f;
    bool is_light_env = (light_t > 0.5f);
    uint32_t env_ru = (env_col >> 16u) & 0xFFu;
    uint32_t env_gu = (env_col >> 8u) & 0xFFu;
    uint32_t env_bu = env_col & 0xFFu;
    uint32_t env_max = env_ru > env_gu ? (env_ru > env_bu ? env_ru : env_bu) : (env_gu > env_bu ? env_gu : env_bu);
    uint32_t env_min = env_ru < env_gu ? (env_ru < env_bu ? env_ru : env_bu) : (env_gu < env_bu ? env_gu : env_bu);
    bool is_cosmic_sapphire = (!is_light_env && env_bu > env_ru + 14u && env_gu > env_ru);
    bool is_chromatic_dark = (!is_light_env && !is_cosmic_sapphire && (env_max - env_min) >= 6u);
    bool is_tinted_dark = (is_cosmic_sapphire || is_chromatic_dark);

    uint32_t bg_r = (bg >> 16u) & 0xFFu, bg_g = (bg >> 8u) & 0xFFu, bg_b = bg & 0xFFu;
    uint32_t bg_max = bg_r > bg_g ? (bg_r > bg_b ? bg_r : bg_b) : (bg_g > bg_b ? bg_g : bg_b);
    uint32_t bg_min = bg_r < bg_g ? (bg_r < bg_b ? bg_r : bg_b) : (bg_g < bg_b ? bg_g : bg_b);
    float bg_sat = has_bg ? ((float)(bg_max - bg_min) / 255.0f) : 0.0f;
    bool is_vivid = (bg_sat >= 0.25f);

    if (elevation == GEN_UI_ELEV_INSET) {
        int32_t x0 = (int32_t)floorf(x - 2.0f), y0 = (int32_t)floorf(y - 2.0f);
        int32_t x1 = (int32_t)ceilf(x + w + 2.0f), y1 = (int32_t)ceilf(y + h + 2.0f);
        if (x0 < cx0_i) x0 = cx0_i; if (y0 < cy0_i) y0 = cy0_i;
        if (x1 > cx1_i) x1 = cx1_i; if (y1 > cy1_i) y1 = cy1_i;
        if (x0 < 0) x0 = 0; if (y0 < 0) y0 = 0;
        if (x1 > fbw) x1 = fbw; if (y1 > fbh) y1 = fbh;
        if (x0 >= x1 || y0 >= y1) return;

        float min_dim = w < h ? w : h;
        float dscale = min_dim < 36.0f ? (min_dim / 36.0f) : 1.0f;
        float off_d = 1.8f + 3.6f * dscale, inv_span_d = 1.0f / (off_d * 2.15f);
        float off_l = 1.5f + 2.8f * dscale, inv_span_l = 1.0f / (off_l * 2.15f);

        uint32_t light_in_dark = gen_ui_mul_rgb(env_col, 0.72f, 0.78f, 0.88f);
        uint32_t light_in_rim_d = gen_ui_mul_rgb(env_col, 0.68f, 0.74f, 0.85f);
        uint32_t dark_lip_base = is_cosmic_sapphire ? 0xFF284674u
            : (is_chromatic_dark ? gen_ui_lerp_rgb(gen_ui_mul_rgb(env_col, 2.3f, 2.3f, 2.3f), 0xFFFFFFFFu, 0.08f) : 0xFF344059u);
        uint32_t dark_in_light_base = is_cosmic_sapphire ? 0xFF1F3862u
            : (is_chromatic_dark ? gen_ui_lerp_rgb(gen_ui_mul_rgb(env_col, 2.0f, 2.0f, 2.0f), 0xFFFFFFFFu, 0.05f) : 0xFF2E384Fu);
        uint32_t dark_rim_light_base = is_cosmic_sapphire ? 0xFF3B66A4u
            : (is_chromatic_dark ? gen_ui_lerp_rgb(gen_ui_mul_rgb(env_col, 2.8f, 2.8f, 2.8f), 0xFFFFFFFFu, 0.16f) : 0xFF3E4C6Au);
        uint32_t outer_lip_col = gen_ui_lerp_rgb(dark_lip_base, 0xFFFFFFFFu, light_t);
        float outer_lip_a = ((is_tinted_dark ? 0.34f : 0.48f) * (1.0f - light_t) + 0.70f * light_t) * opacity;
        uint32_t in_dark_col = gen_ui_lerp_rgb(0xFF04060Au, light_in_dark, light_t);
        uint32_t in_light_col = gen_ui_lerp_rgb(dark_in_light_base, 0xFFFFFFFFu, light_t);
        uint32_t rim_dark_col = gen_ui_lerp_rgb(0xFF020306u, light_in_rim_d, light_t);
        uint32_t rim_light_col = gen_ui_lerp_rgb(dark_rim_light_base, 0xFFFFFFFFu, light_t);
        float dark_peak = ((is_tinted_dark ? (0.48f + 0.08f * dscale) : (0.72f + 0.10f * dscale)) * (1.0f - light_t)
                         + (0.28f + 0.10f * dscale) * light_t) * opacity;
        float light_peak = ((is_tinted_dark ? (0.26f + 0.06f * dscale) : (0.44f + 0.08f * dscale)) * (1.0f - light_t)
                          + (0.65f + 0.10f * dscale) * light_t) * opacity;
        float rim_dark_a = ((is_tinted_dark ? 0.38f : 0.52f) * (1.0f - light_t) + 0.28f * light_t) * opacity;
        float rim_light_a = ((is_tinted_dark ? 0.26f : 0.42f) * (1.0f - light_t) + 0.68f * light_t) * opacity;
        uint32_t fallback_floor = gen_ui_apply_opacity(is_light_env ? 0xFFE3ECF9u : 0xFF0F131Bu, opacity);

        for (int32_t py = y0; py < y1; ++py) {
            uint32_t* row = pixels + (size_t)py * (size_t)fbw;
            float fy = (float)py + 0.5f;
            float v_norm = (fy - cy) * inv_hh;
            for (int32_t px = x0; px < x1; ++px) {
                float fx = (float)px + 0.5f;
                float dist = gen_ui_sdf_rrect(fx, fy, cx, cy, hx, hy, radius);
                float outer_cov = 0.5f - dist;
                if (outer_cov < 0.0f) outer_cov = 0.0f;
                if (outer_cov > 1.0f) outer_cov = 1.0f;
                uint32_t cur = row[px];

                if (dist > -0.25f && dist < 1.8f && outer_cov < 1.0f) {
                    float ldot = gen_ui_edge_light_dot(fx, fy, cx, cy, hx, hy);
                    if (ldot < 0.0f) {
                        float out_ring = (1.0f - (dist > 0.0f ? dist : 0.0f) / 1.8f) * (1.0f - outer_cov);
                        cur = gen_ui_blend_px(cur, outer_lip_col, out_ring * (-ldot) * outer_lip_a);
                    }
                }
                if (outer_cov > 0.0f) {
                    float u_norm = (fx - cx) * inv_hw;
                    float grad = (u_norm + v_norm) * 0.5f;
                    uint32_t base_fill = has_grad ? gen_ui_lerp_rgb(bg, bg2, gen_ui_grad_t(fx, fy, cx, cy, inv_w, inv_h, gx, gy)) : bg;
                    uint32_t floor_col = has_bg ? gen_ui_shade_rgb(base_fill, grad * 2.5f) : fallback_floor;
                    cur = gen_ui_blend_px(cur, floor_col, outer_cov);

                    float d_dark = gen_ui_sdf_rrect(fx, fy, cx + off_d, cy + off_d, hx, hy, radius);
                    float t_dark = (off_d - d_dark) * inv_span_d;
                    if (t_dark < 1.0f) {
                        float a_d = gen_ui_inset_falloff(t_dark) * dark_peak * outer_cov;
                        if (a_d > 0.002f) cur = gen_ui_blend_px(cur, in_dark_col, a_d);
                    }
                    float d_light = gen_ui_sdf_rrect(fx, fy, cx - off_l, cy - off_l, hx, hy, radius);
                    float t_light = (off_l - d_light) * inv_span_l;
                    if (t_light < 1.0f) {
                        float a_l = gen_ui_inset_falloff(t_light) * light_peak * outer_cov;
                        if (a_l > 0.002f) cur = gen_ui_blend_px(cur, in_light_col, a_l);
                    }
                    if (dist > -1.8f) {
                        float ring = 1.0f - fabsf(dist + 0.55f) / 1.15f;
                        if (ring > 0.0f) {
                            float ldot = gen_ui_edge_light_dot(fx, fy, cx, cy, hx, hy);
                            if (ldot > 0.0f) cur = gen_ui_blend_px(cur, rim_dark_col, ring * ldot * rim_dark_a * outer_cov);
                            else cur = gen_ui_blend_px(cur, rim_light_col, ring * (-ldot) * rim_light_a * outer_cov);
                        }
                    }
                    if (uniform_border) {
                        float inner_cov = 0.5f - (dist + bt);
                        if (inner_cov < 0.0f) inner_cov = 0.0f;
                        if (inner_cov > 1.0f) inner_cov = 1.0f;
                        float b_ring = outer_cov - inner_cov;
                        if (b_ring > 0.0f) cur = gen_ui_blend_px(cur, bcol, b_ring);
                    } else if (has_border) {
                        cur = gen_ui_apply_side_borders(cur, fx, fy, x, y, w, h, outer_cov, bmask, bt, br, bb, bl, bcol);
                    }
                }
                row[px] = cur;
            }
        }
        return;
    }

    /* Sculpted floating surface: SOFT (4), RAISED (1), or LIFTED (2) */
    bool is_soft = (elevation == GEN_UI_ELEV_SOFT);
    bool is_lifted = (elevation == GEN_UI_ELEV_LIFTED);
    float ds_ox = is_soft ? 1.5f : (is_lifted ? 6.0f : 4.5f);
    float ds_oy = is_soft ? 6.0f : (is_lifted ? 11.0f : 6.5f);
    float ds_blur = is_soft ? 19.0f : (is_lifted ? 25.0f : 18.0f);
    float ds_alpha = is_soft ? 0.52f : (is_lifted ? 0.85f : 0.78f);
    uint32_t ds_col = is_lifted ? 0xFF040509u : 0xFF05070Bu;

    float hl_ox = is_soft ? -2.5f : (is_lifted ? -5.0f : -4.0f);
    float hl_oy = is_soft ? -3.0f : (is_lifted ? -5.0f : -4.0f);
    float hl_blur = is_soft ? 14.0f : (is_lifted ? 17.0f : 14.5f);
    float hl_alpha = is_soft ? 0.24f : (is_lifted ? 0.64f : 0.54f);
    uint32_t hl_col = is_lifted ? 0xFF33405Au : 0xFF2B354Bu;

    float bev_hi = is_soft ? 0.16f : (is_lifted ? 0.20f : 0.14f);
    float bev_lo = is_soft ? 0.18f : (is_lifted ? 0.34f : 0.26f);
    uint32_t bev_hi_col = 0xFFE2EBFFu;
    uint32_t bev_lo_col = 0xFF04060Au;
    float dome = is_soft ? 2.5f : (is_lifted ? 5.5f : 3.8f);

    if (light_t > 0.01f) {
        uint32_t env_sapphire_ds = gen_ui_mul_rgb(env_col, 0.54f, 0.60f, 0.72f);
        uint32_t light_ds_col = env_sapphire_ds;
        float light_ds_a = is_soft ? 0.16f : (is_lifted ? 0.30f : 0.23f);
        float light_hl_a = is_soft ? 0.72f : (is_lifted ? 0.88f : 0.80f);
        float light_bev_hi = is_soft ? 0.88f : (is_lifted ? 0.94f : 0.88f);
        float light_bev_lo = is_soft ? 0.12f : (is_lifted ? 0.22f : 0.16f);
        uint32_t light_bev_lo_col = gen_ui_mul_rgb(env_col, 0.72f, 0.78f, 0.88f);
        float light_dome = is_soft ? 2.5f : (is_lifted ? 5.0f : 3.5f);

        if (is_vivid) {
            uint32_t jewel_ds = gen_ui_mul_rgb(bg, 0.56f, 0.60f, 0.78f);
            light_ds_col = gen_ui_lerp_rgb(env_sapphire_ds, jewel_ds, 0.62f);
            light_ds_a = is_soft ? 0.28f : (is_lifted ? 0.44f : 0.34f);
            light_hl_a = is_soft ? 0.65f : (is_lifted ? 0.82f : 0.72f);
            light_bev_hi = is_lifted ? 0.55f : 0.42f;
            light_bev_lo = 0.18f;
            light_bev_lo_col = gen_ui_mul_rgb(bg, 0.50f, 0.52f, 0.62f);
            light_dome = is_lifted ? 8.0f : 5.5f;
        }
        hl_col = gen_ui_lerp_rgb(hl_col, 0xFFFFFFFFu, light_t);
        hl_alpha = hl_alpha * (1.0f - light_t) + light_hl_a * light_t;
        ds_col = gen_ui_lerp_rgb(ds_col, light_ds_col, light_t);
        ds_alpha = ds_alpha * (1.0f - light_t) + light_ds_a * light_t;
        bev_hi_col = gen_ui_lerp_rgb(bev_hi_col, 0xFFFFFFFFu, light_t);
        bev_lo_col = gen_ui_lerp_rgb(bev_lo_col, light_bev_lo_col, light_t);
        bev_hi = bev_hi * (1.0f - light_t) + light_bev_hi * light_t;
        bev_lo = bev_lo * (1.0f - light_t) + light_bev_lo * light_t;
        dome = dome * (1.0f - light_t) + light_dome * light_t;
    } else if (is_vivid) {
        hl_col = gen_ui_lerp_rgb(bg, 0xFFFFFFFFu, is_lifted ? 0.28f : 0.18f);
        hl_alpha = is_soft ? 0.22f : (is_lifted ? 0.38f : 0.26f);
        ds_col = gen_ui_lerp_rgb(0xFF030610u, gen_ui_mul_rgb(bg, 0.30f, 0.32f, 0.48f), 0.45f);
        ds_alpha = is_lifted ? 0.72f : 0.58f;
        bev_hi_col = 0xFFFFFFFFu;
        bev_hi = is_lifted ? 0.42f : 0.30f;
        dome = is_lifted ? 8.0f : 5.5f;
    } else if (is_cosmic_sapphire) {
        hl_col = is_lifted ? 0xFF284F88u : 0xFF1F3E6Eu;
        hl_alpha = is_soft ? 0.26f : (is_lifted ? 0.46f : 0.36f);
        ds_col = 0xFF030712u;
        ds_alpha = is_soft ? 0.62f : (is_lifted ? 0.80f : 0.70f);
        bev_hi_col = 0xFFB4D7FFu;
        bev_hi = is_soft ? 0.18f : (is_lifted ? 0.28f : 0.22f);
        bev_lo_col = 0xFF020610u;
        bev_lo = 0.22f;
        dome = is_soft ? 2.5f : (is_lifted ? 5.0f : 3.5f);
    } else if (is_chromatic_dark) {
        float lift_m = is_lifted ? 2.65f : 2.20f;
        hl_col = gen_ui_lerp_rgb(gen_ui_mul_rgb(env_col, lift_m, lift_m, lift_m), 0xFFFFFFFFu, 0.08f);
        hl_alpha = is_soft ? 0.24f : (is_lifted ? 0.42f : 0.32f);
        ds_col = gen_ui_mul_rgb(env_col, 0.24f, 0.24f, 0.24f);
        ds_alpha = is_soft ? 0.62f : (is_lifted ? 0.80f : 0.70f);
        bev_hi_col = gen_ui_lerp_rgb(gen_ui_mul_rgb(env_col, 3.0f, 3.0f, 3.0f), 0xFFFFFFFFu, 0.65f);
        bev_hi = is_soft ? 0.18f : (is_lifted ? 0.28f : 0.22f);
        bev_lo_col = gen_ui_mul_rgb(env_col, 0.18f, 0.18f, 0.18f);
        bev_lo = 0.22f;
        dome = is_soft ? 2.5f : (is_lifted ? 5.0f : 3.5f);
    }

    ds_alpha *= opacity;
    hl_alpha *= opacity;
    bev_hi *= opacity;
    bev_lo *= opacity;

    int32_t pad_tl = (int32_t)ceilf(-hl_ox + hl_blur * 1.35f) + 1;
    int32_t pad_br = (int32_t)ceilf((ds_ox > ds_oy ? ds_ox : ds_oy) + ds_blur * 1.35f) + 1;
    int32_t x0 = (int32_t)floorf(x) - pad_tl, y0 = (int32_t)floorf(y) - pad_tl;
    int32_t x1 = (int32_t)ceilf(x + w) + pad_br, y1 = (int32_t)ceilf(y + h) + pad_br;
    if (x0 < cx0_i) x0 = cx0_i; if (y0 < cy0_i) y0 = cy0_i;
    if (x1 > cx1_i) x1 = cx1_i; if (y1 > cy1_i) y1 = cy1_i;
    if (x0 < 0) x0 = 0; if (y0 < 0) y0 = 0;
    if (x1 > fbw) x1 = fbw; if (y1 > fbh) y1 = fbh;
    if (x0 >= x1 || y0 >= y1) return;

    float max_bw = bt > br ? bt : br;
    if (bb > max_bw) max_bw = bb;
    if (bl > max_bw) max_bw = bl;
    bool opaque_bg = ((bg >> 24u) & 0xFFu) == 0xFFu && !has_grad;
    int32_t core_pad = (int32_t)ceilf(radius + max_bw) + 3;
    int32_t ix0 = (int32_t)floorf(x) + core_pad;
    int32_t ix1 = (int32_t)ceilf(x + w) - core_pad;
    int32_t iy0 = (int32_t)floorf(y) + core_pad;
    int32_t iy1 = (int32_t)ceilf(y + h) - core_pad;
    if (ix0 < x0) ix0 = x0; if (ix1 > x1) ix1 = x1;
    if (iy0 < y0) iy0 = y0; if (iy1 > y1) iy1 = y1;
    uint32_t fallback_surf = gen_ui_apply_opacity(is_light_env ? 0xFFF4F8FFu : 0xFF131D34u, opacity);

    for (int32_t py = y0; py < y1; ++py) {
        uint32_t* row = pixels + (size_t)py * (size_t)fbw;
        float fy = (float)py + 0.5f;
        float v_norm = (fy - cy) * inv_hh;
        bool in_mid_y = (py >= iy0 && py < iy1);

        for (int32_t px = x0; px < x1; ++px) {
            if (in_mid_y && px == ix0 && ix0 < ix1 && opaque_bg) {
                for (int32_t k = ix0; k < ix1; ++k) {
                    float u_n = ((float)k + 0.5f - cx) * inv_hw;
                    float g = -(u_n + v_norm) * 0.5f;
                    row[k] = gen_ui_shade_rgb(bg, g * dome);
                }
                px = ix1 - 1;
                continue;
            }
            float fx = (float)px + 0.5f;
            float dist = gen_ui_sdf_rrect(fx, fy, cx, cy, hx, hy, radius);
            float outer_cov = 0.5f - dist;
            if (outer_cov < 0.0f) outer_cov = 0.0f;
            if (outer_cov > 1.0f) outer_cov = 1.0f;
            uint32_t cur = row[px];

            if (outer_cov < 1.0f) {
                float out_w = 1.0f - outer_cov;
                float d_hl = gen_ui_sdf_rrect(fx, fy, cx + hl_ox, cy + hl_oy, hx, hy, radius);
                float a_hl = gen_ui_soft_falloff(d_hl, hl_blur) * hl_alpha * out_w;
                if (a_hl > 0.002f) cur = gen_ui_blend_px(cur, hl_col, a_hl);

                float d_ds = gen_ui_sdf_rrect(fx, fy, cx + ds_ox, cy + ds_oy, hx, hy, radius);
                float a_ds = gen_ui_soft_falloff(d_ds, ds_blur) * ds_alpha * out_w;
                if (a_ds > 0.002f) cur = gen_ui_blend_px(cur, ds_col, a_ds);
            }
            if (outer_cov > 0.0f) {
                float u_norm = (fx - cx) * inv_hw;
                float grad = -(u_norm + v_norm) * 0.5f;
                uint32_t base_fill = has_grad ? gen_ui_lerp_rgb(bg, bg2, gen_ui_grad_t(fx, fy, cx, cy, inv_w, inv_h, gx, gy)) : bg;
                uint32_t surf_bg = has_bg ? gen_ui_shade_rgb(base_fill, grad * dome) : fallback_surf;
                cur = gen_ui_blend_px(cur, surf_bg, outer_cov);

                if (dist > -1.8f) {
                    float ring = 1.0f - fabsf(dist + 0.60f) / 1.15f;
                    if (ring > 0.0f) {
                        float ldot = gen_ui_edge_light_dot(fx, fy, cx, cy, hx, hy);
                        if (ldot > 0.0f) cur = gen_ui_blend_px(cur, bev_hi_col, ring * ldot * bev_hi * outer_cov);
                        else cur = gen_ui_blend_px(cur, bev_lo_col, ring * (-ldot) * bev_lo * outer_cov);
                    }
                }
                if (uniform_border) {
                    float inner_cov = 0.5f - (dist + bt);
                    if (inner_cov < 0.0f) inner_cov = 0.0f;
                    if (inner_cov > 1.0f) inner_cov = 1.0f;
                    float b_ring = outer_cov - inner_cov;
                    if (b_ring > 0.0f) cur = gen_ui_blend_px(cur, bcol, b_ring);
                } else if (has_border) {
                    cur = gen_ui_apply_side_borders(cur, fx, fy, x, y, w, h, outer_cov, bmask, bt, br, bb, bl, bcol);
                }
            }
            row[px] = cur;
        }
    }
}

static void gen_ui_ensure_fb(int32_t w, int32_t h) {
    if (w < 1) w = 1;
    if (h < 1) h = 1;
    if (_gen_ui.fb_w == w && _gen_ui.fb_h == h && _gen_ui.fb_pixels != NULL) return;
#ifdef _WIN32
    if (_gen_ui.dib_bmp) { DeleteObject(_gen_ui.dib_bmp); _gen_ui.dib_bmp = NULL; }
    if (!_gen_ui.mem_dc) { _gen_ui.mem_dc = CreateCompatibleDC(NULL); }
    BITMAPINFO bmi;
    memset(&bmi, 0, sizeof(bmi));
    bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bmi.bmiHeader.biWidth = w;
    bmi.bmiHeader.biHeight = -h; /* top-down BGRA */
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    void* bits = NULL;
    _gen_ui.dib_bmp = CreateDIBSection(_gen_ui.mem_dc, &bmi, DIB_RGB_COLORS, &bits, NULL, 0);
    SelectObject(_gen_ui.mem_dc, _gen_ui.dib_bmp);
    _gen_ui.fb_pixels = (uint32_t*)bits;
#else
    free(_gen_ui.fb_pixels);
    _gen_ui.fb_pixels = (uint32_t*)malloc((size_t)w * (size_t)h * sizeof(uint32_t));
#endif
    _gen_ui.fb_w = w;
    _gen_ui.fb_h = h;
}

static void gen_ui_draw_text_cmd(const GenUiDrawCmd* cmd) {
#ifdef _WIN32
    if (cmd->text_len <= 0 || cmd->opacity <= 0.002f) return;
    int fpx = (int)(cmd->font_size * (cmd->mono ? 1.15f : 1.20f) + 0.5f);
    if (fpx < 9) fpx = 9;
    int fw = (int)(cmd->font_weight ? cmd->font_weight : (cmd->bold ? FW_SEMIBOLD : FW_NORMAL));
    const char* face = cmd->mono
        ? "Consolas"
        : (cmd->font_size >= 15.0f ? "Segoe UI Variable Display" : "Segoe UI Variable Text");
    HFONT font = CreateFontA(
        -fpx, 0, 0, 0, fw, FALSE, FALSE, FALSE,
        DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS,
        CLEARTYPE_QUALITY,
        cmd->mono ? (FIXED_PITCH | FF_MODERN) : (DEFAULT_PITCH | FF_SWISS),
        face
    );
    int saved_dc = SaveDC(_gen_ui.mem_dc);
    IntersectClipRect(
        _gen_ui.mem_dc,
        (int)floorf(cmd->clip_x0), (int)floorf(cmd->clip_y0),
        (int)ceilf(cmd->clip_x1), (int)ceilf(cmd->clip_y1)
    );
    HGDIOBJ old_font = SelectObject(_gen_ui.mem_dc, font);
    uint32_t c = cmd->color;
    if (cmd->opacity < 0.99f && _gen_ui.fb_pixels) {
        /* Approximate text opacity by blending against sampled local background */
        int32_t sx = (int32_t)(cmd->x + 4.0f), sy = (int32_t)(cmd->y + 4.0f);
        if (sx < 0) sx = 0; else if (sx >= _gen_ui.fb_w) sx = _gen_ui.fb_w - 1;
        if (sy < 0) sy = 0; else if (sy >= _gen_ui.fb_h) sy = _gen_ui.fb_h - 1;
        uint32_t bg_s = _gen_ui.fb_pixels[(size_t)sy * (size_t)_gen_ui.fb_w + (size_t)sx];
        c = gen_ui_lerp_rgb(bg_s, c, cmd->opacity);
    }
    SetTextColor(_gen_ui.mem_dc, RGB((c >> 16u) & 0xFFu, (c >> 8u) & 0xFFu, c & 0xFFu));

    UINT align_flag = (cmd->text_align == GEN_UI_TALIGN_CENTER || cmd->centered)
        ? DT_CENTER
        : (cmd->text_align == GEN_UI_TALIGN_RIGHT ? DT_RIGHT : DT_LEFT);
    const char* txt = _gen_ui.text_buf + cmd->text_off;

    if (cmd->wrap) {
        int32_t l_starts[128], l_lens[128];
        int32_t nlines = gen_ui_wrap_lines(
            txt, cmd->text_len, cmd->w, cmd->font_size,
            cmd->font_weight, cmd->mono, l_starts, l_lens, 128
        );
        float lh = cmd->line_height > 4.0f ? cmd->line_height : (cmd->font_size * 1.40f);
        for (int32_t li = 0; li < nlines; ++li) {
            if (l_lens[li] <= 0) continue;
            float ly = cmd->y + (float)li * lh;
            if (ly + lh < cmd->clip_y0 || ly > cmd->clip_y1) continue;
            RECT rc;
            rc.left = (LONG)floorf(cmd->x);
            rc.top = (LONG)floorf(ly);
            rc.right = (LONG)ceilf(cmd->x + cmd->w);
            rc.bottom = (LONG)ceilf(ly + lh);
            wchar_t wbuf[512];
            int wlen = MultiByteToWideChar(CP_UTF8, 0, txt + l_starts[li], l_lens[li], wbuf, 512);
            if (wlen > 0) {
                DrawTextW(_gen_ui.mem_dc, wbuf, wlen, &rc, DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_NOCLIP | align_flag);
            }
        }
    } else {
        RECT rc;
        rc.left = (LONG)floorf(cmd->x);
        rc.top = (LONG)floorf(cmd->y);
        rc.right = (LONG)ceilf(cmd->x + cmd->w);
        rc.bottom = (LONG)ceilf(cmd->y + cmd->h);
        UINT flags = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_NOCLIP | align_flag;
        wchar_t wbuf[512];
        int wlen = MultiByteToWideChar(CP_UTF8, 0, txt, cmd->text_len, wbuf, 512);
        if (wlen > 0) {
            DrawTextW(_gen_ui.mem_dc, wbuf, wlen, &rc, flags);
        }
    }
    SelectObject(_gen_ui.mem_dc, old_font);
    RestoreDC(_gen_ui.mem_dc, saved_dc);
    DeleteObject(font);
#else
    (void)cmd;
#endif
}

static void gen_ui_draw_shape_cmd(uint32_t* px, int32_t w, int32_t h, const GenUiDrawCmd* cmd) {
    if (cmd->kind == GEN_DRAW_RECT) {
        if (cmd->backdrop_blur >= 1.0f) {
            gen_ui_apply_backdrop_blur(
                px, w, h, cmd->x, cmd->y, cmd->w, cmd->h, cmd->radius,
                cmd->backdrop_blur, cmd->clip_x0, cmd->clip_y0, cmd->clip_x1, cmd->clip_y1
            );
        }
        if (cmd->shadow_blur > 0.5f && (cmd->shadow_color & 0xFF000000u) != 0u) {
            gen_ui_raster_custom_shadow(
                px, w, h, cmd->x, cmd->y, cmd->w, cmd->h, cmd->radius,
                cmd->shadow_x, cmd->shadow_y, cmd->shadow_blur, cmd->shadow_color, cmd->opacity,
                cmd->clip_x0, cmd->clip_y0, cmd->clip_x1, cmd->clip_y1
            );
        }
        gen_ui_raster_neumorphic_rect(
            px, w, h, cmd->x, cmd->y, cmd->w, cmd->h,
            cmd->radius, cmd->bg, cmd->bg2, cmd->gradient_angle,
            cmd->border_mask, cmd->border_t, cmd->border_r, cmd->border_b, cmd->border_l,
            cmd->border_color, cmd->elevation, cmd->opacity,
            cmd->clip_x0, cmd->clip_y0, cmd->clip_x1, cmd->clip_y1
        );
    } else if (cmd->kind == GEN_DRAW_ICON) {
        gen_ui_raster_icon(
            px, w, h, cmd->x, cmd->y, cmd->w, cmd->icon_id, cmd->color, cmd->opacity,
            cmd->clip_x0, cmd->clip_y0, cmd->clip_x1, cmd->clip_y1
        );
    } else if (cmd->kind == GEN_DRAW_PROGRESS) {
        uint32_t track = (cmd->bg & 0xFF000000u) != 0u ? cmd->bg : 0xFF10141Du;
        gen_ui_raster_neumorphic_rect(
            px, w, h, cmd->x, cmd->y, cmd->w, cmd->h,
            cmd->radius, track, 0u, 135.0f,
            cmd->border_mask, cmd->border_t, cmd->border_r, cmd->border_b, cmd->border_l,
            cmd->border_color, cmd->elevation, cmd->opacity,
            cmd->clip_x0, cmd->clip_y0, cmd->clip_x1, cmd->clip_y1
        );
        float pad_f = (cmd->elevation == GEN_UI_ELEV_INSET && cmd->h >= 8.0f) ? 1.5f : 0.0f;
        float fw = (cmd->w - pad_f * 2.0f) * cmd->progress_val;
        float fh = cmd->h - pad_f * 2.0f;
        if (fw >= 2.0f && fh >= 2.0f) {
            float fr = cmd->radius > pad_f ? (cmd->radius - pad_f) : (fh * 0.5f);
            gen_ui_raster_rounded_rect_clipped(
                px, w, h, cmd->x + pad_f, cmd->y + pad_f, fw, fh,
                fr, cmd->color, cmd->bg2, cmd->gradient_angle,
                0u, 0.0f, 0.0f, 0.0f, 0.0f, 0u, cmd->opacity,
                cmd->clip_x0, cmd->clip_y0, cmd->clip_x1, cmd->clip_y1
            );
            if (cmd->elevation == GEN_UI_ELEV_INSET && fh >= 5.0f) {
                gen_ui_raster_rounded_rect_clipped(
                    px, w, h, cmd->x + pad_f + 1.0f, cmd->y + pad_f + 0.5f,
                    fw - 2.0f, fh * 0.36f, fr * 0.5f, 0x38FFFFFFu, 0u, 135.0f,
                    0u, 0.0f, 0.0f, 0.0f, 0.0f, 0u, cmd->opacity,
                    cmd->clip_x0, cmd->clip_y0, cmd->clip_x1, cmd->clip_y1
                );
            }
        }
    } else if (cmd->kind == GEN_DRAW_SLIDER) {
        float th = 6.0f;
        float ty = cmd->y + (cmd->h - th) * 0.5f;
        float tx = cmd->x + 8.0f;
        float tw = cmd->w - 16.0f;
        if (tw < 8.0f) tw = 8.0f;
        uint32_t track = (cmd->bg & 0xFF000000u) != 0u ? cmd->bg : 0xFFE2E8F0u;
        gen_ui_raster_neumorphic_rect(
            px, w, h, tx, ty, tw, th, th * 0.5f, track, 0u, 90.0f,
            0u, 0.0f, 0.0f, 0.0f, 0.0f, 0u, GEN_UI_ELEV_INSET, cmd->opacity,
            cmd->clip_x0, cmd->clip_y0, cmd->clip_x1, cmd->clip_y1
        );
        float fw = tw * cmd->progress_val;
        if (fw >= 2.0f) {
            gen_ui_raster_rounded_rect_clipped(
                px, w, h, tx, ty, fw, th, th * 0.5f, cmd->color, cmd->bg2, 90.0f,
                0u, 0.0f, 0.0f, 0.0f, 0.0f, 0u, cmd->opacity,
                cmd->clip_x0, cmd->clip_y0, cmd->clip_x1, cmd->clip_y1
            );
        }
        float knob_sz = 16.0f;
        float kx = tx + fw - knob_sz * 0.5f;
        float ky = cmd->y + (cmd->h - knob_sz) * 0.5f;
        uint32_t tcol = (cmd->thumb_color & 0xFF000000u) != 0u ? cmd->thumb_color : 0xFFFFFFFFu;
        gen_ui_raster_neumorphic_rect(
            px, w, h, kx, ky, knob_sz, knob_sz, knob_sz * 0.5f, tcol, 0u, 135.0f,
            0x0Fu, 1.5f, 1.5f, 1.5f, 1.5f, cmd->color, GEN_UI_ELEV_SOFT, cmd->opacity,
            cmd->clip_x0, cmd->clip_y0, cmd->clip_x1, cmd->clip_y1
        );
    }
}

static int gen_ui_cmp_draw_order(const void* a, const void* b) {
    int32_t ia = *(const int32_t*)a;
    int32_t ib = *(const int32_t*)b;
    const GenUiDrawCmd* ca = &_gen_ui.draws[ia];
    const GenUiDrawCmd* cb = &_gen_ui.draws[ib];
    if (ca->z_index != cb->z_index) return (ca->z_index < cb->z_index) ? -1 : 1;
    return (ca->order_idx < cb->order_idx) ? -1 : 1;
}

static void gen_ui_render_to_fb(void) {
    int32_t w = (int32_t)_gen_ui.frame_w;
    int32_t h = (int32_t)_gen_ui.frame_h;
    gen_ui_ensure_fb(w, h);
    uint32_t* px = _gen_ui.fb_pixels;
    size_t total = (size_t)w * (size_t)h;
    if (_gen_ui.blit_src && _gen_ui.blit_w > 0 && _gen_ui.blit_h > 0) {
        if (_gen_ui.blit_w == w && _gen_ui.blit_h == h) {
            memcpy(px, _gen_ui.blit_src, total * sizeof(uint32_t));
        } else {
            int32_t sw = _gen_ui.blit_w;
            int32_t sh = _gen_ui.blit_h;
            uint32_t step_x = (uint32_t)(((uint64_t)sw << 16u) / (uint64_t)(w > 0 ? w : 1));
            uint32_t step_y = (uint32_t)(((uint64_t)sh << 16u) / (uint64_t)(h > 0 ? h : 1));
            for (int32_t dy = 0; dy < h; ++dy) {
                int32_t sy = (int32_t)(((uint64_t)dy * (uint64_t)step_y) >> 16u);
                if (sy >= sh) sy = sh - 1;
                const uint32_t* srow = _gen_ui.blit_src + (size_t)sy * (size_t)sw;
                uint32_t* drow = px + (size_t)dy * (size_t)w;
                uint32_t acc_x = 0u;
                for (int32_t dx = 0; dx < w; ++dx) {
                    int32_t sx = (int32_t)(acc_x >> 16u);
                    if (sx >= sw) sx = sw - 1;
                    drow[dx] = srow[sx];
                    acc_x += step_x;
                }
            }
        }
    } else {
        for (size_t i = 0; i < total; ++i) px[i] = 0xFF0A0D14u;
    }

    int32_t n = _gen_ui.draw_count;
    for (int32_t i = 0; i < n; ++i) _gen_ui.draw_order[i] = i;
    if (_gen_ui.has_z_layers && n > 1) {
        qsort(_gen_ui.draw_order, (size_t)n, sizeof(int32_t), gen_ui_cmp_draw_order);
    }

    /* Render in z-index layer groups so elevated frosted-glass modals cover & blur lower text! */
#ifdef _WIN32
    SetBkMode(_gen_ui.mem_dc, TRANSPARENT);
#endif
    int32_t idx = 0;
    while (idx < n) {
        int16_t cur_z = _gen_ui.draws[_gen_ui.draw_order[idx]].z_index;
        int32_t grp_end = idx + 1;
        while (grp_end < n && _gen_ui.draws[_gen_ui.draw_order[grp_end]].z_index == cur_z) {
            grp_end++;
        }
        /* Group Pass A: shapes, backdrop blur, shadows, progress, sliders, icons */
        for (int32_t k = idx; k < grp_end; ++k) {
            const GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_order[k]];
            if (cmd->kind != GEN_DRAW_TEXT) {
                gen_ui_draw_shape_cmd(px, w, h, cmd);
            }
        }
        /* Group Pass B: crisp ClearType text for this z-layer, then GdiFlush before higher z-layers */
#ifdef _WIN32
        bool drew_text = false;
        for (int32_t k = idx; k < grp_end; ++k) {
            const GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_order[k]];
            if (cmd->kind == GEN_DRAW_TEXT) {
                if (!drew_text) { GdiFlush(); drew_text = true; }
                gen_ui_draw_text_cmd(cmd);
            }
        }
        if (drew_text) GdiFlush();
#endif
        idx = grp_end;
    }
}

static bool gen_ui_render_bmp(const char* path) {
    if (!path) return false;
    gen_ui_render_to_fb();
    int32_t w = _gen_ui.fb_w;
    int32_t h = _gen_ui.fb_h;
    int32_t row_stride = ((w * 3 + 3) & ~3);
    uint32_t img_size = (uint32_t)(row_stride * h);
    uint32_t file_size = 54u + img_size;

    FILE* f = fopen(path, "wb");
    if (!f) return false;

    uint8_t hdr[54];
    memset(hdr, 0, sizeof(hdr));
    hdr[0] = 'B'; hdr[1] = 'M';
    hdr[2] = (uint8_t)(file_size & 0xFFu);
    hdr[3] = (uint8_t)((file_size >> 8u) & 0xFFu);
    hdr[4] = (uint8_t)((file_size >> 16u) & 0xFFu);
    hdr[5] = (uint8_t)((file_size >> 24u) & 0xFFu);
    hdr[10] = 54u;
    hdr[14] = 40u;
    hdr[18] = (uint8_t)(w & 0xFF); hdr[19] = (uint8_t)((w >> 8) & 0xFF);
    hdr[20] = (uint8_t)((w >> 16) & 0xFF); hdr[21] = (uint8_t)((w >> 24) & 0xFF);
    hdr[22] = (uint8_t)(h & 0xFF); hdr[23] = (uint8_t)((h >> 8) & 0xFF);
    hdr[24] = (uint8_t)((h >> 16) & 0xFF); hdr[25] = (uint8_t)((h >> 24) & 0xFF);
    hdr[26] = 1u;
    hdr[28] = 24u;
    hdr[34] = (uint8_t)(img_size & 0xFFu);
    hdr[35] = (uint8_t)((img_size >> 8u) & 0xFFu);
    hdr[36] = (uint8_t)((img_size >> 16u) & 0xFFu);
    hdr[37] = (uint8_t)((img_size >> 24u) & 0xFFu);
    fwrite(hdr, 1u, 54u, f);

    uint8_t* row_buf = (uint8_t*)calloc((size_t)row_stride, 1u);
    for (int32_t y = h - 1; y >= 0; --y) {
        const uint32_t* src = _gen_ui.fb_pixels + (size_t)y * (size_t)w;
        for (int32_t x = 0; x < w; ++x) {
            uint32_t p = src[x];
            row_buf[x * 3 + 0] = (uint8_t)(p & 0xFFu);         /* B */
            row_buf[x * 3 + 1] = (uint8_t)((p >> 8u) & 0xFFu); /* G */
            row_buf[x * 3 + 2] = (uint8_t)((p >> 16u) & 0xFFu);/* R */
        }
        fwrite(row_buf, 1u, (size_t)row_stride, f);
    }
    free(row_buf);
    fclose(f);
    return true;
}

/* ---- Native Interactive Win32 Desktop Window ---- */
#ifdef _WIN32
static LRESULT CALLBACK gen_ui_wndproc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    switch (msg) {
        case WM_MOUSEMOVE:
            _gen_ui.mouse_x = (float)(int16_t)(lp & 0xFFFF);
            _gen_ui.mouse_y = (float)(int16_t)((lp >> 16) & 0xFFFF);
            return 0;
        case WM_LBUTTONDOWN:
            _gen_ui.mouse_down = true;
            _gen_ui.mouse_clicked = true;
            SetCapture(hwnd);
            return 0;
        case WM_LBUTTONUP:
            _gen_ui.mouse_down = false;
            ReleaseCapture();
            return 0;
        case WM_MOUSEWHEEL: {
            int16_t delta = (int16_t)((wp >> 16) & 0xFFFF);
            _gen_ui.wheel_delta += (float)delta / 120.0f;
            return 0;
        }
        case WM_SIZE: {
            int nw = (int)(lp & 0xFFFF);
            int nh = (int)((lp >> 16) & 0xFFFF);
            if (nw > 0 && nh > 0) {
                _gen_ui.frame_w = (float)nw;
                _gen_ui.frame_h = (float)nh;
            }
            return 0;
        }
        case WM_CHAR: {
            int32_t ch = (int32_t)(wp & 0xFFFF);
            if (ch == 8 || ch == 13 || (ch >= 32 && ch <= 126)) {
                int32_t nxt = (_gen_ui.key_tail + 1) & 63;
                if (nxt != _gen_ui.key_head) {
                    _gen_ui.key_queue[_gen_ui.key_tail] = ch;
                    _gen_ui.key_tail = nxt;
                }
            }
            return 0;
        }
        case WM_CLOSE:
        case WM_DESTROY:
            _gen_ui.win_should_close = true;
            PostQuitMessage(0);
            return 0;
        default:
            return DefWindowProcA(hwnd, msg, wp, lp);
    }
}

static bool gen_ui_window_open(const char* title, int32_t w, int32_t h) {
    gen_ui_ensure_init();
    HINSTANCE hi = GetModuleHandleA(NULL);
    WNDCLASSA wc;
    memset(&wc, 0, sizeof(wc));
    wc.style = CS_HREDRAW | CS_VREDRAW;
    wc.lpfnWndProc = gen_ui_wndproc;
    wc.hInstance = hi;
    wc.hCursor = LoadCursor(NULL, IDC_ARROW);
    wc.lpszClassName = "GenesisUiWindowClass";
    RegisterClassA(&wc);

    RECT rc = { 0, 0, w, h };
    AdjustWindowRect(&rc, WS_OVERLAPPEDWINDOW, FALSE);
    _gen_ui.hwnd = CreateWindowExA(
        0, "GenesisUiWindowClass", title ? title : "Genesis App",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE,
        CW_USEDEFAULT, CW_USEDEFAULT,
        rc.right - rc.left, rc.bottom - rc.top,
        NULL, NULL, hi, NULL
    );
    if (!_gen_ui.hwnd) return false;
    _gen_ui.frame_w = (float)w;
    _gen_ui.frame_h = (float)h;
    _gen_ui.win_open = true;
    _gen_ui.win_should_close = false;
    return true;
}

static bool gen_ui_window_poll(void) {
    if (!_gen_ui.win_open || _gen_ui.win_should_close) return false;
    _gen_ui.mouse_clicked = false;
    MSG msg;
    while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
        if (msg.message == WM_QUIT) {
            _gen_ui.win_should_close = true;
            return false;
        }
        TranslateMessage(&msg);
        DispatchMessageA(&msg);
    }
    return !_gen_ui.win_should_close;
}

static void gen_ui_window_present(void) {
    if (!_gen_ui.win_open || !_gen_ui.hwnd) return;
    gen_ui_render_to_fb();
    HDC hdc = GetDC(_gen_ui.hwnd);
    BitBlt(hdc, 0, 0, _gen_ui.fb_w, _gen_ui.fb_h, _gen_ui.mem_dc, 0, 0, SRCCOPY);
    ReleaseDC(_gen_ui.hwnd, hdc);
    Sleep(8);
}
#else
static bool gen_ui_window_open(const char* title, int32_t w, int32_t h) {
    (void)title; _gen_ui.frame_w = (float)w; _gen_ui.frame_h = (float)h; return false;
}
static bool gen_ui_window_poll(void) { return false; }
static void gen_ui_window_present(void) {}
#endif

static float gen_ui_window_width(void) { return _gen_ui.frame_w; }
static float gen_ui_window_height(void) { return _gen_ui.frame_h; }
static int32_t gen_ui_key_char(void) {
    if (_gen_ui.key_head == _gen_ui.key_tail) return 0;
    int32_t ch = _gen_ui.key_queue[_gen_ui.key_head];
    _gen_ui.key_head = (_gen_ui.key_head + 1) & 63;
    return ch;
}
"#;
