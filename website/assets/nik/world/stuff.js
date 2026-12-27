// What the land is made of: rock, turf and snow, painted once on the graphics
// chip when the page opens, so that nobody has to download a picture of a
// stone. Every sheet repeats without a seam. In each texel: the slope of the
// surface in two directions, its height, and a second value for its colour.

const TILE = `
vec2 toss(vec2 p,float n){p=mod(p,n);vec3 q=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973));q+=dot(q,q.yzx+33.33);return fract((q.xx+q.yz)*q.zy);}
float soft(vec2 p,float n){vec2 i=floor(p),f=fract(p),u=f*f*f*(f*(f*6.-15.)+10.);
  vec2 a=toss(i,n)*2.-1.,b=toss(i+vec2(1,0),n)*2.-1.,c=toss(i+vec2(0,1),n)*2.-1.,d=toss(i+vec2(1,1),n)*2.-1.;
  return mix(mix(dot(a,f),dot(b,f-vec2(1,0)),u.x),mix(dot(c,f-vec2(0,1)),dot(d,f-vec2(1,1)),u.x),u.y);}
float clouds(vec2 p,float n,int k){float s=0.,w=.5;for(int i=0;i<k;i++){s+=w*soft(p*n+float(i)*3.7,n);n*=2.;w*=.5;}return s;}
float edges(vec2 p,float n,int k){float s=0.,w=.5,g=1.;for(int i=0;i<k;i++){float r=1.-abs(soft(p*n+float(i)*5.1,n))*2.4;r=max(r,0.);r*=r;s+=w*r*g;g=clamp(r*1.6,0.,1.);n*=2.;w*=.52;}return s;}
// Broken plates: the distance to the nearest crack and a value for each plate.
vec3 plates(vec2 p,float n){vec2 q=p*n,i=floor(q),f=fract(q),near,way;float best=9.,own=0.;
  for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 g=vec2(x,y),o=toss(i+g,n),r=g+o-f;float d=dot(r,r);if(d<best){best=d;way=r;near=g;own=toss(i+g+7.,n).x;}}
  float crack=9.;for(int y=-2;y<3;y++)for(int x=-2;x<3;x++){vec2 g=near+vec2(x,y),r=g+toss(i+g,n)-f;if(dot(way-r,way-r)>1e-5)crack=min(crack,dot(.5*(way+r),normalize(r-way)));}
  return vec3(crack,own,sqrt(best));}
// Where pieces have broken off, each leaves a shallow, tilted scoop, and sharp
// ridges stand between them. A tilted scoop reaches far: with fewer neighbours
// the edges of the cells would show as squares.
float chips(vec2 p,float n){vec2 q=p*n,i=floor(q),f=fract(q);float low=9.;
  for(int y=-3;y<4;y++)for(int x=-3;x<4;x++){vec2 g=vec2(x,y),r=g+toss(i+g,n)-f,t=toss(i+g+11.,n)-.5;low=min(low,dot(r,r)*.16+dot(r,t)*1.05+toss(i+g+5.,n).x*.55);}
  return low*1.33+.255;}`;

const KINDS = {
  rock: `vec2 w=p+.045*vec2(clouds(p,5.,4),clouds(p+.37,5.,4));
    float a=chips(w*vec2(1.,2.),4.),b=chips(w.yx+.013*clouds(p,20.,2),9.),c=chips(w,23.),e=chips(w+.31,58.);
    vec3 big=plates(w*vec2(1.,2.)+.02*clouds(p,14.,3),3.),less=plates(w.yx+.02*clouds(p,11.,3)+.4,8.);
    float split=smoothstep(-.03,.035,big.x)*smoothstep(-.05,.05,less.x+.25*step(.45,less.y));
    h=(.60*a+.42*b+.22*c+.10*e+.12*clouds(p,8.,6)+.10*big.y+.24)*(.5+.5*split)*1.35+.10;
    tone=.5+.8*clouds(p,4.,6)+.30*(big.y-.5)+.22*(less.y-.5)+.30*(c-.4)+.4*clouds(p,60.,3);deep=.050;`,
  turf: `vec2 w=p+.02*vec2(clouds(p,9.,3),clouds(p+.61,9.,3));
    float tuft=plates(w,22.).z,fine=plates(w+.1,56.).z,blade=soft(vec2(p.x*150.+p.y*50.,p.y*50.-p.x*50.),50.)*.5+soft(vec2(p.x*50.+p.y*50.,p.y*200.-p.x*100.),50.)*.5;
    h=.45*(1.-tuft)+.25*(1.-fine)+.30*clouds(p,5.,5)+.22*blade;
    tone=.5+.7*clouds(p+.2,6.,5)+.45*(.45-tuft)+.5*blade;deep=.018;`,
  gravel: `vec2 w=p+.006*vec2(clouds(p,20.,2),clouds(p+.4,20.,2)); vec3 a=plates(w,24.),b=plates(w+.37,46.);
    float big=smoothstep(.0,.22,a.x)*(1.-.45*a.z*a.z),less=smoothstep(.0,.25,b.x)*(1.-.5*b.z*b.z)*.6,up=step(.34,a.y);
    h=mix(less,big*(.7+.3*a.y),up);tone=mix(b.y*.8,fract(a.y*7.),up)*.85+.15*clouds(p,40.,2);deep=.012;`,
  snow: `vec2 w=p+.03*vec2(clouds(p,4.,3),clouds(p+.3,4.,3));
    h=.5*edges(vec2(w.x,w.y*1.),3.,3)*.6+.5*clouds(w,5.,4)+.05*soft(p*180.,180.)+.36;
    tone=.5+.8*clouds(p,7.,4);deep=.016;`,
};

export function stuff(THREE, renderer, size = 1024) {
  const stage = new THREE.Scene(), eye = new THREE.PerspectiveCamera(), plate = new THREE.Mesh(new THREE.PlaneGeometry(2, 2));
  plate.frustumCulled = false;
  stage.add(plate);
  const vertexShader = "varying vec2 vUv; void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0.,1.);}";
  const raw = new THREE.WebGLRenderTarget(size, size, { type: THREE.HalfFloatType, depthBuffer: false, wrapS: THREE.RepeatWrapping, wrapT: THREE.RepeatWrapping });
  const out = {}, all = [];
  const draw = (fragmentShader, uniforms, target) => {
    plate.material = new THREE.ShaderMaterial({ vertexShader, fragmentShader, uniforms, depthTest: false, depthWrite: false });
    renderer.setRenderTarget(target);
    renderer.render(stage, eye);
    plate.material.dispose();
  };
  for (const [kind, text] of Object.entries(KINDS)) {
    draw(`varying vec2 vUv; ${TILE} void main(){vec2 p=vUv;float h=0.,tone=.5,deep=.02;${text} gl_FragColor=vec4(h,tone,deep,1.);}`, {}, raw);
    const sheet = new THREE.WebGLRenderTarget(size, size, {
      depthBuffer: false, wrapS: THREE.RepeatWrapping, wrapT: THREE.RepeatWrapping, generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter, magFilter: THREE.LinearFilter, anisotropy: 4,
    });
    draw(`varying vec2 vUv; uniform sampler2D raw; uniform float n; void main(){vec4 c=texture2D(raw,vUv);float e=1./n;
      vec2 g=vec2(texture2D(raw,vUv+vec2(e,0.)).r-texture2D(raw,vUv-vec2(e,0.)).r,texture2D(raw,vUv+vec2(0.,e)).r-texture2D(raw,vUv-vec2(0.,e)).r)*.5*n*c.b;
      gl_FragColor=vec4(clamp(g*.25+.5,0.,1.),clamp(c.r,0.,1.),clamp(c.g,0.,1.));}`, { raw: { value: raw.texture }, n: { value: size } }, sheet);
    all.push(sheet);
    out[kind] = { value: sheet.texture };
  }
  raw.dispose();
  plate.geometry.dispose();
  renderer.setRenderTarget(null);
  return { ...out, dispose() { for (const one of all) one.dispose(); } };
}
