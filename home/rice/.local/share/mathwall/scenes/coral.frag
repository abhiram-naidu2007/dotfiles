// feedback
// fps 60
// substeps 6
// Gray-Scott reaction-diffusion morphogenesis: living coral and Turing patterns in your palette.

vec4 step_sim(vec2 uv, vec2 q, float t) {
    if (u_frame == 0) {
        float n = fbm(q * 3.2 + vec2(1.7, -2.3));
        float ring = smoothstep(0.06, 0.0, abs(length(q) - 0.35 - 0.12 * sin(atan(q.y, q.x) * 3.0)));
        float seed = max(smoothstep(0.56, 0.62, n), ring);
        float v = clamp(seed, 0.0, 1.0) * 0.5;
        return vec4(1.0 - v, v, 0.0, 1.0);
    }
    vec2 e = 1.0 / vec2(textureSize(u_prev, 0));
    vec2 ab = texture(u_prev, uv).rg;
    vec2 lap = -ab;
    lap += 0.20 * (texture(u_prev, uv + vec2(e.x, 0.0)).rg + texture(u_prev, uv - vec2(e.x, 0.0)).rg
                 + texture(u_prev, uv + vec2(0.0, e.y)).rg + texture(u_prev, uv - vec2(0.0, e.y)).rg);
    lap += 0.05 * (texture(u_prev, uv + vec2(e.x, e.y)).rg + texture(u_prev, uv + vec2(-e.x, e.y)).rg
                 + texture(u_prev, uv + vec2(e.x, -e.y)).rg + texture(u_prev, uv + vec2(-e.x, -e.y)).rg);

    // gently vary feed/kill across coral branching and mitosis regimes
    float wave = 0.5 + 0.5 * sin(q.x * 1.4 + t * 0.04) * cos(q.y * 1.6 - t * 0.03);
    float feed = mix(0.037, 0.054, wave);
    float kill = mix(0.060, 0.0625, 0.5 + 0.5 * cos(q.y * 1.8 + t * 0.025));

    float u = ab.x, v = ab.y;
    float uvv = u * v * v;
    float nu = u + (1.0 * lap.x - uvv + feed * (1.0 - u));
    float nv = v + (0.5 * lap.y + uvv - (feed + kill) * v);

    // cursor nurtures living ridges; gentle self-seeding prevents dying out
    float md = length(q - u_mouse.xy);
    float mspd = clamp(length(u_mouse.zw) * 4.0, 0.0, 1.0);
    nv += exp(-md * md * 280.0) * (0.015 + 0.12 * mspd);
    vec2 orb = vec2(0.45 * cos(t * 0.17), 0.28 * sin(t * 0.23));
    nv += exp(-dot(q - orb, q - orb) * 400.0) * 0.015;

    return vec4(clamp(nu, 0.0, 1.0), clamp(nv, 0.0, 1.0), lap.y, 1.0);
}

vec3 scene(vec2 uv, vec2 q, float t) {
    vec2 e = 2.0 / vec2(textureSize(u_prev, 0));
    float v = texture(u_prev, uv).g;
    float vx = texture(u_prev, uv + vec2(e.x, 0.0)).g - texture(u_prev, uv - vec2(e.x, 0.0)).g;
    float vy = texture(u_prev, uv + vec2(0.0, e.y)).g - texture(u_prev, uv - vec2(0.0, e.y)).g;
    vec3 n = normalize(vec3(-vx * 7.0, -vy * 7.0, 1.0));
    float light = clamp(dot(n, normalize(vec3(0.4, 0.6, 0.7))), 0.0, 1.0);
    float ridge = smoothstep(0.08, 0.34, v);
    float edge = smoothstep(0.10, 0.22, v) * (1.0 - smoothstep(0.24, 0.38, v));

    if (u_light > 0.5) {
        vec3 paper = mix(u_bg, u_deep, 0.08);
        return mix(paper, mix(u_fg, u_a, edge), ridge * 0.88);
    }
    vec3 base = mix(u_deep, u_bg, 0.45 * (1.0 - smoothstep(0.2, 1.7, length(q))));
    vec3 bio = mix(u_a, u_b, 0.5 + 0.5 * sin(v * 9.0 + q.x * 1.5 - t * 0.1));
    vec3 col = mix(base, bio * (0.55 + 0.75 * light), ridge);
    col += u_fg * edge * 0.28 * light;
    return clamp(col, 0.0, 1.0);
}
