const float DURATION = 0.16;
const float STRENGTH = 0.55;

vec2 center(vec4 c) { return vec2(c.x + c.z * 0.5, c.y - c.w * 0.5); }

vec2 span(float p, float start, float delta, float reach) {
    if (abs(delta) < 0.001) return abs(p - start) <= reach ? vec2(0.0, 1.0) : vec2(1.0, 0.0);
    float a = (p - start - reach) / delta;
    float b = (p - start + reach) / delta;
    return vec2(min(a, b), max(a, b));
}

void mainImage(out vec4 color, in vec2 at) {
    color = texture(iChannel0, at / iResolution.xy);
    float age = (iTime - iTimeCursorChange) / DURATION;
    if (iFocus == 0 || age < 0.0 || age >= 1.0) return;

    vec2 head = center(iCurrentCursor);
    vec2 from = center(iPreviousCursor);
    if (distance(head, from) < iCurrentCursor.w * 0.8) return;

    vec2 tail = mix(from, head, 1.0 - pow(1.0 - age, 3.0));
    vec2 path = head - tail;
    vec2 reach = max(iCurrentCursor.zw * 0.5, vec2(1.0));
    vec2 x = span(at.x, tail.x, path.x, reach.x);
    vec2 y = span(at.y, tail.y, path.y, reach.y);
    float enter = max(max(x.x, y.x), 0.0);
    float leave = min(min(x.y, y.y), 1.0);
    if (enter > leave) return;

    float glow = STRENGTH * leave * leave;
    color.rgb = mix(color.rgb, iCursorColor, glow);
    color.a = max(color.a, glow);
}
