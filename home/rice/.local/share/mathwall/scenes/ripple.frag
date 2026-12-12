// feedback
// fps 60
// 2D wave interference & caustics: ripples spread from two drifting harmonic drops and your cursor.

vec4 step_sim(vec2 uv, vec2 q, float t) {
    if (u_frame == 0) {
        float h = 0.35 * exp(-dot(q, q) * 18.0) * cos(length(q) * 28.0);
        return vec4(h, h, 0.0, 1.0);
    }
    vec2 e = 1.0 / vec2(textureSize(u_prev, 0));
    vec4 c = texture(u_prev, uv);
    float l = texture(u_prev, uv - vec2(e.x, 0.0)).r;
    float r = texture(u_prev, uv + vec2(e.x, 0.0)).r;
    float d = texture(u_prev, uv - vec2(0.0, e.y)).r;
    float u = texture(u_prev, uv + vec2(0.0, e.y)).r;
    float lap = l + r + d + u - 4.0 * c.r;
    float h = (2.0 * c.r - c.g + 0.23 * lap) * 0.994;

    // cursor wake + two gentle orbital drops + occasional raindrop
    float mdist = length(q - u_mouse.xy);
    float mspd = clamp(length(u_mouse.zw) * 3.0, 0.0, 1.0);
    h += exp(-mdist * mdist * 320.0) * (0.04 + 0.32 * mspd);

    vec2 p1 = vec2(0.55 * cos(t * 0.23), 0.35 * sin(t * 0.31));
    vec2 p2 = vec2(-0.55 * cos(t * 0.19), 0.38 * sin(t * 0.27));
    h += 0.035 * sin(t * 4.2) * exp(-dot(q - p1, q - p1) * 260.0);
    h += 0.035 * cos(t * 3.7) * exp(-dot(q - p2, q - p2) * 260.0);

    float slot = floor(t * 0.9);
    float ph = fract(t * 0.9);
    if (ph < 0.04) {
        vec2 drop = vec2((hash1(slot * 7.1) - 0.5) * 2.2, (hash1(slot * 13.7) - 0.5) * 1.4);
        h += 0.18 * exp(-dot(q - drop, q - drop) * 280.0);
    }

    float energy = mix(c.b * 0.97, clamp(abs(lap) * 6.0 + mspd * exp(-mdist * mdist * 180.0), 0.0, 1.5), 0.15);
    return vec4(clamp(h, -1.5, 1.5), c.r, energy, 1.0);
}

vec3 scene(vec2 uv, vec2 q, float t) {
    vec2 e = 1.0 / vec2(textureSize(u_prev, 0));
    float h = texture(u_prev, uv).r;
    float hx = texture(u_prev, uv + vec2(e.x, 0.0)).r - texture(u_prev, uv - vec2(e.x, 0.0)).r;
    float hy = texture(u_prev, uv + vec2(0.0, e.y)).r - texture(u_prev, uv - vec2(0.0, e.y)).r;
    vec3 n = normalize(vec3(-hx * 5.0, -hy * 5.0, 1.0));
    float energy = texture(u_prev, uv).b;

    vec3 ldir = normalize(vec3(0.45, 0.55, 0.7));
    float spec = pow(max(dot(reflect(-ldir, n), vec3(0.0, 0.0, 1.0)), 0.0), 42.0);
    float fres = pow(1.0 - max(n.z, 0.0), 3.0);

    if (u_light > 0.5) {
        // paper mood: topographic ink contours + subtle wash
        float contour = smoothstep(0.18, 0.02, abs(fract(h * 7.0) - 0.5));
        vec3 base = mix(u_bg, u_deep, 0.08 + 0.12 * smoothstep(0.2, 1.8, length(q)));
        return mix(base, u_fg, contour * 0.65 + fres * 0.35);
    }

    // refracted caustic floor + iridescent wave crests
    vec2 ruv = uv + n.xy * 0.045;
    float caust = pow(clamp(1.0 - abs(texture(u_prev, ruv).r) * 2.5, 0.0, 1.0), 2.5) * (0.25 + energy * 1.6);
    vec3 bed = mix(u_deep, u_bg, 0.55 + 0.35 * smoothstep(1.7, 0.05, length(q)));
    vec3 tint = mix(u_a, u_b, 0.5 + 0.5 * sin(h * 5.0 + t * 0.15));
    vec3 col = bed + tint * (fres * 0.85 + caust * 0.55 + spec * 0.85);
    col += u_fg * spec * 0.40;
    return clamp(col, 0.0, 1.0);
}
