// Nik's fur and eyes, as on the home page (website/assets/js/nik.js).
// Fur is drawn as shells: the same surface many times, each a little further
// out, and each keeps only the points where a hair still reaches that far.
// `_fur` holds the combing direction and the hair length. The shells are
// skinned like the skin below them, so they follow every bone.
export const FUR_VERTEX = `#include <skinning_pars_vertex>
attribute float shell; attribute vec4 _fur;
varying vec3 vP,vN,vC,vV,vW,vG,vT; varying float vH,vL; uniform float time;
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
  vW=(modelMatrix*vec4(transformed,1.)).xyz; vG=normalize(mat3(modelMatrix)*objectNormal);
  vec3 hair=n*(1.-.76*h)+k*1.9*h+k*.4; vT=normalize(mat3(modelMatrix)*hair);
  gl_Position=projectionMatrix*m;
}`;

// The light on the fur is the light on the land: the sun with the shadows of
// hills, trees and houses, and the sky. A hair shines along its side, and the
// sun shows through the tips when it stands behind him.
export const furFragment = (light) => `precision highp sampler3D; uniform sampler3D hairs; uniform float pixel;
varying vec3 vP,vN,vC,vV,vW,vG,vT; varying float vH,vL;
${light}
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
  vec3 N=normalize(vG), V=normalize(cameraPosition-vW), T=normalize(vT+(f.g-.5)*.5*N.zxy);
  float furry=smoothstep(0.,.06,vL), lit=sunOn(vW+toSun*.3+N*.05), nl=dot(N,toSun);
  // Deep between the hairs it is darker, and light goes a little round the edge.
  float depth=mix(1.,mix(mix(.50,.80,smoothstep(.15,.6,vC.g)),1.12,smoothstep(0.,.75,vH)),furry);
  vec3 c=vC*(.88+.24*f.g)*(.93+.14*g.r);
  float wrap=max((nl+.35)/1.35,0.);
  vec3 sun=sunColour*(.36*wrap*wrap+.05*wrap)*lit;
  // The sky from above, and from below what the bright land throws back.
  vec3 sky=skyLight*(.72+.28*N.y)*1.25+sunColour*(.075+.05*max(-N.y+.4,0.));
  sky=mix(sky,vec3(dot(sky,vec3(.3,.5,.2))),.35)*(1.+.55*stars);
  vec3 l=sun*mix(vec3(1.),vec3(1.10,.96,.84),1.-smoothstep(0.,.5,wrap))+sky+fireOn(vW,N);
  float edge=1.-max(dot(N,V),0.), th=dot(T,toSun), tv=dot(T,V);
  float shine=pow(max(sqrt(max(1.-th*th,0.))*sqrt(max(1.-tv*tv,0.))-th*tv,0.),22.)*smoothstep(-.1,.4,nl);
  float behind=pow(max(dot(-V,toSun)*.5+.5,0.),2.);
  c=c*l*depth
   +sunColour*lit*furry*(mix(vec3(.5),c,.6)*shine*.10*vH+(c*.6+.05)*pow(edge,2.5)*vH*(.08+.75*behind)*smoothstep(-.75,.3,nl))
   +skyLight*c*pow(edge,3.)*.55*(.5+.5*N.y);
  gl_FragColor=vec4(withHaze(c,vW,cameraPosition),a);
  #include <colorspace_fragment>
}`;

export const EYE_VERTEX = `varying vec3 vO,vN;
void main(){vO=normalize(normal);vN=normalize(normalMatrix*normal);gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`;

// Pupil, iris with fibres, two highlights and the lid, all painted on a ball.
export const EYE_FRAGMENT = `uniform vec3 gaze,lid,tint; uniform float closed,joy; varying vec3 vO,vN;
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
  c=mix(c,lid*(.5+.55*max(n.y*.55+n.z*.6,0.))*(.93+.14*noise(o.x*70.+o.y*9.+90.,299.)),smoothstep(-.01,.01,d));
  c=mix(c,vec3(.02,.012,.01),(1.-smoothstep(.0,.05,abs(d)))*step(.02,closed));
  // A smile lifts the cheek over the eye from below.
  float u=mix(-1.25,.42,joy)-o.x*o.x*mix(.4,.95,joy)-o.y;
  c=mix(c,lid*(.5+.55*max(n.y*.55+n.z*.6,0.))*(.93+.14*noise(o.x*70.+o.y*9.+90.,299.)),smoothstep(-.01,.01,u));
  c=mix(c,vec3(.02,.012,.01),(1.-smoothstep(.02,mix(.045,.085,joy),abs(u)))*step(.02,joy));
  // Laughing, only the line of the lashes is left.
  c=mix(c,lid*(.5+.55*max(n.y*.55+n.z*.6,0.))*(.93+.14*noise(o.x*70.+o.y*9.+90.,299.)),smoothstep(.75,1.,joy)*smoothstep(.0,.03,-u-.07));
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
