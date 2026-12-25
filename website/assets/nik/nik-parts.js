// Nik's fur and eyes, as on the home page (website/assets/js/nik.js).
// Fur is drawn as shells: the same surface many times, each a little further
// out, and each keeps only the points where a hair still reaches that far.
// `_fur` holds the combing direction and the hair length. The shells are
// skinned like the skin below them, so they follow every bone.
export const FUR_VERTEX = `#include <skinning_pars_vertex>
attribute float shell; attribute vec4 _fur;
varying vec3 vP,vN,vC,vV; varying float vH,vL; uniform float time;
void main(){
  vH=shell; vP=position; vC=color.rgb; vL=_fur.w*.4*1.2;
  vec3 n=normalize(normal), k=_fur.xyz;
  float h=shell;
  vec3 transformed=position+n*vL*h*(1.-.38*h)+k*vL*h*h*.95;
  transformed.x+=sin(time*1.7+position.y*2.)*vL*h*h*.06;
  vec3 objectNormal=normalize(n+k*.35*h);
  #include <skinbase_vertex>
  #include <skinnormal_vertex>
  #include <skinning_vertex>
  vec4 m=modelViewMatrix*vec4(transformed,1.);
  vN=normalize(normalMatrix*objectNormal); vV=-m.xyz;
  gl_Position=projectionMatrix*m;
}`;

export const FUR_FRAGMENT = `precision highp sampler3D; uniform sampler3D hairs; uniform float pixel; uniform vec3 tint;
varying vec3 vP,vN,vC,vV; varying float vH,vL;
void main(){
  // The level of detail follows the distance, not the viewing angle:
  // otherwise the outline goes bald.
  float n=float(textureSize(hairs,0).x), level=max(0.,log2(length(vV)*pixel*2.3*n));
  vec4 f=textureLod(hairs,vP*2.3,level), g=texture(hairs,vP*.21+.37);
  float len=.84+.16*f.g;
  float a=1.;
  if(vH>.01){
    float r=f.r*1.3-.04, d=r-vH/len*.8, b=.08+.05*level;
    a=smoothstep(-b,b,d)*smoothstep(.0,.02,vL);
    if(a<.25) discard;
  }
  vec3 N=normalize(vN), V=normalize(vV), L=normalize(vec3(-.45,.7,.75));
  float light=dot(N,L)*.5+.5; light*=light;
  float depth=mix(1.,mix(mix(.68,.9,smoothstep(.15,.6,vC.g)),1.08,smoothstep(0.,.7,vH)),smoothstep(0.,.06,vL));
  vec3 c=vC*(.93+.14*f.g)*(.95+.1*g.r);
  vec3 l=mix(vec3(.70,.60,.60),vec3(1.24,1.18,1.08),light);
  l+=vec3(.10,.08,.05)*max(-N.y,0.);
  float rim=pow(1.-max(dot(N,V),0.),3.);
  c=c*l*depth+c*rim*.45*(.4+.6*max(N.y+.4,0.));
  gl_FragColor=vec4(c*tint,a);
  #include <colorspace_fragment>
}`;

export const EYE_VERTEX = `varying vec3 vO,vN;
void main(){vO=normalize(normal);vN=normalize(normalMatrix*normal);gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`;

// Pupil, iris with fibres, two highlights and the lid, all painted on a ball.
export const EYE_FRAGMENT = `uniform vec3 gaze,lid,tint; uniform float closed; varying vec3 vO,vN;
float rnd(float x){return fract(sin(x*91.7)*4375.5);}
float noise(float x,float p){float i=floor(x),f=fract(x);return mix(rnd(mod(i,p)),rnd(mod(i+1.,p)),f*f*(3.-2.*f));}
void main(){
  vec3 o=normalize(vO),n=normalize(vN),z=normalize(gaze),x=normalize(cross(vec3(0,1,0),z)),y=cross(z,x);
  float w=acos(clamp(dot(o,z),-1.,1.)); float q=atan(dot(o,y),dot(o,x))/6.28318+.5;
  float fibre=.6*noise(q*70.,70.)+.4*noise(q*150.,150.);
  float t=clamp((w-.68)/.36,0.,1.);
  vec3 iris=mix(vec3(.13,.042,.006),vec3(.55,.215,.028),smoothstep(0.,.65,t));
  iris*=.55+.75*fibre; iris*=1.-.75*smoothstep(.7,1.,t);
  iris*=mix(.5,1.7,smoothstep(.5,-.8,dot(o,y)));
  vec3 c=mix(vec3(.006,.005,.008),iris,smoothstep(.66,.71,w));
  c=mix(c,vec3(.018,.010,.008),smoothstep(1.0,1.07,w));
  c+=vec3(.05,.06,.09)*pow(max(n.y,0.),2.)*(1.-smoothstep(.0,.9,length(n.xy-vec2(0.,.75))));
  float e=fwidth(n.x)+.012;
  c=mix(c,vec3(1.),smoothstep(e,-e,length((n.xy-vec2(-.30,.36))*vec2(1.,.9))-.215));
  c=mix(c,vec3(.95),smoothstep(e,-e,length(n.xy-vec2(.30,-.34))-.095));
  float g=mix(1.15,-1.1,closed)-o.x*o.x*.12*closed;
  float d=o.y-g;
  c=mix(c,lid*(.42+.75*max(n.y*.6+n.z*.55,0.))*(.86+.28*noise(q*90.+w*3.,90.)),smoothstep(-.01,.01,d));
  c=mix(c,vec3(.02,.012,.01),(1.-smoothstep(.0,.05,abs(d)))*step(.02,closed));
  gl_FragColor=vec4(c*mix(vec3(1.),tint,.6),1.);
  #include <colorspace_fragment>
}`;

export function hairTexture(THREE) {
  const n = 80, cells = 20, size = n / cells, radius = 2.1;
  const data = new Uint8Array(n * n * n * 2);
  let seed = 7;
  const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const wrap = (i) => ((i % n) + n) % n;
  for (let i = 0; i < cells ** 3; i++) {
    const x = ((i % cells) + random()) * size;
    const y = ((Math.floor(i / cells) % cells) + random()) * size;
    const z = (Math.floor(i / cells / cells) + random()) * size;
    const own = Math.floor(random() * 255);
    for (let c = Math.ceil(z - radius); c <= z + radius; c++) {
      for (let b = Math.ceil(y - radius); b <= y + radius; b++) {
        for (let a = Math.ceil(x - radius); a <= x + radius; a++) {
          const near = Math.round(255 * (1 - Math.hypot(a - x, b - y, c - z) / radius));
          const k = (wrap(c) * n * n + wrap(b) * n + wrap(a)) * 2;
          if (near > data[k]) {
            data[k] = near;
            data[k + 1] = own;
          }
        }
      }
    }
  }
  const texture = new THREE.Data3DTexture(data, n, n, n);
  texture.format = THREE.RGFormat;
  texture.wrapS = texture.wrapT = texture.wrapR = THREE.RepeatWrapping;
  texture.minFilter = THREE.LinearMipmapLinearFilter;
  texture.magFilter = THREE.LinearFilter;
  texture.unpackAlignment = 1;
  texture.generateMipmaps = true;
  texture.needsUpdate = true;
  return texture;
}
