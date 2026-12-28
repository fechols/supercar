#version 450
layout(set=0,binding=0) uniform texture2D filtered;
layout(set=0,binding=1) uniform sampler nearestTap;
layout(location=0) in vec3 source;
layout(location=0) out vec4 result;
void main() {
    // The nearest sampler replicates each filtered texel exactly four times.
    result = textureLod(sampler2D(filtered, nearestTap), source.xy, 0.);
}
