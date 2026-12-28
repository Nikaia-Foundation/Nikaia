// The mountains: a height field grown from the tree of checked expressions.
//
// Every function is a massif around the valley. Every expression is a point
// on a ridge, one level higher than the expression that holds it, so the most
// deeply nested code is a summit. A loop is a level of its own: the checker does
// not stop there, but what it repeats stands above it.

import { weigh as weighFunctions, carve } from "./weight.js";
import { SUNLIGHT } from "./sunlight.js";

import { GRAVEL } from "./ground.js";
export function noise2(x, y) {
  const i = Math.floor(x), j = Math.floor(y), f = x - i, g = y - j;
  const h = (a, b) => {
    let n = Math.imul(a, 374761393) + Math.imul(b, 668265263);
    n = Math.imul(n ^ (n >>> 13), 1274126177);
    return ((n ^ (n >>> 16)) >>> 0) / 4294967295;
  };
  const u = f * f * (3 - 2 * f), v = g * g * (3 - 2 * g);
  const a = h(i, j), b = h(i + 1, j), c = h(i, j + 1), d = h(i + 1, j + 1);
  return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
}
export function fractal(x, y, octaves = 4) {
  let sum = 0, weight = 0.5;
  for (let i = 0; i < octaves; i++) {
    sum += weight * noise2(x, y);
    [x, y] = [x * 1.6 + y * 1.2 + 7.1, y * 1.6 - x * 1.2 + 3.7];
    weight *= 0.5;
  }
  return sum;
}
const ridged = (x, y) => {
  let sum = 0, weight = 0.55;
  for (let i = 0; i < 4; i++) {
    sum += weight * (1 - Math.abs(2 * noise2(x, y) - 1));
    [x, y] = [x * 1.6 + y * 1.2 + 5.3, y * 1.6 - x * 1.2 + 9.1];
    weight *= 0.5;
  }
  return sum;
};
// High mountains, worn by water: each finer layer of ridges is weaker where the
// ground is already steep, so sharp crests stand over smooth, wide feet.
const alps = (x, y) => {
  let sum = 0, weight = 0.5, a = 0, b = 0, turned = 1;
  for (let i = 0; i < 6; i++) {
    const e = 0.06, n = 1 - Math.abs(2 * noise2(x, y) - 1), dx = (1 - Math.abs(2 * noise2(x + e, y) - 1) - n) / e, dy = (1 - Math.abs(2 * noise2(x, y + e) - 1) - n) / e;
    [a, b] = [a + dx * 0.42, b + dy * 0.42];
    const got = (weight * n * n * turned) / (1 + (a * a + b * b) * 0.55);
    sum += got;
    turned = Math.min(1, 0.35 + n);
    [x, y] = [x * 1.6 + y * 1.2 + 5.3, y * 1.6 - x * 1.2 + 9.1];
    weight *= 0.54;
  }
  return sum;
};
const chance = (n) => noise2(n * 17.31 + 0.5, n * 5.77 + 0.5);

const STEP = 11, RISE = 3.9;

// Places each expression that holds others (and each statement) on the map.
// `order` are the checker's stops, `points` also has the loops between them.
export function layOut(data) {
  const byId = new Map(), order = [], points = [];
  const feet = data.functions.map((fn, i) => ({ foot: true, fn: i, kids: [], depth: 0, name: fn.name, word: fn.word }));
  for (const raw of data.nodes) {
    const node = { ...raw, kids: [], small: [], parts: [] };
    byId.set(node.id, node);
    const parent = node.up === null ? feet[node.fn] : byId.get(node.up);
    // What a loop repeats also belongs to the expression around the loop.
    let holder = parent;
    while (holder.loop) holder = holder.parent;
    if (node.leaf) {
      parent.small.push(node);
      holder.parts?.push(node);
      continue;
    }
    node.parent = parent;
    node.depth = parent.depth + 1;
    parent.kids.push(node);
    points.push(node);
    if (node.loop) continue;
    holder.parts?.push(node);
    order.push(node);
  }
  const weigh = (node) => (node.weight = node.kids.length ? node.kids.reduce((s, k) => s + weigh(k), 0) : 1);
  // Deeper code climbs in smaller steps, so every summit stays inside the valley's rim.
  const flat = Math.min(1, 7 / points.reduce((most, node) => Math.max(most, node.depth), 1));
  const share = feet.map((f) => Math.pow(weigh(f), 0.8) + 2);
  const FOOT = edge(data.plain, 13);
  const whole = share.reduce((a, b) => a + b);
  let from = Math.PI + 0.35;
  const place = (node, start, width) => {
    const jitter = chance(node.id ?? node.fn + 900) - 0.5;
    const tip = !node.kids.length;
    const angle = start + width / 2 + (node.foot ? 0 : Math.min(width * 0.3, 0.07) * jitter);
    const radius = node.foot ? FOOT(angle) : FOOT(angle) + node.depth * flat * STEP * (0.94 + 0.012 * node.depth * flat) + jitter * 5.5;
    node.x = Math.sin(angle) * radius;
    node.z = Math.cos(angle) * radius;
    node.y = node.foot ? 1 : 1 + node.depth * flat * RISE + jitter * 2 + (tip ? 1.8 : 0);
    let a = start;
    for (const kid of node.kids) {
      const w = (width * kid.weight) / node.weight;
      place(kid, a, w);
      a += w;
    }
  };
  feet.forEach((foot, i) => {
    const width = (share[i] / whole) * Math.PI * 2;
    place(foot, from + width * 0.05, width * 0.9);
    from += width;
  });
  const map = { feet, order, points, calls: data.calls };
  map.plain = data.plain; Object.defineProperty(map, "edge", { value: FOOT });
  weighFunctions(map);
  map.rings = []; map.ponds = [];
  return map;
}

// The plain in the middle of the valley, where the networks lie.
export const LEVEL = 0.6;
const edge = ({ x0, x1, z0, z1 }, more) => { const a = Math.max(-x0, x1) + more, b = Math.max(-z0, z1) + more; return (angle) => 1 / ((Math.abs(Math.sin(angle)) / a) ** 4 + (Math.abs(Math.cos(angle)) / b) ** 4) ** 0.25; };
export const off = ([ax, az], [bx, bz], x, z) => { const dx = bx - ax, dz = bz - az, t = Math.min(1, Math.max(0, ((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz || 1))); return Math.hypot(x - ax - dx * t, z - az - dz * t); };

// A ridge bends: its middle is moved sideways, then the middles of its halves.
function ridge(a, b, seed) {
  let points = [[a.x, a.z, a.y], [b.x, b.z, b.y]];
  for (let round = 0, sway = 0.2; round < 2; round++, sway *= 0.55) {
    const next = [points[0]];
    for (let i = 1; i < points.length; i++) {
      const p = points[i - 1], q = points[i];
      const s = (chance(seed * 3.3 + round * 11 + i) - 0.5) * 2 * sway;
      const dip = round ? 0 : -0.25;
      next.push([(p[0] + q[0]) / 2 - (q[1] - p[1]) * s, (p[1] + q[1]) / 2 + (q[0] - p[0]) * s, (p[2] + q[2]) / 2 + dip], q);
    }
    points = next;
  }
  return points;
}

export function grow(map, cells) {
  const inner = Math.max(...[0, 1, 2, 3, 4, 5, 6].map((k) => map.edge(k * 0.262))), half = inner + 130, n = cells + 1, step = (half * 2) / cells;
  const crest = new Float32Array(n * n).fill(-99), near = new Float32Array(n * n).fill(99);
  const reach = 26;
  for (const node of map.points) {
    node.ridge = ridge(node.parent, node, node.id + 1);
    // Work that is repeated makes a mountain broader.
    const bulk = map.feet[node.fn].bulk, wide = 7.2 * (1 + 0.55 * bulk), slope = 0.42 / (1 + 0.45 * bulk);
    for (let k = 1; k < node.ridge.length; k++) {
      const [ax, az, ay] = node.ridge[k - 1], [bx, bz, by] = node.ridge[k];
      const dx = bx - ax, dz = bz - az, l2 = dx * dx + dz * dz;
      const i0 = Math.max(0, Math.floor((Math.min(ax, bx) - reach + half) / step));
      const i1 = Math.min(n - 1, Math.ceil((Math.max(ax, bx) + reach + half) / step));
      const j0 = Math.max(0, Math.floor((Math.min(az, bz) - reach + half) / step));
      const j1 = Math.min(n - 1, Math.ceil((Math.max(az, bz) + reach + half) / step));
      for (let j = j0; j <= j1; j++) {
        for (let i = i0; i <= i1; i++) {
          const x = i * step - half, z = j * step - half;
          const t = Math.min(1, Math.max(0, ((x - ax) * dx + (z - az) * dz) / l2));
          const d = Math.hypot(x - ax - dx * t, z - az - dz * t);
          // Steep below the crest, flatter towards the valley.
          const h = ay + (by - ay) * t - (d < 0.7 ? d * 0.15 : 0.1 + 11 * (1 - Math.exp(-(d - 0.7) / wide)) + (d - 0.7) * slope);
          const at = j * n + i, old = crest[at];
          const m = Math.max(0, 1 - Math.abs(old - h) / 1.1);
          crest[at] = Math.max(old, h) + m * m * 0.27;
          if (d < near[at]) near[at] = d;
        }
      }
    }
  }
  const height = new Float32Array(n * n);
  for (let j = 0; j < n; j++) {
    for (let i = 0; i < n; i++) {
      const x = i * step - half, z = j * step - half, at = j * n + i, r = Math.hypot(x, z);
      const rough = Math.min(1, Math.max(0, (near[at] - 0.8) / 6));
      const rim = map.edge(Math.atan2(x, z)), wide = Math.max(0, r - rim - 92) / 34;
      const floor = 0.2 + 2.2 * fractal(x * 0.05, z * 0.05) * Math.min(1, r / 16) - 1.5 * Math.max(0, 1 - r / 13)
        // High in one place, a pass in the next, and behind it all falls away.
        + Math.min(1, wide * 1.5) * (0.45 + 0.75 * Math.min(1, Math.max(0, (noise2(x * 0.017 + 9, z * 0.017 + 3) - 0.28) * 2.2))) * (1 + 34 * alps(x * 0.03 + 4, z * 0.03));
      const top = crest[at] + rough * (ridged(x * 0.11, z * 0.11) - 0.55) * 6.5 + rough * ((fractal(x * 0.5, z * 0.5, 3) - 0.4) * 1.3 + (ridged(x * 0.31, z * 0.31) - 0.55) * 2.2);
      const m = Math.max(0, 1 - Math.abs(floor - top) / 3);
      height[at] = Math.max(floor, top) + m * m * 0.75;
    }
  }
  const field = { half, n, step, height, near };
  carve(map, field);
  return field;
}

// How high the ground is at any place.
export function heightsOf({ half, n, step, height }) {
  const cells = n - 1;
  return (x, z) => {
    const u = Math.min(cells - 0.001, Math.max(0, (x + half) / step)), v = Math.min(cells - 0.001, Math.max(0, (z + half) / step));
    const i = Math.floor(u), j = Math.floor(v), f = u - i, g = v - j, at = j * n + i;
    // The same two triangles that are drawn, so feet stand on the ground.
    return f + g <= 1
      ? height[at] + (height[at + 1] - height[at]) * f + (height[at + n] - height[at]) * g
      : height[at + n + 1] + (height[at + n] - height[at + n + 1]) * (1 - f) + (height[at + 1] - height[at + n + 1]) * (1 - g);
  };
}

// The ground as it is drawn, with the sunlight that reaches each point (cast shadows and the
// open sky above it) worked out once.
export function relief(field, toSun) {
  const { half, n, step, height } = field;
  const position = new Float32Array(n * n * 3), normal = new Float32Array(n * n * 3), light = new Float32Array(n * n * 2);
  const get = (i, j) => height[Math.min(n - 1, Math.max(0, j)) * n + Math.min(n - 1, Math.max(0, i))];
  const flat = Math.hypot(toSun.x, toSun.z), sx = toSun.x / flat, sz = toSun.z / flat, slope = toSun.y / flat;
  for (let j = 0; j < n; j++) {
    for (let i = 0; i < n; i++) {
      const at = j * n + i, h = height[at];
      position.set([i * step - half, h, j * step - half], at * 3);
      const nx = get(i - 1, j) - get(i + 1, j), nz = get(i, j - 1) - get(i, j + 1), l = Math.hypot(nx, 2 * step, nz);
      normal.set([nx / l, (2 * step) / l, nz / l], at * 3);
      let lit = 1;
      for (let k = 1.5; k < 46 / step; k *= 1.16) {
        const over = get(Math.round(i + sx * k), Math.round(j + sz * k)) - (h + 0.25 + slope * k * step);
        if (over > 0) lit = Math.min(lit, Math.max(0, 1 - over / (0.4 + 0.05 * k * step)));
      }
      let sky = 0;
      for (const r of [2, 5, 10]) {
        for (let a = 0; a < 8; a++) {
          const rise = (get(Math.round(i + Math.cos(a * 0.785) * r), Math.round(j + Math.sin(a * 0.785) * r)) - h) / (r * step);
          sky += Math.max(0, Math.min(1.3, rise));
        }
      }
      light[at * 2] = lit;
      light[at * 2 + 1] = 1 - Math.min(1, sky / 24);
    }
  }
  const index = new Uint32Array((n - 1) * (n - 1) * 6);
  let k = 0;
  for (let j = 0; j < n - 1; j++) {
    for (let i = 0; i < n - 1; i++) {
      const a = j * n + i;
      index.set([a, a + n, a + 1, a + 1, a + n, a + n + 1], k);
      k += 6;
    }
  }
  return { position, normal, light, index };
}

export function mesh(THREE, { position, normal, light, index }) {
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.BufferAttribute(position, 3));
  geometry.setAttribute("normal", new THREE.BufferAttribute(normal, 3));
  geometry.setAttribute("light", new THREE.BufferAttribute(light, 2));
  geometry.setIndex(new THREE.BufferAttribute(index, 1));
  return geometry;
}

// The grain of the ground, a cube of noise that repeats every GRAIN_CELLS. In
// each texel: the value, then its slope in x, y and z. A cube, not a flat
// pattern laid over the land, because a flat one is drawn out on every slope.
export const GRAIN_SIZE = 64;
const GRAIN_CELLS = 8;

export function grain() {
  const n = GRAIN_SIZE, value = new Float32Array(n ** 3);
  let seed = 7;
  const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
  for (const [cells, weight] of [[8, 0.5], [16, 0.25], [32, 0.125]]) {
    const points = Float32Array.from({ length: cells ** 3 }, random);
    const at = Array.from({ length: n }, (_, i) => {
      const x = (i * cells) / n, low = Math.floor(x), f = x - low;
      return [low, (low + 1) % cells, f * f * (3 - 2 * f)];
    });
    let k = 0;
    for (const [z0, z1, fz] of at) for (const [y0, y1, fy] of at) {
      const a = (z0 * cells + y0) * cells, b = (z0 * cells + y1) * cells;
      const c = (z1 * cells + y0) * cells, d = (z1 * cells + y1) * cells;
      const wa = (1 - fz) * (1 - fy), wb = (1 - fz) * fy, wc = fz * (1 - fy), wd = fz * fy;
      for (const [x0, x1, fx] of at) {
        const left = wa * points[a + x0] + wb * points[b + x0] + wc * points[c + x0] + wd * points[d + x0];
        const right = wa * points[a + x1] + wb * points[b + x1] + wc * points[c + x1] + wd * points[d + x1];
        value[k++] += weight * (left + (right - left) * fx);
      }
    }
  }
  const out = new Uint8Array(value.length * 4), last = n - 1;
  const perCell = n / GRAIN_CELLS / 2;
  const slope = (more, less) => Math.max(0, Math.min(255, 127.5 + (value[more] - value[less]) * perCell * 63.75));
  for (let z = 0, k = 0; z < n; z++) for (let y = 0; y < n; y++) for (let x = 0; x < n; x++, k++) {
    const row = (z * n + y) * n, column = z * n * n + x, layer = y * n + x;
    out[k * 4] = value[k] * 255 + 8;
    out[k * 4 + 1] = slope(row + ((x + 1) & last), row + ((x - 1) & last));
    out[k * 4 + 2] = slope(column + ((y + 1) & last) * n, column + ((y - 1) & last) * n);
    out[k * 4 + 3] = slope(layer + ((z + 1) & last) * n * n, layer + ((z - 1) & last) * n * n);
  }
  return out;
}

export const NOISE = `
float hash(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float vnoise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
  return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 p){float s=0.,w=.5;for(int i=0;i<4;i++){s+=w*vnoise(p);p=mat2(1.6,1.2,-1.2,1.6)*p+3.1;w*=.5;}return s;}`;

// How far one sees before the air colours anything, for an eye `far` from
// what it looks at. One value for every view, so that no scene brings a haze
// of its own.
export const clearTo = (far) => 1500 + far * 12;

// The air: the clear sky in a direction, and what of it lies between the eye
// and a place. The air is clear: only what lies very far away turns blue.
export const HAZE = `
uniform vec3 hazeLow,hazeHigh,zenith,sunColour,toSun; uniform float hazeFar,stars; uniform vec4 fire;
${SUNLIGHT}
// The light of the campfire: its place, and how strongly it burns.
vec3 fireOn(vec3 w,vec3 n){vec3 d=fire.xyz-w;float l=dot(d,d);return vec3(1.,.40,.10)*fire.w*max(dot(n,d)/sqrt(l+.001)*.75+.25,0.)/(.6+l)*smoothstep(90.,30.,l);}
vec3 air(vec3 d){
  float up=max(d.y,0.),s=max(dot(d,toSun),0.),low=exp(-up*5.);
  vec3 c=mix(mix(zenith,hazeHigh,exp(-up*3.2)),hazeLow,low*low);
  float dayly=1.-.75*stars;
  // Around the sun the air itself is lit, and most of all low over the land.
  return c+sunColour*dayly*(vec3(.115,.070,.036)*pow(s,3.)*(.35+.65*low)+vec3(.13,.10,.065)*pow(s,24.)+.16*pow(s,260.));
}
vec3 withHaze(vec3 c,vec3 world,vec3 eye){
  return c; // the air is clear
  vec3 d=world-eye; float l=length(d); d/=l;
  float f=1.-exp(-pow(l/hazeFar,1.45));
  vec3 a=air(normalize(vec3(d.x,max(d.y,.02)*.6,d.z)));
  // Far things turn blue before they turn pale.
  c*=mix(vec3(1.),vec3(.80,.90,1.),f);
  return mix(c,a,f);
}`;

// The same air for three's own materials: a figure far away fades like the
// mountain it stands on.
export function aired(material, shared) {
  material.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, shared);
    shader.vertexShader = shader.vertexShader.replace("void main() {", "varying vec3 vAir;\nvoid main() {").replace("#include <project_vertex>", "#include <project_vertex>\nvAir=(inverse(viewMatrix)*mvPosition).xyz;" + (material.userData.nearer ? `gl_Position=projectionMatrix*vec4(mvPosition.xyz*${material.userData.nearer},1.);` : ""));
    shader.fragmentShader = shader.fragmentShader.replace("void main() {", `varying vec3 vAir;${HAZE}\nvoid main() {`).replace("#include <opaque_fragment>", "#include <opaque_fragment>\ngl_FragColor.rgb=withHaze(gl_FragColor.rgb,vAir,cameraPosition);");
  };
}

export const GROUND_VERTEX = `varying vec3 vW,vN;
void main(){vW=position;vN=normal;gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);}`;

// The floor of a loop is blue-grey, that of a branch a fresh green: a tone of what grows there.
export const FLOORS = `vec3 floor_(vec3 c,vec4 lay,float k){float g=dot(c,vec3(.3,.55,.15));
  c=mix(c,g*vec3(1.05,1.28,1.50)+vec3(.020,.032,.042),k*.55*smoothstep(.47,.53,lay.b));
  return mix(c,g*vec3(.95,1.55,.42)+vec3(.01,.03,.0),k*.75*smoothstep(.47,.53,lay.a));}`;

export const GROUND_FRAGMENT = `varying vec3 vW,vN;
uniform vec3 meadow,meadowDry,rock,rockDark,snow,skyLight,nik; uniform float snowLine; uniform highp sampler3D grain; uniform sampler2D rockMap,turfMap,snowMap,laid; uniform float laidWide;
${NOISE}${HAZE}${GRAVEL}${FLOORS}
// A stuff from above, in two sizes that do not repeat together.
vec4 flat2(sampler2D m,vec2 p,float w){vec4 a=texture2D(m,p*w),b=texture2D(m,mat2(.8,.6,-.6,.8)*p*w*.27+.37);
  float far=clamp(length(fwidth(p*w))*6.,0.,1.);return mix(a*.62+b*.38,a*.25+b*.75,far);}
void main(){
  vec3 eye=cameraPosition-vW; float far=length(eye); vec3 V=eye/far;
  float big=fbm(vW.xz*.16), mid=texture(grain,vW*.071).r, fine=texture(grain,vW*.31+.3).r;
  // The slope from the picture of the land: softer than from corner to corner.
  // The place is shifted a little by noise, so that no edge of the grid shows.
  vec2 at=vW.xz+vec2(mid-.5,fine-.5)*1.1, d1=vec2(1.,.4)*landWide/300., d2=vec2(-d1.y,d1.x);
  vec2 fall=(d1*(landAt(at-d1).r-landAt(at+d1).r)+d2*(landAt(at-d2).r-landAt(at+d2).r))/(2.*dot(d1,d1));
  vec3 N0=normalize(normalize(vN)*.2+normalize(vec3(fall.x,1.,fall.y))*.8);
  float steep=1.-N0.y;
  vec4 land=landAt(vW.xz);

  // Rock, seen from the three sides.
  vec3 w=pow(abs(N0),vec3(5.)); w/=w.x+w.y+w.z;
  vec3 q=vW+vec3(0.,.35*(mid-.5),0.);
  vec4 rx=flat2(rockMap,q.zy,.21),ry=flat2(rockMap,q.xz,.21),rz=flat2(rockMap,q.xy,.21);
  // The same again, five times as large: what still shows from far away.
  const mat2 turn=mat2(.036,.024,-.024,.036);
  vec4 bx=texture2D(rockMap,turn*q.zy+.2),by=texture2D(rockMap,turn*q.xz+.2),bz=texture2D(rockMap,turn*q.xy+.2), bk=bx*w.x+by*w.y+bz*w.z;
  vec4 rk=rx*w.x+ry*w.y+rz*w.z;
  vec3 gr=vec3(0.,rx.g-.5,rx.r-.5)*w.x+vec3(ry.r-.5,0.,ry.g-.5)*w.y+vec3(rz.r-.5,rz.g-.5,0.)*w.z;
  // And once more for what lies right before the eye.
  float close=smoothstep(15.,3.,far);
  if(close>0.){
    vec4 nx=texture2D(rockMap,q.zy*.83+.6),ny=texture2D(rockMap,q.xz*.83+.6),nz=texture2D(rockMap,q.xy*.83+.6),nk=nx*w.x+ny*w.y+nz*w.z;
    gr+=close*.8*(vec3(0.,nx.g-.5,nx.r-.5)*w.x+vec3(ny.r-.5,0.,ny.g-.5)*w.y+vec3(nz.r-.5,nz.g-.5,0.)*w.z);
    rk=mix(rk,rk+(nk-.5)*.7,close);
  }
  vec3 gb=vec3(0.,bx.g-.5,bx.r-.5)*w.x+vec3(by.r-.5,0.,by.g-.5)*w.y+vec3(bz.r-.5,bz.g-.5,0.)*w.z;
  // Layers, slightly tilted and bent: harder ones stand out.
  float bed=vW.y*1.15+vW.x*.10+vW.z*.06+big*2.4+mid*.8, layer=vnoise(vec2(bed*1.9,3.))*.6+vnoise(vec2(bed*5.3,9.))*.4;
  float ledge=vnoise(vec2(bed*1.9+.18,3.))-vnoise(vec2(bed*1.9-.18,3.));
  vec3 stone=mix(rockDark,rock,clamp(-.05+.75*layer+.95*(rk.a-.35),0.,1.3));
  stone=mix(stone,stone*vec3(1.10,.99,.87),smoothstep(.45,.75,mid+.25*(layer-.5)));
  // Cracks are dark, edges catch the light.
  stone*=(.48+.81*smoothstep(.18,.55,rk.b)+.35*smoothstep(.55,.8,rk.b))*(.55+.75*smoothstep(.1,.6,bk.b));

  vec4 tf=flat2(turfMap,vW.xz,.34), sn=flat2(snowMap,vW.xz,.13);
  tf=mix(tf,tf+(texture2D(turfMap,vW.xz*1.27+.4)-.5)*.8,close); sn=mix(sn,sn+(texture2D(snowMap,vW.xz*.71+.4)-.5)*.6,close);
  float dry=smoothstep(.36,.66,big+.5*(mid-.5)+.25*(tf.a-.5));
  vec3 grass=mix(meadow,meadowDry,dry)*(.42+1.05*tf.a)*(.6+.55*tf.b);
  grass=mix(grass,grass*vec3(1.25,.92,.62),smoothstep(.55,.75,fine)*.45);

  // Grass holds on where it is not too steep, soil and scree lie between.
  float hold=steep+(mid-.5)*.20+(rk.b-.5)*.16+max(0.,vW.y-(snowLine-4.))*.028;
  float bare=smoothstep(.15,.21,hold), scree=smoothstep(.085,.15,hold)*(1.-bare);
  vec3 soil=mix(rockDark,meadowDry,.45)*vec3(.92,.80,.66)*(.5+.9*tf.a);
  vec3 c=mix(mix(grass,soil,scree*.75),stone,bare);
  vec3 g=mix(vec3(tf.r-.5,0.,tf.g-.5)*2.6,gr*6.5+gb*4.6+vec3(0.,ledge*.8,0.),max(bare,scree*.35));
  // Shores: wet, dark and stony.
  float shore=smoothstep(.55,.12,land.b+(ry.b-.5)*.35);
  vec3 pebble=mix(rockDark,rock,ry.a)*vec3(.95,.92,.86)*(.35+.9*ry.b);
  c=mix(c,pebble,shore*(1.-bare)); g=mix(g,vec3(ry.r-.5,0.,ry.g-.5)*4.,shore*(1.-bare));
  float wet=smoothstep(.22,.02,land.b); c*=1.-.45*wet;

  // Snow lies high up, where the ground can hold it, and first in the cracks.
  float relief_=mix(tf.b,rk.b,bare);
  float cover=(vW.y-snowLine)*.17+(big-.5)*1.5+(mid-.5)*.45-max(0.,steep-.20)*3.6+(.5-relief_)*mix(.75,.4,bare)+((.5-bk.b)*.35+(fine-.5)*2.4+(mid-.5)*2.4)*steep*1.5-shore*.6;
  float white=smoothstep(-.06,.12+.22*steep,cover);
  float dust=smoothstep(.30,.62,.55-relief_*.8+N0.y*.35)*smoothstep(-.45,.05,cover)*.75*(1.-.85*bare);
  white=max(white,dust*(1.-shore));
  c=mix(c,snow*(.90+.14*sn.a),white);
  g=mix(g,vec3(sn.r-.5,0.,sn.g-.5)*1.5+gb*1.6*smoothstep(.1,.4,steep),white*smoothstep(-.1,.45,cover+.1));
  // What the networks lay on it (ground.js).
  vec4 lay=texture2D(laid,clamp(vW.xz/laidWide+.5,0.,1.));
  if(lay.r+lay.g+lay.b+lay.a>.02){
    float ragged=(vnoise(vW.xz*3.1)-.5)*.16+(vnoise(vW.xz*11.)-.5)*.12+(tf.b-.5)*.10, soft_=fwidth(lay.r)+.03;
    lay.ba+=ragged*.35*step(.02,lay.ba); c=floor_(c,lay,1.);
    float line_=max(smoothstep(.06,.02,abs(lay.b-.5)),smoothstep(.06,.02,abs(lay.a-.5)))*smoothstep(.35,.6,vnoise(vW.xz*9.));
    float earth=smoothstep(.84-soft_,.90+soft_,lay.g+ragged), heap_=smoothstep(.84-soft_,.88+soft_,lay.r+ragged);
    c=mix(c,vec3(.30,.225,.145)*(.55+.8*tf.a)*(.6+.6*tf.b),earth); g=mix(g,vec3(tf.r-.5,0.,tf.g-.5)*1.6,earth);
    vec4 st=stones_(vW.xz); float strewn=max(heap_,max(line_*.8,earth*.55*smoothstep(.62,.72,vnoise(vW.xz*5.+3.))));
    c=mix(c,gravel_(st),strewn); g=mix(g,vec3(st.r-.5,0.,st.g-.5)*2.4,strewn);
  }
  float near=smoothstep(120.,18.,far);
  vec3 N=normalize(N0-(g-N0*dot(g,N0))*(.35+.65*near)-(gb-N0*dot(gb,N0))*2.*(1.-near)*smoothstep(.08,.3,steep));

  float sun=groundSun(vW), open=.28+.72*land.g;
  float straight=dot(N,toSun), lit=max(straight,0.)*smoothstep(-.05,.12,dot(N0,toSun));
  // Light goes a little way into snow, and through blades of grass from behind.
  lit=mix(lit,max((straight+.22)/1.22,0.)*.92,white);
  float back=pow(max(dot(-V,toSun),0.),3.)*(1.-bare)*(1.-white);
  vec3 l=sunColour*sun*(lit+back*.35);
  l+=(skyLight*.95+vec3(.22,.17,.12)*(1.-stars))*open*(.66+.44*N.y+.30*bare)*mix(1.,.55+.6*relief_,.8*near);
  l+=sunColour*vec3(.95,.92,.80)*.13*open*max(dot(N,normalize(vec3(-toSun.x,.25,-toSun.z))),0.);
  vec3 col=c*(l+fireOn(vW,N));
  // Close under his feet, where the shadow of the sun does not reach in.
  float gap=max(0.,nik.y-vW.y), d=length(vW.xz-nik.xz);
  col*=1.-.42*smoothstep(.75,.05,d/(1.+gap*.12))/(1.+gap*.9);
  // Shine: wet stones, snow that glitters.
  vec3 H=normalize(V+toSun);
  float nh=max(dot(N,H),0.),fres=pow(1.-max(dot(N,V),0.),5.);
  col+=sunColour*sun*(wet*.5*pow(nh,120.)+white*.035*pow(nh,14.)+bare*(1.-white)*.05*pow(nh,24.));
  col+=air(reflect(-V,N))*fres*(wet*.5+white*.10)*open;
  vec2 cell=vW.xz*34.; vec3 tilt=vec3(hash(floor(cell)),hash(floor(cell)+7.),hash(floor(cell)+13.))-.5;
  float glint=pow(max(dot(normalize(N+tilt*1.1),H),0.),260.)*smoothstep(.45,.1,length(fract(cell)-.5));
  col+=sunColour*glint*white*sun*smoothstep(30.,4.,far)*2.2;
  gl_FragColor=vec4(withHaze(col,vW,cameraPosition),1.);
  #include <colorspace_fragment>
}`;

export const SKY_VERTEX = `varying vec3 vD; void main(){vD=position;vec4 p=projectionMatrix*vec4(mat3(viewMatrix)*position,1.);gl_Position=p.xyww;}`;
export const SKY_FRAGMENT = `varying vec3 vD; uniform vec3 cloud,skyLight; uniform float time;
${NOISE}${HAZE}
float puffs(vec2 q){return fbm(q+.9*vec2(fbm(q*1.3+time*.004),fbm(q*1.3+5.)));}
// The country behind the last peaks: a meadow plain and three ranges, each at
// its own distance, so that they sink and open up when the eye climbs.
float crests(vec2 p){float h=0.,w=.55;p+=2.;for(int i=0;i<5;i++){float n=1.-abs(2.*vnoise(p)-1.);h+=w*n*n;p=mat2(1.6,1.2,-1.2,1.6)*p+3.1;w*=.46;}return h;}
vec4 country(vec3 d){
  float flat_=length(d.xz),t=d.y/max(flat_,.001),soft=fwidth(t),far=330.,high=58.,eye=cameraPosition.y,blue=.10;
  vec2 a=d.xz/max(flat_,.001);vec4 all=vec4(0.);
  for(int i=0;i<3;i++){
    float y=eye+t*far;
    if(y<high*1.15){
      vec2 out_=a*far;float top=high*(.10+.95*crests(out_*.0105+float(i)*7.)*(.5+.6*vnoise(out_*.004+float(i)*3.))),in_=smoothstep(0.,far*soft*1.5+.05,top-y);
      if(in_>0.){
        // Lower on a slope is nearer; under its foot lies the plain.
        float down=max(top-max(y,0.),0.);vec2 p=y<0.?a*max(eye,1.)/max(-t,.001):a*(far-down*1.5);
        vec2 b=vec2(-a.y,a.x)*1.6;float side=crests((p+b)*.034)-crests((p-b)*.034),rough=fbm(p*.11);
        float steep=y<0.?0.:1.,face=clamp(.55+side*1.7*steep*sign(dot(toSun.xz,vec2(-a.y,a.x)))*-1.,0.,1.);
        float white=smoothstep(.36,.52,y/high+(rough-.5)*.55)*smoothstep(1.,.75,abs(side)*1.6);
        vec3 green=mix(vec3(.105,.150,.035),vec3(.022,.050,.026),mix(smoothstep(.40,.56,fbm(p*.035+9.)+(rough-.5)*.5),.4,smoothstep(150.,420.,length(p))*(1.-steep)));
        vec3 stuff=mix(mix(green,vec3(.17,.16,.155)*(.6+.8*rough),smoothstep(.10,.30,y/high+(rough-.5)*.3)),vec3(.80,.85,.92),white);
        vec3 lit=stuff*(skyLight*.55+sunColour*.75*face),haze=mix(air(normalize(vec3(d.x,.05,d.z))),hazeHigh,.45);
        float thick=y<0.?mix(blue*min(1.,length(p)/330.),.45,smoothstep(400.,1600.,length(p))):blue;
        all+=vec4(mix(lit,haze,thick),1.)*in_*(1.-all.a);
        if(all.a>.995)break;
      }
    }
    far*=1.75;high*=1.55;blue+=.09;
  }
  return all;
}
void main(){
  vec3 d=normalize(vD); float up=max(d.y,0.),s=max(dot(d,toSun),0.);
  vec3 c=air(d); vec4 land=country(d);
  if(land.a<.995){
  // Two layers of cloud: heaps, and thin ice high above.
  vec2 q=d.xz/(up+.11)*.62+time*.003; vec2 on=toSun.xz*.10;
  float here=puffs(q),heap=smoothstep(.50,.68,here)*smoothstep(.015,.16,up);
  float facing=clamp(.62+(here-puffs(q+on))*3.2,0.,1.);
  vec2 r=d.xz/(up+.22)*mat2(.9,.42,-.42,.9); float ice=smoothstep(.42,.85,fbm(vec2(r.x*.55,r.y*2.4)+fbm(r*1.1)))*smoothstep(.05,.35,up);
  c=mix(c,cloud*(skyLight*.75+sunColour*.20)+sunColour*.30*pow(s,8.),ice*.30);
  vec3 lit=cloud*(skyLight*.70+sunColour*.46*facing*facing)+sunColour*pow(s,10.)*(1.-heap)*.9;
  c=mix(c,mix(lit,air(vec3(d.x,.03,d.z)),smoothstep(.22,.02,up)*.75),heap*.92);
  float disc=dot(d,toSun),clear=(1.-heap)*(1.-ice*.3);
  c+=sunColour*smoothstep(.99955,.99972,disc)*mix(9.,2.2,stars)*clear;
  vec2 g=vec2(atan(d.z,d.x)*60.,asin(d.y)*60.);
  float h=hash(floor(g)); vec2 o=fract(g)-.5;
  c+=stars*step(.965,h)*smoothstep(.13,.0,length(o))*(.3+2.4*pow(fract(h*71.),6.))*smoothstep(.04,.3,up)*clear*(.8+.2*sin(time*3.+h*400.));
  }
  gl_FragColor=vec4(c*(1.-land.a)+land.rgb,1.);
  #include <colorspace_fragment>
}`;
