#version 450
// One triangle covers the target. The FXAA pass uses firstInstance to
// distinguish two 640 x 180 views from one 640 x 360 view.
layout(location=0) out vec3 source;
void main() {
    vec2 uv = vec2((gl_VertexIndex << 1) & 2, gl_VertexIndex & 2);
    gl_Position = vec4(uv * vec2(2., -2.) + vec2(-1., 1.), 0., 1.);
    source = vec3(uv, float(gl_InstanceIndex));
}
