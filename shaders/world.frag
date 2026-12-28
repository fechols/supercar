#version 450
layout(set=0,binding=0) uniform texture2D atlas;
layout(set=0,binding=1) uniform sampler pixel;
layout(location=0) in vec2 uv;
layout(location=1) in vec4 shade;
layout(location=2) in vec4 fog;
#ifdef SUN
layout(set=0,binding=2) uniform texture2D depths;
layout(set=0,binding=3) uniform samplerShadow sun;
layout(set=0,binding=4) uniform texture2D distant;
layout(location=3) in vec3 shadow;
layout(location=4) in vec2 wideUV;
#endif
layout(location=0) out vec4 result;
void main(){
 vec4 c=texture(sampler2D(atlas,pixel),uv)*shade;
 c.rgb+=max(0.,-shade.a)*vec3(.89,.95,1.);
 if(shade.a<0.) c.a=1.;
#ifdef SUN
 vec2 edge=abs(shadow.xy-.5);
 float blend=smoothstep(.36,.49,max(edge.x,edge.y));
 float nearLit=1., farLit=1.;
 if(blend<1.) {
    nearLit=textureLod(sampler2DShadow(depths,sun),vec3(shadow.xy,shadow.z-.00012),0.);
 }
 if(blend>0.) {
    vec2 outer=abs(wideUV-.5);
    float radius=max(outer.x,outer.y);
    if(radius<.49) {
       float lit=textureLod(sampler2DShadow(distant,sun),vec3(wideUV,shadow.z-.00036),0.);
       farLit=mix(lit,1.,smoothstep(.38,.49,radius));
    }
 }
 c.rgb*=1.-vec3(.46,.405,.32)*(1.-mix(nearLit,farLit,blend));
#endif
 result=vec4(mix(c.rgb,fog.rgb,fog.a),c.a);
}
