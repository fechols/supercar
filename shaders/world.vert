#version 450
layout(location=0) in vec3 position;
layout(location=1) in vec2 tex;
layout(location=2) in vec4 color;
layout(location=3) in vec4 col0;
layout(location=4) in vec4 col1;
layout(location=5) in vec4 col2;
layout(location=6) in vec4 col3;
layout(location=7) in vec4 tint;
layout(location=8) in vec4 haze;
layout(location=14) in vec4 lamp;
layout(location=15) in vec4 beam;
layout(location=0) out vec2 uv;
layout(location=1) out vec4 shade;
layout(location=2) out vec4 fog;
#ifdef SUN
layout(location=9) in vec4 sun0;
layout(location=10) in vec4 sun1;
layout(location=11) in vec4 sun2;
layout(location=12) in vec4 sun3;
layout(location=13) in vec4 cascade;
layout(location=3) out vec3 shadow;
layout(location=4) out vec2 wideUV;
#endif
void main(){
 gl_Position=mat4(col0,col1,col2,col3)*vec4(position,1.);
#ifdef SUN
 vec4 light=mat4(sun0,sun1,sun2,sun3)*vec4(position,1.);
 shadow=vec3(light.xy*vec2(.5,-.5)+.5,light.z);
 wideUV=(light.xy*cascade.xy+cascade.zw)*vec2(.5,-.5)+.5;
#endif
 uv=tex;
 shade=color*tint;
 // Surface normals and a glass flag are packed into the car vertex colors.
 // Reflected sky and roadside bands move as the car turns under the camera.
 if(tint.w<0.) {
    vec3 n=color.xyz*2.-1.;
    vec3 view=normalize(vec3(col0.w,col1.w,col2.w));
    vec3 refl=reflect(view,n);
    float up=refl.y+.13*refl.x;
    float sky=smoothstep(-.06,.13,up);
    float line=max(0.,1.-abs(up-.19)*8.);
    float shine=max(0.,dot(refl,vec3(.42,.77,-.48)));
    shine*=shine; shine*=shine; shine*=shine;
    bool glass=color.a>.006;
    float light=.8+.22*n.y-.09*n.x+.04*n.z;
    float gloss=glass ? .07+.19*sky+.12*line : .013+.045*sky+.055*line+.24*shine*shine;
    shade=vec4(tint.rgb*light*(glass?.62:1.),-gloss*tint.g);
 }
 if(lamp.w>0.) {
    vec3 p=(position-lamp.xyz)*beam.w;
    float d=dot(p,beam.xyz);
    float q=length(p-d*beam.xyz);
    float power=smoothstep(-1.,4.,d)*(1.-smoothstep(18.,82.,d))*(1.-smoothstep(.07,.28,q/max(d,8.)));
    shade.rgb+=power*lamp.w*vec3(.9,.83,.65);
 }
 fog=vec4(haze.rgb,smoothstep(.33,1.,gl_Position.w*haze.a));
}
