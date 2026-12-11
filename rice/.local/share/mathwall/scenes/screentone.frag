// fps 12
// Manga focus lines (shuuchuu-sen) over screentone, in ink and paper. Kept dim at night so the
// desk stays quiet on the eyes: the lines breathe, the dots drift, a red seal sits in the corner.

float tone(vec2 p, float cell, float amount) {
    vec2 g = rot(0.785) * p / cell;
    float d = length(fract(g) - 0.5);
    float r = sqrt(clamp(amount, 0.0, 1.0) / PI);
    float aa = 0.9 * px / cell;
    return smoothstep(r + aa, r - aa, d);
}

vec3 scene(vec2 uv, vec2 q, float t) {
    float f = floor(t * 12.0);
    vec3 paper = u_light > 0.5 ? u_bg : u_deep;
    vec3 ink = u_light > 0.5 ? u_fg : mix(u_deep, u_fg, 0.5);
    vec3 c = paper;
    float d = length(q);
    c = mix(c, ink, tone(q, 0.016, smoothstep(0.35, 1.9, d) * 0.5));
    // uneven wedges converging on the centre; each one has its own start and width
    float k = 220.0;
    float a = (atan(q.y, q.x) + PI) / TAU * k + t * 0.06;
    float id = floor(a), fr = fract(a);
    float s1 = hash1(id), s2 = hash1(id * 7.0 + 3.0);
    float breath = 0.04 * sin(t * 0.6 + s2 * 6.0) * step(0.5, hash1(f * 0.1 + id));
    float w = 0.08 + 0.42 * s1;
    float start = 0.42 + 0.5 * s2 + breath;
    float line = smoothstep(w, w * 0.6, abs(fr - 0.5) * 2.0) * smoothstep(start, start + 0.35, d);
    c = mix(c, ink, line * 0.9);
    // the seal
    vec2 sp = q - vec2(u_res.x / u_res.y - 0.22, -0.72);
    float box = step(max(abs(sp.x), abs(sp.y)), 0.1);
    c = mix(c, u_b, box * (0.75 + 0.25 * hash(floor(gl_FragCoord.xy / 2.0))) * 0.9);
    return c;
}
