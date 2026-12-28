// The whole program in one picture. Every file is a mountain, and a railway
// climbs it from the foot to the top in the order of the file: the longer the
// file, the longer the way and the higher the mountain. Every function stands
// beside the rails as a tower, as wide as it is long, one storey for each level
// its expressions are nested. The colour of a storey says what most of them do.
const TAU = Math.PI * 2, SHELF = 2, RISE = 2.3, TOP = 1.3, FOOT = 1.35, STOREY = .3;
export const GROUPS = {
  a: ["calculations", 0xc9a565], b: ["choices", 0x7f9a66], c: ["calls", 0x6b8ba6], d: ["parts taken out", 0x76a39c],
  e: ["values put together", 0x957a9c], f: ["loops", 0xb07450], g: ["ways out", 0xa8564a], h: ["the rest", 0xbcb39d],
};
const many = (letter) => 2 ** ((letter.charCodeAt(0) - 97) / 2);
const rough = (x, y) => { const s = Math.sin(x * 127.1 + y * 311.7) * 43758.5453; return s - Math.floor(s); };
const soft = (x, y) => { const i = Math.floor(x), j = Math.floor(y), a = x - i, b = y - j, u = a * a * (3 - 2 * a), v = b * b * (3 - 2 * b); return (rough(i, j) * (1 - u) + rough(i + 1, j) * u) * (1 - v) + (rough(i, j + 1) * (1 - u) + rough(i + 1, j + 1) * u) * v; };

// A box of size one that stands on the ground.
function cube(THREE) {
  const pos = [], nor = [], index = [];
  for (const [n, u, v] of [[[1, 0, 0], [0, 0, -1], [0, 1, 0]], [[-1, 0, 0], [0, 0, 1], [0, 1, 0]], [[0, 0, 1], [1, 0, 0], [0, 1, 0]], [[0, 0, -1], [-1, 0, 0], [0, 1, 0]], [[0, 1, 0], [1, 0, 0], [0, 0, -1]]]) {
    const b = pos.length / 3; for (const [s, t] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) { pos.push(...[0, 1, 2].map((k) => (n[k] + u[k] * s + v[k] * t) / 2 + (k === 1 ? .5 : 0))); nor.push(...n); } index.push(b, b + 1, b + 2, b, b + 2, b + 3);
  }
  const g = new THREE.BufferGeometry(); g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(pos), 3)); g.setAttribute("normal", new THREE.BufferAttribute(new Float32Array(nor), 3)); g.setIndex(index); return g;
}

/** The mountains: how high, how wide, and where. Those of one part of the
    compiler, by the first word of the file's name, stand together, and each
    stands so that its foot touches that of others: there the railways meet. */
export function survey(files) {
  const hills = files.map((f, index) => {
    const name = f.file.split("/").pop().replace(".nika", ""), towers = []; let s = 1.6;
    for (const [fn, line, lines, storeys, calls] of f.functions) { const wide = .42 + lines / 28; towers.push({ fn, line, lines, storeys, calls, s: s + wide / 2, wide }); s += wide + .16; }
    const long = s + 1.2, R = Math.sqrt((long * SHELF) / Math.PI + TOP * TOP), turns = (R - TOP) / SHELF;
    return { index, file: f.file, name, part: name.split("_")[0], lines: f.lines, towers, R, turns, r: R + FOOT, high: turns * RISE + 1.2 };
  });
  const parts = new Map(); for (const h of hills) parts.set(h.part, [...(parts.get(h.part) ?? []), h]);
  const alone = []; for (const [k, list] of parts) if (list.length < 3) { alone.push(...list); parts.delete(k); }
  const rows = [...parts.values()].sort((a, b) => b.length - a.length); rows.push(alone);
  const put = []; let spots = [];
  const near = (x, z, r) => put.some((p) => Math.hypot(p.x - x, p.z - z) < p.r + r - .01);
  for (const list of rows) {
    list.sort((a, b) => b.r - a.r); let cx = 0, cz = 0, mass = 0;
    for (const h of list) {
      let best = null, least = Infinity;
      if (!put.length) best = [0, 0]; else if (put.length === 1) best = [put[0].r + h.r, 0];
      else for (let i = 0; i < put.length; i++) for (const j of put[i].by) {
        if (j <= i) continue; const p = put[i], q = put[j], a = p.r + h.r, b = q.r + h.r, d = Math.hypot(q.x - p.x, q.z - p.z); if (a + b < d) continue;
        const k = (a * a - b * b + d * d) / (2 * d), up = Math.sqrt(Math.max(0, a * a - k * k)), ux = (q.x - p.x) / d, uz = (q.z - p.z) / d;
        for (const side of [1, -1]) {
          const x = p.x + ux * k - uz * up * side, z = p.z + uz * k + ux * up * side;
          const cost = Math.hypot(x, z * 1.25) + (mass ? 1.0 * Math.hypot(x - cx, z - cz) : 0); if (cost < least && !near(x, z, h.r)) { least = cost; best = [x, z]; }
        }
      }
      [h.x, h.z] = best; h.by = [];
      put.forEach((p, i) => { if (Math.hypot(p.x - h.x, p.z - h.z) < p.r + h.r + 9) { h.by.push(i); p.by.push(put.length); } });
      put.push(h); cx = (cx * mass + h.x) / (mass + 1); cz = (cz * mass + h.z) / (mass + 1); mass++;
    }
  }
  const x0 = Math.min(...put.map((p) => p.x - p.r)), x1 = Math.max(...put.map((p) => p.x + p.r)), z0 = Math.min(...put.map((p) => p.z - p.r)), z1 = Math.max(...put.map((p) => p.z + p.r));
  for (const h of put) { h.x -= (x0 + x1) / 2; h.z -= (z0 + z1) / 2; h.from = rough(h.index, 3) * TAU; }
  return { hills, wide: x1 - x0, deep: z1 - z0 };
}

/** No mountain is round: how far out it reaches in one direction. */
export const bulge = (h, a) => 1 + .085 * Math.sin(a * 2 + h.index * 1.7) + .055 * Math.sin(a * 3 + h.index * 2.9) - .06;

/** Where the way of a hill is after so many units: the angle, the outer edge
    of the shelf there, and the height. A spiral of even steps. */
export function wayOf(hill, s) {
  const r = Math.sqrt(Math.max(TOP * TOP, hill.R * hill.R - (s * SHELF) / Math.PI)), t = (hill.R - r) / SHELF;
  const a = hill.from + t * TAU; return { t, r: r * bulge(hill, a), a, y: .12 + t * RISE };
}

export function range(THREE, { shared, sheets, data, small, inside, wood }) {
  const { hills, wide, deep } = survey(data.files), scene = new THREE.Scene();
  const pos = [], cover = [], way = [], index = [];
  const corner = (x, y, z, c, u = 0, v = 9) => { pos.push(x, y, z); cover.push(...c); way.push(u, v); return pos.length / 3 - 1; };
  const GRASS = [1, 0, 0], BED = [0, 1, 0], ROCK = [0, 0, 0], CENTRE = .62;
  const quad = (a, b, c, d) => index.push(a, c, b, b, c, d);
  // Across the shelf, from its edge to the foot of the rock and up to the next.
  const cut = [[0, -.16, GRASS, 1], [.10, 0, GRASS], [.24, .02, BED], [1.0, .02, BED], [1.12, 0, GRASS], [1.62, .04, GRASS], [1.70, .85, ROCK, .6], [1.86, 1.65, ROCK, .7]];
  const step = small ? 1.3 : .75;
  for (const h of hills) {
    const ring = (a, r, y, c, u, v) => corner(h.x + Math.cos(a) * r, y, h.z + Math.sin(a) * r, c, u, v), at = (a, r, y, c, u, v) => ring(a, r * bulge(h, a), y, c, u, v);
    const jag = (t) => (soft(Math.cos(h.from + t * TAU) * 3 + h.index, Math.sin(h.from + t * TAU) * 3 + t * 5) - .5) * .28;
    const ts = [0]; while (ts.at(-1) < h.turns) { const r = h.R - ts.at(-1) * SHELF; ts.push(Math.min(h.turns, ts.at(-1) + 1 / Math.max(18, Math.round((TAU * r) / step)))); }
    let last = null; const run = (t) => (Math.PI * (h.R * h.R - (h.R - t * SHELF) ** 2)) / SHELF;
    const rows = ts.map((t) => {
      const a = h.from + t * TAU, r = h.R - t * SHELF, y = .12 + t * RISE, high = Math.min(1, y / 14), green = [Math.max(.25, 1 - high), 0, y > 15 ? 1 : 0];
      const last_ = Math.max(0, Math.min(1, t - h.turns + 1)), in_ = (v) => (v > .5 ? v : .5 * Math.exp((v - .5) * .9)), low = 1 - .5 * last_;
      const row = cut.map(([d, up, c, j = 0]) => at(a, in_(r - d + j * (d ? jag(t + 1) : jag(t)) + (j && d ? (soft(a * 9 + d * 7, t * 9) - .5) * .3 : 0)), y + (up > .5 ? up * low : up), c === GRASS ? green : c, run(t), c === BED || d === .1 || d === 1.12 ? (d - CENTRE) : 9));
      row.push(at(a, in_(r - SHELF + jag(t + 1)), y + (RISE - .16) * low, [.7, 0, y > 14 ? 1 : 0]));
      if (last) for (let i = 1; i < row.length; i++) quad(last[i - 1], last[i], row[i - 1], row[i]);
      last = row; return row;
    });
    // The slope under the first turn, and the top the last turn goes round.
    let foot = null; const under = [];
    for (let k = 0; k < ts.length && ts[k] <= 1.0001 || k < 2; k++) {
      const t = Math.min(ts[k] ?? 1, 1), a = h.from + t * TAU, r = h.R - t * SHELF, y = .12 + t * RISE - .16, out = h.R + .62, m = (soft(a * 7, h.index) - .5) * .5;
      const row = [at(a, r + jag(t), y, [.8, 0, 0]), at(a, r + (out - r) * .32 + m * .4 * t, Math.max(.06, y * .5), [.15, 0, 0]), ring(a, out, -.05, GRASS)];
      if (foot) for (let i = 1; i < 3; i++) quad(row[i - 1], row[i], foot[i - 1], foot[i]);
      foot = row; under.push(row);
    }
    // Where the first turn has come round, the slope ends in a wall over the start of the way.
    { const a = foot, b = rows[0]; index.push(a[0], b.at(-1), b[5], a[0], b[5], a[1], a[1], b[5], b[1], a[1], b[1], a[2]); }
    // The last turn goes round a summit that rounds off in two rings.
    { const end = ts.at(-1), y = .12 + end * RISE, c = [Math.max(.3, 1 - end * RISE / 14), 0, end * RISE > 14 ? 1 : 0], peak = corner(h.x, y + 1.62, h.z, c), from = Math.max(0, ts.findIndex((t) => t >= end - 1.0001));
      let was = null; const cap = [];
      for (let k = from; k < ts.length; k++) {
        const a = h.from + ts[k] * TAU, low = rows[k].at(-1), r = Math.hypot(pos[low * 3] - h.x, pos[low * 3 + 2] - h.z), yy = pos[low * 3 + 1];
        const mid = [low, ...[[.72, .5], [.38, .86]].map(([out, up]) => ring(a, r * out, yy + (y + 1.62 - yy) * up, c)), peak]; cap.push(mid);
        if (was) for (let i = 1; i < 4; i++) quad(was[i - 1], was[i], mid[i - 1], mid[i]); was = mid;
      }
      const e = rows.at(-1), a = cap.at(-1), b = cap[0]; for (let i = 1; i < 4; i++) quad(a[i - 1], a[i], b[i - 1], b[i]);
      for (let i = 1; i < e.length; i++) index.push(e[i], b[0], e[i - 1]); }
    // The railway round the foot: it touches that of the next hills.
    { const n = Math.max(24, Math.round((TAU * h.r) / step)); let was = null;
      for (let i = 0; i <= n; i++) { const a = (i / n) * TAU, u = a * h.r, row = [[-.46, -.03, GRASS], [-.36, .05, BED], [.36, .05, BED], [.46, -.03, GRASS]].map(([d, y, c]) => ring(a, h.r - d, y, c, u, d)); if (was) for (let k = 1; k < 4; k++) quad(was[k - 1], was[k], row[k - 1], row[k]); was = row; } }
  }
  // Round the mountains the land goes on in soft hills.
  const land_ = (x, z) => { const d = Math.max(0, Math.hypot(x / wide, z / deep) - .56); return -.04 + Math.min(1, d * 5) * Math.min(1, d * 1.6) * (soft(x * .021 + 9, z * .021) - .3) * 14 + d * d * 26 * soft(x * .006, z * .006 + 4); };
  const far = Math.max(wide, deep) * 3.2, cells = small ? 120 : 220, base = pos.length / 3;
  for (let j = 0; j <= cells; j++) for (let i = 0; i <= cells; i++) {
    const s = (k) => { const q = (k / cells) * 2 - 1; return Math.sign(q) * (Math.abs(q) * .55 + Math.abs(q) ** 3 * .45) * far; }, x = s(i), z = s(j), d = Math.max(0, Math.hypot(x / wide, z / deep) - .56);
    corner(x, land_(x, z), z, GRASS);
    if (i && j) { const a = base + j * (cells + 1) + i; quad(a - cells - 2, a - 1, a - cells - 1, a); }
  }
  const land = new THREE.BufferGeometry();
  land.setAttribute("position", new THREE.BufferAttribute(new Float32Array(pos), 3)); land.setAttribute("cover", new THREE.BufferAttribute(new Float32Array(cover), 3)); land.setAttribute("way", new THREE.BufferAttribute(new Float32Array(way), 2)); land.setIndex(index); land.computeVertexNormals();
  const earth = new THREE.MeshStandardMaterial({ flatShading: true, roughness: .95, side: THREE.DoubleSide });
  earth.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { rockMap: sheets.rock, turfMap: sheets.turf, stoneMap: sheets.gravel });
    s.vertexShader = s.vertexShader.replace("void main() {", "attribute vec3 cover; attribute vec2 way; varying vec3 vCover,vPlace; varying vec2 vWay;\nvoid main() { vCover=cover; vWay=way; vPlace=position;");
    s.fragmentShader = s.fragmentShader.replace("void main() {", `varying vec3 vCover,vPlace; varying vec2 vWay; uniform sampler2D rockMap,turfMap,stoneMap; vec4 skin; float steel;
      void main() {`).replace("#include <color_fragment>", `
      vec3 face=normalize(cross(dFdx(vPlace),dFdy(vPlace))); vec3 b=pow(abs(face),vec3(4.)); b/=b.x+b.y+b.z;
      #define TRI(m,k) (texture2D(m,vPlace.zy*k)*b.x+texture2D(m,vPlace.xz*k)*b.y+texture2D(m,vPlace.xy*k)*b.z)
      vec4 rock=TRI(rockMap,.21),wall=TRI(rockMap,.05),turf=TRI(turfMap,.33),lea=texture2D(turfMap,vPlace.xz*.021),stone=TRI(stoneMap,.55); steel=0.;
      float bed=smoothstep(.35,.65,vCover.g+(stone.b-.5)*.5), green=smoothstep(.36,.62,vCover.r+(rock.b-.5)*.6)*(1.-bed), snow=smoothstep(.4,.6,vCover.b+(rock.b-.5)*.5)*smoothstep(.45,.75,abs(face.y))*(1.-bed);
      float layers=.86+.22*sin(vPlace.y*5.+wall.b*7.);
      vec3 c=mix(vec3(.19,.165,.135),vec3(.44,.40,.335),rock.a*.55+wall.a*.45)*layers;
      c=mix(c,mix(vec3(.055,.095,.022),vec3(.20,.27,.065),turf.a*.6+lea.a*.55-.1),green);
      c=mix(c,mix(vec3(.17,.16,.145),vec3(.50,.47,.43),stone.a),bed);
      c=mix(c,vec3(.86,.90,.95),snow);
      if(abs(vWay.y)<.5){ float w=fwidth(vWay.y),l=fwidth(vWay.x)/.3,x=abs(fract(vWay.x/.3)-.5);
        float tie=mix(smoothstep(.27+l,.27-l,x),.5,smoothstep(.3,1.,l))*smoothstep(.30+w,.30-w,abs(vWay.y));
        c=mix(c,mix(vec3(.10,.06,.035),vec3(.19,.12,.07),rock.a),tie*.9);
        float half_=max(.026,w*.55); steel=smoothstep(half_+w,half_,abs(abs(vWay.y)-.17)); c=mix(c,vec3(.52,.54,.57),steel); }
      skin=mix(mix(rock,turf,green),stone,bed); diffuseColor.rgb=c;`)
      .replace("#include <roughnessmap_fragment>", "float roughnessFactor=mix(roughness,.35,steel);")
      .replace("#include <metalnessmap_fragment>", "float metalnessFactor=steel*.6;")
      .replace("#include <normal_fragment_maps>", `{ vec2 g=(skin.rg-.5)*1.5*(1.-steel); vec3 n=face*sign(dot(face,cameraPosition-vPlace)); vec3 u=normalize(abs(n.y)>.9?cross(n,vec3(1.,0.,0.)):cross(n,vec3(0.,1.,0.))),v=cross(n,u); normal=normalize((viewMatrix*vec4(normalize(n+u*g.x+v*g.y),0.)).xyz); }`);
  };
  const ground = new THREE.Mesh(land, earth); ground.receiveShadow = ground.castShadow = true; scene.add(ground);

  // ---- the towers
  // A long one is built in lengths, so that it follows the bend of the rails.
  const lengths = (h, t) => Math.max(1, Math.ceil(t.wide / Math.max(.7, wayOf(h, t.s).r * .16)));
  const storeys = hills.reduce((n, h) => n + h.towers.reduce((m, t) => m + (t.storeys.length / 2 + 1) * lengths(h, t), 0), 0);
  const box = cube(THREE);
  const brick = new THREE.MeshStandardMaterial({ roughness: .62 }), towers = new THREE.InstancedMesh(box, brick, storeys * 1.4 | 0), what = new Float32Array((storeys * 1.4 | 0) * 2), M = new THREE.Matrix4(), Q = new THREE.Quaternion(), Y = new THREE.Vector3(0, 1, 0), P = new THREE.Vector3(), Z = new THREE.Vector3(), C = new THREE.Color(); let n = 0;
  for (const h of hills) for (const t of h.towers) {
    const w = wayOf(h, t.s), r = w.r - 1.4, list = t.storeys.match(/../g) ?? [], most = Math.max(1, ...list.map((s) => many(s[1]))), cuts = lengths(h, t); t.x = h.x + Math.cos(w.a) * r; t.z = h.z + Math.sin(w.a) * r; t.y = w.y;
    // Every storey keeps to the middle, so one sees which are the wide ones.
    const lay = (part, y, high, deep, tone, kind) => { const W = t.wide * part, n_ = Math.max(1, Math.round(cuts * part)); for (let i = 0; i < n_; i++) {
      const s = t.s + ((i + .5) / n_ - .5) * W, o = wayOf(h, s), q = wayOf(h, s + .02), e = wayOf(h, s - .02), R = -1.4, x = (o.r + R) * Math.cos(o.a), z = (o.r + R) * Math.sin(o.a), dx = q.r * Math.cos(q.a) - e.r * Math.cos(e.a), dz = q.r * Math.sin(q.a) - e.r * Math.sin(e.a);
      Q.setFromAxisAngle(Y, Math.atan2(-dz, dx)); C.setHex(tone).multiplyScalar(kind > 8 ? 1 : .86 + .22 * rough(t.from, 1));
      towers.setMatrixAt(n, M.compose(P.set(h.x + x, y + (o.y - w.y) - .02, h.z + z), Q, Z.set((W / n_) * (o.r + R + deep / 2) / o.r * (n_ > 1 ? 1.03 : 1), high, deep))); towers.setColorAt(n, C); what[n * 2] = kind; what[n * 2 + 1] = rough(t.from, 7); n++; } };
    t.from = n; let y = w.y, k = .5;
    for (const s of list) { k = (many(s[1]) / most) ** .5; lay((.3 + .7 * k) * .96, y, STOREY, .5 * (.55 + .45 * k), GROUPS[s[0]][1], "abcdefgh".indexOf(s[0])); y += STOREY; }
    lay((.3 + .7 * k) * 1.0, y, .06, .5 * (.55 + .45 * k) * 1.12, 0x57504a, 9); t.top = y;
  }
  box.setAttribute("what", new THREE.InstancedBufferAttribute(what, 2)); towers.count = n;
  brick.onBeforeCompile = (s) => {
    s.uniforms.night = shared.stars;
    s.vertexShader = s.vertexShader.replace("void main() {", "attribute vec2 what; varying vec2 vWhat; varying vec3 vOn,vSide,vBig;\nvoid main() { vWhat=what; vBig=vec3(length(instanceMatrix[0].xyz),length(instanceMatrix[1].xyz),length(instanceMatrix[2].xyz)); vOn=position*vBig; vSide=normal;");
    s.fragmentShader = s.fragmentShader.replace("void main() {", "varying vec2 vWhat; varying vec3 vOn,vSide,vBig; uniform float night; float pane;\nvoid main() {").replace("#include <color_fragment>", `#include <color_fragment>
      pane=0.; if(vWhat.x<8.5&&abs(vSide.y)<.5){ float x=abs(vSide.z)>.5?vOn.x+vBig.x*.5:vOn.z+vBig.z*.5,W=abs(vSide.z)>.5?vBig.x:vBig.z,y=vOn.y/vBig.y,w=max(fwidth(x),.002),h=fwidth(y);
        float n=max(1.,floor(W/.17)),q=x/W*n,f=fract(q)-.5,e=w/W*n,see=smoothstep(.9,.25,e); int k=int(vWhat.x+.5); float in_=0.;
        #define BOX(a,lo,hi) (smoothstep(a+e,a-e,abs(f))*smoothstep(lo-h,lo+h,y)*smoothstep(hi+h,hi-h,y))
        if(k==0) in_=BOX(.13,.24,.80); else if(k==1) in_=smoothstep(e,-e,abs(f)-(.82-y)*.5)*smoothstep(.2-h,.2+h,y);
        else if(k==2) in_=max(BOX(.30,.18,.55),smoothstep(.30+e,.30-e,length(vec2(f,(y-.55)*1.76)))*step(.55,y)); else if(k==3) in_=max(BOX(.38,.22,.46),BOX(.38,.56,.80));
        else if(k==5) in_=smoothstep(.34+e,.34-e,length(vec2(f,(y-.5)*1.5))); else if(k==6) in_=BOX(.34,.14,.74); else in_=BOX(.24,.3,.74);
        pane=in_*see; float edge=max(smoothstep(.10+h,.10-h,y),smoothstep(.93-h,.93+h,y)); diffuseColor.rgb=mix(diffuseColor.rgb,diffuseColor.rgb*.45+.02,edge*.8);
        diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.045,.055,.07),pane*.85); diffuseColor.rgb*=1.-.18*(1.-see); }`)
      .replace("#include <roughnessmap_fragment>", "float roughnessFactor=mix(roughness,.12,pane);").replace("#include <emissivemap_fragment>", "totalEmissiveRadiance+=vec3(1.,.62,.24)*pane*(night*1.6)*step(.35,fract(vWhat.y*7.+floor(vOn.x*5.8)*.37));");
  };
  towers.castShadow = towers.receiveShadow = true; towers.frustumCulled = false; scene.add(towers);

  // ---- woods between the mountains and round them
  const spots = [];
  for (let k = 0, most = small ? 1400 : 4200; k < 60000 && spots.length < most; k++) {
    const x = (rough(k, 11) * 2 - 1) * wide * 1.1, z = (rough(k, 13) * 2 - 1) * deep * 1.25; if (soft(x * .06, z * .06 + 3) < .42 + .25 * rough(k, 5)) continue;
    if (hills.some((h) => Math.abs(h.x - x) < h.r + .6 && Math.hypot(h.x - x, h.z - z) < h.r + .6)) continue;
    const s = .75 + rough(k, 17) * .9; spots.push([x, land_(x, z) - .05, z, s, s * (1.05 + rough(k, 19) * .4), rough(k, 23) * TAU]);
  }
  const woods = wood(spots); scene.add(woods.group);

  // ---- the file whose inside the page shows carries a flag
  const home = hills.find((h) => h.file.endsWith(inside)), flag = new THREE.Group(), waves = { value: 0 };
  { const pole = new THREE.Mesh(new THREE.ConeGeometry(.1, 5.2, 12), new THREE.MeshStandardMaterial({ color: 0xd8d2c4, roughness: .4 })); pole.position.y = 2.5;
    const knob = new THREE.Mesh(new THREE.SphereGeometry(.13, 14, 10), new THREE.MeshStandardMaterial({ color: 0xd9a531, roughness: .3, metalness: .4 })); knob.position.y = 5.05;
    const cloth = new THREE.Mesh(new THREE.PlaneGeometry(3, 1.7, 24, 6), new THREE.MeshStandardMaterial({ color: 0xc8322b, roughness: .8, side: THREE.DoubleSide })); cloth.geometry.translate(1.55, 4.1, 0);
    cloth.material.onBeforeCompile = (s) => { s.uniforms.time = shared.time; s.vertexShader = s.vertexShader.replace("void main() {", "uniform float time;\nvoid main() {").replace("#include <begin_vertex>", "vec3 transformed=position; transformed.z+=sin(position.x*2.6-time*4.)*.16*position.x*.6; transformed.y-=position.x*position.x*.03;"); };
    flag.add(pole, knob, cloth); flag.position.set(home.x, .12 + home.turns * RISE + 1.2, home.z); for (const one of flag.children) one.castShadow = true; scene.add(flag); }

  // ---- the calls of one mountain into others: a rainbow each
  const bows = new THREE.Mesh(new THREE.BufferGeometry(), new THREE.MeshBasicMaterial({ vertexColors: true, side: THREE.DoubleSide, transparent: true, opacity: .85, depthWrite: false })); bows.frustumCulled = false; scene.add(bows);
  const BANDS = [0xd23c32, 0xe88b2d, 0xf0cf3c, 0x4fae52, 0x3b82c8, 0x7a4fa8].map((c) => new THREE.Color(c));
  function mark(hill) {
    const pos = [], col = [], index = [], to = new Map(), by = new Map(), byFile = data.files.map((_, i) => hills.find((h) => h.index === i));
    if (hill) for (const t of hill.towers) for (let k = 0; k < t.calls.length; k += 2) {
      const h = byFile[t.calls[k]], q = h?.towers[t.calls[k + 1]]; if (!q || h === hill) continue; to.set(h, [...(to.get(h) ?? []), [t, q]]);
    }
    // And who calls it, paler.
    if (hill) for (const h of hills) if (h !== hill) for (const t of h.towers) for (let k = 0; k < t.calls.length; k += 2) if (t.calls[k] === hill.index) { const q = hill.towers[t.calls[k + 1]]; if (q) by.set(h, [...(by.get(h) ?? []), [t, q]]); }
    // One rainbow to each mountain, the wider the more calls go there, and all
    // the slimmer the more there are.
    const slim = Math.min(1, (16 / (to.size + by.size)) ** .6);
    for (const [calls, pale] of [...[...by.values()].map((c) => [c, .45]), ...[...to.values()].map((c) => [c, 0])]) {
      const [t, q] = calls[calls.length >> 1];
      const dx = q.x - t.x, dz = q.z - t.z, d = Math.hypot(dx, dz), ux = -dz / d, uz = dx / d, up = 3 + d * .2, w = .05 * Math.min(6, calls.length ** .5) * slim, base = pos.length / 3, N = 36;
      for (let i = 0; i <= N; i++) { const s = i / N, y = t.top + (q.top - t.top) * s + up * 4 * s * (1 - s); for (let b = 0; b < 6; b++) for (const e of [b, b + 1]) { const o = (e - 3) * w * 2; pos.push(t.x + dx * s + ux * o, y, t.z + dz * s + uz * o); col.push(BANDS[b].r + (1 - BANDS[b].r) * pale, BANDS[b].g + (1 - BANDS[b].g) * pale, BANDS[b].b + (1 - BANDS[b].b) * pale); } }
      for (let i = 0; i < N; i++) for (let b = 0; b < 6; b++) { const p = base + i * 12 + b * 2; index.push(p, p + 1, p + 12, p + 1, p + 13, p + 12); }
    }
    bows.geometry.dispose(); bows.geometry = new THREE.BufferGeometry(); bows.visible = pos.length > 0;
    bows.geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(pos), 3)); bows.geometry.setAttribute("color", new THREE.BufferAttribute(new Float32Array(col), 3)); bows.geometry.setIndex(index);
    return { calls: to.size, by: by.size };
  }
  mark(null);

  const reach = Math.max(wide, deep) * .56, hemi = new THREE.HemisphereLight(0xffffff, 0xffffff, 2), sun = new THREE.DirectionalLight(0xffffff, 2);
  sun.castShadow = true; sun.shadow.mapSize.setScalar(small ? 2048 : 4096); Object.assign(sun.shadow.camera, { left: -reach, right: reach, top: reach, bottom: -reach, near: 1, far: 900 }); sun.shadow.bias = -.0006; sun.shadow.normalBias = .06; sun.shadow.radius = 1.5;
  scene.add(hemi, sun, sun.target);

  /** The height of the ground: on a hill that of its way there. */
  const high = (x, z) => { let y = 0; for (const h of hills) { const d = Math.hypot(x - h.x, z - h.z); if (d < h.R * 1.1) { const q = d / bulge(h, Math.atan2(z - h.z, x - h.x)); if (q < h.R) y = Math.max(y, .12 + ((h.R - q) / SHELF) * RISE); }; } return y; };
  /** What a ray meets first: a hill, and the tower nearest to the place. */
  const a = new THREE.Vector3();
  function find(ray) {
    for (let k = 0, y = 0; k < 900; k += .25) { a.copy(ray.origin).addScaledVector(ray.direction, k); if (a.y > 34) continue; y = high(a.x, a.z); if (a.y < 0) break;
      const h = hills.find((one) => Math.hypot(a.x - one.x, a.z - one.z) < one.R + .6); if (!h || a.y > y + 2.4) continue;
      let best = null, least = .75; for (const t of h.towers) { const d = Math.hypot(a.x - t.x, a.z - t.z) - t.wide * .3; if (d < least && a.y < t.top + .2 && a.y > t.y - .3) { least = d; best = t; } }
      if (best || a.y <= y) return { hill: h, tower: best }; }
    return null;
  }
  return { scene, hills, home, wide, deep, high, find, mark, woods, hemi, sun, ground, towers };
}
