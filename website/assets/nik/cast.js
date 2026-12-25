// The figures of the story around Nik: his tablet, the crab (Rust), her plan,
// the dragon (LLVM), the egg and the young being that hatches: the finished
// program. All of it is drawn here from shapes, no model or picture is loaded.
//
// Units are the landscape's. There Nik sits 1.22 high and about 1.05 wide.
// Beside him: crab .95 high and 1.7 wide, dragon 1.45 high, egg 1.04, what
// hatches .6 (.88 with its ears), tablet .76 x .56, plan 1.3 wide and,
// unrolled, 1.23 high.
//
// Every figure has `.group`, standing on y = 0 and looking to +z, and
// `.pose(name, t, time)`: t is how far the pose has come (0..1), time is in
// seconds. A change of pose is blended over a third of a second. Who walks says
// in `.pace` how many units a second its feet cover: the crab goes sideways to
// +x, the young one ahead to +z; whoever places the group moves it. A figure is
// built when it is first asked for.
let T;
const TAU = Math.PI * 2, { sin, cos, abs, hypot, min, max } = Math;
const clamp = (v, a = 0, b = 1) => min(b, max(a, v)), mix = (a, b, t) => a + (b - a) * t;
const span = (t, a, b) => { t = clamp((t - a) / (b - a)); return t * t * (3 - 2 * t); }, ease = (t) => span(t, 0, 1);
let clock = 0;
const wave = (every, lag = 0) => sin((clock / every + lag) * TAU), part = (x) => x - Math.floor(x);

// ---------------------------------------------------------------- shapes

// A lump of clay. Lumps melt into each other within `k`, and every spot of the
// skin follows the bones of the lumps next to it. A name ending in * stands for
// a left one (l) and its mirror image (r), of a bone as of what hangs on it.
const SIDES = [[1, "l"], [-1, "r"]], twin = (bone, make) => (bone.endsWith("*") ? SIDES.map(([s, side]) => make(s, bone.slice(0, -1) + side)) : [make(1, bone)]);
const ball = (bone, colour, [x, y, z], [a, b, c], k = .08, turn = 0) => ({ bone, colour, x, y, z, a, b, c, k, turn, far: max(a, b, c) });
const rod = (bone, colour, [x, y, z], [u, v, w], a, b = a, k = .05) => ({ bone, colour, x, y, z, u: u - x, v: v - y, w: w - z, a, b, k, long: 1, far: max(a, b) });
function distance(o, x, y, z) {
  x -= o.x; y -= o.y; z -= o.z;
  if (o.long) {
    const t = clamp((x * o.u + y * o.v + z * o.w) / (o.u * o.u + o.v * o.v + o.w * o.w));
    return Math.sqrt((x - o.u * t) ** 2 + (y - o.v * t) ** 2 + (z - o.w * t) ** 2) - mix(o.a, o.b, t);
  }
  if (o.turn) { const c = cos(o.turn), s = sin(o.turn), h = x; x = h * c + y * s; y = y * c - h * s; }
  x /= o.a; y /= o.b; z /= o.c;
  const n = Math.sqrt(x * x + y * y + z * z);
  x /= o.a; y /= o.b; z /= o.c;
  return n < 1e-6 ? -min(o.a, o.b, o.c) : (n * (n - 1)) / Math.sqrt(x * x + y * y + z * z);
}
const field = (lumps) => (x, y, z) => {
  let d = 9;
  for (const o of lumps) { const e = distance(o, x, y, z), h = max(o.k - abs(d - e), 0); d = min(d, e) - (h * h) / o.k / 4; }
  return d;
};
function slope(f, x, y, z, e = .006) {
  const a = f(x + e, y - e, z - e), b = f(x - e, y - e, z + e), c = f(x - e, y + e, z - e), d = f(x + e, y + e, z + e);
  const u = a - b - c + d, v = d + c - a - b, w = d + b - a - c, l = hypot(u, v, w) || 1;
  return [u / l, v / l, w / l];
}
function onto(f, [x, y, z], out = 0, times = 4) {
  while (times--) { const d = f(x, y, z) - out, [a, b, c] = slope(f, x, y, z); x -= a * d; y -= b * d; z -= c * d; }
  return [x, y, z];
}

// Collects the parts of a figure into one geometry.
function sculptor(names) {
  const lists = { position: [], normal: [], color: [], skin: [], ball: [], aux: [] }, index = [], known = {};
  const rgb = (hex) => { if (!known[hex]) { const c = new T.Color(hex); known[hex] = [c.r, c.g, c.b]; } return known[hex]; };
  const put = (p, n, c, bone, other = bone, share = 0, eye = [0, 0, 0], extra = 0) => {
    lists.position.push(...p); lists.normal.push(...n); lists.color.push(...c); lists.skin.push(names.indexOf(bone), names.indexOf(other), share); lists.ball.push(...eye);
    return lists.aux.push(extra) - 1;
  };
  const quad = (a, b, c, d, back) => (back ? index.push(c, b, a, d, c, a) : index.push(a, b, c, a, c, d));
  const self = {
    // Paints are soft spots of colour: [colour, at, radii, strength].
    clay(given, cell, paints = [], extra = () => 0) {
      const lumps = given.flatMap((o) => twin(o.bone, (s, bone) => ({ ...o, bone: names.includes(bone) ? bone : bone.slice(0, -1), x: s * o.x, u: s * o.u, turn: s * o.turn })));
      const f = field(lumps), edge = (sign, a, u) => sign * max(...lumps.map((o) => sign * (o[a] + (o.long ? max(0, sign * o[u]) * sign : 0)) + o.far)) + sign * cell * 2;
      const low = [edge(-1, "x", "u"), edge(-1, "y", "v"), edge(-1, "z", "w")];
      const [nx, ny, nz] = [edge(1, "x", "u"), edge(1, "y", "v"), edge(1, "z", "w")].map((h, i) => Math.ceil((h - low[i]) / cell / 4) * 4 + 1);
      const v = new Float32Array(nx * ny * nz).fill(9), id = new Int32Array(v.length), step = [1, nx, nx * ny], corner = [0, 1, 2, 3, 4, 5, 6, 7].map((c) => (c & 1) + ((c >> 1) & 1) * nx + (c >> 2) * nx * ny);
      const X = (i) => low[0] + i * cell, Y = (j) => low[1] + j * cell, Z = (k) => low[2] + k * cell;
      const spot = (i, j, k, g) => {
        const q = i + nx * j + nx * ny * k, o = [0, 0, 0];
        let inside = 0, count = 0;
        for (const c of corner) inside += v[q + c] < 0;
        if (!inside || inside === 8) return;
        for (let c = 0; c < 8; c++) for (let w = 0; w < 3; w++) {
          const a = v[q + corner[c]], b = v[q + corner[c] + step[w]];
          if ((c >> w) & 1 || a < 0 === b < 0) continue;
          for (let e = 0; e < 3; e++) o[e] += ((c >> e) & 1) + (e === w ? a / (a - b) : 0);
          count++;
        }
        const p = onto(g.f, [X(i + o[0] / count), Y(j + o[1] / count), Z(k + o[2] / count)], 0, 2), n = slope(g.f, ...p, cell * .4), c = [0, 0, 0], share = {};
        const each = g.lumps.map((one) => distance(one, ...p)), near = min(...each);
        let sum = 0;
        g.lumps.forEach((one, l) => {
          const s = Math.exp((near - each[l]) / .022);
          sum += s;
          rgb(one.colour).forEach((h, w) => { c[w] += h * s; });
          share[one.bone] = (share[one.bone] ?? 0) + s;
        });
        // Folds are darker: there is less room around the spot.
        const room = [.05, .13].reduce((r, d) => r + clamp(f(p[0] + n[0] * d, p[1] + n[1] * d, p[2] + n[2] * d) / d) / 2, 0);
        for (let w = 0; w < 3; w++) c[w] /= sum;
        for (const [hex, to, r, force] of paints) {
          const s = force * ease(1.5 * (1 - hypot(...p.map((e, w) => ((w ? e : abs(e)) - to[w]) / r[w]))));
          rgb(hex).forEach((h, w) => { c[w] = mix(c[w], h, s); });
        }
        const [a, b = [a[0], 0]] = Object.entries(share).sort((l, r) => r[1] - l[1]);
        id[q] = put(p, n, c.map((h) => h * mix(.55, 1, room)), a[0], b[0], b[1] / (a[1] + b[1]), undefined, extra(p));
      };
      // Block by block, each with the lumps near it; far from the skin nothing is worked out.
      for (let k = 0; k < nz - 1; k += 4) for (let j = 0; j < ny - 1; j += 4) for (let i = 0; i < nx - 1; i += 4) {
        const at = [X(i + 2), Y(j + 2), Z(k + 2)], d = f(...at), far = abs(d) > cell * 7, some = far ? [] : lumps.filter((o) => distance(o, ...at) < d + o.k + cell * 9), g = { f: field(some), lumps: some };
        for (let c = k; c < k + 5; c++) for (let b = j; b < j + 5; b++) for (let a = i; a < i + 5; a++) { const q = a + nx * b + nx * ny * c; if (v[q] === 9) v[q] = far ? Math.sign(d) * 8 : g.f(X(a), Y(b), Z(c)); }
        if (!far) for (let c = k; c < k + 4; c++) for (let b = j; b < j + 4; b++) for (let a = i; a < i + 4; a++) spot(a, b, c, g);
      }
      for (let q = nx * ny; q < v.length - nx * ny; q++) for (let w = 0; w < 3; w++) {
        const a = step[(w + 1) % 3], b = step[(w + 2) % 3];
        if (v[q] < 0 !== v[q + step[w]] < 0) quad(id[q - a - b], id[q - b], id[q], id[q - a], v[q] >= 0);
      }
      return f;
    },
    // A sheet of points: at(u, v) gives the spot.
    sheet(name, hex, nu, nv, place, extra = () => 0, flip = false, eye) {
      const e = 1e-3, less = (a, b) => a.map((x, i) => x - b[i]);
      twin(name, (s, bone) => {
        const at = (u, v) => { const o = place(u, v); o[0] *= s; return o; }, back = flip !== s < 0;
        if (!names.includes(bone)) bone = bone.slice(0, -1);
        for (let j = 0; j <= nv; j++) for (let i = 0; i <= nu; i++) {
          const u = i / nu, v = j / nv, h = clamp(v, .02, .98), [a, b, c] = less(at(u + e, h), at(u - e, h)), [x, y, z] = less(at(u, h + e), at(u, h - e));
          const n = [b * z - c * y, c * x - a * z, a * y - b * x], l = hypot(...n) * (back ? -1 : 1);
          const q = put(at(u, v), eye ? eye(s * u, v) : n.map((m) => m / l), rgb(hex), bone, bone, 0, eye?.(s * u, v), extra(u, v));
          if (i && j) quad(q - nu - 2, q - nu - 1, q, q - 1, back);
        }
      });
    },
    // A cord through the points, thinner to both ends.
    cord(bone, hex, points, r, blunt = .35) {
      const n = points.length - 1, on = (t) => {
        const x = clamp(t) * n, i = min(n - 1, Math.floor(x)), f = x - i, [a, b, c, d] = [points[max(0, i - 1)], points[i], points[i + 1], points[min(n, i + 2)]];
        return b.map((q, w) => q + .5 * f * (c[w] - a[w] + f * (2 * a[w] - 5 * q + 4 * c[w] - d[w] + f * (3 * (q - c[w]) + d[w] - a[w]))));
      };
      self.sheet(bone, hex, 10, n * 6, (u, v) => {
        const o = on(v - .01), d = on(v + .01).map((x, w) => x - o[w]), l = hypot(...d), [x, y] = [d[0] / l, d[1] / l], a = -u * TAU;
        const thick = r * mix(blunt, 1, Math.sqrt(sin(Math.PI * clamp(v)))) * (v <= 0 || v >= 1 ? .02 : 1), p = on(v);
        return [p[0] - thick * cos(a) * y, p[1] + thick * cos(a) * x, p[2] + thick * sin(a)];
      });
    },
    // An eye is a ball that knows its own directions; what is on it is painted.
    eye(bone, lid, at, r) {
      const way = (u, v) => [sin(v * Math.PI) * sin(u * TAU), cos(v * Math.PI), sin(v * Math.PI) * cos(u * TAU)];
      self.sheet(bone, lid, 28, 14, (u, v) => way(u, v).map((x, w) => at[w] + x * r), undefined, true, way);
    },
    // The closed smile and the open mouth with its tongue, laid on the skin.
    mouth(f, hex, [y, z], wide, r, out = .004) {
      const open = (r, low, up, out) => (u, v) => onto(f, [sin(u * TAU) * r * v, y - low - cos(u * TAU) * r * v * (cos(u * TAU) < 0 ? up : 1), z], out - v * v * .007);
      self.cord("smile", hex, [-1, -.5, 0, .5, 1].map((x) => onto(f, [x * wide, y + x * x * wide * .45, z], out)), wide * .12 + .002);
      self.sheet("mouth", hex, 24, 6, open(r, 0, .35, out + .004));
      self.sheet("mouth", 0xff8a80, 16, 4, open(r * .55, r * .42, .7, out + .0065));
    },
    done(kind = T.BufferGeometry) {
      const g = new kind();
      for (const name in lists) g.setAttribute(name, new T.BufferAttribute(new Float32Array(lists[name]), name === "aux" ? 1 : 3));
      g.setIndex(new T.BufferAttribute(new Uint32Array(index), 1));
      return g;
    },
  };
  return self;
}

// ---------------------------------------------------------------- bones

// `bones`: name -> [x, y, z, parent]. `draw(f, name, t, time)` sets a pose,
// always from the shape as built. Nothing here makes a new object per picture.
function rig(given, draw) {
  const bones = {};
  for (const [name, [x, y, z, on]] of Object.entries(given)) twin(name, (s, one) => { bones[one] = [s * x, y, z, on?.replace("*", s < 0 ? "r" : "l")]; });
  const names = Object.keys(bones), n = names.length, W = 10, E = n * W, no = Object.fromEntries(names.map((name, i) => [name, i]));
  const V = () => new T.Vector3(), rest = names.map((name) => V().fromArray(bones[name])), up = names.map((name) => no[bones[name][3]] ?? -1);
  const shift = rest.map((r) => new T.Matrix4().makeTranslation(-r.x, -r.y, -r.z)), list = names.map(() => new T.Matrix4());
  // Ten numbers a bone (place, turn, size), then the look and four of the figure's own.
  const now = new Float32Array(E + 8), old = now.slice(), shown = now.slice();
  const m = new T.Matrix4(), q = new T.Quaternion(), p = V(), s = V(), a = V(), d = V(), o = V(), knee = V(), one = V(), two = V();
  let last = null, since = 0;
  const bone = (i, from) => {
    const k = i * W;
    return m.compose(p.fromArray(from, k).add(rest[i]), q.fromArray(from, k + 3).normalize(), s.fromArray(from, k + 7)).multiply(shift[i]);
  };
  const limb = (i, from, to, at) => { q.setFromUnitVectors(from.normalize(), to.normalize()).toArray(now, i * W + 3); one.copy(at).sub(rest[i]).toArray(now, i * W); };
  const self = {
    names, bones, list, uniforms: { bones: { value: list }, look: { value: shown.subarray(E, E + 4) }, more: { value: shown.subarray(E + 4) } },
    move(name, x, y, z) { const k = no[name] * W; now[k] += x; now[k + 1] += y; now[k + 2] += z; },
    turn(name, x, y = 0, z = 0) {
      const k = no[name] * W + 3, a = cos(x / 2), b = cos(y / 2), c = cos(z / 2), d = sin(x / 2), e = sin(y / 2), f = sin(z / 2);
      now[k] = d * b * c + a * e * f; now[k + 1] = a * e * c - d * b * f; now[k + 2] = a * b * f + d * e * c; now[k + 3] = a * b * c - d * e * f;
    },
    /** The left one as told, the right one mirrored. */
    pair(name, x, y, z) { self.turn(`${name}l`, x, y, z); self.turn(`${name}r`, x, -y, -z); },
    size(name, x, y = x, z = x) { const k = no[name] * W + 7; now[k] = x; now[k + 1] = y; now[k + 2] = z; },
    own(which, value) { now[E + 4 + which] = value; },
    look(x, y, shut, happy = 0) {
      // Now and then the eyes close for a moment.
      const t = (clock % 3.9) / .16;
      now[E] = x; now[E + 1] = y; now[E + 2] = shut || (t < 1 ? sin(t * Math.PI) : 0); now[E + 3] = happy;
    },
    gape(k) { self.size("mouth", max(.001, k)); self.size("smile", max(.01, 1 - k)); },
    /** Bends two bones on the body so that the end comes to x, y, z; the joint points to px, py, pz. */
    reach(side, upper, lower, end, x, y, z, px, py, pz) {
      const u = no[upper + side], l = no[lower + side], e = no[end + side], lu = rest[u].distanceTo(rest[l]), ll = rest[l].distanceTo(rest[e]);
      a.copy(rest[u]).applyMatrix4(bone(no.body, now));
      d.set(x, y, z).sub(a);
      const far = clamp(d.length(), abs(lu - ll) + .01, (lu + ll) * .998), along = (lu * lu + far * far - ll * ll) / (2 * far);
      d.normalize();
      o.set(px, py, pz).addScaledVector(d, -(px * d.x + py * d.y + pz * d.z)).normalize();
      knee.copy(a).addScaledVector(d, along).addScaledVector(o, Math.sqrt(max(0, lu * lu - along * along)));
      limb(u, one.copy(rest[l]).sub(rest[u]), two.copy(knee).sub(a), a);
      a.addScaledVector(d, far);
      limb(l, one.copy(rest[e]).sub(rest[l]), two.copy(a).sub(knee), knee);
      a.sub(rest[e]).toArray(now, e * W);
    },
    pose(name, t = 0, time = 0) {
      if (name !== last) { old.set(shown); since = last === null ? time - 9 : time; last = name; }
      now.fill(0);
      for (let k = 0; k < E; k += W) now[k + 6] = now[k + 7] = now[k + 8] = now[k + 9] = 1;
      clock = time;
      self.look(0, 0);
      if (no.mouth) self.gape(0);
      draw(self, name, clamp(t), time);
      const k = time < since ? 1 : span(time - since, 0, .32);
      for (let i = 0; i < now.length; i++) shown[i] = mix(old[i], now[i], k);
      for (let i = 0; i < n; i++) { list[i].copy(bone(i, shown)); if (up[i] >= 0) list[i].premultiply(list[up[i]]); }
    },
  };
  return self;
}

// ---------------------------------------------------------------- looks

// The scene's own lights fall on the figures, so they follow its theme. The
// eyes are like Nik's: a wide pupil, a coloured ring and two highlights.
const PAINT = `varying vec3 vRest,vBall; varying float vAux,vH; uniform vec4 look,more; uniform vec3 iris;
float hash(vec3 p){p=fract(p*.3183+.1)*17.;return fract(p.x*p.y*p.z*(p.x+p.y+p.z));}
// Round dots of different size, one in some of the cells.
float dots(vec3 p,float many){float s=0.;for(int i=0;i<27;i++){vec3 q=floor(p)+vec3(i%3-1,(i/3)%3-1,i/9-1);float h=hash(q);
  if(h<many)s=max(s,smoothstep(.06,-.06,length(p-q-.25-.5*vec3(hash(q+7.),hash(q+13.),hash(q+29.)))-.12-.3*h/many));}return s;}
vec3 eye(vec3 o,vec3 n,vec3 lid){
  vec3 z=normalize(vec3(look.xy,1.)),x=normalize(cross(vec3(0,1,0),z)),y=cross(z,x); float w=acos(clamp(dot(o,z),-1.,1.)),q=atan(dot(o,y),dot(o,x));
  vec3 c=mix(vec3(.008,.006,.01),iris*mix(.3,1.5,clamp((w-.7)/.36,0.,1.))*(.85+.15*sin(q*29.+4.*sin(q*7.)))*mix(.45,1.7,smoothstep(.5,-.8,dot(o,y))),smoothstep(.69,.76,w));
  c=mix(c,vec3(.02,.012,.012),smoothstep(1.,1.08,w)); float e=fwidth(n.x)+.015;
  c=mix(c,vec3(1.),smoothstep(e,-e,length((n.xy-vec2(-.28,.36))*vec2(1.,.9))-.22));
  c=mix(c,vec3(.95),smoothstep(e,-e,length(n.xy-vec2(.3,-.32))-.1));
  // Shut eyes are the lid all over and one bow, down asleep, up glad.
  float shut=look.z,d=o.y-mix(1.25,mix(-.32,.12,look.w)+mix(.5,-.6,look.w)*o.x*o.x,shut);
  c=mix(c,lid,max(smoothstep(-.02,.02,d),smoothstep(.85,.97,shut)));
  return mix(c,vec3(.03,.015,.015),(1.-smoothstep(.04,.09,abs(d)))*step(.03,shut)*smoothstep(.1,.35,o.z));}
`;
function cloth(figure, { iris = 0x9a5a16, paint = "", late = "", vertex = "", ...more }) {
  const material = new T.MeshStandardMaterial({ vertexColors: true, roughness: .45, side: T.DoubleSide, ...more });
  const after = (text, part, code) => text.replace(`#include <${part}>`, `#include <${part}>\n${code}`);
  material.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, figure.uniforms, { iris: { value: new T.Color(iris) } });
    shader.vertexShader = after(after(after(shader.vertexShader, "common", `attribute vec3 skin,ball; attribute float aux; uniform mat4 bones[${figure.names.length}]; varying vec3 vRest,vBall; varying float vAux,vH;`),
      "beginnormal_vertex", "mat4 M=bones[int(skin.x+.5)]*(1.-skin.z)+bones[int(skin.y+.5)]*skin.z; vRest=position;vBall=ball;vAux=aux;vH=0.; objectNormal=normalize(mat3(M)*normal);"),
    "begin_vertex", `transformed=(M*vec4(position,1.)).xyz; ${vertex}`);
    shader.fragmentShader = after(after(shader.fragmentShader, "common", PAINT), "color_fragment", `bool skinned=dot(vBall,vBall)<.3; ${paint}`)
      .replace("#include <opaque_fragment>", `vec3 seen=normalize(vViewPosition); outgoingLight+=reflectedLight.indirectDiffuse*pow(1.-clamp(dot(normal,seen),0.,1.),2.5)*1.1; ${late}
        if(!skinned) outgoingLight=eye(normalize(vBall),normalize(vNormal),outgoingLight);\n#include <opaque_fragment>`);
  };
  material.customProgramCacheKey = () => `cast ${figure.names.length} ${paint}${late}${vertex}`;
  return material;
}
function stand(figure, meshes, more) {
  const group = new T.Group();
  for (const mesh of meshes) {
    mesh.geometry.computeBoundingSphere();
    mesh.geometry.boundingSphere.radius *= 1.8;
    group.add(mesh);
  }
  return { group, pose: figure.pose, ...more };
}

// ---------------------------------------------------------------- the crab

const CRAB = .95, STRIDE = .42, LEGS = [0, 1, 2].flatMap((i) => [[1, "l", i, i % 2], [-1, "r", i, 1 - (i % 2)]]);
function legs(f, time, go) {
  for (const [s, side, i, other] of LEGS) {
    const at = part(time / STRIDE + other * .5 + i * .06), on = at < .58, u = on ? at / .58 : (at - .58) / .42, half = CRAB * STRIDE * .29;
    f.reach(side, `hip${i}`, `knee${i}`, `toe${i}`, s * (.8 - i * .04) + go * (on ? mix(half, -half, u) : mix(-half, half, ease(u))), .02 + go * (on ? 0 : sin(u * Math.PI) * .11), .27 - i * .31, s * .5, 1, 0);
  }
}
// The claws: where they are, how they are turned, how far they are open.
function claw(f, sides, x, y, z, rx, rz, open) {
  for (const [s, side] of SIDES) {
    if (!sides.includes(side)) continue;
    f.reach(side, "arm", "fore", "claw", s * x, y, z, s, -.7, -.2);
    f.turn(`claw${side}`, rx, 0, s * rz);
    f.turn(`nip${side}`, 0, 0, s * open);
  }
}
function crabs(f, name, t, time) {
  const breath = wave(2.6), go = name === "scuttle";
  if (go) {
    const beat = wave(STRIDE / 2), sway = wave(STRIDE);
    f.move("body", 0, .035 + beat * .014, 0);
    f.turn("body", 0, 0, sway * .05 - .07);
    f.turn("stalkl", 0, 0, .08 + sway * .1); f.turn("stalkr", 0, 0, .08 + sway * .1);
    claw(f, "l", .66, .5 + sway * .05, .3, -.1, -.25, .1 + .14 * beat);
    claw(f, "r", .66, .5 - sway * .05, .3, -.1, -.25, .1 - .14 * beat);
    f.look(.4, .02);
  } else {
    f.move("body", 0, breath * .008, 0);
    f.size("body", 1 + breath * .006, 1 - breath * .008, 1);
  }
  if (name === "take") {
    const k = span(t, 0, .6), grip = span(t, .65, .9);
    f.move("body", 0, .03 * k, .05 * k);
    f.turn("body", -.08 * k);
    claw(f, "lr", mix(.64, .4, k), mix(.42, .34, k), mix(.34, .52, k), .85 * k, .15 * k, k * .5 * (1 - grip));
    f.gape(span(t, .1, .5) * (1 - .6 * grip));
    f.look(0, .1 * k);
  } else if (name === "read") {
    const line = part(time * .45);
    f.turn("body", .08, wave(5) * .03, wave(3.4) * .03);
    claw(f, "lr", .4, .27, .48, .85, .15, .05);
    f.look(mix(-.28, .28, line < .85 ? line / .85 : (1 - line) / .15), -.42);
  } else if (name === "draw") {
    const x = wave(1.7) * .13, y = wave(1.1, .2) * .07;
    f.turn("body", .06, .1 + x * .4, -.03);
    claw(f, "l", .4 + x, .36 + y, .5, .9, .2, .02);
    claw(f, "r", .6, .34, .34, .1, .05, .12);
    f.look(.34 + x, -.3 + y);
  } else if (name === "unroll") {
    const k = ease(t);
    f.move("body", 0, .05 * sin(k * Math.PI), 0);
    f.turn("body", -.1 * k);
    claw(f, "lr", mix(.24, .68, k), mix(.36, .56, k), mix(.5, .32, k), .5 * (1 - k), mix(.3, -.35, k), .1 + .25 * k * (.5 + .5 * wave(.6)));
    f.gape(k);
    f.look(0, .1, span(t, .8, .95), 1);
  } else if (!go) {
    f.pair("stalk", 0, 0, wave(5.2) * .05);
    claw(f, "l", .64, .42 + breath * .015, .34, 0, wave(3.1) * .06, .1 + .2 * max(0, wave(1.3)) * (time % 5 < 1.3));
    claw(f, "r", .64, .42 - breath * .015, .34, 0, wave(3.1, .4) * .06, .05);
    f.look(wave(7) * .22, .06);
  }
  legs(f, time, +go);
}
function crab() {
  const SHELL = 0xe9602f, TIP = 0xffa877, HORN = 0xffa060, arm = [.38, .36, .14], fore = [.62, .28, .26], hand = [.64, .42, .34], leg = [0, 1, 2].map((i) => [[.34, .27, .12 - i * .16], [.62, .37, .2 - i * .24], [.8 - i * .04, .02, .27 - i * .31]]);
  const bones = { body: [0, .34, 0], smile: [0, .4, .34, "body"], mouth: [0, .38, .36, "body"], "stalk*": [.17, .6, .08, "body"], "arm*": arm, "fore*": fore, "claw*": hand, "nip*": [.58, .54, .36, "claw*"] };
  leg.forEach(([hip, knee, toe], i) => Object.assign(bones, { [`hip${i}*`]: hip, [`knee${i}*`]: knee, [`toe${i}*`]: toe }));
  const f = rig(bones, crabs), a = sculptor(f.names);
  const face = a.clay([
    ball("body", SHELL, [0, .41, 0], [.48, .265, .36]), ball("body", 0xffc49a, [0, .28, .04], [.38, .15, .31], .06),
    // A crown of soft points on the edge of the shell, and the stalks of the eyes.
    ...[[.45, .5, .04], [.485, .41, -.03], [.36, .585, 0]].map((at) => ball("body*", HORN, at, [.045, .045, .045], .05)),
    rod("stalk*", SHELL, [.16, .58, .08], [.205, .78, .09], .075, .085, .07), ball("stalk*", SHELL, [.21, .835, .08], [.142, .142, .12], .05),
  ], .03, [[0xff8f86, [.27, .41, .28], [.11, .08, .14], .85]]);
  a.eye("stalk*", 0xf07c48, [.212, .84, .115], .14);
  a.clay([
    rod("arm*", SHELL, arm, fore, .06, .065), rod("fore*", SHELL, fore, hand, .065, .07), ball("claw*", SHELL, [.67, .55, .36], [.16, .16, .12], .05),
    rod("claw*", TIP, [.77, .64, .36], [.72, .84, .37], .082, .032, .09), rod("claw*", TIP, [.72, .84, .37], [.65, .89, .375], .034, .022, .03),
  ], .027);
  a.clay([rod("nip*", SHELL, [.57, .58, .37], [.51, .7, .38], .07, .055), rod("nip*", TIP, [.51, .7, .38], [.55, .81, .38], .053, .024)], .026);
  a.clay(leg.flatMap(([hip, knee, toe], i) => [rod(`hip${i}*`, SHELL, hip, knee, .055, .058, .03), rod(`knee${i}*`, SHELL, knee, toe, .056, .026, .03), ball(`knee${i}*`, 0xb93d22, toe, [.026, .03, .026], .03)]), .027);
  a.mouth(face, 0x5c1c14, [.39, .45], .085, .062);
  return stand(f, [new T.Mesh(a.done(), cloth(f, { roughness: .42, paint: "if(skinned&&vRest.y<.68)diffuseColor.rgb=mix(diffuseColor.rgb,vec3(1.,.5,.22),.6*smoothstep(.46,.58,vRest.y)*smoothstep(.22,-.02,vRest.z)*step(abs(vRest.x),.42)*dots(vRest*9.,.45));" }))], { pace: CRAB });
}

// ---------------------------------------------------------------- the dragon

function dragon() {
  const SKIN = 0x35a99c, SOFT = 0x6cc7b0, HORN = 0xfff0cf, CREST = 0xffc45c, INK = 0x123f42;
  const heat = { time: { value: 0 }, force: { value: 0 } };
  const f = rig({
    body: [0, .06, 0], head: [0, .68, .02, "body"], smile: [0, .81, .42, "head"], mouth: [0, .79, .42, "head"], "wing*": [.17, .6, -.2, "body"], "arm*": [.26, .52, .12, "body"],
    "foot*": [.24, .05, .2], tail0: [.1, .16, -.26], tail1: [.42, .11, -.42, "tail0"], tail2: [.7, .13, -.2, "tail1"],
  }, (f, name, t, time) => {
    const breath = wave(name === "sleep" ? 4.4 : 3);
    heat.time.value = time;
    heat.force.value = 0;
    f.size("body", 1 + breath * .012, 1 + breath * .012, 1 + breath * .014);
    const wag = (every, k) => { f.turn("tail1", 0, wave(every) * .12 * k); f.turn("tail2", 0, wave(every, -.2) * .2 * k); };
    wag(3.6, 1);
    if (name === "sleep") {
      f.size("body", 1.08 + breath * .014, .74 + breath * .022, 1.06);
      f.move("head", 0, -.36, .2);
      f.size("head", .94, 1.27 - breath * .03, .95);
      f.turn("head", .12, 0, .12);
      f.pair("wing", 0, .5, breath * .03 - .75);
      f.pair("arm", -.3, 0, .2);
      f.look(0, 0, 1);
    } else if (name === "look") {
      const k = ease(t * 3);
      f.turn("head", .3 * k, wave(3.8) * .2 * k, wave(5.3) * .12);
      f.pair("wing", 0, .15, breath * .05 - .2);
      f.pair("arm", -.35 * k, 0, .1 * k);
      f.look(wave(3.8) * .2, -.32 * k);
    } else if (name === "breathe") {
      const inn = span(t, 0, .26) * (1 - span(t, .28, .38)), out = span(t, .29, .4) * (1 - span(t, .88, 1));
      f.size("body", 1 + inn * .09, 1 + inn * .05, 1 + inn * .12);
      f.turn("head", .1 * out - .3 * inn, 0, wave(.17) * .008 * out);
      f.move("head", 0, .02 * inn, .07 * out - .05 * inn);
      f.gape(max(.35 * inn, out));
      f.pair("wing", 0, .1 - .4 * inn, .35 * inn + .25 * out + wave(.24) * .07 * out);
      f.pair("arm", .3 * inn - .4 * out, 0, .4 * inn);
      heat.force.value = out;
      f.look(0, -.05, out * .22);
    } else if (name === "proud") {
      const k = ease(t * 2.5);
      f.size("body", 1 + .06 * k, 1 + .04 * k + breath * .01, 1 + .07 * k);
      f.turn("head", -.14 * k, 0, wave(2.4) * .06 * k);
      wag(.9, 1.8 * k);
      f.pair("wing", 0, -.15 * k, .45 * k + wave(1.1) * .1 * k);
      f.pair("arm", -.35 * k, 0, .75 * k);
      f.look(0, .1, k, 1);
    } else f.pair("wing", 0, 0, breath * .04);
  });
  const a = sculptor(f.names), crest = (bone, y, z, r, x = 0) => ball(bone, CREST, [x, y, z], [r * .5, r, r], .02);
  const face = a.clay([
    ball("head", SKIN, [0, .98, .04], [.37, .31, .31]), ball("head", SKIN, [0, .86, .13], [.33, .19, .24], .1), ball("head", SOFT, [0, .85, .32], [.2, .115, .13]),
    rod("head*", HORN, [.17, 1.22, -.02], [.25, 1.4, -.07], .058, .022, .03), ball("head*", SKIN, [.4, 1.02, -.05], [.12, .055, .05], .06, .5), ball("head*", SOFT, [.07, .945, .41], [.04, .03, .03], .03),
    crest("head", 1.29, .06, .07), crest("head", 1.25, -.1, .085), crest("head", 1.1, -.24, .085),
  ], .031, [[0xff9d94, [.27, .86, .26], [.1, .07, .14], .8]]);
  a.clay([
    ball("body", SKIN, [0, .36, 0], [.34, .34, .3]), ball("body", SKIN, [0, .62, .02], [.21, .2, .19], .14), ball("body", 0xd6f0c4, [0, .35, .09], [.25, .28, .235], .05),
    rod("arm*", SKIN, [.25, .53, .12], [.3, .41, .28], .07, .062), ball("arm*", SOFT, [.285, .395, .315], [.066, .056, .06], .03),
    ball("foot*", SKIN, [.25, .14, .12], [.15, .135, .17], .06), ball("foot*", SOFT, [.26, .07, .29], [.105, .07, .11], .05),
    ...[-.055, 0, .055].map((x) => ball("foot*", HORN, [.26 + x, .045, .395 - abs(x) * .3], [.022, .026, .035], .012)),
    rod("tail0", SKIN, [.02, .2, -.2], [.42, .12, -.42], .17, .105, .1), rod("tail1", SKIN, [.42, .12, -.42], [.7, .1, -.2], .105, .065), rod("tail2", SKIN, [.7, .1, -.2], [.74, .2, .02], .065, .04),
    ball("tail2", CREST, [.74, .27, .05], [.075, .1, .045], .03), crest("body", .62, -.2, .075), crest("body", .45, -.31, .085), crest("tail0", .31, -.33, .075, .14),
  ], .031);
  a.eye("head*", 0x4dbba9, [.178, 1, .232], .146);
  a.sheet("head*", INK, 10, 3, (u, v) => onto(face, [.07 + sin(u * TAU) * .012 * v, .955 + cos(u * TAU) * .017 * v, .46], .004 - v * .003), undefined, true);
  // A wing: a skin between four fingers, hollowed between them.
  const wing = (u, v) => { const g = mix(-.35, 1.45, u), h = abs(sin(u * 3 * Math.PI)), r = v * .47 * (1 - .2 * h) * (.72 + .4 * u); return [.17 + cos(g) * r, .6 + sin(g) * r, -.25 - .22 * r - .035 * h * v]; };
  a.sheet("wing*", 0xffd98a, 36, 6, wing);
  a.clay([0, 1 / 3, 2 / 3, 1].map((u) => rod("wing*", SKIN, [.17, .6, -.24], wing(u, .97), .036, .016, .03)), .026);
  a.mouth(face, INK, [.8, .5], .1, .066);
  const body = new T.Mesh(a.done(), cloth(f, { iris: 0xc88a1e, paint: "if(skinned)diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.03,.27,.3),.45*smoothstep(.02,-.12,vRest.z)*step(diffuseColor.r,.2)*dots(vRest*8.,.5));" }));
  // The fire: soft round puffs, all of them worked out in the shader.
  const puffs = new T.InstancedBufferGeometry();
  puffs.setAttribute("position", new T.BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0]), 3));
  puffs.setIndex(new T.BufferAttribute(new Uint16Array([0, 1, 2, 0, 2, 3]), 1));
  puffs.instanceCount = 34;
  const fire = new T.Mesh(puffs, new T.ShaderMaterial({
    uniforms: heat, transparent: true, depthWrite: false,
    vertexShader: `uniform float time,force; varying vec2 vP; varying float vL,vA;
      void main(){float i=float(gl_InstanceID),l=fract(time*.95+i/34.),r=fract(sin(i*12.99)*437.5),q=fract(sin(i*78.2)*437.5),wide=.03+.36*l;
      vP=position.xy;vL=l+.18*(r-.5);vA=force*smoothstep(0.,.07,l)*smoothstep(1.,.6,l);
      vec4 v=modelViewMatrix*vec4((r-.5)*wide,.81+(q-.5)*wide+.13*l*l-.05*l,.5+l*(.35+.75*force),1.);
      v.xy+=position.xy*(.045+.17*sqrt(l))*(.75+.5*q)*force*length(modelMatrix[0].xyz);gl_Position=projectionMatrix*v;}`,
    fragmentShader: `varying vec2 vP; varying float vL,vA;
      void main(){float r=length(vP),a=smoothstep(1.,.25,r)*vA; if(a<.01)discard;
      vec3 c=mix(mix(vec3(1.,.93,.55),vec3(1.,.5,.1),smoothstep(.05,.5,vL+.3*r)),vec3(.93,.2,.08),smoothstep(.45,.95,vL+.25*r));
      gl_FragColor=vec4(c,a*.85);
      #include <colorspace_fragment>
      }`,
  }));
  fire.frustumCulled = false;
  fire.renderOrder = 4;
  const all = stand(f, [body]);
  all.group.add(fire);
  return all;
}

// ---------------------------------------------------------------- the egg

// Its own two numbers: how much it glows, and how far the crack has run.
function egg() {
  const TEETH = 12, f = rig({ all: [0, 0, 0], cup: [0, .3, 0, "all"], top0: [0, .8, .1, "all"], top1: [.1, .8, -.1, "all"], top2: [-.1, .8, -.1, "all"] }, (f, name, t, time) => {
    const pulse = .5 + .5 * wave(1.5);
    if (name === "glow") f.own(0, ease(t * 2) * (.45 + .4 * pulse));
    else if (name === "wobble") {
      const k = mix(.25, 1, t) * max(0, wave(1.7)) ** .5;
      f.turn("all", 0, 0, wave(.36) * .15 * k);
      f.move("all", 0, abs(wave(.36)) * .03 * k, 0);
      f.own(0, .3 + .2 * pulse);
    } else if (name === "crack") {
      const k = span(t, .65, 1);
      f.turn("all", 0, 0, sin(time * 34) * (1 - t) * .02);
      f.own(1, ease(t * 1.5));
      f.own(0, .4 + .35 * t);
      f.move("top0", 0, .035 * k, .03 * k); f.move("top1", .03 * k, .03 * k, -.015 * k); f.move("top2", -.03 * k, .045 * k, -.015 * k);
      f.turn("top0", .07 * k); f.turn("top2", 0, 0, .06 * k);
    } else if (name === "open") {
      // Three pieces fly off, fall and lie there like bowls, rocking a little.
      const k = clamp(t * 1.25), y = sin(k * Math.PI) * .34 - .66 * k * k, rock = wave(1.1) * .05 * (1 - span(t, .8, 1));
      f.own(1, 1);
      f.own(0, .75 * (1 - span(t, .2, .9)));
      f.move("top0", -.62 * k, y, .42 * k); f.turn("top0", 1.75 * k + rock, .3 * k, .5 * k);
      f.move("top1", .58 * k, y, .12 * k); f.turn("top1", -1.2 * k, .8 * k, rock - 1.5 * k);
      f.move("top2", -.55 * k, y, -.3 * k); f.turn("top2", rock - 1.5 * k, -.4 * k, 1.2 * k);
    }
  });
  const a = sculptor(f.names), jag = (i) => .55 + .45 * abs(sin((i % TEETH) * 5.3 + 1));
  const seam = (r) => { const x = part(r) * TEETH, i = Math.floor(x), u = x - i; return 1.32 + .13 * (u < .5 ? mix(-jag(i), jag(i + .5), u * 2) : mix(jag(i + .5), -jag(i + 1), u * 2 - 1)); };
  const spot = (lat, round, r) => { const c = cos(lat), s = sin(lat) * (1 - .13 * c) * .39 * r; return [sin(round * TAU) * s, .52 + .52 * c * r, cos(round * TAU) * s]; };
  // One piece, from `pole` to the seam: outer side, inner side and the edge.
  const piece = (bone, nu, from, wide, pole, bend) => {
    const at = (u, v, r) => { const g = from + wide * u; return spot(mix(pole, seam(g), v * (1.3 - .3 * v)), g + bend * sin(v * 19) * v * (1 - v), r); };
    a.sheet(bone, 0xfbeedb, nu, 16, (u, v) => at(u, v, 1), (u, v) => min((1 - v) * (1 - .3 * v) * .8, bend ? min(u, 1 - u) * v * .8 : 1, .9), true);
    a.sheet(bone, 0xffd9a0, nu, 8, (u, v) => at(u, v, .93), () => 1, true);
    a.sheet(bone, 0xfff6e6, nu, 1, (u, v) => at(u, 1, .985 - .055 * v), () => 1);
  };
  piece("cup", TEETH * 6, 0, 1, Math.PI, 0);
  for (const i of [0, 1, 2]) piece(`top${i}`, TEETH * 2, (i - .5) / 3, 1 / 3, .0001, .14);
  return stand(f, [new T.Mesh(a.done(), cloth(f, {
    roughness: .6,
    paint: "if(vAux<.99)diffuseColor.rgb=mix(mix(diffuseColor.rgb,vec3(.86,.33,.12),.7*dots(vRest*15.+5.,.2)),vec3(.13,.5,.46),.8*dots(vRest*7.5,.34));",
    // The crack runs round from the front to both sides.
    late: `float on=smoothstep(.02,-.02,abs(atan(vRest.x,vRest.z))/3.1416-more.y*1.1)*step(.001,more.y);
      outgoingLight=mix(outgoingLight,mix(vec3(.16,.07,.03),vec3(1.,.72,.25),clamp(more.x*1.3,0.,1.)),smoothstep(.022,.008,vAux)*on);
      outgoingLight+=vec3(1.,.55,.16)*more.x*(vAux>.99?.55:.1+.42*pow(clamp(dot(normal,seen),0.,1.),2.)+.5*smoothstep(.12,0.,vAux)*on);`,
  }))]);
}

// ---------------------------------------------------------------- what hatches

const RUN = .93, STEP = .34, NEST = .62;
function chick() {
  const FUR = 0xffd97f, FOOT = 0xf08a3c, LAYERS = 14;
  const f = rig({ body: [0, .05, 0], smile: [0, .28, .28, "body"], mouth: [0, .28, .28, "body"], "ear*": [.1, .55, 0, "body"], "paw*": [.24, .29, .08, "body"], "foot*": [.1, .08, .02] }, (f, name, t, time) => {
    const breath = wave(1.9), squash = (k) => f.size("body", 1 + k * .6, 1 - k, 1 + k * .6);
    if (name === "hatch") {
      // Its group stands NEST ahead of the egg's: out of there come first the
      // ears, then a look round, then with one hop all of it.
      const peek = span(t, .05, .3), out = span(t, .6, .85), hop = sin(out * Math.PI), about = sin(span(t, .3, .58) * TAU), small = mix(.64, 1, out);
      const land = sin(clamp((t - .82) / .18) * Math.PI) * .16, y = mix(mix(.02, .48, peek), 0, out) + hop * .3;
      for (const one of ["body", "footl", "footr"]) { f.move(one, 0, y, (out - 1) * NEST); f.size(one, small * (1 + land * .6), small * (1 - land), small); }
      f.turn("body", 0, about * .35);
      f.pair("ear", 0, 0, .12 * hop - .5 * (1 - peek));
      f.pair("paw", 0, 0, .5 * peek + hop);
      f.gape(span(t, .55, .65));
      f.look(about * .4, .15, max(1 - span(t, .12, .28), span(t, .62, .68) * (1 - span(t, .92, .98))), span(t, .5, .6));
    } else if (name === "shake") {
      const k = sin(clamp(t) * Math.PI) ** .5, s = sin(time * 30);
      f.turn("body", 0, s * .3 * k, sin(time * 30 + 1) * .1 * k);
      f.turn("earl", 0, 0, s * .4 * k); f.turn("earr", 0, 0, s * .4 * k);
      f.pair("paw", 0, 0, .7 * k);
      squash(.05 * k);
      f.look(0, 0, span(k, .2, .5), .8);
    } else if (name === "run") {
      const s = time / STEP, bob = abs(sin(s * Math.PI));
      f.move("body", 0, .015 + bob * .06, 0);
      f.turn("body", .16, wave(STEP * 2) * .1, wave(STEP * 2) * .09);
      squash(.05 * (1 - bob * 2));
      for (const [side, one] of SIDES) {
        const u = part(s / 2 + side / 4), v = part(u * 2), on = u < .5, half = (RUN * STEP) / 2;
        f.move(`foot${one}`, 0, on ? 0 : sin(v * Math.PI) * .11, on ? mix(half, -half, v) : mix(-half, half, ease(v)));
        f.turn(`foot${one}`, on ? .5 * span(v, .6, 1) : mix(.7, -.3, ease(v)));
      }
      f.pair("ear", bob * .1 - .35, 0, .1 + bob * .14);
      f.pair("paw", .3, 0, .9 + wave(STEP) * .35);
      f.gape(.95);
      f.look(0, .05);
    } else {
      squash(breath * .018);
      f.turn("body", 0, wave(6.3) * .12, wave(3.1) * .03);
      f.pair("ear", 0, 0, breath * .05 + .25 * max(0, wave(.3)) * (time % 4.3 < .3));
      f.pair("paw", 0, 0, .08 + breath * .05);
      f.look(wave(6.3) * .25, .08);
    }
  });
  const a = sculptor(f.names), coat = sculptor(f.names), near = (p, x, y, r) => clamp((hypot(abs(p[0]) - x, p[1] - y) - r) / .07);
  // The coat is short around the eyes and the mouth.
  const face = coat.clay([
    ball("body", FUR, [0, .31, 0], [.26, .255, .235]), ball("body", FUR, [0, .21, .01], [.235, .16, .22], .1), ball("body", FUR, [0, .19, -.23], [.08, .075, .07], .06),
    ball("paw*", FUR, [.275, .26, .09], [.05, .08, .055], .04, .45),
  ], .034, [[0xfff3d6, [0, .2, .2], [.2, .17, .16], .9], [0xff9f8a, [.185, .285, .16], [.075, .055, .1], .85]],
  (p) => p[2] < .05 ? 1 : mix(.12, 1, min(near(p, .1, .36, .08), near(p, 0, .28, .03))));
  a.eye("body*", 0xffdc96, [.103, .365, .145], .1);
  // The ears are a pair of curly braces.
  a.cord("ear*", 0xe0602c, [[-.07, .315], [-.018, .305], [.008, .26], [.01, .205], [.062, .16], [.01, .115], [.008, .06], [-.018, .015], [-.07, .005]].map(([x, y]) => [.125 + x, .565 + y, 0]), .028, .75);
  a.clay([ball("foot*", FOOT, [.1, .035, .07], [.062, .036, .085], .02), ...[-.035, 0, .035].map((x) => ball("foot*", FOOT, [.1 + x, .03, .145 - abs(x) * .4], [.02, .026, .028], .015)), rod("foot*", FOOT, [.1, .04, .03], [.1, .12, .01], .028)], .02);
  a.mouth(face, 0x6a2a20, [.275, .3], .036, .036, .009);
  const geometry = coat.done(T.InstancedBufferGeometry);
  geometry.instanceCount = LAYERS;
  const fur = new T.Mesh(geometry, cloth(f, {
    roughness: .9, transparent: true,
    vertex: `vH=float(gl_InstanceID)/${LAYERS - 1}.;transformed+=(objectNormal-vec3(0.,.45,0.)*vH)*.062*aux*vH;`,
    paint: `if(vH>0.){vec3 d=normalize(vRest-vec3(0.,.29,0.)),b=abs(d);vec2 g=b.x>b.y&&b.x>b.z?d.yz/b.x+3.:b.y>b.z?d.xz/b.y+7.:d.xy/b.z+11.;
      g=g*26.+.35*sin(g.yx*44.);vec2 c=floor(g),o=vec2(hash(c.xyy),hash(c.yxx+3.));float r=length(fract(g)-.5-.3*(o-.5));
      float a=smoothstep(.06,-.06,r-.62*sqrt(max(0.,1.-vH/(.55+.45*hash(c.xyx+9.)))));if(a<.05)discard;diffuseColor.a=a;diffuseColor.rgb*=mix(.95,1.1,o.x);}
      diffuseColor.rgb*=mix(vec3(.86,.72,.6),vec3(1.12),vH);`,
    // It has a little light of its own, or the night would turn it olive.
    late: "outgoingLight+=diffuseColor.rgb*vec3(.22,.16,.12);",
  }));
  fur.renderOrder = 2;
  return stand(f, [new T.Mesh(a.done(), cloth(f, {})), fur], { pace: RUN, nest: NEST });
}

// ---------------------------------------------------------------- tablet and plan

const MONO = "ui-monospace, 'JetBrains Mono', Menlo, Consolas, 'DejaVu Sans Mono', monospace";
const INKS = {
  nikaia: { paper: "#132430", bar: "#1d3543", name: "main.nika", plain: "#e6eef0", word: "#ffb066", text: "#a5dc9a", number: "#8fd3e8", note: "#7f97a3", mark: "#ffa25e" },
  rust: { paper: "#2a1a17", bar: "#3d2620", name: "main.rs", plain: "#f7e9e0", word: "#ff8f6b", text: "#f2cf7c", number: "#a9d8c4", note: "#a98a7e", mark: "#ff7a48" },
};
const WORDS = new Set("fn let mut pub struct enum trait impl for in while if else match return use mod self Self as const type where loop break continue and or not dyn ref move async await spawn grammar rule true false test with throws".split(" "));
const TOKENS = /(\/\/.*)|("(?:\\.|[^"\\])*"?)|(\b\d[\w.]*)|([A-Za-z_]\w*)|(\s+|[^\s\w"]+)/g;
function canvasOf(wide, high) {
  const canvas = document.createElement("canvas");
  canvas.width = wide;
  canvas.height = high;
  const texture = new T.CanvasTexture(canvas);
  texture.colorSpace = "srgb";
  texture.anisotropy = 8;
  return { texture, ink: canvas.getContext("2d") };
}

function tablet() {
  const W = .76, H = .56, PX = 768, PY = 544, HEAD = 58, Y = H / 2 + .03;
  const f = rig({ slab: [0, Y, 0] }, (f, name, t, time) => {
    const bob = wave(3.2) * .008, k = ease(t);
    // Handed over it is lifted and turned half round: who takes it can read it.
    if (name === "handed") { f.move("slab", 0, sin(k * Math.PI) * .16 + bob, 0); f.turn("slab", mix(-.2, .2, k), Math.PI * k, sin(k * Math.PI) * .1); }
    else if (name === "reading") { f.move("slab", 0, .02 + bob, 0); f.turn("slab", -.42, wave(5.1) * .03, wave(4.3) * .02); }
    else { f.move("slab", 0, bob, 0); f.turn("slab", -.16); }
  }), a = sculptor(f.names), round = (x) => Math.sign(x) * abs(x) ** .3;
  // A plate with round corners and a soft edge.
  a.sheet("slab", 0xe8793f, 64, 16, (u, v) => {
    const g = v * Math.PI, soft = .03 * (1 - sin(g) ** .6), flat = clamp(min(v, 1 - v) * 16);
    return [round(cos(u * TAU)) * (W / 2 - soft) * flat, Y + round(sin(u * TAU)) * (H / 2 - soft) * flat, -round(cos(g)) * .028];
  });
  const { texture, ink } = canvasOf(PX, PY), screen = new T.Mesh(new T.PlaneGeometry(W - .06, H - .06), new T.MeshBasicMaterial({ map: texture, transparent: true })), holder = new T.Group();
  holder.matrixAutoUpdate = false;
  screen.position.set(0, Y, .0305);
  holder.add(screen);
  let shown = null, count = -1, tint = "";
  /** The text as far as it is written; it moves up when it gets too long. */
  function show(lines = [], done = 1, hue = "nikaia") {
    let all = 0;
    for (const line of lines) all += line.length + 1;
    const now = Math.round(all * clamp(done));
    if (lines === shown && now === count && hue === tint) return;
    [shown, count, tint] = [lines, now, hue];
    const c = INKS[hue] ?? INKS.nikaia, size = 27, high = 36, rows = Math.floor((PY - HEAD - 24) / high);
    ink.clearRect(0, 0, PX, PY);
    ink.beginPath(); ink.roundRect(0, 0, PX, PY, 40); ink.fillStyle = c.paper; ink.fill();
    ink.save(); ink.clip();
    ink.fillStyle = c.bar; ink.fillRect(0, 0, PX, HEAD);
    ink.fillStyle = c.mark; ink.beginPath(); ink.arc(40, HEAD / 2, 10, 0, TAU); ink.fill();
    ink.fillStyle = c.note; ink.font = `600 24px ${MONO}`; ink.textBaseline = "middle"; ink.fillText(c.name, 64, HEAD / 2 + 1);
    ink.font = `500 ${size}px ${MONO}`;
    let last = 0, left = now;
    while (last < lines.length - 1 && left > lines[last].length) left -= lines[last++].length + 1;
    const top = max(0, last - rows + 1), wide = ink.measureText("0").width;
    for (let i = top; i <= last && i < lines.length; i++) {
      const y = HEAD + 30 + (i - top) * high, text = i === last ? lines[i].slice(0, left) : lines[i];
      ink.fillStyle = c.note; ink.globalAlpha = .6; ink.textAlign = "right"; ink.fillText(String(i + 1), 56, y);
      ink.globalAlpha = 1; ink.textAlign = "left";
      let x = 78;
      for (const [part, note, string, number, word] of text.matchAll(TOKENS)) {
        ink.fillStyle = note ? c.note : string ? c.text : number ? c.number : word && WORDS.has(word) ? c.word : c.plain;
        ink.fillText(part, x, y);
        x += part.length * wide;
      }
      if (i === last && done < 1) { ink.fillStyle = c.mark; ink.fillRect(x + 3, y - size / 2 - 2, 13, size + 3); }
    }
    ink.restore();
    texture.needsUpdate = true;
  }
  show();
  const all = stand(f, [new T.Mesh(a.done(), cloth(f, {}))], { show });
  all.group.add(holder);
  all.pose = (name, t, time) => { f.pose(name, t, time); holder.matrix.copy(f.list[0]); holder.matrixWorldNeedsUpdate = true; };
  return all;
}

// The plan hangs from a rod and unrolls downwards. Where the blocks lie is
// taken as given, in any unit, y downwards, and fitted to the paper.
function plan() {
  const W = 1.16, L = 1.02, TOP = 1.2, PX = 768, PY = 680;
  const f = rig({ rod: [0, TOP, 0], roll: [0, TOP, .03] }, (f, name, t) => { const k = mix(.06, .985, ease(t)); f.own(0, k); f.move("roll", 0, -k * L, .018); });
  const a = sculptor(f.names), { texture, ink } = canvasOf(PX, PY), X = W / 2 + .05;
  for (const [bone, z] of [["rod", 0], ["roll", .03]]) a.clay([rod(bone, 0xb9793f, [-X, TOP, z], [X, TOP, z], .024, .024, .01), ball(`${bone}*`, 0xe8793f, [X, TOP, z], [.045, .045, .045], .02)], .022);
  const look = new T.MeshStandardMaterial({ map: texture, side: T.DoubleSide, roughness: .85, emissive: 0xffffff, emissiveMap: texture, emissiveIntensity: .22 });
  look.onBeforeCompile = (shader) => {
    shader.uniforms.more = f.uniforms.more;
    // Below the open part the paper runs round the roll, wound ever tighter.
    shader.vertexShader = shader.vertexShader.replace("#include <common>", "#include <common>\nuniform vec4 more;")
      .replace("#include <beginnormal_vertex>", `float s=(1.-uv.y)*${L},o=more.x*${L},on=max(0.,s-o),r0=.03+.045*sqrt(1.-more.x),r=max(.024,r0-on*.022),g=on/r0; vec3 objectNormal=vec3(0.,-sin(g),cos(g));`)
      .replace("#include <begin_vertex>", `vec3 transformed=vec3(position.x,${TOP}-min(s,o)-r*sin(g),s<o?.018+.02*sin(s*5.)*(1.-s):.018+r0-r*cos(g));`);
  };
  look.customProgramCacheKey = () => "cast plan";
  const paper = new T.Mesh(new T.PlaneGeometry(W, L, 1, 90), look);
  let shown = null, count = -1;
  /** `done` 0..1: how much of it is drawn already, block by block. */
  function show(what = { blocks: [], links: [] }, done = 1) {
    const { blocks, links } = what, now = Math.round(clamp(done) * blocks.length * 4) / 4;
    if (what === shown && now === count) return;
    [shown, count] = [what, now];
    ink.fillStyle = "#fbf1da"; ink.fillRect(0, 0, PX, PY);
    ink.strokeStyle = "#ead9b6"; ink.lineWidth = 2; ink.beginPath();
    for (let x = 32; x < PX; x += 44) { ink.moveTo(x, 0); ink.lineTo(x, PY); }
    for (let y = 32; y < PY; y += 44) { ink.moveTo(0, y); ink.lineTo(PX, y); }
    ink.stroke();
    if (blocks.length) {
      let [l, r, t, b] = [1e9, -1e9, 1e9, -1e9];
      for (const { x, y, w } of blocks) { l = min(l, x - w / 2); r = max(r, x + w / 2); t = min(t, y); b = max(b, y); }
      const levels = new Set(blocks.map(({ y }) => y)).size, tall = min(64, (PY - 120) / levels / 1.7), sx = (PX - 110) / (r - l || 1), sy = (PY - 120 - tall) / (b - t || 1);
      const at = ({ x, y, w }) => [55 + (x - l) * sx, 60 + tall / 2 + (y - t) * sy, min(200, max(26, w * sx * .86))];
      ink.lineCap = ink.lineJoin = "round";
      ink.lineWidth = 5;
      for (const [from, to] of links) {
        if (!blocks[from] || !blocks[to] || max(from, to) >= now) continue;
        const [ax, ay] = at(blocks[from]), [bx, by] = at(blocks[to]), back = by <= ay, y0 = ay + tall / 2, y1 = by - tall / 2 - 5;
        ink.strokeStyle = ink.fillStyle = back ? "#2f8f86" : "#a5482a";
        ink.beginPath(); ink.moveTo(ax, y0);
        if (back) { const side = max(ax, bx) + 110; ink.bezierCurveTo(side, y0 + 40, side, y1 - 40, bx, y1); } else ink.bezierCurveTo(ax, mix(y0, y1, .55), bx, mix(y0, y1, .45), bx, y1);
        ink.stroke();
        ink.beginPath(); ink.moveTo(bx, y1 + 6); ink.lineTo(bx - 9, y1 - 11); ink.lineTo(bx + 9, y1 - 11); ink.fill();
      }
      blocks.forEach((block, i) => {
        if (i >= now) return;
        const [x, y, w] = at(block), part = clamp(now - i);
        ink.globalAlpha = part;
        ink.beginPath(); ink.roundRect(x - w / 2, y - tall / 2, w, tall, min(16, tall / 3)); ink.fillStyle = "#ffd9b8"; ink.fill(); ink.strokeStyle = "#c2542c"; ink.stroke();
        ink.fillStyle = "#d98a62";
        for (let row = 0; row < 2; row++) ink.fillRect(x - w * .32, y - tall * .2 + row * tall * .27, w * (row ? .4 : .62), max(3, tall * .1));
        ink.globalAlpha = 1;
      });
    }
    texture.needsUpdate = true;
  }
  show();
  const all = stand(f, [new T.Mesh(a.done(), cloth(f, {}))], { show });
  paper.frustumCulled = false;
  all.group.add(paper);
  return all;
}

export function cast(THREE) {
  T = THREE;
  const made = {}, all = {};
  for (const [name, make] of Object.entries({ tablet, crab, dragon, egg, chick, plan })) Object.defineProperty(all, name, { enumerable: true, get: () => (made[name] ??= make()) });
  return all;
}
