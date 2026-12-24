/// Genesis v0.4.1 Zero-Malloc Frame-Arena Immediate-Mode Flexbox UI Engine
/// + Sub-Pixel SDF Anti-Aliased Rounded-Rect & Obsidian Neumorphic Rasterizer
/// + Native Win32 Desktop Window & ClearType GDI Typography Renderer
/// + Headless 24-bit BMP Exporter
///
/// Emitted ONLY when a Genesis program uses `style` or `ui_*` (0% overhead on non-UI programs!).
pub const GEN_UI_RUNTIME_C: &str = r#"
/* ============================================================
 * Genesis v0.4.1 Immediate-Mode Flexbox UI + Obsidian Neumorphic Renderer
 *   - 0 heap allocations per frame (pre-allocated frame arena)
 *   - 2-pass non-recursive Clay-style Flexbox layout solver
 *   - Sub-pixel SDF anti-aliased rounded rects, borders & dual-sided neumorphism
 *   - Native Win32 ClearType Segoe UI typography + 24-bit BMP export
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

#define GEN_UI_NODE_PANEL    0u
#define GEN_UI_NODE_TEXT     1u
#define GEN_UI_NODE_BUTTON   2u
#define GEN_UI_NODE_PROGRESS 3u
#define GEN_UI_NODE_SPACER   4u

#define GEN_DRAW_RECT        0u
#define GEN_DRAW_PROGRESS    1u
#define GEN_DRAW_TEXT        2u

#define GEN_UI_MAX_NODES     16384
#define GEN_UI_MAX_DRAWS     32768
#define GEN_UI_MAX_STACK     256
#define GEN_UI_TEXT_CAP      262144
#define GEN_UI_HIT_CAP       4096

typedef struct GenStyleProps {
    uint8_t layout;
    uint8_t align;
    uint8_t justify;
    uint8_t bold;
    uint8_t elevation;
    float gap;
    float pad_x;
    float pad_y;
    float width;
    float height;
    float grow;
    uint32_t bg;
    uint32_t color;
    float border_width;
    uint32_t border_color;
    float radius;
    float font_size;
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
    const GenStyle* style;
    int32_t parent;
    int32_t first_child;
    int32_t last_child;
    int32_t next_sibling;
    int32_t child_count;
    float x, y, w, h;
    float param_f;   /* progress value or spacer grow */
    uint32_t id_hash;
    int32_t text_off;
    int32_t text_len;
} GenUiNode;

typedef struct GenUiDrawCmd {
    uint8_t kind;
    uint8_t bold;
    uint8_t centered;
    uint8_t elevation;
    float x, y, w, h;
    float radius;
    float border_width;
    float font_size;
    float progress_val;
    uint32_t bg;
    uint32_t color;
    uint32_t border_color;
    int32_t text_off;
    int32_t text_len;
} GenUiDrawCmd;

typedef struct GenUiHitEntry {
    uint32_t hash;
    uint32_t frame_gen;
    float x, y, w, h;
} GenUiHitEntry;

typedef struct GenUiContext {
    bool initialized;
    GenUiNode* nodes;
    GenUiDrawCmd* draws;
    char* text_buf;
    GenUiHitEntry* hits;
    int32_t stack[GEN_UI_MAX_STACK];
    int32_t stack_top;
    int32_t node_count;
    int32_t draw_count;
    int32_t text_len;
    uint32_t frame_gen;
    float frame_w;
    float frame_h;
    float mouse_x;
    float mouse_y;
    bool mouse_down;
    bool mouse_clicked;
    double last_layout_us;
    /* Offscreen DIB / framebuffer */
    int32_t fb_w;
    int32_t fb_h;
    uint32_t* fb_pixels;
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
    { GEN_UI_COL, GEN_UI_ALIGN_STRETCH, GEN_UI_JUST_START, 0u, GEN_UI_ELEV_FLAT, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0x00000000u, 0xFFF4F6FAu, 0.0f, 0u, 0.0f, 14.0f },
    { GEN_UI_COL, GEN_UI_ALIGN_STRETCH, GEN_UI_JUST_START, 0u, GEN_UI_ELEV_FLAT, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0x00000000u, 0xFFF4F6FAu, 0.0f, 0u, 0.0f, 14.0f },
    { GEN_UI_COL, GEN_UI_ALIGN_STRETCH, GEN_UI_JUST_START, 0u, GEN_UI_ELEV_FLAT, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0x00000000u, 0xFFF4F6FAu, 0.0f, 0u, 0.0f, 14.0f },
    0u, 0u
};

static void gen_ui_ensure_init(void) {
    if (_gen_ui.initialized) return;
    memset(&_gen_ui, 0, sizeof(_gen_ui));
    _gen_ui.nodes = (GenUiNode*)malloc(sizeof(GenUiNode) * GEN_UI_MAX_NODES);
    _gen_ui.draws = (GenUiDrawCmd*)malloc(sizeof(GenUiDrawCmd) * GEN_UI_MAX_DRAWS);
    _gen_ui.text_buf = (char*)malloc(GEN_UI_TEXT_CAP);
    _gen_ui.hits = (GenUiHitEntry*)calloc(GEN_UI_HIT_CAP, sizeof(GenUiHitEntry));
    if (!_gen_ui.nodes || !_gen_ui.draws || !_gen_ui.text_buf || !_gen_ui.hits) {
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

static float gen_ui_measure_text_w(const char* s, int32_t len, float font_size, uint8_t bold) {
    if (!s || len <= 0) return 0.0f;
    float w = 0.0f;
    float scale = bold ? (font_size * 0.66f) : (font_size * 0.59f);
    for (int32_t i = 0; i < len; ++i) {
        uint8_t b = (uint8_t)s[i];
        /* Skip UTF-8 continuation bytes so multi-byte glyphs count once */
        if ((b & 0xC0u) == 0x80u) continue;
        if (b >= 0xC0u) {
            w += scale * 1.15f;
            continue;
        }
        char c = (char)b;
        if (c == ' ' || c == '.' || c == ',' || c == ':' || c == ';' || c == '!' || c == 'i' || c == 'l' || c == 'I' || c == '|' || c == 't' || c == 'f' || c == 'r') {
            w += scale * 0.62f;
        } else if (c == 'm' || c == 'w' || c == 'M' || c == 'W' || c == '%') {
            w += scale * 1.38f;
        } else if (c >= 'A' && c <= 'Z') {
            w += scale * 1.16f;
        } else {
            w += scale;
        }
    }
    return w + 10.0f;
}

static int32_t gen_ui_add_node(uint8_t kind, const GenStyle* style) {
    if (_gen_ui.node_count >= GEN_UI_MAX_NODES) return -1;
    int32_t idx = _gen_ui.node_count++;
    GenUiNode* n = &_gen_ui.nodes[idx];
    n->kind = kind;
    n->state = 0u;
    n->style = style ? style : &_gen_ui_root_style;
    n->parent = _gen_ui.stack_top > 0 ? _gen_ui.stack[_gen_ui.stack_top - 1] : -1;
    n->first_child = -1;
    n->last_child = -1;
    n->next_sibling = -1;
    n->child_count = 0;
    n->x = 0.0f; n->y = 0.0f; n->w = 0.0f; n->h = 0.0f;
    n->param_f = 0.0f;
    n->id_hash = 0u;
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
    if (hash == 0u) return;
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

static bool gen_ui_hit_test(uint32_t hash, float mx, float my) {
    if (hash == 0u) return false;
    uint32_t mask = GEN_UI_HIT_CAP - 1u;
    uint32_t slot = hash & mask;
    for (uint32_t step = 0u; step < 32u; ++step) {
        const GenUiHitEntry* e = &_gen_ui.hits[(slot + step) & mask];
        if (e->hash == 0u) return false;
        if (e->hash == hash && e->frame_gen + 1u >= _gen_ui.frame_gen) {
            return mx >= e->x && mx <= e->x + e->w && my >= e->y && my <= e->y + e->h;
        }
    }
    return false;
}

static void gen_ui_begin_frame(float w, float h) {
    gen_ui_ensure_init();
    _gen_ui.frame_gen += 1u;
    _gen_ui.node_count = 0;
    _gen_ui.draw_count = 0;
    _gen_ui.stack_top = 0;
    _gen_ui.text_len = 0;
    _gen_ui.frame_w = w;
    _gen_ui.frame_h = h;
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

static void gen_ui_spacer(float grow) {
    int32_t idx = gen_ui_add_node(GEN_UI_NODE_SPACER, &_gen_ui_root_style);
    if (idx >= 0) {
        _gen_ui.nodes[idx].param_f = grow > 0.0f ? grow : 1.0f;
    }
}

static void gen_ui_set_mouse(float mx, float my, bool down, bool clicked) {
    gen_ui_ensure_init();
    _gen_ui.mouse_x = mx;
    _gen_ui.mouse_y = my;
    _gen_ui.mouse_down = down;
    _gen_ui.mouse_clicked = clicked;
}

static void gen_ui_end_frame(void) {
    double t0 = gen_clock_ms() * 1000.0;
    int32_t count = _gen_ui.node_count;
    GenUiNode* nodes = _gen_ui.nodes;

    /* Pass 1: Bottom-up intrinsic sizing (zero recursion!) */
    for (int32_t i = count - 1; i >= 0; --i) {
        GenUiNode* n = &nodes[i];
        const GenStyleProps* p = gen_ui_node_props(n);
        if (n->kind == GEN_UI_NODE_SPACER) {
            n->w = 0.0f;
            n->h = 0.0f;
        } else if (n->kind == GEN_UI_NODE_PROGRESS) {
            n->w = p->width > 0.0f ? p->width : 120.0f;
            n->h = p->height > 0.0f ? p->height : 10.0f;
        } else if (n->kind == GEN_UI_NODE_TEXT || n->kind == GEN_UI_NODE_BUTTON) {
            float tw = gen_ui_measure_text_w(_gen_ui.text_buf + n->text_off, n->text_len, p->font_size, p->bold);
            float th = p->font_size * 1.38f;
            n->w = p->width > 0.0f ? p->width : (tw + p->pad_x * 2.0f);
            n->h = p->height > 0.0f ? p->height : (th + p->pad_y * 2.0f);
        } else {
            float cw = 0.0f;
            float ch = 0.0f;
            int32_t cidx = n->first_child;
            int32_t seen = 0;
            while (cidx >= 0) {
                const GenUiNode* c = &nodes[cidx];
                if (p->layout == GEN_UI_ROW) {
                    cw += c->w;
                    if (c->h > ch) ch = c->h;
                } else {
                    if (c->w > cw) cw = c->w;
                    ch += c->h;
                }
                seen += 1;
                cidx = c->next_sibling;
            }
            if (seen > 1) {
                if (p->layout == GEN_UI_ROW) cw += p->gap * (float)(seen - 1);
                else ch += p->gap * (float)(seen - 1);
            }
            n->w = p->width > 0.0f ? p->width : (cw + p->pad_x * 2.0f);
            n->h = p->height > 0.0f ? p->height : (ch + p->pad_y * 2.0f);
        }
    }

    /* Root fills the viewport */
    if (count > 0) {
        nodes[0].x = 0.0f;
        nodes[0].y = 0.0f;
        nodes[0].w = _gen_ui.frame_w;
        nodes[0].h = _gen_ui.frame_h;
    }

    /* Pass 2: Top-down Flexbox placement & grow distribution (zero recursion!) */
    for (int32_t i = 0; i < count; ++i) {
        GenUiNode* n = &nodes[i];
        if (n->first_child < 0) continue;
        const GenStyleProps* p = gen_ui_node_props(n);
        float ix = n->x + p->pad_x;
        float iy = n->y + p->pad_y;
        float iw = n->w - p->pad_x * 2.0f;
        float ih = n->h - p->pad_y * 2.0f;
        if (iw < 0.0f) iw = 0.0f;
        if (ih < 0.0f) ih = 0.0f;

        bool is_row = (p->layout == GEN_UI_ROW);
        float main_avail = is_row ? iw : ih;
        float cross_avail = is_row ? ih : iw;
        float total_gap = n->child_count > 1 ? p->gap * (float)(n->child_count - 1) : 0.0f;

        float fixed_main = 0.0f;
        float total_grow = 0.0f;
        for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
            GenUiNode* c = &nodes[cidx];
            const GenStyleProps* cp = gen_ui_node_props(c);
            float cg = c->kind == GEN_UI_NODE_SPACER ? c->param_f : cp->grow;
            if (cg > 0.0f) {
                total_grow += cg;
                float explicit_main = is_row ? cp->width : cp->height;
                fixed_main += explicit_main;
            } else {
                fixed_main += is_row ? c->w : c->h;
            }
        }

        float rem = main_avail - fixed_main - total_gap;
        if (rem < 0.0f) rem = 0.0f;

        if (total_grow > 0.0f && rem > 0.0f) {
            for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
                GenUiNode* c = &nodes[cidx];
                const GenStyleProps* cp = gen_ui_node_props(c);
                float cg = c->kind == GEN_UI_NODE_SPACER ? c->param_f : cp->grow;
                if (cg > 0.0f) {
                    float share = rem * (cg / total_grow);
                    if (is_row) c->w = (cp->width > 0.0f ? cp->width : 0.0f) + share;
                    else c->h = (cp->height > 0.0f ? cp->height : 0.0f) + share;
                }
            }
            rem = 0.0f;
        }

        float cursor = 0.0f;
        float extra_gap = 0.0f;
        if (p->justify == GEN_UI_JUST_CENTER) {
            cursor = rem * 0.5f;
        } else if (p->justify == GEN_UI_JUST_END) {
            cursor = rem;
        } else if (p->justify == GEN_UI_JUST_BETWEEN && n->child_count > 1) {
            extra_gap = rem / (float)(n->child_count - 1);
        }

        for (int32_t cidx = n->first_child; cidx >= 0; cidx = nodes[cidx].next_sibling) {
            GenUiNode* c = &nodes[cidx];
            const GenStyleProps* cp = gen_ui_node_props(c);
            float cross_sz = is_row ? c->h : c->w;
            float explicit_cross = is_row ? cp->height : cp->width;
            if (p->align == GEN_UI_ALIGN_STRETCH && explicit_cross <= 0.0f) {
                cross_sz = cross_avail;
                if (is_row) c->h = cross_avail;
                else c->w = cross_avail;
            }
            float cross_off = 0.0f;
            if (p->align == GEN_UI_ALIGN_CENTER) cross_off = (cross_avail - cross_sz) * 0.5f;
            else if (p->align == GEN_UI_ALIGN_END) cross_off = cross_avail - cross_sz;

            if (is_row) {
                c->x = ix + cursor;
                c->y = iy + cross_off;
                cursor += c->w + p->gap + extra_gap;
            } else {
                c->x = ix + cross_off;
                c->y = iy + cursor;
                cursor += c->h + p->gap + extra_gap;
            }
        }
    }

    /* Emit flat draw command buffer + update interactive button hitboxes */
    _gen_ui.draw_count = 0;
    for (int32_t i = 0; i < count; ++i) {
        const GenUiNode* n = &nodes[i];
        const GenStyleProps* p = gen_ui_node_props(n);
        if (n->kind == GEN_UI_NODE_BUTTON) {
            gen_ui_hit_put(n->id_hash, n->x, n->y, n->w, n->h);
        }
        if (n->kind == GEN_UI_NODE_SPACER) continue;

        if (n->kind == GEN_UI_NODE_PROGRESS) {
            if (_gen_ui.draw_count < GEN_UI_MAX_DRAWS) {
                GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_count++];
                cmd->kind = GEN_DRAW_PROGRESS;
                cmd->bold = 0u; cmd->centered = 0u; cmd->elevation = p->elevation;
                cmd->x = n->x; cmd->y = n->y; cmd->w = n->w; cmd->h = n->h;
                cmd->radius = p->radius;
                cmd->border_width = p->border_width;
                cmd->font_size = p->font_size;
                cmd->progress_val = n->param_f;
                cmd->bg = p->bg;
                cmd->color = p->color;
                cmd->border_color = p->border_color;
                cmd->text_off = 0; cmd->text_len = 0;
            }
            continue;
        }

        if ((p->bg & 0xFF000000u) != 0u || p->border_width > 0.0f || p->elevation != GEN_UI_ELEV_FLAT) {
            if (_gen_ui.draw_count < GEN_UI_MAX_DRAWS) {
                GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_count++];
                cmd->kind = GEN_DRAW_RECT;
                cmd->bold = 0u; cmd->centered = 0u; cmd->elevation = p->elevation;
                cmd->x = n->x; cmd->y = n->y; cmd->w = n->w; cmd->h = n->h;
                cmd->radius = p->radius;
                cmd->border_width = p->border_width;
                cmd->font_size = p->font_size;
                cmd->progress_val = 0.0f;
                cmd->bg = p->bg;
                cmd->color = p->color;
                cmd->border_color = p->border_color;
                cmd->text_off = 0; cmd->text_len = 0;
            }
        }

        if ((n->kind == GEN_UI_NODE_TEXT || n->kind == GEN_UI_NODE_BUTTON) && n->text_len > 0) {
            if (_gen_ui.draw_count < GEN_UI_MAX_DRAWS) {
                float press_off = (n->kind == GEN_UI_NODE_BUTTON && n->state == 2u && p->elevation == GEN_UI_ELEV_INSET) ? 1.0f : 0.0f;
                GenUiDrawCmd* cmd = &_gen_ui.draws[_gen_ui.draw_count++];
                cmd->kind = GEN_DRAW_TEXT;
                cmd->bold = p->bold;
                cmd->centered = (p->justify == GEN_UI_JUST_CENTER) ? 1u : 0u;
                cmd->elevation = 0u;
                cmd->x = n->x + p->pad_x + press_off;
                cmd->y = n->y + p->pad_y + press_off;
                cmd->w = n->w - p->pad_x * 2.0f;
                cmd->h = n->h - p->pad_y * 2.0f;
                cmd->radius = 0.0f;
                cmd->border_width = 0.0f;
                cmd->font_size = p->font_size;
                cmd->progress_val = 0.0f;
                cmd->bg = 0u;
                cmd->color = p->color;
                cmd->border_color = 0u;
                cmd->text_off = n->text_off;
                cmd->text_len = n->text_len;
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

/* ---- Sub-Pixel SDF Anti-Aliased Rounded Rect & Obsidian Neumorphic Rasterizer ---- */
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

/* Pure-rational C1 Gaussian-like soft shadow falloff (zero expf, zero hard cutoff seam!) */
GEN_INLINE float gen_ui_soft_falloff(float d, float blur) {
    float s = (d + blur * 0.35f) / (blur * 1.65f);
    if (s <= 0.0f) return 1.0f;
    if (s >= 1.0f) return 0.0f;
    float inv = 1.0f - s;
    float u = s * 2.5f;
    return (inv * inv) / (1.0f + u * u);
}

/* Pure-rational C1 inner cavity falloff over [0, span] */
GEN_INLINE float gen_ui_inset_falloff(float t) {
    if (t <= 0.0f) return 1.0f;
    if (t >= 1.0f) return 0.0f;
    float inv = 1.0f - t;
    float u = t * 1.75f;
    return (inv * inv) / (1.0f + u * u);
}

/* Analytic outward unit normal dotted with top-left key light (-0.707, -0.707) */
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

static void gen_ui_raster_rounded_rect(
    uint32_t* pixels, int32_t fbw, int32_t fbh,
    float x, float y, float w, float h,
    float radius, uint32_t bg, float bw, uint32_t bcol
) {
    if (w <= 0.5f || h <= 0.5f) return;
    float max_r = (w < h ? w : h) * 0.5f;
    if (radius > max_r) radius = max_r;
    if (radius < 0.0f) radius = 0.0f;

    int32_t x0 = (int32_t)floorf(x);
    int32_t y0 = (int32_t)floorf(y);
    int32_t x1 = (int32_t)ceilf(x + w);
    int32_t y1 = (int32_t)ceilf(y + h);
    if (x0 < 0) x0 = 0;
    if (y0 < 0) y0 = 0;
    if (x1 > fbw) x1 = fbw;
    if (y1 > fbh) y1 = fbh;
    if (x0 >= x1 || y0 >= y1) return;

    float cx = x + w * 0.5f;
    float cy = y + h * 0.5f;
    float hx = w * 0.5f - radius;
    float hy = h * 0.5f - radius;
    bool has_bg = (bg & 0xFF000000u) != 0u;
    bool opaque_bg = ((bg >> 24u) & 0xFFu) == 0xFFu;
    bool has_border = bw > 0.0f && (bcol & 0xFF000000u) != 0u;
    int32_t pad_in = (int32_t)ceilf(radius + bw) + 2;
    int32_t ix0 = x0 + pad_in;
    int32_t ix1 = x1 - pad_in;
    int32_t iy0 = y0 + pad_in;
    int32_t iy1 = y1 - pad_in;
    if (ix0 < x0) ix0 = x0;
    if (ix1 > x1) ix1 = x1;
    if (iy0 < y0) iy0 = y0;
    if (iy1 > y1) iy1 = y1;
    uint32_t solid_bg = 0xFF000000u | (bg & 0x00FFFFFFu);

    for (int32_t py = y0; py < y1; ++py) {
        uint32_t* row = pixels + (size_t)py * (size_t)fbw;
        bool in_mid_y = (py >= iy0 && py < iy1);
        float dy_c = fabsf((float)py + 0.5f - cy) - hy;
        float qy_pos = dy_c > 0.0f ? dy_c : 0.0f;

        for (int32_t px = x0; px < x1; ++px) {
            if (in_mid_y && px == ix0 && ix0 < ix1 && opaque_bg) {
                for (int32_t k = ix0; k < ix1; ++k) row[k] = solid_bg;
                px = ix1 - 1;
                continue;
            }
            float dx_c = fabsf((float)px + 0.5f - cx) - hx;
            float qx_pos = dx_c > 0.0f ? dx_c : 0.0f;
            float out_d = sqrtf(qx_pos * qx_pos + qy_pos * qy_pos);
            float max_q = dx_c > dy_c ? dx_c : dy_c;
            float in_d = max_q < 0.0f ? max_q : 0.0f;
            float dist = out_d + in_d - radius;

            float outer_cov = 0.5f - dist;
            if (outer_cov <= 0.0f) continue;
            if (outer_cov > 1.0f) outer_cov = 1.0f;

            uint32_t cur = row[px];
            if (has_border) {
                float inner_cov = 0.5f - (dist + bw);
                if (inner_cov < 0.0f) inner_cov = 0.0f;
                if (inner_cov > 1.0f) inner_cov = 1.0f;
                if (has_bg && inner_cov > 0.0f) {
                    cur = gen_ui_blend_px(cur, bg, inner_cov);
                }
                float ring_cov = outer_cov - inner_cov;
                if (ring_cov > 0.0f) {
                    cur = gen_ui_blend_px(cur, bcol, ring_cov);
                }
                row[px] = cur;
            } else if (has_bg) {
                row[px] = gen_ui_blend_px(cur, bg, outer_cov);
            }
        }
    }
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
    uint32_t r = (uint32_t)((float)((c0 >> 16u) & 0xFFu) * inv + (float)((c1 >> 16u) & 0xFFu) * t + 0.5f);
    uint32_t g = (uint32_t)((float)((c0 >> 8u) & 0xFFu) * inv + (float)((c1 >> 8u) & 0xFFu) * t + 0.5f);
    uint32_t b = (uint32_t)((float)(c0 & 0xFFu) * inv + (float)(c1 & 0xFFu) * t + 0.5f);
    return 0xFF000000u | (r << 16u) | (g << 8u) | b;
}

/* Adaptive Light Crystalline / Dark Obsidian Neumorphic SDF Surface Rasterizer (raised | lifted | inset) */
static void gen_ui_raster_neumorphic_rect(
    uint32_t* pixels, int32_t fbw, int32_t fbh,
    float x, float y, float w, float h,
    float radius, uint32_t bg, float bw, uint32_t bcol, uint8_t elevation
) {
    if (elevation == GEN_UI_ELEV_FLAT) {
        gen_ui_raster_rounded_rect(pixels, fbw, fbh, x, y, w, h, radius, bg, bw, bcol);
        return;
    }
    if (w <= 0.5f || h <= 0.5f) return;
    float max_r = (w < h ? w : h) * 0.5f;
    if (radius > max_r) radius = max_r;
    if (radius < 0.0f) radius = 0.0f;

    float cx = x + w * 0.5f;
    float cy = y + h * 0.5f;
    float hx = w * 0.5f - radius;
    float hy = h * 0.5f - radius;
    bool has_bg = (bg & 0xFF000000u) != 0u;
    bool has_border = bw > 0.0f && (bcol & 0xFF000000u) != 0u;
    float inv_hw = 1.0f / (w * 0.5f + 1.0f);
    float inv_hh = 1.0f / (h * 0.5f + 1.0f);

    /* Sample surrounding parent canvas luminance so shadows & highlights adapt seamlessly
       between Light Crystalline Diamond (#E9F1FB) and Dark Obsidian/Sapphire canvases! */
    int32_t sx = (int32_t)cx;
    int32_t sy = (int32_t)cy;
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

    uint32_t bg_r = (bg >> 16u) & 0xFFu;
    uint32_t bg_g = (bg >> 8u) & 0xFFu;
    uint32_t bg_b = bg & 0xFFu;
    uint32_t bg_max = bg_r > bg_g ? (bg_r > bg_b ? bg_r : bg_b) : (bg_g > bg_b ? bg_g : bg_b);
    uint32_t bg_min = bg_r < bg_g ? (bg_r < bg_b ? bg_r : bg_b) : (bg_g < bg_b ? bg_g : bg_b);
    float bg_sat = has_bg ? ((float)(bg_max - bg_min) / 255.0f) : 0.0f;
    bool is_vivid = (bg_sat >= 0.25f);

    if (elevation == GEN_UI_ELEV_INSET) {
        /* Sculpted recessed cavity carved INTO the ceramic/obsidian surface */
        int32_t x0 = (int32_t)floorf(x - 2.0f);
        int32_t y0 = (int32_t)floorf(y - 2.0f);
        int32_t x1 = (int32_t)ceilf(x + w + 2.0f);
        int32_t y1 = (int32_t)ceilf(y + h + 2.0f);
        if (x0 < 0) x0 = 0;
        if (y0 < 0) y0 = 0;
        if (x1 > fbw) x1 = fbw;
        if (y1 > fbh) y1 = fbh;
        if (x0 >= x1 || y0 >= y1) return;

        float min_dim = w < h ? w : h;
        float dscale = min_dim < 36.0f ? (min_dim / 36.0f) : 1.0f;
        float off_d = 2.0f + 4.5f * dscale;
        float inv_span_d = 1.0f / (off_d * 1.95f);
        float off_l = 1.6f + 3.4f * dscale;
        float inv_span_l = 1.0f / (off_l * 1.95f);

        uint32_t light_in_dark = gen_ui_mul_rgb(env_col, 0.65f, 0.72f, 0.84f);
        uint32_t light_in_rim_d = gen_ui_mul_rgb(env_col, 0.60f, 0.67f, 0.80f);
        uint32_t outer_lip_col = gen_ui_lerp_rgb(0xFF344059u, 0xFFFFFFFFu, light_t);
        float outer_lip_a = 0.48f * (1.0f - light_t) + 0.90f * light_t;
        uint32_t in_dark_col = gen_ui_lerp_rgb(0xFF04060Au, light_in_dark, light_t);
        uint32_t in_light_col = gen_ui_lerp_rgb(0xFF2E384Fu, 0xFFFFFFFFu, light_t);
        uint32_t rim_dark_col = gen_ui_lerp_rgb(0xFF020306u, light_in_rim_d, light_t);
        uint32_t rim_light_col = gen_ui_lerp_rgb(0xFF3E4C6Au, 0xFFFFFFFFu, light_t);
        float dark_peak = (0.72f + 0.10f * dscale) * (1.0f - light_t) + (0.60f + 0.14f * dscale) * light_t;
        float light_peak = (0.44f + 0.08f * dscale) * (1.0f - light_t) + (0.86f + 0.10f * dscale) * light_t;
        float rim_dark_a = 0.52f * (1.0f - light_t) + 0.46f * light_t;
        float rim_light_a = 0.42f * (1.0f - light_t) + 0.86f * light_t;
        uint32_t fallback_floor = is_light_env ? 0xFFDCE7F6u : 0xFF0F131Bu;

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

                /* Crisp outer bottom-right lip catching the top-left key light */
                if (dist > -0.25f && dist < 1.8f && outer_cov < 1.0f) {
                    float ldot = gen_ui_edge_light_dot(fx, fy, cx, cy, hx, hy);
                    if (ldot < 0.0f) {
                        float out_ring = (1.0f - (dist > 0.0f ? dist : 0.0f) / 1.8f) * (1.0f - outer_cov);
                        cur = gen_ui_blend_px(cur, outer_lip_col, out_ring * (-ldot) * outer_lip_a);
                    }
                }

                if (outer_cov > 0.0f) {
                    /* Slightly inverted dome floor (darker top-left, subtly lighter bottom-right) */
                    float u_norm = (fx - cx) * inv_hw;
                    float grad = (u_norm + v_norm) * 0.5f;
                    uint32_t floor_col = has_bg ? gen_ui_shade_rgb(bg, grad * (is_light_env ? 4.0f : 3.0f)) : fallback_floor;
                    cur = gen_ui_blend_px(cur, floor_col, outer_cov);

                    /* Inner top-left dark cavity shadow (zero crosstalk on bottom-right wall!) */
                    float d_dark = gen_ui_sdf_rrect(fx, fy, cx + off_d, cy + off_d, hx, hy, radius);
                    float t_dark = (off_d - d_dark) * inv_span_d;
                    if (t_dark < 1.0f) {
                        float a_d = gen_ui_inset_falloff(t_dark) * dark_peak * outer_cov;
                        if (a_d > 0.002f) cur = gen_ui_blend_px(cur, in_dark_col, a_d);
                    }

                    /* Inner bottom-right soft rim highlight (zero crosstalk on top-left wall!) */
                    float d_light = gen_ui_sdf_rrect(fx, fy, cx - off_l, cy - off_l, hx, hy, radius);
                    float t_light = (off_l - d_light) * inv_span_l;
                    if (t_light < 1.0f) {
                        float a_l = gen_ui_inset_falloff(t_light) * light_peak * outer_cov;
                        if (a_l > 0.002f) cur = gen_ui_blend_px(cur, in_light_col, a_l);
                    }

                    /* Crisp 1px interior rim bevel */
                    if (dist > -1.8f) {
                        float ring = 1.0f - fabsf(dist + 0.55f) / 1.15f;
                        if (ring > 0.0f) {
                            float ldot = gen_ui_edge_light_dot(fx, fy, cx, cy, hx, hy);
                            if (ldot > 0.0f) {
                                cur = gen_ui_blend_px(cur, rim_dark_col, ring * ldot * rim_dark_a * outer_cov);
                            } else {
                                cur = gen_ui_blend_px(cur, rim_light_col, ring * (-ldot) * rim_light_a * outer_cov);
                            }
                        }
                    }

                    /* Explicit accent border (e.g., sapphire active ring) */
                    if (has_border) {
                        float inner_cov = 0.5f - (dist + bw);
                        if (inner_cov < 0.0f) inner_cov = 0.0f;
                        if (inner_cov > 1.0f) inner_cov = 1.0f;
                        float b_ring = outer_cov - inner_cov;
                        if (b_ring > 0.0f) {
                            cur = gen_ui_blend_px(cur, bcol, b_ring);
                        }
                    }
                }
                row[px] = cur;
            }
        }
        return;
    }

    /* Sculpted floating surface: GEN_UI_ELEV_RAISED (1) or GEN_UI_ELEV_LIFTED (2) */
    bool is_lifted = (elevation == GEN_UI_ELEV_LIFTED);
    float ds_ox = is_lifted ? 9.0f : 6.0f;
    float ds_oy = is_lifted ? 9.0f : 6.0f;
    float ds_blur = is_lifted ? 18.5f : 14.0f;
    float ds_alpha = is_lifted ? 0.88f : 0.80f;
    uint32_t ds_col = is_lifted ? 0xFF040509u : 0xFF05070Bu;

    float hl_ox = is_lifted ? -5.5f : -4.0f;
    float hl_oy = is_lifted ? -5.5f : -4.0f;
    float hl_blur = is_lifted ? 14.5f : 12.0f;
    float hl_alpha = is_lifted ? 0.66f : 0.56f;
    uint32_t hl_col = is_lifted ? 0xFF33405Au : 0xFF2B354Bu;

    float bev_hi = is_lifted ? 0.20f : 0.14f;
    float bev_lo = is_lifted ? 0.36f : 0.28f;
    uint32_t bev_hi_col = 0xFFE2EBFFu;
    uint32_t bev_lo_col = 0xFF04060Au;
    float dome = is_lifted ? 6.5f : 4.5f;

    if (light_t > 0.01f) {
        /* Light Crystalline Diamond Ceramic Physics:
           Pure brilliant-white #FFFFFF top-left facet halo + cool sapphire-crystal #B4C6E0 shadow */
        uint32_t env_sapphire_ds = gen_ui_mul_rgb(env_col, 0.66f, 0.73f, 0.85f);
        uint32_t light_ds_col = env_sapphire_ds;
        float light_ds_a = is_lifted ? 0.86f : 0.74f;
        float light_hl_a = is_lifted ? 0.98f : 0.92f;
        float light_bev_hi = is_lifted ? 0.96f : 0.88f;
        float light_bev_lo = is_lifted ? 0.44f : 0.32f;
        uint32_t light_bev_lo_col = gen_ui_mul_rgb(env_col, 0.70f, 0.77f, 0.88f);
        float light_dome = is_lifted ? 7.5f : 5.5f;

        if (is_vivid) {
            /* Luminous diamond-refracted prismatic shadow under jewel-tone buttons & badges */
            uint32_t jewel_ds = gen_ui_mul_rgb(bg, 0.64f, 0.66f, 0.76f);
            light_ds_col = gen_ui_lerp_rgb(env_sapphire_ds, jewel_ds, 0.48f);
            light_ds_a = is_lifted ? 0.72f : 0.56f;
            light_hl_a = is_lifted ? 0.94f : 0.86f;
            light_bev_hi = is_lifted ? 0.64f : 0.50f;
            light_bev_lo = is_lifted ? 0.34f : 0.24f;
            light_bev_lo_col = gen_ui_mul_rgb(bg, 0.48f, 0.50f, 0.58f);
            light_dome = is_lifted ? 13.0f : 9.5f;
        }

        hl_ox = hl_ox * (1.0f - light_t) + (is_lifted ? -6.5f : -5.0f) * light_t;
        hl_oy = hl_oy * (1.0f - light_t) + (is_lifted ? -6.5f : -5.0f) * light_t;
        hl_blur = hl_blur * (1.0f - light_t) + (is_lifted ? 16.5f : 13.5f) * light_t;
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
        /* Dark-mode backlit prismatic aura for vivid jewel-tone controls */
        hl_col = gen_ui_lerp_rgb(bg, 0xFFFFFFFFu, is_lifted ? 0.24f : 0.16f);
        hl_alpha = is_lifted ? 0.36f : 0.26f;
        ds_col = gen_ui_lerp_rgb(0xFF04060Cu, gen_ui_mul_rgb(bg, 0.22f, 0.22f, 0.30f), 0.35f);
        bev_hi_col = 0xFFFFFFFFu;
        bev_hi = is_lifted ? 0.44f : 0.32f;
        dome = is_lifted ? 10.5f : 7.5f;
    }

    int32_t pad_tl = (int32_t)ceilf(-hl_ox + hl_blur * 1.35f) + 1;
    int32_t pad_br = (int32_t)ceilf(ds_ox + ds_blur * 1.35f) + 1;
    int32_t x0 = (int32_t)floorf(x) - pad_tl;
    int32_t y0 = (int32_t)floorf(y) - pad_tl;
    int32_t x1 = (int32_t)ceilf(x + w) + pad_br;
    int32_t y1 = (int32_t)ceilf(y + h) + pad_br;
    if (x0 < 0) x0 = 0;
    if (y0 < 0) y0 = 0;
    if (x1 > fbw) x1 = fbw;
    if (y1 > fbh) y1 = fbh;
    if (x0 >= x1 || y0 >= y1) return;

    /* Fast inner core bounds where outer shadows & edge bevels are identically 0 */
    bool opaque_bg = ((bg >> 24u) & 0xFFu) == 0xFFu;
    int32_t core_pad = (int32_t)ceilf(radius + bw) + 3;
    int32_t ix0 = (int32_t)floorf(x) + core_pad;
    int32_t ix1 = (int32_t)ceilf(x + w) - core_pad;
    int32_t iy0 = (int32_t)floorf(y) + core_pad;
    int32_t iy1 = (int32_t)ceilf(y + h) - core_pad;
    if (ix0 < x0) ix0 = x0;
    if (ix1 > x1) ix1 = x1;
    if (iy0 < y0) iy0 = y0;
    if (iy1 > y1) iy1 = y1;
    uint32_t fallback_surf = is_light_env ? 0xFFEEF5FDu : 0xFF171C27u;

    for (int32_t py = y0; py < y1; ++py) {
        uint32_t* row = pixels + (size_t)py * (size_t)fbw;
        float fy = (float)py + 0.5f;
        float v_norm = (fy - cy) * inv_hh;
        bool in_mid_y = (py >= iy0 && py < iy1);

        for (int32_t px = x0; px < x1; ++px) {
            /* Fast interior matte/crystalline dome scanline (skips SDF + shadow math inside opaque card core!) */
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

            /* Dual-sided outer soft SDF shadows strictly outside the sculpted card body */
            if (outer_cov < 1.0f) {
                float out_w = 1.0f - outer_cov;
                float d_hl = gen_ui_sdf_rrect(fx, fy, cx + hl_ox, cy + hl_oy, hx, hy, radius);
                float a_hl = gen_ui_soft_falloff(d_hl, hl_blur) * hl_alpha * out_w;
                if (a_hl > 0.002f) cur = gen_ui_blend_px(cur, hl_col, a_hl);

                float d_ds = gen_ui_sdf_rrect(fx, fy, cx + ds_ox, cy + ds_oy, hx, hy, radius);
                float a_ds = gen_ui_soft_falloff(d_ds, ds_blur) * ds_alpha * out_w;
                if (a_ds > 0.002f) cur = gen_ui_blend_px(cur, ds_col, a_ds);
            }

            /* Sculpted surface + crisp crystalline hairline specular bevel */
            if (outer_cov > 0.0f) {
                float u_norm = (fx - cx) * inv_hw;
                float grad = -(u_norm + v_norm) * 0.5f;
                uint32_t surf_bg = has_bg ? gen_ui_shade_rgb(bg, grad * dome) : fallback_surf;
                cur = gen_ui_blend_px(cur, surf_bg, outer_cov);

                if (dist > -1.8f) {
                    float ring = 1.0f - fabsf(dist + 0.60f) / 1.15f;
                    if (ring > 0.0f) {
                        float ldot = gen_ui_edge_light_dot(fx, fy, cx, cy, hx, hy);
                        if (ldot > 0.0f) {
                            cur = gen_ui_blend_px(cur, bev_hi_col, ring * ldot * bev_hi * outer_cov);
                        } else {
                            cur = gen_ui_blend_px(cur, bev_lo_col, ring * (-ldot) * bev_lo * outer_cov);
                        }
                    }
                }

                if (has_border) {
                    float inner_cov = 0.5f - (dist + bw);
                    if (inner_cov < 0.0f) inner_cov = 0.0f;
                    if (inner_cov > 1.0f) inner_cov = 1.0f;
                    float b_ring = outer_cov - inner_cov;
                    if (b_ring > 0.0f) {
                        cur = gen_ui_blend_px(cur, bcol, b_ring);
                    }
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

static void gen_ui_render_to_fb(void) {
    int32_t w = (int32_t)_gen_ui.frame_w;
    int32_t h = (int32_t)_gen_ui.frame_h;
    gen_ui_ensure_fb(w, h);
    uint32_t* px = _gen_ui.fb_pixels;
    size_t total = (size_t)w * (size_t)h;
    for (size_t i = 0; i < total; ++i) px[i] = 0xFF0A0D14u;

    /* Pass A: SDF Anti-Aliased Rounded Rects, Neumorphic Surfaces & Progress Bars */
    for (int32_t i = 0; i < _gen_ui.draw_count; ++i) {
        const GenUiDrawCmd* cmd = &_gen_ui.draws[i];
        if (cmd->kind == GEN_DRAW_RECT) {
            gen_ui_raster_neumorphic_rect(
                px, w, h, cmd->x, cmd->y, cmd->w, cmd->h,
                cmd->radius, cmd->bg, cmd->border_width, cmd->border_color,
                cmd->elevation
            );
        } else if (cmd->kind == GEN_DRAW_PROGRESS) {
            uint32_t track = (cmd->bg & 0xFF000000u) != 0u ? cmd->bg : 0xFF10141Du;
            gen_ui_raster_neumorphic_rect(
                px, w, h, cmd->x, cmd->y, cmd->w, cmd->h,
                cmd->radius, track, cmd->border_width, cmd->border_color,
                cmd->elevation
            );
            float pad_f = (cmd->elevation == GEN_UI_ELEV_INSET && cmd->h >= 8.0f) ? 1.5f : 0.0f;
            float fw = (cmd->w - pad_f * 2.0f) * cmd->progress_val;
            float fh = cmd->h - pad_f * 2.0f;
            if (fw >= 2.0f && fh >= 2.0f) {
                float fr = cmd->radius > pad_f ? (cmd->radius - pad_f) : (fh * 0.5f);
                gen_ui_raster_rounded_rect(
                    px, w, h, cmd->x + pad_f, cmd->y + pad_f, fw, fh,
                    fr, cmd->color, 0.0f, 0u
                );
                /* Subtle top specular gleam on nested luminous progress fill */
                if (cmd->elevation == GEN_UI_ELEV_INSET && fh >= 5.0f) {
                    gen_ui_raster_rounded_rect(
                        px, w, h, cmd->x + pad_f + 1.0f, cmd->y + pad_f + 0.5f,
                        fw - 2.0f, fh * 0.36f, fr * 0.5f, 0x38FFFFFFu, 0.0f, 0u
                    );
                }
            }
        }
    }

    /* Pass B: Crisp Native UTF-8 Typography (Windows GDI ClearType Segoe UI via DrawTextW) */
#ifdef _WIN32
    GdiFlush();
    SetBkMode(_gen_ui.mem_dc, TRANSPARENT);
    for (int32_t i = 0; i < _gen_ui.draw_count; ++i) {
        const GenUiDrawCmd* cmd = &_gen_ui.draws[i];
        if (cmd->kind != GEN_DRAW_TEXT || cmd->text_len <= 0) continue;
        int fpx = (int)(cmd->font_size * 1.18f + 0.5f);
        if (fpx < 9) fpx = 9;
        HFONT font = CreateFontA(
            -fpx, 0, 0, 0,
            cmd->bold ? FW_SEMIBOLD : FW_NORMAL,
            FALSE, FALSE, FALSE,
            DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY, DEFAULT_PITCH | FF_SWISS, "Segoe UI"
        );
        HGDIOBJ old_font = SelectObject(_gen_ui.mem_dc, font);
        uint32_t c = cmd->color;
        SetTextColor(_gen_ui.mem_dc, RGB((c >> 16u) & 0xFFu, (c >> 8u) & 0xFFu, c & 0xFFu));
        RECT rc;
        rc.left = (LONG)floorf(cmd->x);
        rc.top = (LONG)floorf(cmd->y);
        rc.right = (LONG)ceilf(cmd->x + cmd->w);
        rc.bottom = (LONG)ceilf(cmd->y + cmd->h);
        UINT flags = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_NOCLIP | (cmd->centered ? DT_CENTER : DT_LEFT);
        wchar_t wbuf[512];
        int wlen = MultiByteToWideChar(
            CP_UTF8, 0, _gen_ui.text_buf + cmd->text_off, cmd->text_len, wbuf, 512
        );
        if (wlen > 0) {
            DrawTextW(_gen_ui.mem_dc, wbuf, wlen, &rc, flags);
        }
        SelectObject(_gen_ui.mem_dc, old_font);
        DeleteObject(font);
    }
    GdiFlush();
#endif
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
        case WM_SIZE: {
            int nw = (int)(lp & 0xFFFF);
            int nh = (int)((lp >> 16) & 0xFFFF);
            if (nw > 0 && nh > 0) {
                _gen_ui.frame_w = (float)nw;
                _gen_ui.frame_h = (float)nh;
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
"#;
