// The weight of a function, drawn into the ground.
//
//   its loops        a round way with marker stones at the place of the loop;
//                    the lantern goes on by one stone per turn
//   loops + calls    a function that repeats work stands broader (`bulk`)
//   new values       a pond at the foot of its mountain; it is large when what
//                    the function builds grows with the input
//
// The loops come with the tree. How much a function builds is read by hand.
import { fractal, NOISE, LEVEL } from "./terrain.js";
import { deckAt, rise, under } from "./terrace.js";
import { hewn, ROCKFACE } from "./landmarks.js";

const RING = 2.9, SHORE = 13.2, STONES = 11;

export function weigh(map) {
  map.rings = [];
  map.ponds = [];
  for (const foot of map.feet) {
    const loops = map.points.filter((node) => node.loop && node.fn === foot.fn);
    foot.bulk = Math.min(1, loops.length * 0.6);
    for (const loop of loops) {
      // The first of the checker's stops inside the loop.
      const node = map.order.find((one) => {
        while (one && one !== loop) one = one.parent;
        return one;
      });
      if (node && !loop.bare) map.rings.push({ x: loop.x, z: loop.z, loop, node, r: RING });
    }
  }
}

const shore = (pond, a) => pond.r * (0.55 + 0.95 * fractal(Math.cos(a) * 1.7 + pond.x, Math.sin(a) * 1.7 + pond.z, 3));

// Levels the round ways and digs the ponds.
export function carve(map, { half, n, step, height, near }) {
  const at = (x, z) => {
    const u = (x + half) / step, v = (z + half) / step, i = Math.floor(u), j = Math.floor(v), f = u - i, g = v - j, k = j * n + i;
    return (height[k] * (1 - f) + height[k + 1] * f) * (1 - g) + (height[k + n] * (1 - f) + height[k + n + 1] * f) * g;
  };
  const around = (x, z, r, each) => {
    for (let j = Math.floor((z - r + half) / step); j <= (z + r + half) / step + 1; j++) {
      for (let i = Math.floor((x - r + half) / step); i <= (x + r + half) / step + 1; i++) {
        const dx = i * step - half - x, dz = j * step - half - z;
        each(j * n + i, Math.hypot(dx, dz), Math.atan2(dx, dz));
      }
    }
  };
  // The plain of the networks: level, or a hillside of terraces, with a soft edge.
  const { x0, x1, z0, z1, decks = [] } = map.plain;
  for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) {
    const x = i * step - half, z = j * step - half, o = Math.hypot(Math.max(0, x0 - x, x - x1), Math.max(0, z0 - z, z - z1)), k = j * n + i, deck = decks.length && deckAt(decks, x, z, step * 1.01);
    // The terraces themselves are drawn finer (terrace.js); this land stays under them.
    const up = !decks.length || o > 90 ? 0 : deck ? under(deck, z, step * 1.01) - .12 : rise(decks, x, z), soft = 7 + up * 1.5;
    if (o > soft) continue;
    const s = o / soft, keep = s * s * (3 - 2 * s);
    height[k] = LEVEL + up + (height[k] - LEVEL - up) * keep;
  }
  for (const ring of map.rings) {
    const N = 48;
    let level = Array.from({ length: N }, (_, k) => at(ring.x + Math.sin((k / N) * 6.2832) * ring.r, ring.z + Math.cos((k / N) * 6.2832) * ring.r));
    const top = at(ring.x, ring.z);
    level = level.map((h) => Math.max(h, top - 2.6));
    for (let round = 0; round < 24; round++) level = level.map((h, k) => (level[(k + N - 1) % N] + 2 * h + level[(k + 1) % N]) / 4);
    around(ring.x, ring.z, ring.r + 3.2, (k, d, a) => {
      const f = (((a / 6.2832) * N) % N + N) % N, i = Math.floor(f), h = level[i] + (level[(i + 1) % N] - level[i]) * (f - i);
      const off = d - ring.r, s = off > 0 ? Math.min(1, Math.max(0, (off - 0.65) / 2.3)) : Math.min(1, Math.max(0, (-off - 0.65) / 1.3));
      const keep = s * s * (3 - 2 * s);
      height[k] = h + (height[k] - h) * keep;
      if (Math.abs(off) < 1.6) near[k] = Math.min(near[k], Math.abs(off));
    });
  }
  for (const pond of map.ponds) {
    let low = 99;
    for (let k = 0; k < 24; k++) low = Math.min(low, at(pond.x + Math.sin(k * 0.2618) * shore(pond, k * 0.2618), pond.z + Math.cos(k * 0.2618) * shore(pond, k * 0.2618)));
    pond.level = low - 0.12;
    around(pond.x, pond.z, pond.r * 1.6 + 2.5, (k, d, a) => {
      const off = d - shore(pond, a);
      if (off < 0) height[k] = pond.level - Math.min(1.1, -off * 0.6);
      else {
        const s = Math.min(1, off / 2.4);
        height[k] = pond.level + off * 0.12 + (height[k] - pond.level - off * 0.12) * s * s * (3 - 2 * s);
      }
      if (off < 0.5) near[k] = 0;
    });
  }
}

export function weights(THREE, map, field, shared, LIT) {
  // ---- the ponds
  const flat = [];
  for (const pond of map.ponds) {
    const N = 56, R = pond.r * 1.5 + 0.4;
    for (let k = 0; k < N; k++) {
      const a = (k / N) * 6.2832, b = ((k + 1) / N) * 6.2832;
      const p = (t) => { const r = Math.min(R, shore(pond, t) + 0.5); return [pond.x + Math.sin(t) * r, pond.level, pond.z + Math.cos(t) * r]; };
      flat.push(pond.x, pond.level, pond.z, ...p(a), ...p(b));
    }
  }
  const depth = [];
  const water = new THREE.BufferGeometry();
  // Cut finer, so that the depth below can be read at each corner.
  const fine = [];
  for (let i = 0; i < flat.length; i += 9) {
    const [c, a, b] = [flat.slice(i, i + 3), flat.slice(i + 3, i + 6), flat.slice(i + 6, i + 9)], S = 7;
    const q = (p, s) => p.map((v, k) => c[k] + (v - c[k]) * s);
    for (let s = 0; s < S; s++) fine.push(...q(a, s / S), ...q(a, (s + 1) / S), ...q(b, (s + 1) / S), ...q(a, s / S), ...q(b, (s + 1) / S), ...q(b, s / S));
  }
  for (let i = 0; i < fine.length; i += 3) depth.push(fine[i + 1] - field.heightAt(fine[i], fine[i + 2]));
  water.setAttribute("position", new THREE.BufferAttribute(new Float32Array(fine), 3));
  water.setAttribute("depth", new THREE.BufferAttribute(new Float32Array(depth), 1));
  const pond = new THREE.Mesh(water, new THREE.ShaderMaterial({
    uniforms: shared, transparent: true, depthWrite: false, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -2,
    vertexShader: `attribute float depth; varying vec3 vW; varying float vD; void main(){vW=position;vD=depth;gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);}`,
    fragmentShader: `varying vec3 vW; varying float vD; uniform float time; uniform vec3 meadow,rock,rockDark; ${NOISE}${LIT}
      vec2 swell(vec2 p){float t=time*.55;vec2 g=vec2(0.);float a=1.,f=1.;for(int i=0;i<5;i++){float w=float(i)*2.4+.6;vec2 d=vec2(cos(w),sin(w));
        g+=d*a*cos(dot(p,d)*f*1.9+t*sqrt(f)*1.8+1.7*vnoise(p*f*.6+float(i)));a*=.62;f*=1.75;}return g;}
      // What a look over the water meets: the mountains, read from the picture of the land.
      vec3 mirror(vec3 from,vec3 R){R.y=max(R.y,.015);float far=.6,was=0.;
        for(int i=0;i<26;i++){vec3 p=from+R*far;float gap=p.y-landAt(p.xz).r;
          if(gap<0.){p=from+R*mix(was,far,.6);float e=landWide/380.,h=landAt(p.xz).r;vec3 N=normalize(vec3(landAt(p.xz-vec2(e,0.)).r-landAt(p.xz+vec2(e,0.)).r,2.*e,landAt(p.xz-vec2(0.,e)).r-landAt(p.xz+vec2(0.,e)).r));
            float steep=1.-N.y;vec3 c=mix(meadow*.75,mix(rockDark,rock,.6),smoothstep(.14,.24,steep));c=mix(c,snow,smoothstep(-.1,.5,(h-10.5)*.17-max(0.,steep-.2)*2.9+.2));
            return withHaze(c*(sunColour*hillAt(p.xz)*max(dot(N,toSun),0.)+skyLight*landAt(p.xz).g*(.5+.5*N.y)),p,from);}
          was=far;far=far*1.17+clamp(gap*.3,0.,3.);if(far>120.)break;}
        return air(R);}
      void main(){vec3 V=normalize(cameraPosition-vW); float far=length(cameraPosition-vW);
      float gust=vnoise(vW.xz*.22+time*.06), rough=mix(.012,.05,gust*gust)*smoothstep(90.,10.,far);
      vec2 g=swell(vW.xz)*rough; vec3 N=normalize(vec3(-g.x,1.,-g.y));
      float cosine=max(dot(N,V),0.), f=.02+.98*pow(1.-cosine,5.);
      float sun=sunOn(vW), way=vD/max(V.y,.22);
      // Light loses its red first, then its green.
      vec3 through=exp(-way*vec3(2.1,.62,.50));
      float web=pow(1.-abs(vnoise(vW.xz*3.1+g*30.+time*.35)-vnoise(vW.xz*2.7-time*.28+9.)),9.)*smoothstep(1.2,.1,vD);
      vec3 bed=mix(rockDark,rock,vnoise(vW.xz*5.+g*12.))*vec3(.72,.70,.58);
      vec3 inside=bed*(sunColour*sun*(.45+.8*web)+skyLight*.7)*through+vec3(.010,.085,.095)*(sunColour*sun*.55+skyLight)*(1.-through.g);
      vec3 c=mix(inside,mirror(vW,reflect(-V,N)),f);
      vec2 g2=swell(vW.xz*3.3+4.)*rough*1.6+g; vec3 H=normalize(V+toSun);
      c+=sunColour*sun*pow(max(dot(normalize(vec3(-g2.x,1.,-g2.y)),H),0.),900.)*5.;
      // Thin ice along the shore, clear at its rim.
      float crack=vnoise(vW.xz*4.3)*.09+vnoise(vW.xz*11.)*.04, ice=smoothstep(.17,.145,vD+crack), rim=ice*smoothstep(.10,.145,vD+crack);
      c=mix(c,snow*(sunColour*sun*max(toSun.y,0.)+skyLight*.9),ice*(.38+.35*vnoise(vW.xz*7.))+rim*.15);
      gl_FragColor=vec4(withHaze(c,vW,cameraPosition),smoothstep(-.02,.05,vD));
      #include <colorspace_fragment>
      }`,
  }));

  // ---- the round ways
  const position = [], side = [], index = [], stones = [];
  for (const ring of map.rings) {
    const N = 96, from = position.length / 3;
    for (let k = 0; k <= N; k++) {
      const a = (k / N) * 6.2832;
      for (const s of [-1, 0, 1]) {
        const x = ring.x + Math.sin(a) * (ring.r + s * 0.34), z = ring.z + Math.cos(a) * (ring.r + s * 0.34);
        position.push(x, field.heightAt(x, z) + 0.06, z);
        side.push(s);
      }
      if (k) { const o = from + k * 3; index.push(o - 3, o - 2, o, o - 2, o + 1, o, o - 2, o - 1, o + 1, o - 1, o + 2, o + 1); }
    }
    for (let k = 0; k < STONES; k++) {
      const a = ((k + 0.5) / STONES) * 6.2832, x = ring.x + Math.sin(a) * (ring.r + 0.62), z = ring.z + Math.cos(a) * (ring.r + 0.62);
      // The guard's gate stays free.
      if (Math.cos(a - ring.gate) > 0.8) continue;
      stones.push({ x, y: field.heightAt(x, z), z, k, a });
    }
  }
  const way = new THREE.BufferGeometry();
  way.setAttribute("position", new THREE.BufferAttribute(new Float32Array(position), 3));
  way.setAttribute("side", new THREE.BufferAttribute(new Float32Array(side), 1));
  way.setIndex(new THREE.BufferAttribute(new Uint32Array(index), 1));
  const loop = new THREE.Mesh(way, new THREE.ShaderMaterial({
    uniforms: shared, transparent: true, depthWrite: false, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -3, polygonOffsetUnits: -6,
    vertexShader: `attribute float side; varying vec3 vW; varying float vS; void main(){vW=position;vS=side;gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);}`,
    fragmentShader: `varying vec3 vW; varying float vS; uniform vec3 trail; ${NOISE} ${LIT}
      // A path trodden into the snow: bluish, uneven, with a little earth in it.
      void main(){float r=(vnoise(vW.xz*3.)-.5)*.5+(vnoise(vW.xz*11.)-.5)*.3, s=abs(vS)+r, k=vnoise(vW.xz*6.)*.6+vnoise(vW.xz*19.)*.4;
      vec3 c=mix(snow*vec3(.66,.71,.80),trail*.8,smoothstep(.50,.72,k)*smoothstep(.75,.2,s)*.7);
      c*=sunColour*.42*(.7+.6*k)*groundSun(vW)+skyLight*.55;
      gl_FragColor=vec4(withHaze(c,vW,cameraPosition),smoothstep(1.,.45,s)*.85);
      #include <colorspace_fragment>
      }`,
  }));
  // A stone is an upright piece of weathered granite; one of a ring glows.
  const SIDES = 18, ROWS = 12, { corner, normal } = hewn(0.18, 0.4, 0.16, [[0, 0.1, 1, 0.15], [1, 0.12, 0.35, 0.17], [-1, 0.15, 0.2, 0.18], [0.3, 0.1, -1, 0.15], [0.8, 0.2, -0.7, 0.17], [-0.7, 0.05, -0.8, 0.17], [0.25, 1, 0.1, 0.36], [-0.7, 0.9, 0.3, 0.34], [0, -1, 0, 0.4]], SIDES, ROWS);
  const block = [], facing = [];
  for (let i = 0; i < ROWS; i++) for (let k = 0; k < SIDES; k++) {
    const [a, b, c, d] = [[i, k], [i + 1, k], [i + 1, k + 1], [i, k + 1]].map((at) => corner(...at));
    for (const p of [...(i < ROWS - 1 ? [a, b, c] : []), ...(i > 0 ? [a, c, d] : [])]) { block.push(p[0], p[1] + 0.24, p[2]); facing.push(...normal(p)); }
  }
  const body = new THREE.BufferGeometry();
  body.setAttribute("position", new THREE.BufferAttribute(new Float32Array(block), 3));
  body.setAttribute("normal", new THREE.BufferAttribute(new Float32Array(facing), 3));
  body.setAttribute("turn", new THREE.InstancedBufferAttribute(new Float32Array(stones.map((s) => s.k)), 1));
  const row = new THREE.InstancedMesh(body, new THREE.ShaderMaterial({
    uniforms: shared,
    vertexShader: `attribute float turn; varying vec3 vW,vN,vQ; varying float vT; void main(){vec4 w=instanceMatrix*vec4(position,1.);vW=w.xyz;vQ=position;vT=turn;
      vN=normalize(mat3(instanceMatrix)*normal);gl_Position=projectionMatrix*viewMatrix*w;}`,
    fragmentShader: `varying vec3 vW,vN,vQ; varying float vT; uniform vec3 lamp; uniform float time; ${NOISE} ${LIT} ${ROCKFACE}
      void main(){vec3 N=normalize(vN);float far=length(vW-cameraPosition),up=N.y;
      vec3 c=vec3(.60,.575,.54);float H=granite(vQ+vT*3.7,up,smoothstep(9.,4.,far),smoothstep(26.,10.,far),c);
      vec3 dx=dFdx(vW),dy=dFdy(vW),r1=cross(dy,N),r2=cross(N,dx);float det=dot(dx,r1);
      vec3 g=sign(det)*(dFdx(H)*r1+dFdy(H)*r2);N=normalize(abs(det)*N-clamp(g,-abs(det)*.9,abs(det)*.9));
      float high=vW.y-landAt(vW.xz).r,cold=smoothstep(8.5,12.,vW.y),sun=sunOn(vW+N*.04+toSun*.05);
      c=mix(c,snow*.95,cold*smoothstep(.35,.75,up+(vnoise(vW.xz*9.)-.5)*.5));
      c*=sunColour*max(dot(N,toSun),0.)*sun+(skyLight*(.55+.38*N.y)+sunColour*mix(vec3(.045,.05,.022),snow*.24,cold)*(.62-.38*N.y)*mix(.45,1.,sun))*mix(.42,1.,smoothstep(-.02,.4,high));
      float d=mod(time*1.4-vT,${STONES}.); float on=smoothstep(0.,.25,d)*smoothstep(2.6,.6,d);
      c=mix(c,lamp*1.15,on*smoothstep(.12,.4,vQ.y)*.35);
      gl_FragColor=vec4(withHaze(c,vW,cameraPosition),1.);
      #include <colorspace_fragment>
      }`,
  }), Math.max(1, stones.length));
  row.count = stones.length;
  const m = new THREE.Matrix4(), q = new THREE.Quaternion(), up = new THREE.Vector3(0, 1, 0);
  stones.forEach((s, i) => row.setMatrixAt(i, m.compose(new THREE.Vector3(s.x, s.y - 0.06, s.z), q.setFromAxisAngle(up, s.a + s.k), new THREE.Vector3(1.15, 1 + 0.25 * Math.sin(s.k * 2.1), 1.15))));
  for (const thing of [pond, loop, row]) thing.frustumCulled = false;
  return [pond, loop, row];
}
