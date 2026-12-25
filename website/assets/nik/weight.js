// The weight of a function, drawn into the ground.
//
//   its loops        a round way with marker stones at the place of the loop;
//                    the lantern goes on by one stone per turn
//   loops + calls    a function that repeats work stands broader (`bulk`)
//   new values       a pond at the foot of its mountain; it is large when what
//                    the function builds grows with the input
//
// For this trial the table is read by hand from examples/json/src/main.nika.
import { fractal } from "./terrain.js";

const WEIGHT = {
  show: { loops: [102, 139], bulk: 1, water: 1.7 }, // the indents and the printed pieces
  unescape: { loops: [169], bulk: 0.6, water: 3.1 }, // `out` grows with `raw`
  longest: { loops: [225, 238], bulk: 1, water: 0 }, // only reads
  main: { loops: [], bulk: 0, water: 3.3 }, // the text of the file
  read: { loops: [], bulk: 0, water: 2 },
  total: { loops: [10005], bulk: 0.6, water: 0 },
  render: { loops: [], bulk: 0, water: 2 },
  Stock: { loops: [], bulk: 0, water: 3 },
  Json_: { loops: [32, 44], bulk: 0.6, water: 4.1 }, // the whole tree
};
const RING = 2.9, SHORE = 8.2, STONES = 11;

export function weigh(map) {
  map.rings = [];
  map.ponds = [];
  for (const foot of map.feet) {
    const w = WEIGHT[foot.name] || { loops: [], bulk: 0, water: 0 };
    foot.bulk = w.bulk;
    for (const id of w.loops) {
      const node = map.order.find((n) => n.id === id);
      if (node) map.rings.push({ x: node.x, z: node.z, node, r: foot.name === "Json_" ? 2.2 : RING });
    }
    if (w.water) {
      const a = Math.atan2(foot.x, foot.z);
      map.ponds.push({ x: Math.sin(a) * SHORE, z: Math.cos(a) * SHORE, r: w.water, foot });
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
    fragmentShader: `varying vec3 vW; varying float vD; uniform float time; uniform vec3 zenith; ${LIT}
      void main(){vec3 V=normalize(cameraPosition-vW);
      vec2 p=vW.xz; float t=time*.7;
      vec3 N=normalize(vec3(sin(p.x*2.1+t)+.6*sin(p.y*3.7-t*1.3+p.x),15.,cos(p.y*2.4-t*.8)+.6*sin(p.x*3.1+t+p.y*1.7)));
      float f=pow(1.-max(dot(N,V),0.),3.);
      vec3 deep=mix(vec3(.10,.30,.31),vec3(.02,.09,.14),smoothstep(.1,1.,vD))*(sunColour*.35+skyLight*.6)+zenith*.12;
      vec3 c=mix(deep,mix(hazeHigh,hazeLow,.35),.12+.8*f);
      c+=sunColour*pow(max(dot(reflect(-V,N),toSun),0.),90.)*.7;
      // Thin ice along the shore.
      float ice=smoothstep(.2,.06,vD+.05*sin(p.x*3.+sin(p.y*2.))*sin(p.y*3.4));
      c=mix(c,snow*(sunColour*.45+skyLight*.55),ice*.8);
      gl_FragColor=vec4(withHaze(c,vW,cameraPosition),smoothstep(-.02,.05,vD)*mix(.93,.85,ice));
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
    fragmentShader: `varying vec3 vW; varying float vS; uniform vec3 trail; ${LIT}
      void main(){float r=sin(vW.x*9.)*sin(vW.z*11.)*.12; vec3 c=trail*(sunColour*.5+skyLight*.6);
      gl_FragColor=vec4(withHaze(c,vW,cameraPosition),smoothstep(1.,.5,abs(vS)+r)*.9);
      #include <colorspace_fragment>
      }`,
  }));
  // A stone is a rough upright block with a cap of snow; one of a ring glows.
  const block = [], skin = [[0.17, 0], [0.19, 0.22], [0.13, 0.5], [0, 0.6]];
  for (let l = 1; l < skin.length; l++) for (let i = 0; i < 6; i++) {
    const p = (q, j) => { const a = (j % 6) * 1.0472, w = 1 + 0.22 * Math.sin((j % 6) * 2.3 + q * 1.7); return [Math.sin(a) * skin[q][0] * w, skin[q][1], Math.cos(a) * skin[q][0] * w]; };
    block.push(...p(l - 1, i), ...p(l - 1, i + 1), ...p(l, i + 1), ...p(l - 1, i), ...p(l, i + 1), ...p(l, i));
  }
  const body = new THREE.BufferGeometry();
  body.setAttribute("position", new THREE.BufferAttribute(new Float32Array(block), 3));
  body.computeVertexNormals();
  body.setAttribute("turn", new THREE.InstancedBufferAttribute(new Float32Array(stones.map((s) => s.k)), 1));
  const row = new THREE.InstancedMesh(body, new THREE.ShaderMaterial({
    uniforms: shared, side: THREE.DoubleSide,
    vertexShader: `attribute float turn; varying vec3 vW,vN; varying float vY,vT; void main(){vec4 w=instanceMatrix*vec4(position,1.);vW=w.xyz;vY=position.y;vT=turn;
      vN=normalize(mat3(instanceMatrix)*normal);gl_Position=projectionMatrix*viewMatrix*w;}`,
    fragmentShader: `varying vec3 vW,vN; varying float vY,vT; uniform vec3 rock,lamp; uniform float time; ${LIT}
      void main(){vec3 N=normalize(vN);
      vec3 c=mix(rock*.9,snow,smoothstep(.3,.6,N.y+(vY-.4)));
      c*=sunColour*max(dot(N,toSun)*.8+.2,0.)+skyLight*(.45+.35*N.y);
      float d=mod(time*1.4-vT,${STONES}.); float on=smoothstep(0.,.25,d)*smoothstep(2.6,.6,d);
      c=mix(c,lamp*1.15,on*smoothstep(.12,.4,vY)*.35);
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
