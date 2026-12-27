// The light in the room: the fire, a lamp, the tree and the blue evening
// behind the window. Everything in the room reads it, and Nik's fur too.
export const PLACE = { fire: [-2.15, 0.6, -1.55], tree: [2.95, 1.6, -0.62], window: [0.65, 2.25, -2.05] };
export const BALLS = 16;

export const NOISE = `
float hash(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float vnoise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
  return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 p){float s=0.,w=.5;for(int i=0;i<4;i++){s+=w*vnoise(p);p=mat2(1.6,1.2,-1.2,1.6)*p+3.1;w*=.5;}return s;}`;

const v3 = (a) => `vec3(${a.map((x) => x.toFixed(3)).join(",")})`;
export const LIGHT = `
uniform float glow; uniform float time;
const vec3 toSun=normalize(vec3(-.35,.80,.78)), sunColour=vec3(1.62,1.24,.85), skyLight=vec3(.50,.36,.27), fireAt=${v3(PLACE.fire)}, treeAt=${v3(PLACE.tree)}, windowAt=${v3(PLACE.window)};
const float stars=0.;
float sunOn(vec3 w){return 1.;}
vec3 from(vec3 at,vec3 colour,float soft,vec3 w,vec3 n){vec3 d=at-w;float l=dot(d,d);return colour*max(dot(n,d)/sqrt(l+.001)*.8+.2,0.)/(soft+l);}
vec3 fireOn(vec3 w,vec3 n){return from(fireAt,vec3(9.6,3.3,.8)*glow,1.3,w,n)+from(treeAt,vec3(2.6,1.5,.55),1.6,w,n)+from(windowAt,vec3(.28,.50,1.05),1.4,w,n);}
vec3 withHaze(vec3 c,vec3 w,vec3 eye){return c;}
`;

export const ROOM_VERTEX = `attribute vec3 tone,loc; attribute vec2 kind; varying vec3 vW,vN,vC,vL; varying vec2 vK;
void main(){
  vec4 p=vec4(position,1.); vec3 n=normal; vC=tone;
  #ifdef USE_INSTANCING
    p=instanceMatrix*p; n=mat3(instanceMatrix)*n;
    #ifdef USE_INSTANCING_COLOR
      vC*=instanceColor;
    #endif
  #endif
  p=modelMatrix*p; vW=p.xyz; vN=mat3(modelMatrix)*n; vL=loc; vK=kind;
  gl_Position=projectionMatrix*viewMatrix*p;
}`;

// Kinds: 0 plain, 1 wood along x, 2 stone, 3 wool, 4 wrapping paper, 5 shines
// by itself, 6 glass ball, 7 wall, 8 snow, 9 satin, 10 floor, 11 rug,
// 12 embers, 13 needles, 14 bark.
export const ROOM_FRAGMENT = `uniform vec4 balls[${BALLS}]; varying vec3 vW,vN,vC,vL; varying vec2 vK;
${LIGHT}${NOISE}
// What a shiny thing sees of the room.
vec3 around(vec3 d,vec3 w){
  vec3 c=mix(vec3(.10,.055,.03),vec3(.34,.22,.13),smoothstep(-.4,.7,d.y));
  c+=vec3(6.,2.1,.45)*glow*pow(max(dot(d,normalize(fireAt-w)),0.),26.);
  c+=vec3(.5,.9,1.9)*pow(max(dot(d,normalize(windowAt-w)),0.),40.);
  c+=vec3(1.6,1.0,.4)*pow(max(dot(d,normalize(treeAt-w)),0.),9.)*.5;
  c+=vec3(3.4,2.7,1.9)*pow(max(dot(d,toSun),0.),160.)*2.;
  return c;
}
vec3 grain(vec3 c,vec3 l,float seed){
  float g=fbm(vec2(l.x*1.3+seed*7.3,(l.y+l.z*.8)*13.+seed*3.)), r=.5+.5*sin((l.y*.9+l.z)*31.+g*9.+seed*5.);
  return c*(.62+.62*g)*(.88+.16*r);
}
void main(){
  vec3 N=normalize(vN); if(!gl_FrontFacing) N=-N;
  vec3 V=normalize(cameraPosition-vW), c=vC; int kind=int(vK.x+.5); float seed=kind==4?floor(vK.y+.5):vK.y, rough=.8, shine=.0, wrap=0.;
  if(kind==5){ gl_FragColor=vec4(c*2.2,1.); }
  else {
  if(kind==1){ c=grain(c,vL,seed); rough=.5; shine=.35; }
  else if(kind==14){ float g=fbm(vec2(vL.x*22.+vL.z*22.,vL.y*5.+seed)); c*=.35+1.1*g; }
  else if(kind==2){ float g=fbm(vL.xy*3.4+vL.z*2.7+seed*9.), h=fbm(vL.xy*17.+vL.z*13.+seed); c*=.62+.5*g+.28*h; N=normalize(N+(vec3(h,fbm(vL.yx*17.+seed),.5)-.5)*.45); }
  else if(kind==3){ float k=sin(vL.x*88.+vL.z*88.)*sin(vL.y*76.); c*=.86+.16*k; wrap=.25; }
  else if(kind==4){
    vec3 l=vL*3.2, a=abs(N); int s=int(mod(seed,5.)); vec2 q=a.y>.6?l.xz:(a.x>.6?l.zy:l.xy); vec3 two=mix(vec3(.95,.88,.74),vec3(.95,.66,.22),step(5.,seed)); float m=0.;
    if(s==0){ m=smoothstep(.46,.5,abs(fract((q.x+q.y)*1.2)-.5)*2.-.05); }
    else if(s==1){ vec2 f=fract(q*1.5+vec2(.5*mod(floor(q.y*1.5),2.),0.))-.5; m=smoothstep(.21,.17,length(f)); }
    else if(s==2){ vec2 f=fract(q*1.15)-.5; float r=length(f),t=atan(f.y,f.x); m=smoothstep(.02,-.02,r-.30*(.55+.45*pow(abs(cos(t*2.5+.8)),1.6))); }
    else if(s==3){ m=.5*step(.62,fract(q.x*1.6))+.5*step(.62,fract(q.y*1.6)); }
    else { m=smoothstep(.05,.0,abs(fract(q.y*1.3+.12*sin(q.x*7.))-.5)-.10); }
    c=mix(c,two,m); rough=.38; shine=.6;
  }
  else if(kind==7){
    if(vW.y<1.16){ float x=abs(N.x)>.5?vW.z:vW.x, f=fract(x/.34); c=grain(vec3(.30,.135,.058),vec3(vW.y,x*.5,0.),floor(x/.34)); c*=1.-.75*smoothstep(.035,.0,min(f,1.-f)); rough=.5; shine=.25; }
    else { float g=fbm(vW.xy*5.+vW.z*5.); c*=.90+.16*g; }
  }
  else if(kind==8){ wrap=.4; c*=.94+.1*vnoise(vW.xz*30.); }
  else if(kind==9){ rough=.28; shine=1.; }
  else if(kind==10){
    float w=.40, id=floor(vW.x/w), f=fract(vW.x/w), z=vW.z+hash(vec2(id,3.))*3.1, j=floor(z/2.9), e=fract(z/2.9)*2.9, o=hash(vec2(id,j));
    c=grain(c*(.74+.5*o),vec3(z,vW.x,0.),id+j*7.); float seam=min(min(f,1.-f)*w,min(e,2.9-e)); c*=.22+.78*smoothstep(.002,.016,seam); rough=.30; shine=1.;
  }
  else if(kind==11){
    float r=length(vL.xz*vec2(1.,1.42)), t=atan(vL.z*1.42,vL.x), ring=r*7.2, i=floor(ring), braid=.5+.5*sin(t*(24.+i*9.)+i*2.)*sin(fract(ring)*3.1416);
    float pick=mod(i,6.); c=pick<1.?vec3(.60,.055,.05):pick<2.?vec3(.86,.77,.62):pick<3.?vec3(.60,.055,.05):pick<4.?vec3(.10,.24,.14):pick<5.?vec3(.86,.77,.62):vec3(.72,.40,.13);
    c*=(.55+.45*smoothstep(0.,.35,.5-abs(fract(ring)-.5)))*(.80+.28*braid)*(.9+.2*vnoise(vL.xz*60.)); wrap=.2;
  }
  else if(kind==13){ wrap=.45; }
  // Where little light gets in: along the edges of the room and round what
  // stands on the floor.
  float occ=1.;
  occ*=1.-.55*exp(-max(vW.y,0.)*2.6)*(1.-max(N.y,0.));
  occ*=1.-.55*exp(-max(vW.z+3.,0.)*1.7)*(1.-max(N.z,0.));
  occ*=1.-.45*exp(-max(vW.x+5.,0.)*1.5)*(1.-max(N.x,0.));
  occ*=1.-.45*exp(-max(5.6-vW.x,0.)*1.5)*(1.-max(-N.x,0.));
  occ*=1.-.45*exp(-max(4.8-vW.y,0.)*1.6);
  float lamp=1., warm=1.; vec3 toFire=fireAt-vW; float far=length(toFire); toFire/=far;
  if(kind!=13) for(int i=0;i<${BALLS};i++){
    vec4 b=balls[i]; if(b.w<=0.) continue;
    vec3 o=b.xyz-vW; float d2=dot(o,o), r2=b.w*b.w; if(d2>36.) continue; if(d2<r2*1.02){ if(kind==10||kind==11){ float k=.25+.25*d2/r2; occ*=k; lamp*=.12; warm*=.4; } continue; }
    float d=sqrt(d2); occ*=1.-clamp(max(dot(N,o/d)+.15,0.)*r2/d2*.95,0.,.85);
    // Half-soft shadows of round things, from the lamp and from the fire.
    float s=dot(o,toSun); if(s>0.){ float q=sqrt(max(d2-s*s,0.)); lamp*=smoothstep(-.28,.30,(q-b.w)/(.25+s*.42)); }
    s=dot(o,toFire); if(s>0.&&s<far){ float q=sqrt(max(d2-s*s,0.)); warm*=mix(1.,smoothstep(-.30,.36,(q-b.w)/(.25+s*.5)),.88); }
  }
  occ=max(occ,.30); lamp=max(lamp,.16); warm=max(warm,.22);
  // The mantel keeps the fire's light off the wall above it.
  if(vW.y>1.9&&vW.z<-1.6){ vec3 m=mix(fireAt,vW,(1.86-fireAt.y)/(vW.y-fireAt.y)); warm*=1.-.9*smoothstep(-1.80,-1.98,m.z)*smoothstep(1.75,1.5,abs(m.x-fireAt.x)); }
  if(vW.y>1.16&&vW.z<-2.2) lamp*=.92;
  float nl=max((dot(N,toSun)+wrap)/(1.+wrap),0.);
  vec3 fire=from(fireAt,vec3(9.6,3.3,.8)*glow,1.1,vW,N)*warm, rest=from(treeAt,vec3(2.6,1.5,.55),1.3,vW,N)+from(windowAt,vec3(.34,.62,1.30),1.1,vW,N)*step(-3.05,vW.z);
  float pool=.45+.55*smoothstep(7.,1.6,length(vW-vec3(.4,.6,.4)));
  vec3 l=sunColour*.62*nl*lamp*pool+(skyLight*(.62+.38*N.y)*.9+vec3(.10,.035,.01)*(1.-N.y))*occ+(fire+rest)*(.35+.65*occ);
  vec3 seen=c*l;
  if(kind==6){ vec3 R=reflect(-V,N); float f=.22+.78*pow(1.-max(dot(N,V),0.),4.); seen=c*l*.55+around(R,vW)*mix(c*1.6,vec3(1.),.25)*f*1.3; }
  else if(shine>0.){
    vec3 H=normalize(toSun+V), G=normalize(toFire+V), R=reflect(-V,N); float p=mix(140.,12.,rough), f=pow(1.-max(dot(N,V),0.),5.);
    seen+=shine*(sunColour*.10*pow(max(dot(N,H),0.),p)*lamp+vec3(7.,2.6,.7)*glow*.16*pow(max(dot(N,G),0.),p*.5)*warm/(.8+far*.35));
    seen+=shine*around(R,vW)*(.03+.42*f)*occ*mix(.4,1.,warm);
  }
  if(kind==3||kind==13||kind==11) seen+=c*l*pow(1.-max(dot(N,V),0.),3.)*.5;
  if(kind==12){ float g=fbm(vL.xz*9.+vec2(0.,time*.05)), h=fbm(vL.xz*5.-time*.13); seen=c*.3+vec3(3.2,.62,.07)*smoothstep(.40,.72,g*.6+h*.5)*(.5+.6*glow); }
  gl_FragColor=vec4(seen,1.);
  }
  #include <tonemapping_fragment>
  #include <colorspace_fragment>
}`;
