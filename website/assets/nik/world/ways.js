// Ways over the networks: which track leads from one machine to the next, and a
// line in the world one can ride along.
import { rounded, LEVEL } from "./plant.js";
import { SCALE } from "./network.js";
import { bent } from "./terrace.js";
const JUMP = { return: 1, end: 1, break: 1, continue: 1 };

/** The tracks of one network as a graph; they are only ridden the way they point. */
export function ways(net) {
  const spots = new Map(), key = (x, z) => `${Math.round(x * 20)},${Math.round(z * 20)}`;
  const spot = (x, z) => { const k = key(x, z); let v = spots.get(k); if (!v) spots.set(k, (v = { k, x, z, out: [] })); return v; };
  const link = (a, b, pts) => { let l = 0; for (let i = 1; i < pts.length; i++) l += Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]); if (a !== b) a.out.push({ to: b, l, pts }); };
  const plain = net.tracks.filter((t) => !JUMP[t.kind]), on = [];
  for (const s of net.slots) on.push([s.x, s.z]);
  for (const t of net.tracks) for (const p of JUMP[t.kind] ? [t.pts[0], t.pts[t.pts.length - 1]] : t.pts) on.push(p);
  for (const t of plain) for (let i = 1; i < t.pts.length; i++) {
    const [ax, az] = t.pts[i - 1], [bx, bz] = t.pts[i], l = Math.hypot(bx - ax, bz - az); if (l < 0.02) { link(spot(ax, az), spot(bx, bz), [[ax, az], [bx, bz]]); continue; }
    const cut = on.map(([x, z]) => { const k = ((x - ax) * (bx - ax) + (z - az) * (bz - az)) / l; return k > -0.03 && k < l + 0.03 && Math.abs((x - ax) * (bz - az) - (z - az) * (bx - ax)) / l < 0.06 ? [k, x, z] : null; }).filter(Boolean);
    cut.push([0, ax, az], [l, bx, bz]); cut.sort((a, b) => a[0] - b[0]);
    for (let j = 1; j < cut.length; j++) link(spot(cut[j - 1][1], cut[j - 1][2]), spot(cut[j][1], cut[j][2]), [cut[j - 1].slice(1), cut[j].slice(1)]);
  }
  for (const t of net.tracks) if (JUMP[t.kind]) link(spot(...t.pts[0]), spot(...t.pts[t.pts.length - 1]), t.pts);
  // A return in the midst of a station starts beside its machine.
  for (const s of net.slots) if (s.is === "leave" || s.is === "points") for (const t of net.tracks) if (JUMP[t.kind] && Math.abs(t.pts[0][0] - s.x) < 0.02 && t.pts[0][1] > s.z + 0.1 && t.pts[0][1] < s.z + 2) link(spot(s.x, s.z), spot(...t.pts[0]), [[s.x, s.z], t.pts[0]]);
  const known = new Map();
  return (from, to) => {
    const name = key(...from) + ">" + key(...to); if (known.has(name)) return known.get(name);
    const a = spots.get(key(...from)), goal = spots.get(key(...to)); let line = null;
    if (a && goal) {
      const far = new Map([[a, 0]]), came = new Map(), heap = [[0, a]], done = new Set();
      while (heap.length) {
        let k = 0; for (let i = 1; i < heap.length; i++) if (heap[i][0] < heap[k][0]) k = i;
        const [d, v] = heap[k]; heap[k] = heap[heap.length - 1]; heap.pop();
        if (done.has(v)) continue; done.add(v); if (v === goal) break;
        for (const e of v.out) { const n = d + e.l; if (n < (far.get(e.to) ?? 1e9)) { far.set(e.to, n); came.set(e.to, [v, e]); heap.push([n, e.to]); } }
      }
      if (a === goal) line = [from, to];
      else if (came.has(goal)) { const legs = []; for (let v = goal; v !== a; v = came.get(v)[0]) legs.unshift(came.get(v)[1].pts); line = [legs[0][0]]; for (const l of legs) for (const p of l.slice(1)) { const q = line[line.length - 1]; if (Math.hypot(p[0] - q[0], p[1] - q[1]) > 0.02) line.push(p); } }
    }
    known.set(name, line); return line;
  };
}

/** A line through the world with its length; it grows at its end. */
export class Line {
  constructor(first) { this.p = [first]; this.l = [0]; }
  get long() { return this.l[this.l.length - 1]; }
  get last() { return this.p[this.p.length - 1]; }
  add(p) { const q = this.last, d = Math.hypot(p.x - q.x, p.y - q.y, p.z - q.z); if (d > 1e-4) { this.p.push(p); this.l.push(this.long + d); } return this; }
  addAll(list) { for (const p of list) this.add(p); return this; }
  at(s, out) {
    const { p, l } = this, n = p.length;
    if (n < 2) return out.copy(p[0]);
    let a = 0, b = n - 1; while (b - a > 1) { const m = (a + b) >> 1; if (l[m] <= s) a = m; else b = m; }
    return out.lerpVectors(p[a], p[b], (s - l[a]) / (l[b] - l[a] || 1));
  }
  /** Where along the line it comes closest to a place. */
  near(x, z, from = 0) {
    let best = 1e9, s = 0;
    for (let i = 1; i < this.p.length; i++) {
      if (this.l[i] < from) continue;
      const a = this.p[i - 1], b = this.p[i], dx = b.x - a.x, dz = b.z - a.z, L = dx * dx + dz * dz, k = L ? Math.min(1, Math.max(0, ((x - a.x) * dx + (z - a.z) * dz) / L)) : 0;
      const d = Math.hypot(a.x + dx * k - x, a.z + dz * k - z), q = this.l[i - 1] + (this.l[i] - this.l[i - 1]) * k;
      if (q >= from && d < best - 0.01) { best = d; s = q; }
    }
    return s;
  }
  cut(s0, s1, make) { const out = [this.at(s0, make())]; for (let i = 0; i < this.p.length; i++) if (this.l[i] > s0 + 1e-3 && this.l[i] < s1 - 1e-3) out.push(this.p[i]); if (s1 > s0) out.push(this.at(s1, make())); return out; }
}
export const inWorld = (THREE, net, pts, y = 0.05, r = 0.5) => bent(net, pts.length > 2 ? rounded(pts, r) : pts).map(([x, z]) => { const [X, Z] = net.at(x, z); return new THREE.Vector3(X, LEVEL + net.y(z) + y, Z); });
