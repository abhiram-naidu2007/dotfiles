
#ifdef MATHWALL_FEEDBACK
void main() {
    vec2 res = u_pass == 0 ? vec2(textureSize(u_prev, 0)) : u_res;
    vec2 uv = gl_FragCoord.xy / res;
    vec2 q = (gl_FragCoord.xy * 2.0 - res) / res.y;
    px = 2.0 / res.y;
    if (u_pass == 0) {
        frag = step_sim(uv, q, u_time);
    } else {
        vec3 c = scene(uv, q, u_time);
        c += (hash(gl_FragCoord.xy + 0.37) - 0.5) / 255.0;
        frag = vec4(c, 1.0);
    }
}
#else
void main() {
    vec2 uv = gl_FragCoord.xy / u_res;
    vec2 q = (gl_FragCoord.xy * 2.0 - u_res) / u_res.y;
    px = 2.0 / u_res.y;
    vec3 c = scene(uv, q, u_time);
    c += (hash(gl_FragCoord.xy + 0.37) - 0.5) / 255.0;      // one grey level of noise: no banding in gradients
    frag = vec4(c, 1.0);
}
#endif
