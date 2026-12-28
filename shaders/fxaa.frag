#version 450
layout(set=0,binding=0) uniform texture2D scene;
layout(set=0,binding=1) uniform sampler linearTap;
layout(location=0) in vec3 source;
layout(location=0) out vec4 result;

// Directional FXAA on display-referred RGB at one fragment per scene pixel.
const vec2 pixel = 1. / vec2(640., 360.);
float luma(vec3 c) {
    return dot(c, vec3(.299, .587, .114));
}
vec3 tap(vec2 offset, vec2 limits) {
    vec2 p = source.xy + offset * pixel;
    p.y = clamp(p.y, limits.x, limits.y);
    return textureLod(sampler2D(scene, linearTap), p, 0.).rgb;
}
void main() {
    // Clamp even fractional taps to the texel centres of the current view.
    float halfView = source.z * .5;
    vec2 limits = vec2(.5 * pixel.y, 1. - halfView - .5 * pixel.y)
                + step(.5, source.y) * halfView;
    vec3 center = tap(vec2(0.), limits);
    result = vec4(center, 1.);
    if (source.z > .5 && abs(source.y - .5) < pixel.y) return;
    float nw = luma(tap(vec2(-1., -1.), limits));
    float ne = luma(tap(vec2( 1., -1.), limits));
    float sw = luma(tap(vec2(-1.,  1.), limits));
    float se = luma(tap(vec2( 1.,  1.), limits));
    float lo = min(luma(center), min(min(nw, ne), min(sw, se)));
    float hi = max(luma(center), max(max(nw, ne), max(sw, se)));
    if (hi - lo < max(.03125, .125 * hi)) return;

    // Estimate the edge tangent and try short and long spans along it.
    vec2 dir = vec2((sw + se) - (nw + ne), (nw + sw) - (ne + se));
    float bias = max((nw + ne + sw + se) / 32., 1. / 128.);
    dir = clamp(dir / (min(abs(dir.x), abs(dir.y)) + bias), -8., 8.);
    vec3 a = .5 * (tap(-dir / 6., limits) + tap(dir / 6., limits));
    vec3 b = .5 * a + .25 * (tap(-dir * .5, limits) + tap(dir * .5, limits));
    // Reject taps beyond this edge's contrast range, retaining fine lines.
    float y = luma(b);
    result.rgb = mix(center, (y < lo || y > hi) ? a : b, .8);
}
