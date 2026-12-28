// What is checked, as something standing beside the trail: every kind of
// expression has its own small building. Until the checker has been there it
// lies grey under snow; then the snow falls off, its colours come out, and it
// starts to work: smoke, turning sails, a balance that comes to rest.

import { NOISE } from "./terrain.js";

const WOOD = [0.42, 0.24, 0.13], PLANK = [0.62, 0.38, 0.2], DARK = [0.2, 0.12, 0.09], STONE = [0.42, 0.4, 0.4], PALE = [0.72, 0.68, 0.62];
const ROOF = [0.62, 0.16, 0.1], RED = [0.76, 0.13, 0.09], GOLD = [0.86, 0.52, 0.12], BLUE = [0.1, 0.32, 0.55], GREEN = [0.16, 0.42, 0.24], WHITE = [0.86, 0.87, 0.88], IRON = [0.2, 0.22, 0.26], GRANITE = [0.66, 0.635, 0.6];
const LIGHT = [1, 0.62, 0.22];

// How a part moves once it is awake.
const STILL = 0, GLOW = 1, SAIL = 2, BEAM = 3, CLOTH = 4, SMOKE = 5, PAN = 6, CAP = 7;

// What a thing is made of follows from its colour.
const PAINT = 0, TIMBER = 1, MASONRY = 2, SHINGLE = 3, METAL = 4, PLASTER = 5, ROCK = 6;
const STUFF = new Map([[WOOD, TIMBER], [PLANK, TIMBER], [DARK, TIMBER], [STONE, MASONRY], [PALE, MASONRY], [ROOF, SHINGLE], [GOLD, METAL], [IRON, METAL], [WHITE, PLASTER], [GRANITE, ROCK]]);

// Tones for what stands beside the trail; those not listed in STUFF are painted.
const STEEL = [0.6, 0.63, 0.66], LEATHER = [0.028, 0.02, 0.018], CHARRED = [0.035, 0.028, 0.025];
STUFF.set(STEEL, METAL).set(CHARRED, TIMBER);
const TONES = { WOOD, PLANK, DARK, STONE, ROOF, RED, GOLD, BLUE, WHITE, IRON, GRANITE, STEEL, LEATHER, CHARRED, LIGHT, IVORY: [0.85, 0.78, 0.6], CREAM: [0.8, 0.7, 0.52], NAVY: [0.03, 0.09, 0.27] };

// A rock cut by planes [a, b, c, distance] whose edges the weather has rounded.
export function hewn(w, h, d, planes, sides, rows) {
  const K = 16, unit = planes.map(([a, b, c, far]) => { const l = Math.hypot(a, b, c); return [a / l / far, b / l / far, c / l / far]; });
  const reach = (p, power) => unit.map((n) => Math.max(0, n[0] * p[0] + n[1] * p[1] + n[2] * p[2]) ** power);
  return {
    corner(i, k) {
      const v = (i / rows) * Math.PI, u = (-k / sides) * 2 * Math.PI, p = [w * Math.sin(v) * Math.sin(u), -h * Math.cos(v), d * Math.sin(v) * Math.cos(u)];
      const far = reach(p, K).reduce((sum, q) => sum + q, 0) ** (-1 / K);
      return p.map((c) => c * far);
    },
    normal(p) {
      const n = [0, 0, 0];
      reach(p, K - 1).forEach((q, j) => n.forEach((_, i) => (n[i] += q * unit[j][i])));
      const l = Math.hypot(...n) || 1;
      return n.map((c) => c / l);
    },
  };
}
// Its face: layered grain, cracks, and lichen where the rain runs. Gives the relief.
export const ROCKFACE = `float granite(vec3 q,float up,float fine,float close,inout vec3 tone){
        vec2 p=vec2(q.x+q.z*.7,q.y+q.z*.35);float big_=vnoise(p*4.3+2.), mid_=vnoise(p*13.+big_*3.), grit=mix(.5,vnoise(p*58.)*.55+vnoise(p*127.)*.45,fine);
        float crack=1.-smoothstep(.0,.045,abs(vnoise(p*vec2(3.1,5.7)+mid_*.35)-.5)), moss=smoothstep(.56,.72,vnoise(p*6.5+9.)*.7+mid_*.3+.10*up);
        tone*=mix(1.,(.62+.45*big_)*(.72+.56*mid_)*(.70+.60*grit),.3+.7*close);tone*=1.-.62*crack*close;
        tone=mix(tone,mix(vec3(.46,.40,.16),vec3(.40,.44,.34),step(.5,fract(big_*5.)))*(.6+.7*grit),moss*.6);
        return (mid_*.030+grit*.006-crack*.016)*close;}`;

// Collects triangles. Each corner also knows where it lies in its own box or
// round body: from that the shader works out boards, stones and worn edges.
class Shape {
  at = []; normal = []; tone = []; part = []; pivot = []; inside = []; size = [];
  frame = null;
  tri(a, b, c, tone, part = STILL, pivot = [0, 0, 0]) {
    const u = b.map((v, i) => v - a[i]), v = c.map((w, i) => w - a[i]);
    const n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], l = Math.hypot(...n) || 1;
    for (const p of [a, b, c]) {
      this.at.push(...p);
      const f = this.frame;
      this.normal.push(...(f?.smooth?.(p, n, l) ?? n.map((v) => v / l)));
      this.inside.push(...(f ? f.at(p) : p), f?.lean ?? 0);
      this.size.push(...(f?.size ?? [0, 0, 0]), f?.stuff ?? STUFF.get(tone) ?? PAINT);
      this.tone.push(...tone);
      this.part.push(part);
      this.pivot.push(...pivot);
    }
    return this;
  }
  within(frame, build) {
    this.frame = frame;
    build();
    this.frame = null;
    return this;
  }
  // Two rings of the same number of corners, joined and closed.
  loft(low, high, tone, part = STILL, pivot = [0, 0, 0]) {
    const n = low.length;
    for (let i = 0; i < n; i++) {
      const j = (i + 1) % n;
      this.tri(low[i], high[i], high[j], tone, part, pivot);
      this.tri(low[i], high[j], low[j], tone, part, pivot);
    }
    for (let i = 1; i < n - 1; i++) {
      this.tri(high[0], high[i + 1], high[i], tone, part, pivot);
      this.tri(low[0], low[i], low[i + 1], tone, part, pivot);
    }
    return this;
  }
  // A box around (x, y, z), turned by `lean` about the axis towards the trail.
  box(x, y, z, w, h, d, tone, part, pivot, lean = 0) {
    const c = Math.cos(lean), s = Math.sin(lean);
    const ring = (v) => [[-w, -d], [w, -d], [w, d], [-w, d]].map(([a, b]) => [x + (a * c - v * s) / 2, y + (a * s + v * c) / 2, z + b / 2]);
    const at = ([p, q, r]) => [(p - x) * c + (q - y) * s, (q - y) * c - (p - x) * s, r - z];
    return this.within({ at, lean, size: [w, h, d], stuff: part === CAP ? PLASTER : undefined }, () => this.loft(ring(-h), ring(h), tone, part, pivot));
  }
  // A round post or cone.
  post(x, y, z, r, top, h, tone, sides = 7, part, pivot) {
    // Few corners are meant as corners, everything else is round.
    const round = sides > 4;
    if (round) sides = r < 0.12 ? 10 : 18;
    const ring = (q, v) => Array.from({ length: sides }, (_, i) => [x + q * Math.sin((-i / sides) * 2 * Math.PI), v, z + q * Math.cos((-i / sides) * 2 * Math.PI)]);
    const smooth = (p, n, l) => {
      if (!round || Math.abs(n[1] / l) > 0.97) return null;
      const a = Math.atan2(p[0] - x, p[2] - z), k = Math.hypot(h, r - top) || 1;
      return [(Math.sin(a) * h) / k, (r - top) / k, (Math.cos(a) * h) / k];
    };
    const roof = r > 0.3 && top < 0.05;
    return this.within({ at: (p) => [p[0] - x, p[1] - y, p[2] - z], lean: 9, size: [r * 2, h, r * 2], smooth, stuff: roof ? SHINGLE : undefined },
      () => this.loft(ring(r, y), ring(Math.max(top, 0.001), y + h), tone, part, pivot));
  }
  ball(x, y, z, r, tone, part, pivot) {
    const [a, b, c] = Array.isArray(r) ? r : [r, r, r];
    r = Math.max(a, b, c);
    const sides = r < 0.12 ? 10 : 18, rows = r < 0.12 ? 6 : 11;
    const ring = (q, v) => Array.from({ length: sides }, (_, i) => [x + q * a * Math.sin((-i / sides) * 2 * Math.PI), y + v * b, z + q * c * Math.cos((-i / sides) * 2 * Math.PI)]);
    const levels = Array.from({ length: rows + 1 }, (_, i) => [Math.max(0.01, Math.sin((i / rows) * Math.PI)), -Math.cos((i / rows) * Math.PI)]);
    const smooth = (p) => { const n = [(p[0] - x) / a / a, (p[1] - y) / b / b, (p[2] - z) / c / c], l = Math.hypot(...n); return n.map((v) => v / l); };
    return this.within({ at: (p) => [p[0] - x, p[1] - y, p[2] - z], lean: 9, size: [a * 2, b * 2, c * 2], smooth }, () => {
      for (let i = 0; i < rows; i++) for (let k = 0; k < sides; k++) {
        const low = ring(...levels[i]), high = ring(...levels[i + 1]), j = (k + 1) % sides;
        this.tri(low[k], high[k], high[j], tone, part, pivot);
        this.tri(low[k], high[j], low[j], tone, part, pivot);
      }
    });
  }
  // A surface bent freely: `at(u, v)` gives its points. With `thick` it has an underside.
  sheet(at, nu, nv, tone, thick = 0) {
    const e = 1e-3, normal = (u, v) => {
      const a = at(Math.min(1, u + e), v), b = at(Math.max(0, u - e), v), c = at(u, Math.min(1, v + e)), d = at(u, Math.max(0, v - e));
      const p = a.map((q, i) => q - b[i]), q = c.map((r, i) => r - d[i]), n = [q[1] * p[2] - q[2] * p[1], q[2] * p[0] - q[0] * p[2], q[0] * p[1] - q[1] * p[0]], l = Math.hypot(...n) || 1;
      return n.map((r) => r / l);
    };
    for (const down of thick ? [0, 1] : [0]) {
      const point = (i, k) => { const n = normal(i / nu, k / nv), p = at(i / nu, k / nv).map((q, j) => q - down * thick * n[j]); p.n = n.map((q) => (down ? -q : q)); return p; };
      this.within({ at: (p) => p, lean: 9, size: [1, 1, 1], smooth: (p) => p.n }, () => {
        for (let i = 0; i < nu; i++) for (let k = 0; k < nv; k++) {
          const a = point(i, k), b = point(i + 1, k), c = point(i + 1, k + 1), d = point(i, k + 1);
          if (down) this.tri(a, b, c, tone).tri(a, c, d, tone); else this.tri(a, c, b, tone).tri(a, d, c, tone);
        }
      });
    }
    return this;
  }
  // A square bar from one point to another.
  beam(a, b, thick, tone) {
    const d = b.map((v, i) => v - a[i]), l = Math.hypot(...d), y = d.map((v) => v / l), q = Math.abs(y[1]) > 0.98 ? [1, 0, 0] : [0, 1, 0];
    const cross = (u, v) => [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    const z = cross(q, y), m = Math.hypot(...z), Z = z.map((v) => v / m), X = cross(y, Z);
    return this.turned({ elements: [...X, 0, ...y, 0, ...Z, 0, ...a.map((v, i) => (v + b[i]) / 2), 1] }, (s) => s.box(0, 0, 0, thick, l, thick, tone));
  }
  // What `build` adds is turned and moved: `turn` is a matrix.
  turned(turn, build) {
    const from = this.at.length;
    build(this);
    const e = turn.elements;
    for (let i = from; i < this.at.length; i += 3) for (const [list, w] of [[this.at, 1], [this.normal, 0]]) {
      const [x, y, z] = list.slice(i, i + 3);
      for (let j = 0; j < 3; j++) list[i + j] = e[j] * x + e[j + 4] * y + e[j + 8] * z + e[j + 12] * w;
    }
    return this;
  }
  // A gable roof with its ridge along x.
  roof(x, y, z, w, h, d, tone, thick = 0.09) {
    for (const side of [1, -1]) {
      const a = (v) => [[x - w / 2, y + h + v, z], [x - w / 2, y + v, z + (side * d) / 2], [x + w / 2, y + v, z + (side * d) / 2], [x + w / 2, y + h + v, z]];
      const low = a(0), high = a(thick);
      const long = Math.hypot(h, d / 2), c = d / 2 / long, s = h / long;
      // Along the ridge, up the slope, out of the roof.
      const at = (p) => { const u = side * (p[2] - z), v = p[1] - y; return [p[0] - x, v * s - u * c, v * c + u * s]; };
      const put = (a, b, ...more) => (side > 0 ? this.loft(a, b, ...more) : this.loft(a.reverse(), b.reverse(), ...more));
      this.within({ at, size: [0, 0, 0] }, () => put(low, high, tone));
      // The snow on it, which slides down once the building wakes.
      const q = 0.05, cap = (up, o) => [[x - w / 2 - o, y + h + thick + up, z], [x - w / 2 - o, y + thick + up - 0.03, z + side * (d / 2 + q)], [x + w / 2 + o, y + thick + up - 0.03, z + side * (d / 2 + q)], [x + w / 2 + o, y + h + thick + up, z]];
      this.within({ at, size: [0, 0, 0], stuff: PLASTER }, () => { put(cap(-0.02, 0.03), cap(0.075, 0.03), WHITE, CAP, [side * s, side * c, 0]); put(cap(0.075, 0.0), cap(0.13, -0.06), WHITE, CAP, [side * s, side * c, 0]); });
    }
    return this;
  }
  // A stone as it breaks from the rock: what lies inside all the planes
  // (direction and distance), its edges worn round.
  stone(x, y, z, w, h, d, planes, tone, sides = 28, rows = 18) {
    const { corner, normal } = hewn(w, h, d, planes, sides, rows), at = (p) => [p[0] - x, p[1] - y, p[2] - z];
    const put = (i, k) => corner(i, k).map((v, j) => v + [x, y, z][j]);
    return this.within({ at, lean: 9, size: [1, 1, 1], smooth: (p) => normal(at(p)) }, () => {
      for (let i = 0; i < rows; i++) for (let k = 0; k < sides; k++) {
        const a = put(i, k), b = put(i + 1, k), c = put(i + 1, k + 1), e = put(i, k + 1);
        if (i < rows - 1) this.tri(a, b, c, tone);
        if (i > 0) this.tri(a, c, e, tone);
      }
    });
  }
  // Cloth hanging from two corners, seen from both sides.
  cloth(points, tone, pivot) {
    for (let i = 1; i < points.length - 1; i++) {
      this.tri(points[0], points[i], points[i + 1], tone, CLOTH, pivot);
      this.tri(points[0], points[i + 1], points[i], tone, CLOTH, pivot);
    }
    return this;
  }
}

const footing = (r = 0.62) => new Shape().post(0, -0.9, 0, r * 1.1, r, 0.98, STONE, 8);
// An arm of a signpost, pointed at its end.
function arm(shape, y, side, long, tone, z = 0.08) {
  const s = side, ring = (d) => { const r = [[-0.16 * s, y - 0.12, z + d], [long * s, y - 0.12, z + d], [(long + 0.16) * s, y, z + d], [long * s, y + 0.12, z + d], [-0.16 * s, y + 0.12, z + d]]; return s > 0 ? r.reverse() : r; };
  return shape.loft(ring(0), ring(0.07), tone);
}

const BUILDINGS = {
  // A call goes into another function: a hut where somebody is at work.
  hut() {
    const s = footing(0.86);
    s.box(0, 0.5, 0, 1.2, 0.86, 0.9, PLANK).roof(0, 0.86, 0, 1.5, 0.56, 1.3, ROOF);
    for (const x of [-0.6, 0.6]) s.loft([[x - 0.02, 0.92, 0.45], [x - 0.02, 0.92, -0.45], [x + 0.02, 0.92, -0.45], [x + 0.02, 0.92, 0.45]], [[x - 0.02, 1.36, 0.01], [x - 0.02, 1.36, -0.01], [x + 0.02, 1.36, -0.01], [x + 0.02, 1.36, 0.01]], PLANK);
    for (const x of [-0.6, 0.6]) for (const z of [-0.45, 0.45]) s.box(x, 0.5, z, 0.1, 0.9, 0.1, WOOD);
    s.box(-0.24, 0.38, 0.46, 0.32, 0.6, 0.05, DARK).box(0.26, 0.54, 0.46, 0.4, 0.36, 0.05, WOOD).box(0.26, 0.54, 0.485, 0.32, 0.28, 0.04, LIGHT, GLOW);
    s.box(0.26, 0.54, 0.51, 0.03, 0.28, 0.03, WOOD).box(0.26, 0.54, 0.51, 0.32, 0.03, 0.03, WOOD);
    s.box(0.61, 0.54, 0, 0.04, 0.28, 0.32, LIGHT, GLOW).box(-0.61, 0.54, 0, 0.04, 0.28, 0.32, LIGHT, GLOW);
    s.box(0.38, 1.36, -0.2, 0.2, 0.56, 0.2, STONE);
    for (let i = 0; i < 4; i++) s.ball(0.38, 1.7, -0.2, 0.16, WHITE, SMOKE, [0.38, 1.7, i / 4]);
    return s;
  },
  // A method works for the value it belongs to: a mill.
  mill() {
    const s = footing(0.66);
    s.post(0, 0.05, 0, 0.52, 0.36, 1.25, WHITE, 8).post(0, 1.3, 0, 0.46, 0.02, 0.44, BLUE, 8);
    s.box(0, 0.34, 0.47, 0.26, 0.5, 0.08, DARK).box(0, 0.88, 0.41, 0.18, 0.2, 0.06, LIGHT, GLOW);
    const hub = [0, 1.3, 0.56];
    s.box(0, 1.3, 0.46, 0.12, 0.12, 0.3, WOOD, SAIL, hub);
    for (let i = 0; i < 4; i++) {
      const a = (i * Math.PI) / 2 + 0.4, c = Math.cos(a), n = Math.sin(a), out = (u, v) => [u * c - v * n, 1.3 + u * n + v * c];
      s.box(...out(0.44, 0), 0.6, 0.84, 0.05, 0.05, WOOD, SAIL, hub, a).box(...out(0.52, 0.12), 0.58, 0.6, 0.2, 0.025, PALE, SAIL, hub, a);
    }
    return s;
  },
  // An if: the way parts in two.
  fork() {
    const s = footing(0.34);
    s.post(0, 0, 0, 0.08, 0.07, 1.72, WOOD).ball(0, 1.74, 0, 0.1, RED);
    arm(s, 1.42, 1, 0.66, GREEN);
    arm(s, 1.08, -1, 0.66, RED);
    return s.box(0.3, 1.42, 0.16, 0.34, 0.045, 0.02, LIGHT, GLOW).box(-0.3, 1.08, 0.16, 0.34, 0.045, 0.02, LIGHT, GLOW);
  },
  // A match: one way for every case.
  crossroads() {
    const s = footing(0.4);
    s.post(0, 0, 0, 0.1, 0.08, 2.2, WOOD).box(0, 2.3, 0, 0.24, 0.24, 0.24, LIGHT, GLOW).post(0, 2.42, 0, 0.24, 0.02, 0.18, IRON, 4);
    [BLUE, GOLD, GREEN, RED, PLANK].forEach((tone, i) => arm(s, 1.98 - i * 0.29, i % 2 ? -1 : 1, 0.72 - 0.06 * i, tone, i % 2 ? 0.05 : 0.09));
    return s;
  },
  // One case of a match: a flag on the way that fits.
  flag() {
    const s = footing(0.3);
    s.post(0, 0, 0, 0.045, 0.035, 1.95, PALE).ball(0, 1.98, 0, 0.075, LIGHT, GLOW);
    for (let i = 0; i < 4; i++) {
      const a = 0.04 + i * 0.22, b = a + 0.22, h = (x) => 0.31 * (1 - (x - 0.04) / 1.05);
      s.cloth([[a, 1.55 - h(a), 0], [b, 1.55 - h(b), 0], [b, 1.55 + h(b), 0], [a, 1.55 + h(a), 0]], i % 2 ? WHITE : GOLD, [0, 0, 0]);
    }
    return s;
  },
  // An operator weighs two sides: a balance.
  balance() {
    const s = footing(0.44), top = [0, 1.5, 0];
    s.post(0, 0.05, 0, 0.26, 0.2, 0.12, IRON, 8).post(0, 0.1, 0, 0.07, 0.05, 1.42, GOLD).ball(0, 1.56, 0, 0.09, LIGHT, GLOW);
    s.box(0, 1.5, 0, 1.5, 0.07, 0.07, GOLD, BEAM, top);
    for (const x of [-0.72, 0.72]) {
      for (const d of [-0.2, 0.2]) s.box(x + d / 2, 1.2, 0, 0.018, 0.62, 0.018, IRON, PAN, [x, 0, 0], d > 0 ? 0.33 : -0.33);
      s.post(x, 0.82, 0, 0.12, 0.29, 0.1, GOLD, 9, PAN, [x, 0, 0]);
    }
    return s.ball(-0.72, 0.99, 0, 0.14, BLUE, PAN, [-0.72, 0, 0]).box(0.72, 1, 0, 0.21, 0.21, 0.21, RED, PAN, [0.72, 0, 0]);
  },
  // An f-string joins texts and values: a line of small flags.
  bunting() {
    const s = new Shape(), sag = (x) => 1.66 - 0.34 * (1 - (x / 1.0) ** 2);
    for (const x of [-1, 1]) s.post(x, -0.7, 0, 0.16, 0.13, 0.76, STONE).post(x, 0, 0, 0.05, 0.04, 1.75, WOOD).ball(x, 1.78, 0, 0.075, LIGHT, GLOW);
    const tones = [BLUE, WHITE, RED, GREEN, GOLD, BLUE, WHITE];
    for (let i = 0; i < 7; i++) {
      const a = -1 + (i * 2) / 7, b = a + 2 / 7, m = (a + b) / 2;
      s.box(m, (sag(a) + sag(b)) / 2, 0, 0.3, 0.02, 0.02, DARK, STILL, undefined, Math.atan2(sag(b) - sag(a), b - a));
      s.cloth([[a + 0.03, sag(a) - 0.34, 0], [b - 0.03, sag(b) - 0.34, 0], [b - 0.03, sag(b), 0], [a + 0.03, sag(a), 0]], tones[i], [0, sag(m), 1]);
    }
    return s;
  },
  // A field takes something out of a value: an open chest.
  chest() {
    const s = footing(0.6);
    s.box(0, 0.32, 0, 1, 0.5, 0.62, PLANK).box(0, 0.57, 0, 0.88, 0.06, 0.5, LIGHT, GLOW).box(0, 0.86, -0.38, 1, 0.56, 0.14, PLANK);
    for (const x of [-0.38, 0.38]) s.box(x, 0.32, 0, 0.1, 0.54, 0.66, IRON).box(x, 0.86, -0.38, 0.1, 0.6, 0.18, IRON);
    s.box(0, 0.44, 0.33, 0.16, 0.18, 0.06, GOLD).ball(-0.2, 0.62, 0.02, 0.13, GOLD).ball(0.1, 0.64, 0.06, 0.15, BLUE).ball(0.29, 0.61, -0.06, 0.1, RED);
    return s;
  },
  // A return goes home with the result: a gate with a bell.
  gate() {
    const s = new Shape();
    for (const x of [-0.72, 0.72]) s.post(x, -0.8, 0, 0.24, 0.2, 0.9, STONE).box(x, 0.95, 0, 0.16, 1.75, 0.16, RED);
    s.box(0, 1.84, 0, 2.1, 0.15, 0.24, RED).box(0, 1.5, 0, 1.6, 0.1, 0.12, RED).box(0, 1.94, 0, 2.24, 0.06, 0.32, IRON);
    return s.post(0, 1.12, 0, 0.19, 0.08, 0.28, LIGHT, 9, GLOW).box(0, 1.43, 0, 0.03, 0.12, 0.03, IRON);
  },
  // catch and a fallback are there for the case that something fails: the
  // mountain rescue, a tent with a cross.
  rescue() {
    const s = new Shape();
    s.loft([[-0.75, -0.5, -0.6], [0.75, -0.5, -0.6], [0.75, -0.5, 0.6], [-0.75, -0.5, 0.6]], [[-0.75, 0.05, -0.6], [0.75, 0.05, -0.6], [0.75, 0.05, 0.6], [-0.75, 0.05, 0.6]], STONE);
    s.loft([[-0.7, 0.05, -0.55], [0.7, 0.05, -0.55], [0.7, 0.05, 0.55], [-0.7, 0.05, 0.55]], [[-0.02, 1.2, -0.55], [0.02, 1.2, -0.55], [0.02, 1.2, 0.55], [-0.02, 1.2, 0.55]], RED);
    s.loft([[-0.26, 0.05, 0.54], [0.26, 0.05, 0.54], [0.26, 0.05, 0.57], [-0.26, 0.05, 0.57]], [[-0.01, 0.78, 0.54], [0.01, 0.78, 0.54], [0.01, 0.78, 0.57], [-0.01, 0.78, 0.57]], LIGHT, GLOW);
    s.post(0.86, -0.4, 0.2, 0.05, 0.04, 2.1, PALE).box(0.86, 1.72, 0.2, 0.52, 0.52, 0.06, WHITE).box(0.86, 1.72, 0.22, 0.36, 0.12, 0.07, RED).box(0.86, 1.72, 0.22, 0.12, 0.36, 0.07, RED);
    return s;
  },
  // A new value, or one turned into another type: somebody built a snowman.
  snowman() {
    const s = new Shape();
    s.ball(0, 0.36, 0, 0.5, WHITE).ball(0, 0.98, 0, 0.36, WHITE).ball(0, 1.46, 0, 0.26, WHITE);
    s.post(0, 1.63, 0, 0.3, 0.28, 0.05, IRON, 9).post(0, 1.66, 0, 0.19, 0.18, 0.28, IRON, 9).post(0, 1.2, 0, 0.27, 0.25, 0.1, RED, 9);
    for (const x of [-0.09, 0.09]) s.ball(x, 1.52, 0.23, 0.035, DARK);
    for (const y of [0.9, 1.06]) s.ball(0, y, 0.35, 0.04, DARK);
    s.loft([[-0.04, 1.4, 0.22], [0.04, 1.4, 0.22], [0.04, 1.48, 0.22], [-0.04, 1.48, 0.22]].reverse(), [[-0.005, 1.43, 0.5], [0.005, 1.43, 0.5], [0.005, 1.44, 0.5], [-0.005, 1.44, 0.5]].reverse(), LIGHT, GLOW);
    return s.box(-0.52, 1.12, 0, 0.5, 0.04, 0.04, WOOD, STILL, undefined, -0.5).box(0.52, 1.12, 0, 0.5, 0.04, 0.04, WOOD, STILL, undefined, 0.5);
  },
  // A name or a literal is simply there: a milestone.
  milestone() {
    const s = new Shape();
    s.stone(0, 0.42, 0, 0.32, 0.68, 0.15, [[0, 0, 1, 0.145], [0.1, 0.06, -1, 0.15], [1, 0.1, 0.12, 0.29], [-1, 0.06, 0.1, 0.31], [0.75, 0, 0.7, 0.3], [-0.7, 0.1, 0.75, 0.32], [-0.8, 0.2, -0.6, 0.28], [0.7, -0.1, -0.8, 0.27], [0.3, 1, 0.1, 0.62], [-0.6, 0.9, 0, 0.6], [0.95, 0.75, -0.1, 0.56], [0.1, 0.8, -0.8, 0.5], [0, 0.7, 0.9, 0.47], [0, -1, 0, 0.75]], GRANITE);
    s.stone(0.36, 0.02, 0.1, 0.17, 0.13, 0.14, [[1, 0.3, 0.2, 0.15], [-1, 0.2, 0, 0.16], [0.2, 1, 0.2, 0.11], [-0.5, 0.8, 0.5, 0.13], [0, 0.3, 1, 0.13], [0.3, 0.2, -1, 0.13], [0, -1, 0, 0.2], [0.8, 0.7, -0.5, 0.13]], GRANITE, 16, 10);
    s.stone(-0.3, 0, 0.2, 0.12, 0.1, 0.12, [[1, 0.2, -0.3, 0.1], [-1, 0.4, 0.1, 0.12], [-0.2, 1, 0.1, 0.08], [0.6, 0.7, 0.4, 0.09], [0.1, 0.2, 1, 0.11], [0, 0.4, -1, 0.1], [0, -1, 0, 0.2]], GRANITE, 14, 9);
    return s.box(0, 0.68, 0.15, 0.3, 0.06, 0.03, LIGHT, GLOW).box(0, 0.5, 0.15, 0.3, 0.06, 0.03, LIGHT, GLOW);
  },
};

const OF = {
  call: "hut", "method call": "mill", if: "fork", match: "crossroads", "match arm": "flag", operator: "balance", "f-string": "bunting", field: "chest",
  return: "gate", catch: "rescue", fallback: "rescue", cast: "snowman", "new value": "snowman",
};
const TOP = { hut: 2.1, mill: 2.5, fork: 2.1, crossroads: 2.85, flag: 2.35, balance: 1.95, bunting: 2.15, chest: 1.45, gate: 2.3, rescue: 2.3, snowman: 2.25, milestone: 1.4 };

// `lit` is the page's shader text for haze and light. Returns the things to
// draw and, for every station, where its sign hangs.
// How far each checker has come, how long ago it got there, and which one
// a place in the order belongs to.
export const PICK = `uniform vec3 reached,since,from; float pick(vec3 v,float o){return o>=from.z?v.z:o>=from.y?v.y:v.x;}`;

export function landmarks(THREE, map, field, shared, lit) {
  const groups = new Map(), tops = [], up = new THREE.Vector3(0, 1, 0);
  map.order.forEach((node, number) => {
    if (node.bare) { tops.push([node.x, node.y + 1, node.z]); return; }
    const [ax, az] = node.ridge.at(-2), l = Math.hypot(node.x - ax, node.z - az) || 1;
    const ox = -(node.z - az) / l, oz = (node.x - ax) / l, name = OF[node.kind] ?? "milestone";
    const x = node.x + ox * 1.55, z = node.z + oz * 1.55, y = field.heightAt(x, z);
    const matrix = new THREE.Matrix4().compose(new THREE.Vector3(x, y, z), new THREE.Quaternion().setFromAxisAngle(up, Math.atan2(-ox, -oz) + 0.35), new THREE.Vector3(1, 1, 1));
    if (!groups.has(name)) groups.set(name, []);
    groups.get(name).push({ matrix, number });
    tops.push([x, y + TOP[name], z]);
  });
  const material = new THREE.ShaderMaterial({
    uniforms: shared,
    vertexShader: `attribute vec3 tone,pivot; attribute vec4 inside,size; attribute float part,order; uniform float time; ${PICK}
      varying vec3 vW,vN,vTone; varying float vOn,vSmoke; flat varying float vGlow,vPart; varying vec4 vIn; flat varying vec4 vSize; varying vec3 vX,vZ;
      mat2 rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
      void main(){
        float done=pick(reached,order), new_=pick(since,order), latest=step(order+.98,done)*step(done,order+1.95);
        float on=step(order+.98,done)*mix(1.,smoothstep(0.,.7,new_),latest);
        float age=mix(9.,new_,latest), t=time+order*1.7; vec3 p=position,n=normal; vSmoke=0.; float lean=inside.w>8.?0.:inside.w; vec2 ax=vec2(cos(lean),sin(lean));
        float swing=.3*(1.-on)+on*.26*exp(-age*.9)*cos(age*4.5)+on*.03*sin(t*1.3);
        if(part==${SAIL}.){mat2 r=rot(on*t*1.1+order);p.xy=pivot.xy+r*(p.xy-pivot.xy);n.xy=r*n.xy;ax=r*ax;}
        if(part==${BEAM}.){mat2 r=rot(swing);p.xy=pivot.xy+r*(p.xy-pivot.xy);n.xy=r*n.xy;ax=r*ax;}
        if(part==${PAN}.){vec2 e=rot(swing)*vec2(pivot.x,0.);p.xy+=e-vec2(pivot.x,0.);}
        if(part==${CLOTH}.){float hang=pivot.z>.5?(pivot.y-p.y):p.x;float w=on*hang*sin(t*3.2-p.x*5.+p.y*2.)*.24;p.z+=w;n=normalize(n+vec3(w*2.,0.,0.));p.y-=(1.-on)*(pivot.z>.5?0.:p.x*.75);}
        if(part==${SMOKE}.){float k=fract(time*.22+pivot.z+order*.37);vec3 c=vec3(pivot.xy,-.2);p=c+(p-c)*on*(.45+1.5*k)*(1.-k*k*k)+vec3(k*.55,k*1.5,k*.2);vSmoke=1.-k*k;}
        if(part==7.){p+=on*(vec3(0.,-abs(pivot.x),pivot.y)*1.1-vec3(0.,on*.7,0.));if(on>.97)p=vec3(0.);}
        p*=1.+.16*on*exp(-age*3.5)*sin(age*13.)*step(0.,p.y);
        mat4 M=modelMatrix*instanceMatrix; vec4 w=M*vec4(p,1.);
        vW=w.xyz;vN=normalize(mat3(M)*n);vTone=tone;vOn=on;vGlow=part==${GLOW}.?1.:0.;vPart=part;vIn=inside;vSize=size;vX=mat3(M)*vec3(ax,0.);vZ=mat3(M)*vec3(0.,0.,1.);
        gl_Position=projectionMatrix*viewMatrix*w;}`,
    alphaToCoverage: true,
    fragmentShader: `varying vec3 vW,vN,vTone; varying float vOn,vSmoke; flat varying float vGlow,vPart; varying vec4 vIn; flat varying vec4 vSize; varying vec3 vX,vZ; uniform float time; uniform vec3 rock,lamp,nik; ${NOISE} ${lit} ${ROCKFACE}
      // A building between the camera and Nik thins out, so that he is always seen.
      float seen(){return 1.;} float seen_(){vec3 way=nik+vec3(0.,.6,0.)-cameraPosition;float far=length(way);way/=far;
        float along=dot(vW-cameraPosition,way);if(along>far-.35)return 1.;
        return smoothstep(.85,1.2,length(vW-cameraPosition-way*along));}
      // Stones of a dry wall: how far from the joint, and which stone.
      vec2 stones(vec2 p){vec2 i=floor(p),f=fract(p);float a=9.,b=9.,id=0.;
        for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){vec2 g=vec2(x,y),o=vec2(hash(i+g),hash(i+g+7.7))*.7+.15;float d=length((g+o-f)*vec2(.8,1.15));if(d<a){b=a;a=d;id=hash(i+g+3.1);}else b=min(b,d);}
        return vec2(b-a,id);}
      void main(){
      float grain=fract(52.9829*fract(dot(floor(gl_FragCoord.xy),vec2(.06711,.00584)))), alpha=seen();
      vec3 eye=cameraPosition-vW; float far=length(eye); vec3 V=eye/far, N=normalize(vN), X=normalize(vX), Z=normalize(vZ), Y=cross(Z,X);
      if(vSmoke>0.){float f=max(dot(N,V),0.);
        gl_FragColor=vec4(withHaze(mix(skyLight*.75+.1,sunColour*.55+skyLight*.35,.5+.5*dot(N,toSun)),vW,cameraPosition),f*f*.5*vSmoke*alpha);
      }else{
      float stuff=vSize.w, dot_=length(fwidth(vIn.xyz)), close=smoothstep(.055,.014,dot_), fine=smoothstep(.016,.004,dot_), H=0., rough=.8, shine=.05;
      vec3 q=vIn.xyz, s=vSize.xyz, face=abs(vec3(dot(N,X),dot(N,Y),dot(N,Z))), flat_=vec3(0.); bool round_=vIn.w>8.;
      if(round_&&s.x<.25&&stuff==${MASONRY}.)stuff=${TIMBER}.;
      if(vPart==${CLOTH}.)stuff=9.;
      // Where on the surface: along the boards and across them.
      vec2 at; float wide=1.;
      if(round_)at=face.y>.9?q.xz:vec2(q.y,atan(q.x,q.z)*s.x*.5);
      else if(s.x>0.){vec3 f=step(face.yzx,face)*step(face.zxy,face), m=step(s.yzx,s)*step(s.zxy,s);
        if(dot(m,f)>.5)m=f.x>.5?vec3(0,0,1):vec3(1,0,0); vec3 c=clamp(1.-m-f,0.,1.);flat_=f;at=vec2(dot(q,m),dot(q,c));wide=dot(s,c);
        // Worn edges: the light runs round them.
        float bevel=min(.045,.24*min(s.x,min(s.y,s.z))); vec3 k=(1.-smoothstep(vec3(0.),vec3(bevel),s*.5-abs(q)))*(1.-f)*sign(q);
        N=normalize(N+(X*k.x+Y*k.y+Z*k.z)*.75);
      }else at=stuff==${SHINGLE}.||vPart==7.?q.xy:q.yx;
      float cloudy=vnoise(q.xy*5.+q.z*3.7);
      vec3 tone=vTone;
      if(stuff==${TIMBER}.||stuff==${PAINT}.){
        float board=wide>.3&&!round_?.143:9., id=floor(at.y/board+.5), gap=wide>.3&&!round_?abs(fract(at.y/board)-.5)*board:1.;
        gap=smoothstep(.001,.011,gap); float line=mix(.5,vnoise(vec2(at.x*3.1+id*9.,at.y*70.+vnoise(at*vec2(3.,9.)+id)*5.)),fine), ring_=vnoise(vec2(at.x*1.3+id*5.,at.y*22.+cloudy*2.));
        if(stuff==${TIMBER}.){tone*=mix(1.,(.55+.5*line+.4*ring_)*(.78+.45*hash(vec2(id,2.))),close*.85+.15);tone=mix(tone,vec3(dot(tone,vec3(.33)))*vec3(1.05,1.,.93),.28*cloudy);}
        else{float worn=smoothstep(.66,.8,line*.5+ring_*.3+cloudy*.3);tone=mix(tone*(.82+.28*ring_),vec3(.36,.27,.2)*(.6+.7*line),worn*.3*close);shine=.18;}
        tone*=mix(1.,gap,.75*close);H+=(line*.004*fine+ring_*.004*fine+gap*.010*close)*fine;
      }else if(stuff==${MASONRY}.){vec2 p=round_&&face.y<.9?at.yx:at;vec2 k=stones(p*vec2(4.2,5.4)+3.);float joint=smoothstep(.03,.17,k.x), rough_=mix(.5,vnoise(p*31.)*.6+vnoise(p*77.)*.4,fine);
        tone*=mix(1.,mix(.34,(.72+.5*k.y)*(.68+.6*rough_),joint),.25+.75*close);tone*=mix(vec3(1.),mix(vec3(1.08,1.,.9),vec3(.88,.97,1.08),fract(k.y*7.3)),.8);
        tone=mix(tone,vec3(.20,.26,.10)*(.6+.7*rough_),smoothstep(.55,.8,cloudy+.25*N.y)*.55);H+=(joint*.022+rough_*.006)*fine;
      }else if(stuff==${SHINGLE}.){vec2 p=round_?vec2(atan(q.x,q.z)*.42,q.y):at;float row=floor(p.y/.105), up=fract(p.y/.105);p.x+=mod(row,2.)*.055+hash(vec2(row,4.))*.03;float n=floor(p.x/.11), id=hash(vec2(row,n));
        float gap=smoothstep(.050,.044,abs(fract(p.x/.11)-.5)*.11), lip=smoothstep(0.,.14,up);
        tone*=mix(.8,(.58+.62*id)*mix(.35,1.,gap)*mix(.30,1.,lip)*(.75+.4*mix(.5,vnoise(vec2(p.x*60.,p.y*6.)),fine)),.2+.8*close);H+=((1.-up)*.020+gap*.012)*fine;
      }else if(stuff==${ROCK}.){
        H+=granite(q,N.y,fine,close,tone);
      }else if(stuff==${METAL}.){tone*=.72+.4*cloudy;rough=.3;shine=.9;H+=vnoise(at*26.)*.002*fine;}
      else if(vPart!=${CLOTH}.){float k=mix(.5,vnoise(q.xy*17.+q.z*13.)*.6+vnoise(q.xz*41.+q.y*23.)*.4,close);tone*=.84+.24*k;H+=k*.008*fine;}
      if(vPart==${CLOTH}.){float weave=sin(q.x*260.)*sin(q.y*260.);tone*=(.93+.07*weave*fine)*(.86+.2*vnoise(q.xy*vec2(5.,1.7)+q.z));H=0.;}
      // The relief turns the surface.
      vec3 dx=dFdx(vW),dy=dFdy(vW),r1=cross(dy,N),r2=cross(N,dx);float det=dot(dx,r1);
      vec3 g=sign(det)*(dFdx(H)*r1+dFdy(H)*r2);N=normalize(abs(det)*N-clamp(g,-abs(det)*.9,abs(det)*.9));
      if(dot(N,V)<0.&&vPart==${CLOTH}.)N=-N;

      float high=vW.y-landAt(vW.xz).r, sun=sunOn(vW+N*.04+toSun*(vPart==${CLOTH}.?.22:.05)), open=mix(.42,1.,smoothstep(-.02,.5,high))*(.8+.2*N.y);
      // Asleep: rime on everything, snow where it can lie, no fire inside.
      float flakes=vnoise(vW.xz*7.+vW.y*3.), rime=(1.-vOn)*(vPart==${CLOTH}.?.22:.24+.34*smoothstep(.35,.75,vnoise(q.xy*5.+q.z*4.)));
      vec3 c=mix(mix(tone*.8,vec3(dot(tone,vec3(.3,.6,.1)))*vec3(.62,.70,.80),.45),tone,vOn);
      c=mix(c,snow*.8,rime*.62);
      float cover=smoothstep(.42,.78,normalize(vN).y+(flakes-.5)*.5)*mix(1.,.0,smoothstep(.0,.9,vOn+.35*flakes*vOn));
      cover=max(cover,smoothstep(.17,.03,high+(flakes-.5)*.16)*mix(1.,.55,vOn)*step(1.,stuff));
      if(vPart==${CLOTH}.)cover=0.;
      if(vPart==${CAP}.)cover=1.;
      c=mix(c,snow*(.9+.12*flakes),cover); shine*=1.-cover;
      float lit_=max(dot(N,toSun),0.);
      if(vPart==${CLOTH}.)lit_=max(lit_,.55*max(-dot(N,toSun),0.)+.12);
      if(cover>0.)lit_=mix(lit_,(lit_+.18)/1.18,cover);
      vec3 half_=normalize(V+toSun);float edge_=pow(1.-max(dot(N,V),0.),4.);
      vec3 light=c*(fireOn(vW,N)+sunColour*lit_*sun+(skyLight*(.55+.38*N.y)+vec3(.10,.085,.06)*sunColour*max(-N.y+.3,0.))*open
        // The sunlit ground shines back at the walls, brightest from snow.
        +sunColour*mix(vec3(.045,.05,.022),snow*.24,smoothstep(8.5,12.,vW.y))*(.62-.38*N.y)*mix(.45,1.,sun)*open);
      vec3 mirror=air(reflect(-V,N));
      vec3 glint=sunColour*pow(max(dot(N,half_),0.),mix(90.,14.,rough))*lit_*sun;
      light=stuff==${METAL}.?mix(light,mix(vec3(.04),c,1.-cover)*(mirror*1.1+glint*3.)*open+light*.35,shine*.8):light+glint*shine*.6+mirror*edge_*.10*open;
      if(vGlow>.5){
        // A pane with the sky in it; awake, a room full of lamplight.
        float deep=vnoise(q.xy*vec2(9.,6.)+q.z*8.);
        vec3 pane=mix(vec3(.025,.035,.05),mirror,.18+.6*edge_)+snow*.25*rime;
        float flicker=.94+.06*sin(time*7.3+vW.x*9.)*sin(time*4.1+vW.z*5.);
        vec3 warm=mix(lamp,vec3(1.,.80,.42),.45*deep+.15)*(1.05+1.1*deep+.35*max(dot(N,V),0.))*flicker;
        // Window bars, and a frame of wood around them.
        vec3 in_=1.-flat_, rim=s*.5-abs(q); float bar=9.;
        if(!round_&&s.x>0.&&dot(in_*step(.1,s),vec3(1.))>1.5){vec3 r=rim*in_+flat_*9., b=abs(q)*in_+flat_*9.+step(s,vec3(.2))*9.;
          bar=min(min(r.x,min(r.y,r.z))-.022,min(b.x,min(b.y,b.z))-.011);}
        float wood_=smoothstep(dot_*.7,-dot_*.7,bar);
        vec3 beam_=mix(vec3(.16,.085,.045),vec3(.42,.46,.5),rime)*(sunColour*lit_*sun+skyLight*.6*open);
        light=mix(mix(pane,warm*(.72+.28*smoothstep(0.,.05,bar)),vOn),beam_+warm*.05*vOn,wood_);}
      gl_FragColor=vec4(withHaze(light,vW,cameraPosition),clamp(alpha+(grain-.5)*.24*step(.01,alpha)*step(alpha,.99),0.,1.));
      }
      #include <colorspace_fragment>
      }`,
  });
  // Smoke and what glows throw no shadow.
  material.userData.cut = "varying float vSmoke; flat varying float vGlow; void main(){if(vGlow>.5)discard;gl_FragColor=vec4(1.);}";
  const things = [], smoke = material.clone();
  Object.assign(smoke, { uniforms: shared, transparent: true, depthWrite: false, alphaToCoverage: false });
  const meshes = (shape, places) => {
    const made = [], order = new THREE.InstancedBufferAttribute(new Float32Array(places.map((p) => p.number)), 1);
    // Smoke is drawn after everything else, as it lets it through.
    for (const airy of [false, true]) {
      const which = shape.part.flatMap((p, i) => ((p === SMOKE) === airy ? [i] : []));
      if (!which.length) continue;
      const geometry = new THREE.BufferGeometry();
      const give = (key, list, size) => geometry.setAttribute(key, new THREE.BufferAttribute(new Float32Array(which.flatMap((i) => list.slice(i * size, (i + 1) * size))), size));
      give("position", shape.at, 3);
      give("normal", shape.normal, 3);
      give("tone", shape.tone, 3);
      give("part", shape.part, 1);
      give("pivot", shape.pivot, 3);
      give("inside", shape.inside, 4);
      give("size", shape.size, 4);
      geometry.setAttribute("order", order);
      const all = new THREE.InstancedMesh(geometry, airy ? smoke : material, places.length);
      places.forEach((p, i) => all.setMatrixAt(i, p.matrix));
      all.frustumCulled = false;
      all.userData.casts = !airy;
      if (airy) all.renderOrder = 3;
      made.push(all);
    }
    return made;
  };
  for (const [name, places] of groups) things.push(...meshes(BUILDINGS[name](), places));
  // The same materials for whatever else is built: a single thing, always awake.
  const make = (build) => { const shape = new Shape(); build(shape); return meshes(shape, [{ matrix: new THREE.Matrix4(), number: -99 }])[0]; };
  make.many = (build, places) => { const shape = new Shape(); build(shape); return meshes(shape, places.map((matrix) => ({ matrix, number: -99 })))[0]; };
  make.tones = TONES;
  return { things, tops, make };
}

// The type that was found, on a board above the station Nik has reached.
export function typeBoard(THREE, shared) {
  const canvas = document.createElement("canvas"), pen = canvas.getContext("2d");
  canvas.width = 1024;
  canvas.height = 160;
  const texture = new THREE.CanvasTexture(canvas);
  texture.anisotropy = 4;
  const board = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), new THREE.ShaderMaterial({
    uniforms: { ...shared, since: { value: 9 }, words: { value: texture }, place: { value: new THREE.Vector3() }, wide: { value: 0.5 }, clear: { value: 1 } }, transparent: true,
    vertexShader: `uniform vec3 place; uniform float since,wide; varying vec2 vUv; varying float vD;
      void main(){float k=smoothstep(.15,.6,since);k*=1.+.25*sin(k*3.14159);
      vec4 v=viewMatrix*vec4(place+vec3(0.,.12*k,0.),1.);vD=-v.z;v.xy+=position.xy*vec2(6.4*wide,1.)*.52*k;
      vUv=vec2(.5+position.x*wide,uv.y);gl_Position=projectionMatrix*v;
      vec4 nearer=projectionMatrix*vec4(v.xy,min(v.z+1.6,-.2),1.);gl_Position.z=nearer.z/nearer.w*gl_Position.w;}`,
    fragmentShader: `uniform sampler2D words; uniform float clear; varying vec2 vUv; varying float vD;
      void main(){vec4 c=texture2D(words,vUv);c.rgb/=max(c.a,.001);gl_FragColor=vec4(pow(c.rgb,vec3(2.2)),c.a*clear*(1.-smoothstep(28.,45.,vD)));
      #include <colorspace_fragment>
      }`,
  }));
  board.frustumCulled = false;
  board.renderOrder = 2;
  board.visible = false;
  const sign = new THREE.Vector3(), nik = new THREE.Vector3();
  return {
    board,
    age(dt) { board.material.uniforms.since.value += dt; },
    // Never in front of the squirrel: it clears away while it would cover him.
    yield(dt, camera, him, jump) {
      if (!board.visible) return;
      const { place, wide, clear } = board.material.uniforms;
      sign.copy(place.value).applyMatrix4(camera.matrixWorldInverse);
      nik.copy(him).applyMatrix4(camera.matrixWorldInverse);
      const side = Math.abs(sign.x / sign.z - nik.x / nik.z) * -nik.z, high = Math.abs(sign.y / sign.z - nik.y / nik.z) * -nik.z;
      const covers = sign.z - 0.2 > nik.z - 1.6 && side < (1.7 * wide.value * nik.z) / sign.z + 0.6 && high < (0.26 * nik.z) / sign.z + 0.75;
      clear.value += ((covers ? 0 : 1) - clear.value) * (jump ? 1 : 1 - Math.exp(-dt * 12));
    },
    show(text, place) {
      board.material.uniforms.since.value = 0;
      board.visible = Boolean(text);
      if (!text) return;
      pen.clearRect(0, 0, 1024, 160);
      let size = 92;
      const font = () => (pen.font = `600 ${size}px ui-monospace, "SF Mono", Menlo, Consolas, monospace`);
      font();
      while (pen.measureText(text).width > 900 && size > 30) { size -= 4; font(); }
      const w = Math.max(200, pen.measureText(text).width + 90);
      pen.fillStyle = "#3a2114";
      pen.beginPath(); pen.roundRect(512 - w / 2, 6, w, 148, 26); pen.fill();
      pen.fillStyle = "#8a5430";
      pen.beginPath(); pen.roundRect(512 - w / 2 + 9, 15, w - 18, 130, 19); pen.fill();
      pen.fillStyle = "#fff3dc";
      pen.textAlign = "center";
      pen.textBaseline = "middle";
      pen.fillText(text, 512, 84);
      board.material.uniforms.wide.value = w / 1024;
      board.material.uniforms.place.value.set(...place);
      texture.needsUpdate = true;
    },
  };
}
