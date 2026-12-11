// fps 12
// Spider-Verse night: a halftone sky, a printed moon and a skyline that never quite registers.
// Drawn on twos, like the film: twelve held frames a second, so it also costs half the GPU.

// round dots on a rotated grid; `amount` is the share of each cell that is ink
float dots(vec2 p, float cell, float ang, float amount) {
    vec2 g = rot(ang) * p / cell;
    float d = length(fract(g) - 0.5);
    float r = sqrt(clamp(amount, 0.0, 1.0) / PI);
    float aa = 0.9 * px / cell;
    return smoothstep(r + aa, r - aa, d);
}

// 1 inside a building of the skyline, plus its lit windows in .y
vec2 city(vec2 q, float t) {
    float col = floor((q.x + 8.0) * 3.2);
    float x0 = col / 3.2 - 8.0, w = 1.0 / 3.2;
    float h = -0.62 + 0.62 * hash1(col * 1.7) + 0.25 * step(0.8, hash1(col * 3.1));
    float gap = 0.012 + 0.03 * hash1(col * 5.3);
    float inx = step(x0 + gap, q.x) * step(q.x, x0 + w - gap);
    float spire = step(0.7, hash1(col * 9.1)) * step(abs(q.x - (x0 + w * 0.5)), 0.012) * step(q.y, h + 0.14);
    float b = max(inx * step(q.y, h), spire);
    vec2 cell = vec2((q.x - x0) / 0.045, (h - q.y) / 0.06);
    vec2 id = floor(cell);
    float win = step(0.25, fract(cell.x)) * step(fract(cell.x), 0.7) * step(0.3, fract(cell.y)) * step(fract(cell.y), 0.75);
    float lit = win * step(0.72, hash(id + col * 13.0 + floor(t / 6.0) * 0.37)) * step(0.5, cell.y) * inx * step(q.y, h);
    return vec2(b, lit);
}

vec3 scene(vec2 uv, vec2 q, float t) {
    float f = floor(t * 12.0);                       // the held frame
    float jit = 0.004 + 0.004 * hash1(f * 0.37);     // the press shifts a little every frame
    // a glitch band now and then
    float band = step(0.93, hash1(floor(t * 2.0) * 1.3)) * step(abs(q.y - (hash1(floor(t * 2.0)) * 1.6 - 0.8)), 0.025);
    q.x += band * 0.06 * (hash1(f) - 0.5) * 2.0;

    vec3 ink = mix(vec3(0.035, 0.02, 0.07), u_fg, u_light * 0.9);
    vec3 skyc = mix(u_deep, mix(u_deep, u_a, 0.35), smoothstep(1.0, -0.6, q.y));
    if (u_light > 0.5) skyc = mix(u_bg, u_deep, 0.3);
    vec3 c = skyc;
    c = mix(c, u_a, dots(q, 0.028, 0.26, smoothstep(0.9, -0.7, q.y) * 0.5) * 0.55);

    // the moon, shaded in yellow halftone towards its lower left
    vec2 m = vec2(0.62, 0.42);
    float r = 0.33, d = length(q - m);
    float disc = smoothstep(r + px, r - px, d);
    float shade = clamp(0.95 - 0.5 * (dot(q - m, vec2(-0.7, -0.7)) / r + 1.0) * 0.5, 0.2, 0.95);
    c = mix(c, u_yellow * 0.35 + c * 0.65, disc);
    c = mix(c, u_yellow, disc * dots(q, 0.018, 0.78, shade));
    c = mix(c, ink, smoothstep(2.5 * px, 0.8 * px, abs(d - r)));

    // action lines out of the moon, on twos
    float a = atan(q.y - m.y, q.x - m.x);
    float rays = step(0.985, sin(a * 48.0 + 1.3 + 0.08 * hash1(f))) * smoothstep(r * 1.15, r * 1.7, d) * smoothstep(3.0, 1.2, d);
    c = mix(c, u_fg, rays * 0.3);

    // the skyline printed three times: cyan and magenta plates off register, then ink
    vec2 sc = city(q + vec2(-jit * 2.2, jit), t);
    vec2 sm = city(q + vec2(jit * 1.8, -jit * 0.8), t);
    vec2 s = city(q, t);
    c = mix(c, u_b, sc.x * 0.9);
    c = mix(c, u_a, sm.x * 0.85);
    c = mix(c, ink, s.x);
    c = mix(c, mix(ink, u_magenta, 0.35), s.x * dots(q, 0.014, 0.78, 0.2 + 0.25 * smoothstep(0.0, -1.0, q.y)) * 0.7);
    c = mix(c, u_yellow, s.y);
    c = mix(c, u_b, sc.y * (1.0 - s.y) * 0.6);

    // the band splits into its colours
    if (band > 0.5) c = vec3(c.r * 1.2, c.g * 0.8, c.b * 1.3);
    return c;
}
