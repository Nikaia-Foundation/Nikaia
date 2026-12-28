// What grows and lies on the ground near the eye: tufts of grass, flowers and
// stones. There is one patch of each, and it repeats: whoever leaves it on
// one side comes in again on the other, at a place that is always the same.
// Where something stands and how it looks is read from the same pictures and
// the same noise as the ground under it.
import { NOISE, FLOORS } from "./terrain.js";

const WIDE = 26;

// The place of one plant, the ground there and the light it passes on.
const STAND = `attribute vec4 spot; uniform sampler2D landMap; uniform float landWide,time,snowLine; uniform vec2 middle; uniform vec3 nik; uniform highp sampler3D grain; uniform sampler2D laid; uniform float laidWide;
uniform vec3 meadow,meadowDry; varying vec3 vW,vN,vC; varying float vUp;
${NOISE}${FLOORS}
vec4 lay_(vec2 p){return textureLod(laid,clamp(p/laidWide+.5,0.,1.),0.);}
vec4 land(vec2 p){return textureLod(landMap,p/landWide+.5,0.);}
vec2 place(){vec2 p=spot.xy*${WIDE}.;return p+floor((middle-p)/${WIDE}.+.5)*${WIDE}.;}
float rim(vec2 p){return smoothstep(${WIDE / 2}.,${WIDE / 2 - 5}.,length(p-middle));}
vec2 slope(vec2 p){vec2 d=vec2(.45,0.);return vec2(land(p-d.xy).r-land(p+d.xy).r,land(p-d.yx).r-land(p+d.yx).r)/.9;}
// Nothing may stand between the eye and Nik, or right before the eye.
float clear_(vec3 w){vec3 a=w-cameraPosition,b=nik+vec3(0.,.35,0.)-cameraPosition;float far=length(b);b/=far;float k=dot(a,b);
  return smoothstep(.8,2.,length(a))*(k<far-.25?smoothstep(.12,.6,length(a-b*k)):1.);}
// Towards rails, machines and lists the grass gets short, and on them there is none.
float mown(vec2 p){vec4 l=lay_(p);float n=clamp(max(l.r,l.g)*1.12,0.,1.);return pow(1.-n,1.5);}
float white(vec2 p,float h,float steep,float big){return smoothstep(-.10,.25,(h-snowLine)*.17+(big-.5)*1.5-max(0.,steep-.2)*3.6);}`;

function patch(THREE, count, shape, seed) {
  const geometry = new THREE.InstancedBufferGeometry(), spot = new Float32Array(count * 4);
  const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (let i = 0; i < spot.length; i++) spot[i] = random();
  geometry.setAttribute("spot", new THREE.InstancedBufferAttribute(spot, 4));
  for (const [name, list, size] of shape.lists) geometry.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list), size));
  geometry.setIndex(shape.index);
  geometry.instanceCount = count;
  return geometry;
}

// Blades from one root: [across, along] on the blade, and where it leans to.
function tuft(blades, parts) {
  const blade = [], lean = [], index = [];
  let seed = 5;
  const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (let b = 0; b < blades; b++) {
    const own = [(b / blades + random() * 0.12) * 6.2832, 0.35 + random() * 0.65, random() * 0.17, random()], first = blade.length / 2;
    for (let k = 0; k <= parts; k++) for (const s of k < parts ? [-1, 1] : [0]) {
      blade.push(s, k / parts);
      lean.push(...own);
    }
    for (let k = 0; k < parts; k++) {
      const at = first + k * 2;
      index.push(at, at + 1, at + 2);
      if (k < parts - 1) index.push(at + 1, at + 3, at + 2);
    }
  }
  return { lists: [["position", blade.flatMap((v, i) => (i % 2 ? [v, 0] : [v])), 3], ["lean", lean, 4]], index };
}

// A stalk and five petals round a yolk; x is what it is: 0 stalk, 1 petal, 2 yolk.
function blossom() {
  const position = [], kind = [], index = [];
  const put = (x, y, z, k) => (position.push(x, y, z), kind.push(k), kind.length - 1);
  for (const [dx, dz] of [[1, 0], [0, 1]]) {
    const a = put(-dx * 0.035, 0, -dz * 0.035, 0), b = put(dx * 0.035, 0, dz * 0.035, 0), c = put(0, 1, 0, 0);
    index.push(a, b, c);
  }
  for (let i = 0; i < 5; i++) {
    const a = i * 1.2566, at = (r, t, y) => put(Math.cos(a + t) * r, 1 + y, Math.sin(a + t) * r, 1);
    const root = at(0.03, 0, 0), l = at(0.22, -0.5, 0.09), r = at(0.22, 0.5, 0.09), p = at(0.36, -0.26, 0.1), q = at(0.36, 0.26, 0.1);
    index.push(root, l, r, l, p, r, p, q, r);
  }
  const top = put(0, 1.09, 0, 2), ring = [0, 1, 2, 3, 4].map((i) => put(Math.cos(i * 1.2566) * 0.09, 1.03, Math.sin(i * 1.2566) * 0.09, 2));
  ring.forEach((one, i) => index.push(top, one, ring[(i + 1) % 5]));
  return { lists: [["position", position, 3], ["kind", kind, 1]], index };
}

// A round body, twenty faces cut in four each, whose corners every stone
// pushes about in its own way.
function pebble() {
  const g = 1.618, position = [], index = [], between = new Map();
  const put = (x, y, z) => { const r = Math.hypot(x, y, z); position.push(x / r, y / r, z / r); return position.length / 3 - 1; };
  for (const [x, y, z] of [[-1, g, 0], [1, g, 0], [-1, -g, 0], [1, -g, 0], [0, -1, g], [0, 1, g], [0, -1, -g], [0, 1, -g], [g, 0, -1], [g, 0, 1], [-g, 0, -1], [-g, 0, 1]]) put(x, y, z);
  const half = (a, b) => {
    const key = Math.min(a, b) * 100 + Math.max(a, b);
    if (!between.has(key)) between.set(key, put(...[0, 1, 2].map((k) => position[a * 3 + k] + position[b * 3 + k])));
    return between.get(key);
  };
  const faces = [0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11, 1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7, 1, 8, 3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8, 9, 4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9, 8, 1];
  for (let i = 0; i < 60; i += 3) {
    const [a, b, c] = faces.slice(i, i + 3), d = half(a, b), e = half(b, c), f = half(c, a);
    index.push(a, d, f, d, b, e, f, e, c, d, e, f);
  }
  return { lists: [["position", position, 3]], index };
}

export function meadow(THREE, shared, lit, grain, rockMap, small, snow = 10.5) {
  const middle = { value: new THREE.Vector2() }, group = new THREE.Group(), ahead = new THREE.Vector3();
  const uniforms = { ...shared, middle, grain, rockMap, snowLine: { value: snow } };
  const add = (geometry, vertexShader, fragment, side) => {
    const mesh = new THREE.Mesh(geometry, new THREE.ShaderMaterial({
      uniforms, side, vertexShader: STAND + vertexShader,
      fragmentShader: `varying vec3 vW,vN,vC; varying float vUp; uniform vec3 rockDark; uniform sampler2D rockMap; ${lit}
        void main(){vec3 V=normalize(cameraPosition-vW),N=normalize(vN),c=vC; float sun=groundSun(vW),open=.28+.72*landAt(vW.xz).g; vec3 l; ${fragment}
        gl_FragColor=vec4(withHaze(c*l,vW,cameraPosition),1.);
        #include <colorspace_fragment>
        }`,
    }));
    mesh.frustumCulled = false;
    group.add(mesh);
  };

  add(patch(THREE, small ? 11000 : 12000, tuft(12, 3), 77), `attribute vec4 lean;
    void main(){vec2 p=place(); vec4 g=land(p); vec2 s=slope(p); vec3 N=normalize(vec3(s.x,1.,s.y)); float steep=1.-N.y,big=fbm(p*.16);
      float mid=textureLod(grain,vec3(p.x,g.r,p.y)*.071,0.).r,fine=textureLod(grain,vec3(p.x,g.r,p.y)*.31+.3,0.).r;
      float hold=steep+(mid-.5)*.2+max(0.,g.r-(snowLine-4.))*.028,cold=white(p,g.r,steep,big);
      // Reeds stand with their feet in the water, grass keeps off the shore.
      float reed=smoothstep(-.12,.0,g.b)*smoothstep(.34,.2,g.b)*step(.52,vnoise(p*.55+7.));
      float dense=smoothstep(.30,.62,vnoise(p*.75)*.6+vnoise(p*2.3+4.)*.4);
      float size=smoothstep(.20,.11,hold)*smoothstep(.42,.7,g.b)*smoothstep(.40,.85,g.a+(spot.z-.5)*.5)*(.35+.65*dense)*(1.-cold*(.45+.75*spot.w));
      size=max(size,reed*1.9)*(.65+.7*spot.z)*rim(p);
      vec3 root=vec3(p.x,g.r-.03,p.y); size*=clear_(root)*mown(p);
      if(size<.12){gl_Position=vec4(2.,2.,2.,1.);return;}
      float a=lean.x+spot.w*6.2832,t=position.y,tall=(.17+.16*lean.w)*size*(1.+.5*reed); vec2 go=vec2(cos(a),sin(a));
      float gust=.5+.5*sin(time*.55+p.x*.13+p.y*.09),shake=sin(time*2.3+p.x*1.7+p.y*1.3+lean.w*4.);
      // The wind runs over the meadow in waves; Nik's feet push the blades aside.
      vec2 bend=go*lean.y*.55*(1.-.6*reed)+vec2(.8,.45)*(.18*gust+.12*gust*shake); vec2 off=p-nik.xz; float by=length(off);
      bend+=off/max(by,.05)*smoothstep(.75,.15,by)*1.6*step(abs(nik.y-g.r),.6);
      float far=length(root-cameraPosition),thin=(.0062+.0011*far)*(1.-t*t*.85);
      vec3 w=root+vec3(go.x,0.,go.y)*lean.z*(1.-.4*reed)*1.3+vec3(bend.x*t*t,t*(1.-.22*dot(bend,bend)*t),bend.y*t*t)*tall;
      w.xz+=vec2(-go.y,go.x)*position.x*thin; w.y+=(dot(s,-(w.xz-p)))*(1.-t);
      vW=w; vUp=t; vN=normalize(mix(vec3(go.x*.5,.55,go.y*.5),N,.62));
      float dry=smoothstep(.36,.66,big+.5*(mid-.5));
      vec3 c=mix(meadow,meadowDry,clamp(dry+(lean.w-.5)*.35+cold*1.1+reed*.5,0.,1.)); c=mix(c,c*vec3(1.25,.92,.62),smoothstep(.55,.75,fine)*.45);
      c*=mix(.62,1.25,t)*(.82+.36*lean.w); c=floor_(c,lay_(p),.9); vC=mix(c,vec3(.62,.64,.68),cold*(1.-t)*(1.-t)*.8); gl_Position=projectionMatrix*viewMatrix*vec4(w,1.);}`, `
      float straight=max(dot(N,toSun),0.),thru=pow(max(dot(-V,toSun),0.),3.);
      l=sunColour*sun*(straight*(.75+.25*vUp)+thru*.9*vUp+.05*vUp)+(skyLight*.95+vec3(.22,.17,.12)*(1.-stars))*open*(.62+.45*vUp)+fireOn(vW,vec3(0.,1.,0.))*(.35+.8*vUp);`, 2);

  add(patch(THREE, 1500, blossom(), 1234), `attribute float kind;
    void main(){vec2 p=place(); vec4 g=land(p); vec2 s=slope(p); float steep=1.-normalize(vec3(s.x,1.,s.y)).y,big=fbm(p*.16);
      // They grow in company, and every company has its colour.
      float troop=vnoise(p*.42+20.),size=smoothstep(.15,.08,steep)*smoothstep(.5,.8,g.b)*smoothstep(.62,.9,g.a)*smoothstep(.50,.62,troop+(spot.z-.5)*.22)*(1.-white(p,g.r,steep,big))*rim(p);
      vec3 root=vec3(p.x,g.r-.02,p.y); size*=clear_(root)*mown(p)*(.7+.6*spot.w);
      if(size<.2){gl_Position=vec4(2.,2.,2.,1.);return;}
      float a=spot.w*50.,tall=(.13+.13*spot.z)*size,gust=.5+.5*sin(time*.55+p.x*.13+p.y*.09); mat2 turn=mat2(cos(a),-sin(a),sin(a),cos(a));
      vec2 sway=vec2(.8,.45)*(.05*gust+.03*gust*sin(time*2.1+spot.w*30.))+vec2(cos(a*3.),sin(a*3.))*.05; float head=kind>.5?1.:position.y;
      vec3 q=position-vec3(0.,1.,0.); q.xz=turn*q.xz; q.y-=dot(q.xz,sway)*2.+(kind>.5?q.x*.35*sin(a*5.):0.);
      float broad=.105*size*(.8+.4*spot.z);
      vec3 w=root+vec3(sway.x,1.,sway.y)*tall*head; if(kind>.5)w+=q*broad; else w.xz+=q.xz*broad;
      vW=w; vUp=head; vN=kind>.5?normalize(vec3(q.x*.5,1.,q.z*.5)):vec3(0.,1.,0.);
      float which=fract(vnoise(p*.23+3.)*5.+spot.w*.22);
      vec3 petal=which<.3?vec3(.86,.85,.80):which<.52?vec3(.90,.62,.06):which<.76?vec3(.10,.13,.62):vec3(.62,.14,.36);
      vC=kind<.5?meadow*.8:kind<1.5?petal*(.55+.45*smoothstep(.05,.3,length(position.xz))):vec3(.85,.52,.05);
      gl_Position=projectionMatrix*viewMatrix*vec4(w,1.);}`, `
      l=sunColour*sun*(max(dot(N,toSun),0.)*.8+pow(max(dot(-V,toSun),0.),2.)*.5+.1)+skyLight*open*.95+fireOn(vW,N);`, 2);

  add(patch(THREE, 2600, pebble(), 4321), `
    void main(){vec2 p=place(); vec4 g=land(p); vec2 s=slope(p); vec3 up=normalize(vec3(s.x,1.,s.y)); float steep=1.-up.y,big=fbm(p*.16);
      // Along the ways, at the water and on scree; a few lie anywhere.
      float way=smoothstep(.36,.5,g.a)*smoothstep(1.1,.6,g.a),lies=max(max(way,smoothstep(.6,.25,g.b)*.9),smoothstep(.07,.12,steep))*smoothstep(.23,.13,steep);
      lies*=1.-.93*white(p,g.r,steep,big); // Deep snow covers them.
      vec4 lay=lay_(p); float heap=smoothstep(.78,.86,lay.r); lies=max(lies*(1.-smoothstep(.5,.7,lay.r)),heap); float small_=spot.w*spot.w*spot.w*(1.-.75*heap),size=step(spot.z,lies*.75+.012)*step(.38,g.a)*(.022+.12*small_)*(1.-.7*way*small_)*rim(p);
      vec3 root=vec3(p.x,g.r,p.y); size*=clear_(root)*step(lay.g,.7);
      if(size<.012){gl_Position=vec4(2.,2.,2.,1.);return;}
      float a=spot.z*300.; mat2 turn=mat2(cos(a),-sin(a),sin(a),cos(a)); vec3 b=position*(.72+.55*vec3(vnoise(position.xy*1.9+a),vnoise(position.yz*1.9+a),vnoise(position.zx*1.9+a)));
      b*=vec3(1.15,.62,.85); b.xz=turn*b.xz; vec3 n=position/vec3(1.15,.62,.85); n.xz=turn*n.xz;
      vW=root+b*size+up*size*.12; vN=normalize(n); vUp=b.y; vC=vec3(spot.z*7.,white(p,g.r,steep,big),smoothstep(.22,.02,g.b));
      gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}`, `
      vec3 flat_=normalize(cross(dFdx(vW),dFdy(vW))); N=normalize(mix(N,flat_*sign(dot(flat_,V)),.55));
      vec4 r=texture2D(rockMap,vW.xy*1.9+vW.z*1.3); float own=fract(vC.x);
      c=mix(rockDark*1.3,vec3(.42,.385,.35),.3+.7*own)*mix(vec3(1.),vec3(1.12,.98,.84),fract(own*7.))*(.55+.75*r.a); c*=1.-.45*vC.z;
      c=mix(c,snow*.92,vC.y*smoothstep(.45,.75,N.y+(r.b-.5)*.4)); float low=smoothstep(-.35,.35,vUp);
      l=sunColour*sun*max(dot(N,toSun),0.)*mix(.5,1.,low)+(skyLight*.95+vec3(.22,.17,.12)*(1.-stars))*open*(.62+.38*N.y)*mix(.5,1.,low);`, 0);

  return {
    group,
    // They stand in no order, so the first of them are thinner everywhere.
    thin(share) {
      for (const { geometry } of group.children) geometry.instanceCount = Math.ceil(geometry.attributes.spot.count * share);
    },
    // The patch lies before the eye; from high above nothing of it is seen.
    move(camera, floor) {
      camera.getWorldDirection(ahead).setY(0).normalize();
      middle.value.set(camera.position.x + ahead.x * WIDE * 0.36, camera.position.z + ahead.z * WIDE * 0.36);
      group.visible = camera.position.y - floor < 13;
    },
  };
}
