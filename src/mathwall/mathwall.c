// mathwall: the math art scenes, drawn by the graphics card into a picture file.
//
// Five kinds of scene:
//   orbits   one long orbit of a chaotic system (Aizawa, Lorenz, Thomas, Halvorsen, Dadras),
//            240 000 points drawn as a single thin additive line
//   curves   a harmonograph, and a sunflower spiral (phyllotaxis) around the golden angle
//   shaders  every *.frag file in ~/.local/share/mathwall/scenes: one function that colours a
//            pixel (temple, chladni ...). Drop a new file there and it is a new scene;
//            _common.glsl in that folder documents what a scene can use.
//   videos   an .mp4/.mkv/.webm/.mov file (a frame of it)
//   pictures a still picture
// Lines and points are summed into a floating-point buffer and tone-mapped, so crowded places
// glow instead of clipping. Colours are the desktop palette (~/.cache/theme/colors.sh); on a
// light mood lines are ink that darkens the paper.
//
// It needs no display: the context is EGL surfaceless (Mesa), so it runs before login, over
// ssh or in a test. `rice` turns a scene into the wallpaper with it.
//   mathwall --snapshot FILE.ppm [--size WxH] [--at SECONDS] [--scene NAME|FILE] [--mood light|dark]
//                           draw one frame into a file; --at picks the moment (default 40)
//   mathwall --bench N [--size WxH] [--scene NAME]
//                           draw N frames, print milliseconds per frame
//   mathwall --list | --list-own
//                           scene names | those with colours of their own
// Build: make -C ~/dotfiles/src/mathwall install
#define _GNU_SOURCE
#define GL_GLEXT_PROTOTYPES
#include <GL/gl.h>
#include <GL/glext.h>
#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <dirent.h>
#include <glob.h>
#include <math.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

#define POINTS 240000          // an orbit; also the size of the vertex buffer
#define CURVE_POINTS 16000
#define DOT_POINTS 2600

typedef void (*Flow)(const double *p, double *d);

static void lorenz(const double *p, double *d) {
    d[0] = 10 * (p[1] - p[0]); d[1] = p[0] * (28 - p[2]) - p[1]; d[2] = p[0] * p[1] - 8.0 / 3 * p[2];
}
static void aizawa(const double *p, double *d) {
    double x = p[0], y = p[1], z = p[2];
    d[0] = (z - 0.7) * x - 3.5 * y; d[1] = 3.5 * x + (z - 0.7) * y;
    d[2] = 0.6 + 0.95 * z - z * z * z / 3 - (x * x + y * y) * (1 + 0.25 * z) + 0.1 * z * x * x * x;
}
static void thomas(const double *p, double *d) {
    const double b = 0.208186;
    d[0] = sin(p[1]) - b * p[0]; d[1] = sin(p[2]) - b * p[1]; d[2] = sin(p[0]) - b * p[2];
}
static void halvorsen(const double *p, double *d) {
    const double a = 1.4; double x = p[0], y = p[1], z = p[2];   // 1.89, often quoted, settles into a loop
    d[0] = -a * x - 4 * y - 4 * z - y * y; d[1] = -a * y - 4 * z - 4 * x - z * z; d[2] = -a * z - 4 * x - 4 * y - x * x;
}
static void dadras(const double *p, double *d) {
    double x = p[0], y = p[1], z = p[2];
    d[0] = y - 3 * x + 2.7 * y * z; d[1] = 1.7 * y - x * z + z; d[2] = 2 * x * y - 9 * z;
}

enum { ORBIT, CURVE, DOTS, SHADER, VIDEO, PICTURE };
typedef struct {
    char name[48];
    int kind;
    Flow flow; double dt, start[3];          // orbits
    char path[600]; float scale; int own;    // shader files: draw size relative to the screen, own colours
    GLuint prog; int tried;
    int fps;                                 // shader files: their own frame rate (0 = the default)
    int feedback, substeps;                  // two-pass GL_RGBA16F ping-pong simulation
} Scene;
static Scene scenes[64] = {
    {"aizawa", ORBIT, aizawa, 0.012, {0.1, 0, 0}, "", 1, 0, 0, 0, 0, 0, 0},
    {"lorenz", ORBIT, lorenz, 0.006, {1, 1, 1}, "", 1, 0, 0, 0, 0, 0, 0},
    {"thomas", ORBIT, thomas, 0.06, {1.1, 1.1, -0.01}, "", 1, 0, 0, 0, 0, 0, 0},
    {"halvorsen", ORBIT, halvorsen, 0.006, {-5, 0, 0}, "", 1, 0, 0, 0, 0, 0, 0},
    {"dadras", ORBIT, dadras, 0.008, {1.1, 2.1, -2}, "", 1, 0, 0, 0, 0, 0, 0},
    {"harmonograph", CURVE, NULL, 0, {0, 0, 0}, "", 1, 0, 0, 0, 0, 0, 0},
    {"phyllotaxis", DOTS, NULL, 0, {0, 0, 0}, "", 1, 0, 0, 0, 0, 0, 0},
};
static int nscenes = 7;
static char scene_dir[512];

static FILE *vpipe;
static pid_t vpid = -1;
static Scene *playing;
static int yuv_ready, vw, vh, vyuv, screen_w = 1920, screen_h = 1080, file_slot = -1;
static unsigned char *vbuf;

static int has_ext(const char *name, const char *const *exts) {
    const char *dot = strrchr(name, '.');
    if (!dot) return 0;
    for (; *exts; exts++) if (!strcasecmp(dot, *exts)) return 1;
    return 0;
}
static const char *const VIDEO_EXTS[] = {".mp4", ".mkv", ".webm", ".mov", NULL};
static const char *const PICTURE_EXTS[] = {".png", ".jpg", ".jpeg", ".webp", ".ppm", NULL};

static int file_scene(const char *path);

static double now_seconds(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec + ts.tv_nsec / 1e9;
}

// ---------------------------------------------------------------- scene files
static char *slurp(const char *dir, const char *name) {
    char path[1200];
    snprintf(path, sizeof path, "%s%s%s", dir, *dir ? "/" : "", name);
    FILE *f = fopen(path, "rb");
    if (!f) return NULL;
    fseek(f, 0, SEEK_END);
    long n = ftell(f);
    rewind(f);
    char *buf = malloc(n + 1);
    buf[fread(buf, 1, n, f)] = 0;
    fclose(f);
    return buf;
}

static int by_name(const void *a, const void *b) { return strcmp(((const Scene *)a)->name, ((const Scene *)b)->name); }

static void find_scene_files(void) {
    const char *env = getenv("MATHWALL_SCENES"), *data = getenv("XDG_DATA_HOME");
    if (env) snprintf(scene_dir, sizeof scene_dir, "%s", env);
    else if (data && *data) snprintf(scene_dir, sizeof scene_dir, "%s/mathwall/scenes", data);
    else snprintf(scene_dir, sizeof scene_dir, "%s/.local/share/mathwall/scenes", getenv("HOME"));
    DIR *d = opendir(scene_dir);
    if (!d) return;
    int first = nscenes;
    struct dirent *e;
    while ((e = readdir(d)) && nscenes < 64) {
        size_t len = strlen(e->d_name);
        if (e->d_name[0] == '_' || e->d_name[0] == '.' || len < 5 || len > 40) continue;
        const char *dot = strrchr(e->d_name, '.');
        int video = dot && (!strcmp(dot, ".mp4") || !strcmp(dot, ".mkv") || !strcmp(dot, ".webm") || !strcmp(dot, ".mov"));
        if (!video && strcmp(e->d_name + len - 5, ".frag")) continue;
        Scene *s = &scenes[nscenes++];
        memset(s, 0, sizeof *s);
        snprintf(s->name, sizeof s->name, "%.*s", (int)(dot - e->d_name), e->d_name);
        snprintf(s->path, sizeof s->path, "%s", e->d_name);
        s->kind = video ? VIDEO : SHADER;
        s->scale = 1;
        if (video) { s->own = 1; continue; }
        char *text = slurp(scene_dir, e->d_name);       // directives sit in the comments at the top
        if (text) {
            char *body = strstr(text, "\nvec"), *p;
            if (body) *body = 0;
            if ((p = strstr(text, "// scale "))) s->scale = strtof(p + 9, NULL);
            if (strstr(text, "// own-colours")) s->own = 1;
            if ((p = strstr(text, "// fps "))) s->fps = atoi(p + 7);
            if (strstr(text, "// feedback")) s->feedback = 1;
            if ((p = strstr(text, "// substeps "))) s->substeps = atoi(p + 12);
            if (s->substeps < 1) s->substeps = 1;
            if (s->substeps > 16) s->substeps = 16;
            if (s->scale < 0.25f || s->scale > 1) s->scale = 1;
            free(text);
        }
    }
    closedir(d);
    qsort(scenes + first, nscenes - first, sizeof(Scene), by_name);
}

// ---------------------------------------------------------------- vertices: x y z, t (0..1 along the figure), tint (0..1)
static float *verts;
static int nverts;

static int by_size(const void *a, const void *b) {
    double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}

static void fill_orbit(const Scene *s) {
    Flow f = s->flow;
    double dt = s->dt, p[3], k1[3], k2[3], k3[3], k4[3], q[3];
    memcpy(p, s->start, sizeof p);
    double *raw = malloc(sizeof(double) * 4 * POINTS), mean[3] = {0, 0, 0}, top = 0, reach;
    for (int i = -12000; i < POINTS; i++) {     // the first 12000 steps only bring it onto the attractor
        f(p, k1);
        for (int j = 0; j < 3; j++) q[j] = p[j] + dt / 2 * k1[j];
        f(q, k2);
        for (int j = 0; j < 3; j++) q[j] = p[j] + dt / 2 * k2[j];
        f(q, k3);
        for (int j = 0; j < 3; j++) q[j] = p[j] + dt * k3[j];
        f(q, k4);
        for (int j = 0; j < 3; j++) p[j] += dt / 6 * (k1[j] + 2 * k2[j] + 2 * k3[j] + k4[j]);
        if (i < 0) continue;
        double speed = sqrt(k1[0] * k1[0] + k1[1] * k1[1] + k1[2] * k1[2]);
        memcpy(raw + 4 * i, p, sizeof p);
        raw[4 * i + 3] = speed;
        for (int j = 0; j < 3; j++) mean[j] += p[j] / POINTS;
        if (speed > top) top = speed;
    }
    // Fit to the screen by the distance that 99.5% of the points stay within: one rare
    // excursion must not shrink the whole figure, and a dense core must not push its wings off screen.
    double *r2 = malloc(sizeof(double) * POINTS);
    for (int i = 0; i < POINTS; i++) {
        r2[i] = 0;
        for (int j = 0; j < 3; j++) r2[i] += (raw[4 * i + j] - mean[j]) * (raw[4 * i + j] - mean[j]);
    }
    qsort(r2, POINTS, sizeof(double), by_size);
    reach = 1.04 * sqrt(r2[(int)(POINTS * 0.995)]);
    free(r2);
    for (int i = 0; i < POINTS; i++) {
        for (int j = 0; j < 3; j++) verts[5 * i + j] = (float)((raw[4 * i + j] - mean[j]) / reach);
        verts[5 * i + 3] = (float)i / POINTS;
        verts[5 * i + 4] = (float)sqrt(raw[4 * i + 3] / top);
    }
    free(raw);
    nverts = POINTS;
}

// Harmonograph: two damped pendulums per axis. Their frequencies sit near a small whole-number
// ratio, which gives a clean rosette; the ratio moves on to the next one every minute and the
// phases never stop drifting, so the figure is always becoming another.
static void fill_curve(double t) {
    static const double RATIO[6][2] = {{2, 3}, {3, 4}, {3, 5}, {4, 5}, {2, 5}, {5, 6}};
    double pos = t / 60.0, blend = pos - floor(pos);
    int k = (int)floor(pos) % 6;
    blend = blend < 0.85 ? 0 : (blend - 0.85) / 0.15;                 // hold, then glide to the next ratio
    blend = blend * blend * (3 - 2 * blend);
    double a = RATIO[k][0] + (RATIO[(k + 1) % 6][0] - RATIO[k][0]) * blend + 0.004 * sin(t * 0.021);
    double b = RATIO[k][1] + (RATIO[(k + 1) % 6][1] - RATIO[k][1]) * blend + 0.004 * cos(t * 0.017);
    for (int i = 0; i < CURVE_POINTS; i++) {
        double s = i * (190.0 / CURVE_POINTS), e1 = exp(-0.0075 * s), e2 = exp(-0.0055 * s);
        verts[5 * i] = (float)(0.60 * (sin(a * s + t * 0.050) * e1 + sin(b * s + t * 0.031) * e2));
        verts[5 * i + 1] = (float)(0.60 * (sin(a * s + 1.57 + t * 0.043) * e2 + sin(b * s + 0.8 + t * 0.027) * e1));
        verts[5 * i + 2] = (float)(0.10 * sin(0.5 * (a + b) * s) * e2);
        verts[5 * i + 3] = verts[5 * i + 4] = (float)i / CURVE_POINTS;
    }
    nverts = CURVE_POINTS;
}

// Phyllotaxis: seed n sits at angle n * g and radius sqrt(n). At the golden angle the seeds
// pack like a sunflower; g drifts a little around it and the spirals rearrange.
static void fill_dots(double t) {
    double g = 2.39996323 + 0.012 * sin(t * 0.05);
    for (int i = 0; i < DOT_POINTS; i++) {
        double r = 1.12 * sqrt((i + 0.5) / DOT_POINTS), a = i * g;
        verts[5 * i] = (float)(r * cos(a));
        verts[5 * i + 1] = (float)(r * sin(a));
        verts[5 * i + 2] = (float)(0.10 * sin(r * 7.0 - t * 0.5));
        verts[5 * i + 3] = (float)(i + 0.5) / DOT_POINTS;
        verts[5 * i + 4] = (float)(0.5 + 0.5 * sin(r * 9.0 - t * 0.35));
    }
    nverts = DOT_POINTS;
}

// ---------------------------------------------------------------- palette
enum { C_BG, C_DEEP, C_FG, C_A, C_B, C_RED, C_GREEN, C_YELLOW, C_BLUE, C_MAGENTA, C_CYAN, NCOL };
static const char *const COLOUR_KEYS[NCOL] = {"bg", "crust", "fg", "accent", "accent2", "red", "green", "yellow", "blue", "magenta", "cyan"};
static const char *const COLOUR_UNIFORMS[NCOL] = {"u_bg", "u_deep", "u_fg", "u_a", "u_b", "u_red", "u_green", "u_yellow", "u_blue", "u_magenta", "u_cyan"};
static float srgb[NCOL][3] = {{0.07f, 0.075f, 0.11f}, {0.03f, 0.04f, 0.07f}, {0.87f, 0.88f, 0.92f}, {0.64f, 0.74f, 1.0f}, {0.95f, 0.62f, 0.6f},
                              {0.96f, 0.6f, 0.62f}, {0.54f, 0.79f, 0.55f}, {0.84f, 0.7f, 0.38f}, {0.53f, 0.73f, 0.99f}, {0.84f, 0.63f, 0.89f}, {0.44f, 0.78f, 0.8f}};
static float linear[NCOL][3];
static int light_mood;

static void load_palette(void) {
    char path[512], line[256], key[64], val[128];
    snprintf(path, sizeof path, "%s/.cache/theme/colors.sh", getenv("HOME"));
    FILE *f = fopen(path, "r");
    while (f && fgets(line, sizeof line, f)) {
        if (sscanf(line, "%63[^=]='%127[^']'", key, val) != 2) continue;
        if (!strcmp(key, "variant")) light_mood = !strcmp(val, "light");
        for (int c = 0; c < NCOL; c++) {
            unsigned r, g, b;
            if (!strcmp(key, COLOUR_KEYS[c]) && sscanf(val, "#%2x%2x%2x", &r, &g, &b) == 3) {
                srgb[c][0] = r / 255.0f; srgb[c][1] = g / 255.0f; srgb[c][2] = b / 255.0f;
            }
        }
    }
    if (f) fclose(f);
    for (int c = 0; c < NCOL; c++)
        for (int k = 0; k < 3; k++) linear[c][k] = powf(srgb[c][k], 2.2f);
}

// ---------------------------------------------------------------- GL
static const char *POINT_VS =
    "#version 330 core\n"
    "layout(location=0) in vec4 a_pos; layout(location=1) in float a_tint;\n"
    "uniform mat4 u_mvp; uniform float u_time, u_size, u_light; uniform int u_mode; uniform vec3 u_a, u_b;\n"
    "out vec3 v_col;\n"
    "void main() {\n"
    "  gl_Position = u_mvp * vec4(a_pos.xyz, 1.0);\n"
    "  // six pulses run along the figure, the way the system itself moves\n"
    "  float pulse = pow(0.5 + 0.5 * cos(6.2831853 * (a_pos.w * 6.0 - u_time * 0.10)), 12.0);\n"
    "  vec3 c = mix(u_a, u_b, a_tint);\n"
    "  if (u_light > 0.5) c = vec3(1.0) - c;            // ink: what it removes from the paper\n"
    "  float near = clamp(1.6 - gl_Position.w * 0.3, 0.5, 1.4);\n"
    "  if (u_mode == 0) {                                // the whole figure as one thin line\n"
    "    v_col = c * (0.22 + 0.5 * pulse) * near;\n"
    "  } else if (u_mode == 1) {                         // soft points, only where a pulse is\n"
    "    v_col = c * 1.6 * pulse * near;\n"
    "    gl_PointSize = u_size * (0.8 + 1.4 * pulse) * near;\n"
    "    if (pulse < 0.04) gl_Position = vec4(2.0, 2.0, 2.0, 1.0);\n"
    "  } else {                                          // every vertex a seed, larger toward the rim\n"
    "    v_col = c * (0.55 + 1.3 * pulse) * near;\n"
    "    gl_PointSize = u_size * (1.1 + 2.2 * a_pos.w) * near;\n"
    "  }\n"
    "}\n";
static const char *POINT_FS =
    "#version 330 core\n"
    "uniform int u_mode;\n"
    "in vec3 v_col; out vec4 frag;\n"
    "void main() {\n"
    "  float soft = 1.0;\n"
    "  if (u_mode != 0) { vec2 d = gl_PointCoord * 2.0 - 1.0; soft = exp(-dot(d, d) * 3.2); }\n"
    "  frag = vec4(v_col * soft, 1.0);\n"
    "}\n";
static const char *SCREEN_VS =
    "#version 330 core\n"
    "void main() { vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0); }\n";
static const char *TONE_FS =      // sum of light (or ink) -> picture
    "#version 330 core\n"
    "uniform sampler2D u_tex; uniform vec2 u_res; uniform vec3 u_bg, u_deep; uniform float u_light, u_fade, u_gain;\n"
    "out vec4 frag;\n"
    "void main() {\n"
    "  vec2 uv = gl_FragCoord.xy / u_res;\n"
    "  vec3 sum = texture(u_tex, uv).rgb * u_gain * u_fade;\n"
    "  vec3 back = mix(u_bg, u_deep, smoothstep(0.25, 0.95, length(uv - 0.5) * 1.25));\n"
    "  vec3 col = u_light > 0.5 ? back * exp(-sum) : back + (vec3(1.0) - exp(-sum)) * (vec3(1.0) - back);\n"
    "  col = pow(col, vec3(1.0 / 2.2));\n"
    "  col += (fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) * 43758.5453) - 0.5) / 255.0;  // no banding\n"
    "  frag = vec4(col, 1.0);\n"
    "}\n";
static const char *SHOW_FS =      // a finished picture, scaled to the screen and faded against the background
    "#version 330 core\n"
    "uniform sampler2D u_tex; uniform vec2 u_res; uniform vec3 u_bg; uniform float u_fade;\n"
    "out vec4 frag;\n"
    "void main() { frag = vec4(mix(u_bg, texture(u_tex, gl_FragCoord.xy / u_res).rgb, u_fade), 1.0); }\n";

static const char *YUV_FS =
    "#version 330 core\n"
    "uniform sampler2D u_y, u_u, u_v; uniform vec2 u_res, u_src;\n"
    "out vec4 frag;\n"
    "void main() {\n"
    "  vec2 uv = gl_FragCoord.xy / u_res;\n"
    "  float sa = u_src.x / u_src.y, da = u_res.x / u_res.y;\n"
    "  vec2 k = sa > da ? vec2(da / sa, 1.0) : vec2(1.0, sa / da);\n"
    "  uv = 0.5 + (uv - 0.5) * k; uv.y = 1.0 - uv.y;\n"
    "  float y = 1.1643 * (texture(u_y, uv).r - 0.0625), u = texture(u_u, uv).r - 0.5, v = texture(u_v, uv).r - 0.5;\n"
    "  frag = vec4(clamp(vec3(y + 1.7927 * v, y - 0.2132 * u - 0.5329 * v, y + 2.1124 * u), 0.0, 1.0), 1.0);\n"
    "}\n";

static GLuint compile(GLenum type, const char *src, const char *what) {
    GLuint s = glCreateShader(type);
    glShaderSource(s, 1, &src, NULL);
    glCompileShader(s);
    GLint ok;
    glGetShaderiv(s, GL_COMPILE_STATUS, &ok);
    if (!ok) {
        char log[2048];
        glGetShaderInfoLog(s, sizeof log, NULL, log);
        fprintf(stderr, "mathwall: %s does not compile:\n%s\n", what, log);
        glDeleteShader(s);
        return 0;
    }
    return s;
}
static GLuint program(const char *vs, const char *fs, const char *what) {
    GLuint v = compile(GL_VERTEX_SHADER, vs, what), f = compile(GL_FRAGMENT_SHADER, fs, what);
    if (!v || !f) return 0;
    GLuint p = glCreateProgram();
    glAttachShader(p, v);
    glAttachShader(p, f);
    glLinkProgram(p);
    GLint ok;
    glGetProgramiv(p, GL_LINK_STATUS, &ok);
    if (!ok) { fprintf(stderr, "mathwall: %s does not link\n", what); return 0; }
    return p;
}

// A scene file becomes a program: shared header + the file + the shared main().
static GLuint scene_program(Scene *s) {
    if (s->tried) return s->prog;
    s->tried = 1;
    char *head = slurp(scene_dir, "_common.glsl"), *body = slurp(scene_dir, s->path), *tail = slurp(scene_dir, "_main.glsl");
    if (head && body && tail) {
        const char *pre = s->feedback ? "#define MATHWALL_FEEDBACK 1\n" : "";
        size_t n = strlen(pre) + strlen(head) + strlen(body) + strlen(tail) + 32;
        char *src = malloc(n);
        const char *ver_end = strchr(head, '\n');
        if (s->feedback && ver_end) {
            size_t vlen = (size_t)(ver_end - head + 1);
            snprintf(src, n, "%.*s%s%s\n#line 1\n%s\n%s", (int)vlen, head, pre, ver_end + 1, body, tail);
        } else {
            snprintf(src, n, "%s\n#line 1\n%s\n%s", head, body, tail);      // errors are reported with the file's own line numbers
        }
        s->prog = program(SCREEN_VS, src, s->path);
        free(src);
    } else fprintf(stderr, "mathwall: %s: missing _common.glsl, _main.glsl or the scene itself in %s\n", s->name, scene_dir);
    free(head); free(body); free(tail);
    return s->prog;
}

static FILE *spawn_pipe(char *const argv[], pid_t *pid_out) {
    int pfd[2];
    if (pipe(pfd) < 0) return NULL;
    pid_t pid = fork();
    if (pid < 0) { close(pfd[0]); close(pfd[1]); return NULL; }
    if (pid == 0) {
        close(pfd[0]);
        dup2(pfd[1], STDOUT_FILENO);
        close(pfd[1]);
        execvp(argv[0], argv);
        _exit(127);
    }
    close(pfd[1]);
    if (pid_out) *pid_out = pid;
    FILE *f = fdopen(pfd[0], "r");
    if (!f) { close(pfd[0]); waitpid(pid, NULL, 0); if (pid_out) *pid_out = -1; }
    return f;
}

static void close_video(void) {
    if (vpipe) fclose(vpipe);
    vpipe = NULL;
    if (vpid > 0) {
        kill(vpid, SIGTERM);
        waitpid(vpid, NULL, 0);
        vpid = -1;
    }
    playing = NULL;
}

static int open_video(Scene *s) {
    close_video();
    if (s->kind == VIDEO && playing != s) yuv_ready = 0;
    char line[128], full[1200], vf[256];
    if (s->path[0] == '/') snprintf(full, sizeof full, "%s", s->path);
    else snprintf(full, sizeof full, "%s/%s", scene_dir, s->path);
    char *probe_argv[] = {
        "ffprobe", "-v", "error", "-select_streams", "v:0",
        "-show_entries", "stream=width,height,r_frame_rate",
        "-of", "csv=p=0", full, NULL
    };
    pid_t ppid = -1;
    FILE *p = spawn_pipe(probe_argv, &ppid);
    int w = 0, h = 0, num = 0, den = 1;
    if (p) {
        if (fgets(line, sizeof line, p)) sscanf(line, "%d,%d,%d/%d", &w, &h, &num, &den);
        fclose(p);
    }
    if (ppid > 0) waitpid(ppid, NULL, 0);
    if (w <= 0 || h <= 0) { fprintf(stderr, "mathwall: cannot read %s\n", s->path); return 0; }
    if (s->kind == VIDEO) {
        if (den > 0 && num > 0) s->fps = (num + den / 2) / den;
        w &= ~1; h &= ~1;
        vyuv = 1;
        if (w != vw || h != vh || !vbuf) { free(vbuf); vbuf = malloc((size_t)w * h * 3 / 2); vw = w; vh = h; }
        snprintf(vf, sizeof vf, "crop=%d:%d:0:0", w, h);
        playing = s;
        char *ff_argv[] = {
            "ffmpeg", "-nostdin", "-loglevel", "quiet", "-threads", "1",
            "-filter_threads", "1", "-flags", "low_delay", "-i", full,
            "-an", "-vf", vf, "-f", "rawvideo", "-pix_fmt", "yuv420p", "-", NULL
        };
        vpipe = spawn_pipe(ff_argv, &vpid);
    } else {
        w = screen_w; h = screen_h;
        vyuv = 0;
        free(vbuf); vbuf = malloc((size_t)w * h * 3); vw = w; vh = h;
        snprintf(vf, sizeof vf,
                 "scale=%d:%d:force_original_aspect_ratio=increase:flags=lanczos,crop=%d:%d,vflip",
                 w, h, w, h);
        char *ff_argv[] = {
            "ffmpeg", "-nostdin", "-loglevel", "quiet", "-i", full,
            "-an", "-vf", vf, "-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-", NULL
        };
        vpipe = spawn_pipe(ff_argv, &vpid);
    }
    return vpipe != NULL;
}

static int read_video(void) {
    for (int attempt = 0; attempt < 2; attempt++) {
        if (!vpipe) return 0;
        size_t need = vyuv ? (size_t)vw * vh * 3 / 2 : (size_t)vw * vh * 3, got = 0;
        while (got < need) {
            size_t n = fread(vbuf + got, 1, need - got, vpipe);
            if (!n) break;
            got += n;
        }
        if (got == need) return 1;
        if (!vyuv || !playing || got) return 0;
        Scene *again = playing;
        if (!open_video(again)) return 0;
    }
    return 0;
}

static void upload_frame(GLuint rgb_tex, const GLuint *yuv_tex, int fresh) {
    glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
    if (!vyuv) {
        glBindTexture(GL_TEXTURE_2D, rgb_tex);
        if (fresh) glTexImage2D(GL_TEXTURE_2D, 0, GL_RGB8, vw, vh, 0, GL_RGB, GL_UNSIGNED_BYTE, vbuf);
        else glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, vw, vh, GL_RGB, GL_UNSIGNED_BYTE, vbuf);
        return;
    }
    yuv_ready = 1;
    const unsigned char *plane = vbuf;
    for (int i = 0; i < 3; i++) {
        int w = i ? vw / 2 : vw, h = i ? vh / 2 : vh;
        glBindTexture(GL_TEXTURE_2D, yuv_tex[i]);
        if (fresh) {
            glTexImage2D(GL_TEXTURE_2D, 0, GL_R8, w, h, 0, GL_RED, GL_UNSIGNED_BYTE, plane);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
        } else glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, w, h, GL_RED, GL_UNSIGNED_BYTE, plane);
        plane += (size_t)w * h;
    }
}

// column-major 4x4: out = a * b
static void mul(const float *a, const float *b, float *out) {
    float r[16];
    for (int c = 0; c < 4; c++)
        for (int k = 0; k < 4; k++)
            r[c * 4 + k] = a[k] * b[c * 4] + a[4 + k] * b[c * 4 + 1] + a[8 + k] * b[c * 4 + 2] + a[12 + k] * b[c * 4 + 3];
    memcpy(out, r, sizeof r);
}

// Whether a render node (/dev/dri/renderD128) belongs to the GPU the firmware started on: the
// integrated one on a laptop.
static int boot_gpu(const char *node) {
    const char *name = node ? strrchr(node, '/') : NULL;
    char path[128];
    if (!name) return 0;
    snprintf(path, sizeof path, "/sys/class/drm%s/device/boot_vga", name);
    FILE *f = fopen(path, "r");
    int yes = f && fgetc(f) == '1';
    if (f) fclose(f);
    return yes;
}

// A desktop OpenGL 3.3 context with no window and no display server behind it.
static int gl_start(void) {
    // GLVND would also start the NVIDIA driver, which wakes the discrete card: 1.6 s for a still
    // that Mesa draws on the integrated GPU in 50 ms. Mesa only, unless the caller chose.
    static const char *const mesa[] = {"/usr/share/glvnd/egl_vendor.d/50_mesa.json", "/etc/glvnd/egl_vendor.d/50_mesa.json"};
    if (!getenv("__EGL_VENDOR_LIBRARY_FILENAMES") && !getenv("__EGL_VENDOR_LIBRARY_DIRS"))
        for (size_t i = 0; i < sizeof mesa / sizeof *mesa; i++)
            if (!access(mesa[i], R_OK)) { setenv("__EGL_VENDOR_LIBRARY_FILENAMES", mesa[i], 1); break; }
    // The boot GPU's device, so Mesa never opens the other card's node; else whatever Mesa picks.
    EGLDisplay d = EGL_NO_DISPLAY;
    PFNEGLQUERYDEVICESEXTPROC devices = (PFNEGLQUERYDEVICESEXTPROC)eglGetProcAddress("eglQueryDevicesEXT");
    PFNEGLQUERYDEVICESTRINGEXTPROC about = (PFNEGLQUERYDEVICESTRINGEXTPROC)eglGetProcAddress("eglQueryDeviceStringEXT");
    EGLDeviceEXT dev[8];
    EGLint n = 0;
    if (devices && about && devices(8, dev, &n))
        for (EGLint k = 0; k < n && d == EGL_NO_DISPLAY; k++)
            if (boot_gpu(about(dev[k], EGL_DRM_RENDER_NODE_FILE_EXT)))
                d = eglGetPlatformDisplay(EGL_PLATFORM_DEVICE_EXT, dev[k], NULL);
    if (d == EGL_NO_DISPLAY || !eglInitialize(d, NULL, NULL))
        d = eglGetPlatformDisplay(EGL_PLATFORM_SURFACELESS_MESA, EGL_DEFAULT_DISPLAY, NULL);
    if (d == EGL_NO_DISPLAY || !eglInitialize(d, NULL, NULL) || !eglBindAPI(EGL_OPENGL_API)) return 0;
    static const EGLint attrs[] = {EGL_CONTEXT_MAJOR_VERSION, 3, EGL_CONTEXT_MINOR_VERSION, 3,
                                   EGL_CONTEXT_OPENGL_PROFILE_MASK, EGL_CONTEXT_OPENGL_CORE_PROFILE_BIT, EGL_NONE};
    EGLContext c = eglCreateContext(d, EGL_NO_CONFIG_KHR, EGL_NO_CONTEXT, attrs);
    return c != EGL_NO_CONTEXT && eglMakeCurrent(d, EGL_NO_SURFACE, EGL_NO_SURFACE, c);
}

static int file_scene(const char *path) {
    int kind = has_ext(path, VIDEO_EXTS) ? VIDEO : has_ext(path, PICTURE_EXTS) ? PICTURE : -1;
    if (kind < 0 || access(path, R_OK)) { fprintf(stderr, "mathwall: cannot show %s\n", path); return -1; }
    if (file_slot < 0) {
        if (nscenes >= 64) return -1;
        file_slot = nscenes++;
    }
    Scene *s = &scenes[file_slot];
    memset(s, 0, sizeof *s);
    const char *base = strrchr(path, '/');
    snprintf(s->name, sizeof s->name, "%.47s", base ? base + 1 : path);
    snprintf(s->path, sizeof s->path, "%s", path);
    s->kind = kind;
    s->scale = 1;
    s->own = 1;
    return file_slot;
}

int main(int argc, char **argv) {
    int scene = -1, W = 1920, H = 1080, bench = 0, list = 0, force_mood = -1;
    const char *snapshot = NULL, *wanted = NULL;
    double at = 40;
    for (int i = 1; i < argc; i++) {
        if (!strcmp(argv[i], "--list")) list = 1;
        else if (!strcmp(argv[i], "--list-own")) list = 2;
        else if (!strcmp(argv[i], "--at") && i + 1 < argc) at = atof(argv[++i]);
        else if (!strcmp(argv[i], "--bench") && i + 1 < argc) bench = atoi(argv[++i]);
        else if (!strcmp(argv[i], "--snapshot") && i + 1 < argc) snapshot = argv[++i];
        else if (!strcmp(argv[i], "--size") && i + 1 < argc) sscanf(argv[++i], "%dx%d", &W, &H);
        else if (!strcmp(argv[i], "--scene") && i + 1 < argc) wanted = argv[++i];
        else if (!strcmp(argv[i], "--mood") && i + 1 < argc) force_mood = !strcmp(argv[++i], "light");
        else { list = -1; break; }
    }
    if (list < 0 || (!list && !snapshot && bench < 1)) {
        fprintf(stderr, "usage: mathwall --snapshot FILE.ppm [--size WxH] [--at SECONDS] [--scene NAME|FILE] [--mood light|dark]\n"
                        "       mathwall --bench N [--size WxH] [--scene NAME]\n"
                        "       mathwall --list | --list-own\n");
        return 2;
    }
    find_scene_files();
    if (list) {
        for (int k = 0; k < nscenes; k++)
            if (list == 1 || scenes[k].own) puts(scenes[k].name);
        return 0;
    }
    for (int k = 0; wanted && wanted[0] != '/' && k < nscenes; k++)
        if (!strcmp(wanted, scenes[k].name)) scene = k;
    if (wanted && wanted[0] == '/') scene = file_scene(wanted);
    if (wanted && scene < 0) { fprintf(stderr, "mathwall: no scene called %s (see --list)\n", wanted); return 2; }
    if (W < 16 || H < 16 || W > 16384 || H > 16384) { fprintf(stderr, "mathwall: --size must be between 16x16 and 16384x16384\n"); return 2; }
    srand((unsigned)time(NULL));
    if (scene < 0) scene = rand() % nscenes;
    screen_w = W; screen_h = H;
    if (!gl_start()) { fprintf(stderr, "mathwall: no OpenGL 3.3 (EGL surfaceless)\n"); return 1; }

    GLuint points = program(POINT_VS, POINT_FS, "figure shader"), tone = program(SCREEN_VS, TONE_FS, "tone shader"),
           show = program(SCREEN_VS, SHOW_FS, "show shader"), yuv = program(SCREEN_VS, YUV_FS, "video shader");
    GLuint yuv_tex[3];
    glGenTextures(3, yuv_tex);
    if (!points || !tone || !show || !yuv) return 1;
    GLuint vao, vbo, empty_vao, fbo, sum, art_fbo, art_tex, sim_fbo[2], sim_tex[2], final_fbo, final_tex;
    verts = malloc(sizeof(float) * 5 * POINTS);
    if (!verts) { fprintf(stderr, "mathwall: out of memory\n"); return 1; }
    glGenVertexArrays(1, &vao); glBindVertexArray(vao);
    glGenBuffers(1, &vbo); glBindBuffer(GL_ARRAY_BUFFER, vbo);
    glBufferData(GL_ARRAY_BUFFER, sizeof(float) * 5 * POINTS, NULL, GL_DYNAMIC_DRAW);
    glEnableVertexAttribArray(0); glVertexAttribPointer(0, 4, GL_FLOAT, GL_FALSE, 5 * sizeof(float), (void *)0);
    glEnableVertexAttribArray(1); glVertexAttribPointer(1, 1, GL_FLOAT, GL_FALSE, 5 * sizeof(float), (void *)(4 * sizeof(float)));
    glGenVertexArrays(1, &empty_vao);
    // sum: where lines add up (floating point).  art: where a shader scene is painted, possibly smaller than the screen.
    glGenFramebuffers(1, &fbo); glGenTextures(1, &sum);
    glBindTexture(GL_TEXTURE_2D, sum);
    glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA16F, W, H, 0, GL_RGBA, GL_HALF_FLOAT, NULL);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
    glBindFramebuffer(GL_FRAMEBUFFER, fbo);
    glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, sum, 0);
    glGenFramebuffers(1, &art_fbo); glGenTextures(1, &art_tex);
    glBindTexture(GL_TEXTURE_2D, art_tex);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    glBindFramebuffer(GL_FRAMEBUFFER, art_fbo);
    glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, art_tex, 0);
    // sim: half-res ping-pong half-float buffers for stateful PDE / feedback shaders
    int sim_w = W / 2 > 0 ? W / 2 : 1, sim_h = H / 2 > 0 ? H / 2 : 1;
    glGenFramebuffers(2, sim_fbo); glGenTextures(2, sim_tex);
    for (int i = 0; i < 2; i++) {
        glBindTexture(GL_TEXTURE_2D, sim_tex[i]);
        glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA16F, sim_w, sim_h, 0, GL_RGBA, GL_HALF_FLOAT, NULL);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
        glBindFramebuffer(GL_FRAMEBUFFER, sim_fbo[i]);
        glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, sim_tex[i], 0);
    }
    // final: every scene ends up here, and the picture file is read from it
    glGenFramebuffers(1, &final_fbo); glGenTextures(1, &final_tex);
    glBindTexture(GL_TEXTURE_2D, final_tex);
    glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, W, H, 0, GL_RGBA, GL_UNSIGNED_BYTE, NULL);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
    glBindFramebuffer(GL_FRAMEBUFFER, final_fbo);
    glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, final_tex, 0);
    glEnable(GL_PROGRAM_POINT_SIZE);
    load_palette();
    if (force_mood >= 0) light_mood = force_mood;

    // Every scene is drawn at the same moment (--at), so its still always looks the same.
    double clock = at, bench_start = 0;
    const int moving = 1;
    int pending = scene, art_w = 0, art_h = 0, frames = 0, ping = 0, sim_frame = 0;
    const float mx = 0.0f, my = 0.0f, mvx = 0.0f, mvy = 0.0f;
    double video_at = 0;
    scene = -1;
    for (;;) {
        if (pending >= 0) {
            int tries = 0;
            while (scenes[pending].kind == SHADER && !scene_program(&scenes[pending]) && tries++ < nscenes)
                pending = (pending + 1) % nscenes;          // a scene that does not compile is skipped
            scene = pending; pending = -1;
            if (scenes[scene].kind == ORBIT) {
                fill_orbit(&scenes[scene]);
                glBindBuffer(GL_ARRAY_BUFFER, vbo);
                glBufferSubData(GL_ARRAY_BUFFER, 0, sizeof(float) * 5 * nverts, verts);
            }
            int filmed = scenes[scene].kind == VIDEO || scenes[scene].kind == PICTURE;
            if (!filmed) close_video();
            if (filmed && open_video(&scenes[scene]) && read_video()) {
                art_w = vw; art_h = vh;
                upload_frame(art_tex, yuv_tex, 1);
            }
            if (scenes[scene].kind == PICTURE) close_video();
            if (scenes[scene].kind == SHADER) {
                int w = (int)(W * scenes[scene].scale), h = (int)(H * scenes[scene].scale);
                if (w != art_w || h != art_h) {
                    art_w = w; art_h = h;
                    glBindTexture(GL_TEXTURE_2D, art_tex);
                    glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, w, h, 0, GL_RGBA, GL_UNSIGNED_BYTE, NULL);
                }
                if (scenes[scene].feedback) {
                    sim_frame = 0;
                    ping = 0;
                    for (int i = 0; i < 2; i++) {
                        glBindFramebuffer(GL_FRAMEBUFFER, sim_fbo[i]);
                        glClearColor(0, 0, 0, 0);
                        glClear(GL_COLOR_BUFFER_BIT);
                    }
                }
            }
        }
        const Scene *s = &scenes[scene];
        double t = now_seconds();

        if (s->kind == VIDEO || s->kind == PICTURE) {
            if (s->kind == VIDEO && moving && t - video_at >= 1.0 / (s->fps > 0 ? s->fps : 30) - 0.002) {
                video_at = t;
                if (read_video()) upload_frame(art_tex, yuv_tex, 0);
            }
            glBindFramebuffer(GL_FRAMEBUFFER, final_fbo);
            glViewport(0, 0, W, H);
            glDisable(GL_BLEND);
            if (s->kind == VIDEO && vyuv && yuv_ready) {
                glUseProgram(yuv);
                for (int i = 0; i < 3; i++) { glActiveTexture(GL_TEXTURE0 + i); glBindTexture(GL_TEXTURE_2D, yuv_tex[i]); }
                glActiveTexture(GL_TEXTURE0);
                glUniform1i(glGetUniformLocation(yuv, "u_y"), 0);
                glUniform1i(glGetUniformLocation(yuv, "u_u"), 1);
                glUniform1i(glGetUniformLocation(yuv, "u_v"), 2);
                glUniform2f(glGetUniformLocation(yuv, "u_res"), (float)W, (float)H);
                glUniform2f(glGetUniformLocation(yuv, "u_src"), (float)vw, (float)vh);
            } else {
                glUseProgram(show);
                glBindTexture(GL_TEXTURE_2D, art_tex);
                glUniform2f(glGetUniformLocation(show, "u_res"), (float)W, (float)H);
                glUniform3fv(glGetUniformLocation(show, "u_bg"), 1, srgb[C_BG]);
                glUniform1f(glGetUniformLocation(show, "u_fade"), s->kind == VIDEO ? 0.0f : 1.0f);
            }
            glBindVertexArray(empty_vao);
            glDrawArrays(GL_TRIANGLES, 0, 3);
        } else if (s->kind == SHADER) {
            glDisable(GL_BLEND);
            glUseProgram(s->prog);
            glUniform1f(glGetUniformLocation(s->prog, "u_time"), (float)clock);
            glUniform2f(glGetUniformLocation(s->prog, "u_res"), (float)art_w, (float)art_h);
            glUniform1f(glGetUniformLocation(s->prog, "u_light"), (float)light_mood);
            glUniform4f(glGetUniformLocation(s->prog, "u_mouse"), mx, my, mvx, mvy);
            glUniform1i(glGetUniformLocation(s->prog, "u_prev"), 1);
            for (int c = 0; c < NCOL; c++) glUniform3fv(glGetUniformLocation(s->prog, COLOUR_UNIFORMS[c]), 1, srgb[c]);
            glBindVertexArray(empty_vao);

            if (s->feedback && (moving || sim_frame == 0)) {
                int steps = snapshot && sim_frame == 0 ? 480 : (s->substeps > 0 ? s->substeps : 1);
                glViewport(0, 0, sim_w, sim_h);
                glUniform1i(glGetUniformLocation(s->prog, "u_pass"), 0);
                GLint loc_frame = glGetUniformLocation(s->prog, "u_frame");
                for (int st = 0; st < steps; st++) {
                    glBindFramebuffer(GL_FRAMEBUFFER, sim_fbo[ping]);
                    glActiveTexture(GL_TEXTURE1);
                    glBindTexture(GL_TEXTURE_2D, sim_tex[1 - ping]);
                    glUniform1i(loc_frame, sim_frame++);
                    glDrawArrays(GL_TRIANGLES, 0, 3);
                    ping ^= 1;
                }
            }
            if (s->feedback) {
                glActiveTexture(GL_TEXTURE1);
                glBindTexture(GL_TEXTURE_2D, sim_tex[1 - ping]);
                glUniform1i(glGetUniformLocation(s->prog, "u_frame"), sim_frame);
            }
            glActiveTexture(GL_TEXTURE0);
            glBindFramebuffer(GL_FRAMEBUFFER, art_fbo);
            glViewport(0, 0, art_w, art_h);
            glUniform1i(glGetUniformLocation(s->prog, "u_pass"), 1);
            glDrawArrays(GL_TRIANGLES, 0, 3);

            glBindFramebuffer(GL_FRAMEBUFFER, final_fbo);
            glViewport(0, 0, W, H);
            glUseProgram(show);
            glBindTexture(GL_TEXTURE_2D, art_tex);
            glUniform2f(glGetUniformLocation(show, "u_res"), (float)W, (float)H);
            glUniform3fv(glGetUniformLocation(show, "u_bg"), 1, srgb[C_BG]);
            glUniform1f(glGetUniformLocation(show, "u_fade"), 1.0f);
            glDrawArrays(GL_TRIANGLES, 0, 3);
        } else {
            // camera: orbits turn gently with cursor parallax; flat figures sway toward the pointer
            float turn = (float)(clock * 0.055) + mx * 0.16f, nod = 0.35f + 0.18f * sinf((float)clock * 0.031f) + my * 0.14f, spin = 0;
            if (s->kind == CURVE) { turn = 0.16f * sinf((float)clock * 0.06f) + mx * 0.14f; nod = 0.12f * sinf((float)clock * 0.045f) + my * 0.12f; }
            if (s->kind == DOTS) { turn = 0.24f * sinf((float)clock * 0.05f) + mx * 0.15f; nod = 0.42f + 0.10f * sinf((float)clock * 0.035f) + my * 0.12f; spin = (float)(clock * 0.03); }
            float aspect = (float)W / H, fl = 1.0f / tanf(0.34f), n = 0.1f, f = 10.0f;
            float proj[16] = {fl / aspect, 0, 0, 0, 0, fl, 0, 0, 0, 0, (f + n) / (n - f), -1, 0, 0, 2 * f * n / (n - f), 0};
            float back[16] = {1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, -3.1f, 1};
            float ry[16] = {cosf(turn), 0, -sinf(turn), 0, 0, 1, 0, 0, sinf(turn), 0, cosf(turn), 0, 0, 0, 0, 1};
            float rx[16] = {1, 0, 0, 0, 0, cosf(nod), sinf(nod), 0, 0, -sinf(nod), cosf(nod), 0, 0, 0, 0, 1};
            float rz[16] = {cosf(spin), sinf(spin), 0, 0, -sinf(spin), cosf(spin), 0, 0, 0, 0, 1, 0, 0, 0, 0, 1};
            float mvp[16];
            mul(ry, rz, mvp); mul(rx, mvp, mvp); mul(back, mvp, mvp); mul(proj, mvp, mvp);

            glBindVertexArray(vao);
            if (s->kind != ORBIT) {
                if (s->kind == CURVE) fill_curve(clock); else fill_dots(clock);
                glBindBuffer(GL_ARRAY_BUFFER, vbo);
                glBufferSubData(GL_ARRAY_BUFFER, 0, sizeof(float) * 5 * nverts, verts);
            }
            glBindFramebuffer(GL_FRAMEBUFFER, fbo);
            glViewport(0, 0, W, H);
            glClearColor(0, 0, 0, 0); glClear(GL_COLOR_BUFFER_BIT);
            glEnable(GL_BLEND); glBlendFunc(GL_ONE, GL_ONE);
            glUseProgram(points);
            glUniformMatrix4fv(glGetUniformLocation(points, "u_mvp"), 1, GL_FALSE, mvp);
            glUniform1f(glGetUniformLocation(points, "u_time"), (float)clock);
            glUniform1f(glGetUniformLocation(points, "u_size"), H / 1080.0f * 3.2f);
            glUniform3fv(glGetUniformLocation(points, "u_a"), 1, linear[C_A]);
            glUniform3fv(glGetUniformLocation(points, "u_b"), 1, linear[C_B]);
            glUniform1f(glGetUniformLocation(points, "u_light"), (float)light_mood);
            GLint mode = glGetUniformLocation(points, "u_mode");
            if (s->kind == DOTS) {
                glUniform1i(mode, 2); glDrawArrays(GL_POINTS, 0, nverts);
            } else {
                glUniform1i(mode, 0); glDrawArrays(GL_LINE_STRIP, 0, nverts);
                glUniform1i(mode, 1); glDrawArrays(GL_POINTS, 0, nverts);
            }

            glBindFramebuffer(GL_FRAMEBUFFER, final_fbo);
            glDisable(GL_BLEND);
            glUseProgram(tone);
            glBindTexture(GL_TEXTURE_2D, sum);
            glUniform2f(glGetUniformLocation(tone, "u_res"), (float)W, (float)H);
            glUniform3fv(glGetUniformLocation(tone, "u_bg"), 1, linear[C_BG]);
            glUniform3fv(glGetUniformLocation(tone, "u_deep"), 1, linear[C_DEEP]);
            glUniform1f(glGetUniformLocation(tone, "u_light"), (float)light_mood);
            glUniform1f(glGetUniformLocation(tone, "u_fade"), 1.0f);
            glUniform1f(glGetUniformLocation(tone, "u_gain"), (light_mood ? 0.55f : 0.85f) * (s->kind == DOTS ? 1.6f : 1.0f));
            glBindVertexArray(empty_vao);
            glDrawArrays(GL_TRIANGLES, 0, 3);
        }

        glFinish();
        if (bench) {
            if (frames == 5) bench_start = now_seconds();          // the first frames pay for compiling
            if (++frames == bench + 5) {
                printf("%s: %.2f ms per frame at %dx%d\n", s->name, (now_seconds() - bench_start) * 1000 / bench, W, H);
                return 0;
            }
            clock += 1.0 / 30;
            continue;
        }
        unsigned char *px = malloc((size_t)W * H * 3);
        if (!px) { fprintf(stderr, "mathwall: out of memory\n"); return 1; }
        glBindFramebuffer(GL_READ_FRAMEBUFFER, final_fbo);
        glPixelStorei(GL_PACK_ALIGNMENT, 1);
        glReadPixels(0, 0, W, H, GL_RGB, GL_UNSIGNED_BYTE, px);
        FILE *out = fopen(snapshot, "wb");
        if (!out) { fprintf(stderr, "mathwall: cannot write %s\n", snapshot); return 1; }
        fprintf(out, "P6\n%d %d\n255\n", W, H);
        for (int row = H - 1; row >= 0; row--) fwrite(px + (size_t)row * W * 3, 3, W, out);   // GL rows run bottom-up
        int bad = ferror(out) | fclose(out);
        close_video();
        if (bad) { fprintf(stderr, "mathwall: cannot write %s\n", snapshot); return 1; }
        return 0;
    }
}
