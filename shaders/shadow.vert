#version 450
layout(location=0) in vec3 position;
layout(location=9) in vec4 sun0;
layout(location=10) in vec4 sun1;
layout(location=11) in vec4 sun2;
layout(location=12) in vec4 sun3;
#ifdef WIDE
layout(location=13) in vec4 cascade;
#endif
void main(){
 gl_Position=mat4(sun0,sun1,sun2,sun3)*vec4(position,1.);
#ifdef WIDE
 gl_Position.xy=gl_Position.xy*cascade.xy+cascade.zw;
#endif
}
