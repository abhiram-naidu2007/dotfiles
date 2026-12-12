// scale 0.75
// fps 30
// 3D raymarched minimal surface (Gyroid + Schwarz-P morph) with volumetric subsurface glow.

float map(vec3 p, vec3 ro, float t) {
    vec3 sp = p * 3.8;
    float morph = 0.5 + 0.5 * sin(t * 0.14);
    float g = dot(sin(sp), cos(sp.yzx));
    float s = (cos(sp.x) + cos(sp.y) + cos(sp.z)) * 0.65;
    float d = mix(g, s, morph * 0.28);
    // open lattice (~70% open space) + smooth camera clearance bubble so ro never clips a wall
    return max((0.76 - abs(d)) / 3.8, 0.38 - length(p - ro));
}

vec3 calc_normal(vec3 p, vec3 ro, float t) {
    vec2 e = vec2(0.002, -0.002);
    return normalize(
        e.xyy * map(p + e.xyy, ro, t) +
        e.yyx * map(p + e.yyx, ro, t) +
        e.yxy * map(p + e.yxy, ro, t) +
        e.xxx * map(p + e.xxx, ro, t)
    );
}

vec3 scene(vec2 uv, vec2 q, float t) {
    vec3 ro = vec3(0.10 * sin(t * 0.13), 0.10 * cos(t * 0.11), t * 0.22);
    vec3 rd = normalize(vec3(q + u_mouse.xy * 0.14, 1.15));
    rd.xy = rot(t * 0.04 + u_mouse.x * 0.18) * rd.xy;
    rd.yz = rot(u_mouse.y * 0.14) * rd.yz;

    float d = 0.05, glow = 0.0;
    vec3 p = ro;
    bool hit = false;
    for (int i = 0; i < 96; i++) {
        p = ro + rd * d;
        float h = map(p, ro, t);
        glow += exp(-abs(h) * 26.0) * 0.018;
        if (h < 0.002) {
            hit = true;
            break;
        }
        d += h * 0.78;
        if (d > 14.0) break;
    }

    vec3 fog = mix(u_deep, u_bg, 0.35 * (1.0 - smoothstep(0.0, 1.5, length(q))));
    if (u_light > 0.5) fog = mix(u_bg, u_deep, 0.12);

    vec3 col = fog;
    if (hit) {
        vec3 n = calc_normal(p, ro, t);
        vec3 ldir = normalize(vec3(0.5, 0.7, -0.4));
        float diff = clamp(dot(n, ldir), 0.0, 1.0);
        float fres = pow(1.0 - max(dot(n, -rd), 0.0), 3.0);
        float vein = 0.5 + 0.5 * sin(p.z * 5.2 + p.x * 4.1 - t * 0.5);
        vec3 surf = mix(u_a, u_b, vein);
        if (u_light > 0.5) {
            col = mix(u_bg, u_fg, (1.0 - diff * 0.65) * 0.75 + fres * 0.25);
        } else {
            col = surf * (0.20 + 0.72 * diff) + mix(u_b, u_fg, 0.4) * fres * 0.65;
        }
        col = mix(col, fog, smoothstep(2.0, 12.5, d));
    }
    if (u_light < 0.5) {
        col += mix(u_a, u_b, 0.5 + 0.5 * sin(t * 0.2 + d * 0.5)) * glow * 0.75;
    }
    return clamp(col, 0.0, 1.0);
}
