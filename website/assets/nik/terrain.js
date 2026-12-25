// The mountains: a height field grown from the tree of checked expressions.
//
// Every function is a massif around the valley. Every expression is a point
// on a ridge, one level higher than the expression that holds it, so the most
// deeply nested code is a summit. A loop is a level of its own: the checker does
// not stop there, but what it repeats stands above it.

import { weigh as weighFunctions, carve } from "./weight.js";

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
const chance = (n) => noise2(n * 17.31 + 0.5, n * 5.77 + 0.5);

const FOOT = 15, STEP = 11, RISE = 3.9;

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
  const whole = share.reduce((a, b) => a + b);
  let from = -0.5;
  const place = (node, start, width) => {
    const jitter = chance(node.id ?? node.fn + 900) - 0.5;
    const tip = !node.kids.length;
    const angle = start + width / 2 + (node.foot ? 0 : Math.min(width * 0.3, 0.07) * jitter);
    const radius = node.foot ? FOOT : FOOT + node.depth * flat * STEP * (0.94 + 0.012 * node.depth * flat) + jitter * 5.5;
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
  const map = { feet, order, points };
  weighFunctions(map);
  return map;
}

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
  const half = 150, n = cells + 1, step = (half * 2) / cells;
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
      const wide = Math.max(0, r - 92) / 48;
      const floor = 0.2 + 2.2 * fractal(x * 0.05, z * 0.05) * Math.min(1, r / 16) - 1.5 * Math.max(0, 1 - r / 13)
        + Math.min(1.25, wide) * (6 + 30 * ridged(x * 0.022 + 4, z * 0.022));
      const top = crest[at] + rough * (ridged(x * 0.11, z * 0.11) - 0.55) * 6.5 + rough * (fractal(x * 0.5, z * 0.5, 3) - 0.4) * 1.3;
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

const NOISE = `
float hash(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float vnoise(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
  return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y);}
float fbm(vec2 p){float s=0.,w=.5;for(int i=0;i<4;i++){s+=w*vnoise(p);p=mat2(1.6,1.2,-1.2,1.6)*p+3.1;w*=.5;}return s;}`;

export const HAZE = `
uniform vec3 hazeLow,hazeHigh,sunColour,toSun; uniform float hazeFar;
vec3 withHaze(vec3 c,vec3 world,vec3 eye){
  vec3 d=world-eye; float l=length(d); d/=l;
  float f=1.-exp(-pow(l/hazeFar,1.7));
  vec3 haze=mix(hazeLow,hazeHigh,clamp(d.y*2.2+.1,0.,1.))+sunColour*.14*pow(max(dot(d,toSun),0.),6.);
  return mix(c,haze,f);
}`;

export const GROUND_VERTEX = `attribute vec2 light; varying vec3 vW,vN; varying vec2 vL;
void main(){vW=position;vN=normal;vL=light;gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);}`;

export const GROUND_FRAGMENT = `varying vec3 vW,vN; varying vec2 vL;
uniform vec3 meadow,meadowDry,rock,rockDark,snow,skyLight,nik; uniform float snowLine; uniform sampler3D grain;
${NOISE}${HAZE}
void main(){
  float far=length(vW-cameraPosition);
  float big=fbm(vW.xz*.16), fine=.7*texture(grain,vW*.16).r+.3*texture(grain,vW.zxy*.061+.3).r;
  float detail=smoothstep(70.,10.,far);
  vec4 turf=texture(grain,vW*.26), tuft=texture(grain,vW.yzx*1.13);
  vec3 grad=(turf.gba-.5)*4.+(tuft.agb-.5)*2.;
  vec3 N0=normalize(vN);
  float steep=1.-N0.y;
  // Snow lies high up and where the ground is flat enough to hold it.
  float cover=(vW.y-snowLine)*.16+(big-.5)*1.7+(fine-.5)*.7-max(0.,steep-.22)*2.7;
  float white=smoothstep(-.10,.16,cover);
  float dust=smoothstep(.50,.62,fine+N0.y*.22-.13)*smoothstep(-1.4,.0,cover)*.75;
  white=max(white,dust);
  vec3 N=normalize(N0-grad*mix(.34,.07,white)*detail);
  // Layers in the rock, slightly tilted.
  float band=vnoise(vec2(vW.y*1.7+big*3.+vW.x*.05,big*2.));
  vec3 stone=mix(rockDark,rock,clamp(.25+.6*band+.5*(fine-.4),0.,1.));
  vec3 grass=mix(meadow,meadowDry,smoothstep(.3,.7,big+.35*(fine-.5)));
  float bare=smoothstep(.13,.30,steep+(fine-.45)*.22+max(0.,vW.y-snowLine*.7)*.025);
  vec3 c=mix(mix(grass,stone,bare),snow,white);
  // Tufts and grit, only close by, where the larger patches look smeared.
  c*=1.+smoothstep(30.,7.,far)*(1.-.8*white)*(.9*(tuft.r-.47)+.5*(turf.r-.47));
  float sun=max(dot(N,toSun),0.)*vL.x;
  float sky=vL.y*(.62+.38*N.y);
  vec3 l=sunColour*sun*1.12+skyLight*sky*.80;
  l+=sunColour*.10*max(dot(N,normalize(vec3(-toSun.x,.2,-toSun.z))),0.)*vL.y;
  vec3 col=c*l;
  // The soft shadow under Nik: smaller and fainter the higher he is.
  float gap=max(0.,nik.y-vW.y), d=length(vW.xz-nik.xz);
  col*=1.-.55*smoothstep(1.15,.15,d/(1.+gap*.12))/(1.+gap*.35);
  float sparkle=step(.9965,hash(floor(vW.xz*26.)))*white*vL.x*smoothstep(26.,5.,far);
  col+=sunColour*sparkle*.4;
  gl_FragColor=vec4(withHaze(col,vW,cameraPosition),1.);
  #include <colorspace_fragment>
}`;

export const SKY_VERTEX = `varying vec3 vD; void main(){vD=position;vec4 p=projectionMatrix*vec4(mat3(viewMatrix)*position,1.);gl_Position=p.xyww;}`;
export const SKY_FRAGMENT = `varying vec3 vD; uniform vec3 zenith,cloud; uniform float stars;
${NOISE}${HAZE}
void main(){
  vec3 d=normalize(vD); float up=max(d.y,0.);
  vec3 c=mix(mix(hazeLow,hazeHigh,clamp(d.y*2.2+.1,0.,1.)),zenith,smoothstep(.12,.75,up));
  c+=sunColour*.14*pow(max(dot(d,toSun),0.),6.);
  vec2 q=d.xz/(up+.16)*1.3;
  float puff=smoothstep(.46,.78,fbm(q+fbm(q*1.7)*.8))*smoothstep(.03,.25,up);
  c=mix(c,cloud,puff*.55);
  float disc=dot(d,toSun);
  c=mix(c,sunColour*1.15,smoothstep(.9988,.9993,disc)*stars*.9);
  vec2 s=vec2(atan(d.z,d.x)*60.,asin(d.y)*60.);
  float h=hash(floor(s)); vec2 o=fract(s)-.5;
  c+=stars*step(.975,h)*smoothstep(.16,.0,length(o))*(.3+.7*fract(h*71.))*smoothstep(.05,.3,up)*(1.-puff);
  gl_FragColor=vec4(c,1.);
  #include <colorspace_fragment>
}`;
