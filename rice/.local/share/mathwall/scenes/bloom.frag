// scale 0.66
// Fluent bloom: glass petals around one point, turning so slowly you only notice it later.
// Each petal is a leaf outline with a crease; the light comes through where they overlap.

vec4 petal(vec2 q, vec2 c, float ang, float len, float wid, vec3 ca, vec3 cb) {
    vec2 d = q - c;
    float u = dot(d, vec2(cos(ang), sin(ang)));
    float v = dot(d, vec2(-sin(ang), cos(ang)));
    float t = u / len;
    float half_w = wid * pow(clamp(sin(clamp(t, 0.0, 1.0) * PI), 0.0, 1.0), 0.8);
    float inside = smoothstep(px * 1.5, -px * 1.5, abs(v) - half_w) * step(0.0, t) * step(t, 1.0);
    float fold = 0.72 + 0.28 * clamp(v / max(half_w, 1e-3), -1.0, 1.0);
    float rim = smoothstep(px * 4.0, 0.0, half_w - abs(v)) * inside;
    vec3 col = mix(ca, cb, clamp(t, 0.0, 1.0)) * fold + rim * 0.35;
    return vec4(col, inside * 0.72);
}

vec3 scene(vec2 uv, vec2 q, float t) {
    vec3 c = mix(u_deep, u_bg, smoothstep(-1.0, 1.0, -q.y) * 0.6);
    vec2 ctr = vec2(0.42, -0.12);
    c += u_a * 0.22 * exp(-dot(q - ctr, q - ctr) * 1.4);
    if (u_light > 0.5) c = mix(u_bg, u_deep, 0.15);
    vec3 pal[5] = vec3[5](mix(u_a, vec3(1.0), 0.25), u_a, u_blue, u_b, mix(u_b, vec3(1.0), 0.3));
    float turn = 0.03 * sin(t * 0.021) + t * 0.004;
    vec3 glow = vec3(0.0);
    for (int i = 0; i < 7; i++) {
        float fi = float(i);
        float ang = -0.55 + fi * (TAU / 7.0) * 0.42 + turn + 0.02 * sin(t * 0.05 + fi);
        vec4 p = petal(q, ctr, ang, 0.86 + 0.08 * hash1(fi), 0.26 + 0.04 * hash1(fi + 7.0), pal[i % 5], pal[(i + 2) % 5]);
        c = mix(c, p.rgb, p.a);
        glow += pal[i % 5] * p.a;
    }
    // bloom: light that leaks around the glass
    float halo = exp(-length(q - ctr - vec2(0.25, 0.1)) * 1.6);
    c += glow * 0.04 + u_a * halo * 0.06 * (1.0 - u_light);
    return c;
}
