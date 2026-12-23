#include <gio/gio.h>
#include <gmodule.h>
#include <string.h>

#include <rofi/helper.h>
#include <rofi/mode.h>
#include <rofi/mode-private.h>
#include <rofi/rofi-icon-fetcher.h>

#define ROW_MARKUP 8

typedef struct RofiViewState RofiViewState;
extern RofiViewState *rofi_view_get_active(void);
extern const char *rofi_view_get_user_input(const RofiViewState *state);

G_MODULE_EXPORT Mode mode;

typedef struct {
    char *input;
} Priv;

typedef struct {
    const char *key, *name, *icon;
} Engine;

static const Engine ENGINES[] = {
    {"g", "Google", "web-browser"},           {"ddg", "DuckDuckGo", "web-browser"},
    {"yt", "YouTube", "youtube"},             {"gh", "GitHub", "github"},
    {"w", "Wikipedia", "wikipedia"},          {"te", "Telugu Wikipedia", "wikipedia"},
    {"aw", "the Arch Wiki", "archlinux"},     {"pkg", "Ubuntu packages", "system-software-install"},
    {"maps", "Maps", "maps"},                 {"tr", "Translate", "accessories-dictionary"},
    {"mal", "MyAnimeList", "web-browser"},    {"dex", "Bulbapedia", "web-browser"},
    {"ai", "Claude", "web-browser"},
};

static const Engine *engine_of(const char *in, const char **rest) {
    const char *sp = strchr(in, ' ');
    if (sp && sp[1]) {
        size_t n = sp - in;
        for (size_t i = 0; i < G_N_ELEMENTS(ENGINES); i++)
            if (strlen(ENGINES[i].key) == n && strncmp(in, ENGINES[i].key, n) == 0) {
                *rest = sp + 1;
                return &ENGINES[i];
            }
    }
    *rest = in;
    return NULL;
}

static gboolean looks_like_url(const char *s) {
    static const char *const TLDS[] = {
        "com", "org", "net", "edu", "gov", "io", "dev", "app", "ai", "co", "in", "uk", "us",
        "de", "fr", "jp", "me", "info", "xyz", "tv", "gg", "so", "sh", "ly", "to", "fm",
        "page", "site", "blog", "wiki", "tech",
    };
    if (strchr(s, ' ')) return FALSE;
    if (g_str_has_prefix(s, "http://") || g_str_has_prefix(s, "https://") ||
        strcmp(s, "localhost") == 0 || g_str_has_prefix(s, "localhost:") || g_str_has_prefix(s, "localhost/"))
        return TRUE;
    const char *slash = strchr(s, '/');
    size_t host_len = slash ? (size_t)(slash - s) : strlen(s);
    const char *colon = memchr(s, ':', host_len);
    if (colon) host_len = (size_t)(colon - s);
    char *host = g_strndup(s, host_len);
    const char *dot = strrchr(host, '.');
    gboolean ok = FALSE;
    if (dot && dot != host && dot[1]) {
        char *tld = g_ascii_strdown(dot + 1, -1);
        for (size_t i = 0; i < G_N_ELEMENTS(TLDS); i++)
            if (strcmp(tld, TLDS[i]) == 0) { ok = TRUE; break; }
        g_free(tld);
    }
    g_free(host);
    return ok;
}

static int s_init(Mode *sw) {
    if (mode_get_private_data(sw) == NULL) mode_set_private_data(sw, g_new0(Priv, 1));
    return TRUE;
}

static unsigned int s_num(G_GNUC_UNUSED const Mode *sw) { return 1; }

static void s_destroy(Mode *sw) {
    Priv *p = mode_get_private_data(sw);
    if (p) {
        g_free(p->input);
        g_free(p);
        mode_set_private_data(sw, NULL);
    }
}

static char *s_pre(Mode *sw, const char *input) {
    Priv *p = mode_get_private_data(sw);
    g_free(p->input);
    p->input = g_strstrip(g_strdup(input ? input : ""));
    return g_strdup(input);
}

static void sync_input(const Mode *sw) {
    Priv *p = mode_get_private_data(sw);
    RofiViewState *v = rofi_view_get_active();
    const char *in = v ? rofi_view_get_user_input(v) : NULL;
    if (!p || !in) return;
    if (!p->input || strcmp(p->input, in) != 0) {
        g_free(p->input);
        p->input = g_strstrip(g_strdup(in));
    }
}

static int s_match(const Mode *sw, G_GNUC_UNUSED rofi_int_matcher **tokens, G_GNUC_UNUSED unsigned int index) {
    sync_input(sw);
    Priv *p = mode_get_private_data(sw);
    return p && p->input && strlen(p->input) >= 2;
}

static char *s_display(const Mode *sw, G_GNUC_UNUSED unsigned int index, int *state, G_GNUC_UNUSED GList **attrs, int get_entry) {
    *state |= ROW_MARKUP;
    if (!get_entry) return NULL;
    sync_input(sw);
    Priv *p = mode_get_private_data(sw);
    const char *in = p && p->input ? p->input : "";
    const char *rest;
    const Engine *e = engine_of(in, &rest);
    if (!*in)
        return g_strdup("Search the web\n<span size='small' alpha='62%'>type words, or start with  g ddg yt gh w te aw pkg maps tr mal dex ai</span>");
    char *q;
    if (!e && !looks_like_url(in)) {
        GString *g = g_string_new(NULL);
        for (const char *c = rest; *c; c = g_utf8_next_char(c)) {
            const char *next = g_utf8_next_char(c);
            char *piece = g_markup_escape_text(c, next - c);
            g_string_append(g, piece);
            g_free(piece);
            if (*next) g_string_append(g, "\u2060\u2060\u2060");
        }
        q = g_string_free(g, FALSE);
    } else {
        q = g_markup_escape_text(rest, -1);
    }
    char *out;
    if (e)
        out = g_strdup_printf("%s\n<span size='small' alpha='62%%'>search %s  ·  Enter</span>", q, e->name);
    else if (looks_like_url(in))
        out = g_strdup_printf("%s\n<span size='small' alpha='62%%'>open this address  ·  Enter</span>", q);
    else
        out = g_strdup_printf("Search the web for “%s”\n<span size='small' alpha='62%%'>Enter  ·  Ctrl+Enter searches from any row  ·  g ddg yt gh w te aw pkg maps tr mal dex ai</span>", q);
    g_free(q);
    return out;
}

static cairo_surface_t *s_icon(const Mode *sw, G_GNUC_UNUSED unsigned int index, unsigned int height) {
    Priv *p = mode_get_private_data(sw);
    const char *rest;
    const Engine *e = engine_of(p && p->input ? p->input : "", &rest);
    static uint32_t uid[G_N_ELEMENTS(ENGINES) + 1];
    static unsigned int uid_size[G_N_ELEMENTS(ENGINES) + 1];
    size_t i = e ? (size_t)(e - ENGINES) : G_N_ELEMENTS(ENGINES);
    if (uid_size[i] != height) {
        uid[i] = rofi_icon_fetcher_query(e ? e->icon : "web-browser", height);
        uid_size[i] = height;
    }
    cairo_surface_t *s = rofi_icon_fetcher_get(uid[i]);
    if (!s && e) {
        static uint32_t fb;
        static unsigned int fb_size;
        if (fb_size != height) {
            fb = rofi_icon_fetcher_query("web-browser", height);
            fb_size = height;
        }
        s = rofi_icon_fetcher_get(fb);
    }
    return s;
}

static ModeMode s_result(Mode *sw, int retv, char **input, G_GNUC_UNUSED unsigned int selected) {
    if (retv & (MENU_NEXT | MENU_PREVIOUS | MENU_QUICK_SWITCH | MENU_CANCEL)) {
        if (retv & MENU_NEXT) return NEXT_DIALOG;
        if (retv & MENU_PREVIOUS) return PREVIOUS_DIALOG;
        if (retv & MENU_QUICK_SWITCH) return retv & MENU_LOWER_MASK;
        return MODE_EXIT;
    }
    Priv *p = mode_get_private_data(sw);
    const char *q = (input && *input && **input) ? *input : (p ? p->input : NULL);
    if (q && *q) {
        char *script = g_build_filename(g_get_home_dir(), ".config/rofi/scripts/websearch.sh", NULL);
        const char *argv[] = {script, q, NULL};
        g_spawn_async(NULL, (char **)argv, NULL, G_SPAWN_DEFAULT, NULL, NULL, NULL, NULL);
        g_free(script);
    }
    return MODE_EXIT;
}

Mode mode = {
    .abi_version = ABI_VERSION,
    .name = "search",
    .type = MODE_TYPE_SWITCHER,
    .cfg_name_key = "display-search",
    ._init = s_init,
    ._get_num_entries = s_num,
    ._result = s_result,
    ._destroy = s_destroy,
    ._token_match = s_match,
    ._get_display_value = s_display,
    ._get_icon = s_icon,
    ._preprocess_input = s_pre,
    .private_data = NULL,
    .free = NULL,
};
