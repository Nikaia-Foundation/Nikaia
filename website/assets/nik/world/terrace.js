// A large program lies on a hillside. The machines of one row stand on a level
// terrace, and where nothing stands between two rows the ground is a ramp that
// the tracks go down. The functions beside the main one have terraces of their
// own; between them the ground is steep.
import { LEVEL } from "./terrain.js";

// How steep a ramp is, how much longer than on the level, how
// narrow a gap may be to become one, and how long it is at least.
const STEEP = 1.3, LONGER = 1.7, SHORTEST = .1, LEAST = 1.5;
// What belongs to a terrace beyond the machines, in the world.
export const RIM = { west: 2.8, east: .6, north: .9, south: .9 };

/** What stands on level ground in a function: pieces [from, to] of its depth. */
function level(net) {
  const taken = [[-9, .4], [net.gate[1] - 1.7, net.gate[1] + 1.9], [net.h - .4, net.h + 9]];
  for (const s of net.slots) taken.push([s.z - 1.45, s.z + 1]);
  for (const y of net.yards) taken.push([y.z - .7, y.z + (y.lists.length - 1) * y.step + .95]);
  for (const t of net.tracks) for (let i = 1; i < t.pts.length; i++) {
    const [a, b] = [t.pts[i - 1], t.pts[i]];
    if (Math.abs(a[0] - b[0]) > .05) taken.push([Math.min(a[1], b[1]) - .42, Math.max(a[1], b[1]) + .42]);
  }
  taken.sort((a, b) => a[0] - b[0]);
  const out = [];
  for (const [a, b] of taken) if (out.length && a <= out.at(-1)[1] + SHORTEST) out.at(-1)[1] = Math.max(out.at(-1)[1], b); else out.push([a, b]);
  return out;
}

/** The side view of a function: [place in it, place on the land, height] from
    north to south, and the ways between the three. On the level it is a line. */
export function profile(net, scale, hilly) {
  const line = [[-1e3, -1e3 * scale, 0]], step = (z, more = 1, down = 0) => { const [a, b, y] = line.at(-1); line.push([z, b + (z - a) * scale * more, y - down]); };
  if (hilly) {
    const held = level(net);
    for (let i = 1; i < held.length; i++) {
      const a = held[i - 1][1], l = held[i][0] - a, more = Math.max(LONGER, LEAST / l / scale), down = l * scale * more * STEEP;
      step(a);
      // Round at both ends, so that nothing tips over an edge.
      for (const [k, part] of [[.14, .05], [.3, .12], [.7, .66], [.86, .12], [1, .05]]) step(a + l * k, more, down * part);
    }
  }
  step(net.h + 1e3);
  const foot = line.at(-1)[2]; for (const p of line) p[2] -= foot;
  const between = (from, to) => (v) => { let a = 0, b = line.length - 1; while (b - a > 1) { const m = (a + b) >> 1; if (line[m][from] <= v) a = m; else b = m; } const p = line[a], q = line[b]; return p[to] + (q[to] - p[to]) * (v - p[from]) / (q[from] - p[from]); };
  return { line, to: between(0, 1), back: between(1, 0), y: between(0, 2), bends: line.slice(1, -1).map((p) => p[0]) };
}

/** Cuts a way through a function where the ground under it bends. */
export function bent(net, pts) {
  const bends = net.bends; if (!bends?.length) return pts;
  const out = [pts[0]];
  for (let i = 1; i < pts.length; i++) {
    const [ax, az] = pts[i - 1], [bx, bz] = pts[i], cuts = bends.filter((z) => (z - az) * (z - bz) < -1e-6);
    if (bz < az) cuts.reverse();
    for (const z of cuts) out.push([ax + (bx - ax) * (z - az) / (bz - az), z]);
    out.push(pts[i]);
  }
  return out;
}

const down = ({ line }, z) => { let a = 0, b = line.length - 1; if (z <= line[0][0]) return line[0][1]; if (z >= line[b][0]) return line[b][1]; while (b - a > 1) { const m = (a + b) >> 1; if (line[m][0] <= z) a = m; else b = m; } const p = line[a], q = line[b]; return p[1] + (q[1] - p[1]) * (z - p[0]) / (q[0] - p[0]); };
const off = (d, x, z) => Math.hypot(Math.max(0, d.x0 - x, x - d.x1), Math.max(0, d.z0 - z, z - d.z1));

/** The terrace a place lies on, or nothing. */
export const deckAt = (decks, x, z, room = 0) => decks.find((d) => x >= d.x0 - room && x <= d.x1 + room && z >= d.z0 - room && z <= d.z1 + room);
/** How high the hillside is at a place, over the plain. */
export function rise(decks, x, z) {
  let sum = 0, all = 0;
  for (const d of decks) { const o = off(d, x, z); if (!o) return down(d, z); const w = 1 / o ** 3; sum += w * down(d, z); all += w; }
  return all ? sum / all : 0;
}
/** The lowest place of a terrace within `room` of here: what lies under it stays under it. */
export const under = (d, z, room) => Math.min(down(d, z - room), down(d, z + room));

/** The ground of the terraces, exact where the coarse land is not: a sheet for each, its edge turned down. */
export function sheets(THREE, decks, light) {
  const position = [], normal = [], lit = [], index = [];
  for (const d of decks) {
    const zs = [d.z0], WIDE = 1.6, SKIRT = [[-1.1, -2.6], [-.45, -.75], [0, 0]];
    for (const [z] of d.line) if (z > d.z0 + .02 && z < d.z1 - .02) zs.push(z);
    zs.push(d.z1);
    const fine = zs.flatMap((z, i) => { if (!i) return [z]; const l = z - zs[i - 1], n = Math.max(1, Math.ceil(l / WIDE)); return Array.from({ length: n }, (_, k) => zs[i - 1] + l * (k + 1) / n); });
    const n = Math.max(2, Math.ceil((d.x1 - d.x0) / WIDE)), across = [...SKIRT.map(([o, y]) => [d.x0 + o, y]), ...Array.from({ length: n - 1 }, (_, i) => [d.x0 + (d.x1 - d.x0) * (i + 1) / n, 0]), ...SKIRT.toReversed().map(([o, y]) => [d.x1 - o, y])];
    const rows = [...SKIRT.map(([o, y]) => [d.z0 + o, y]).slice(0, 2), ...fine.map((z) => [z, 0]), ...SKIRT.toReversed().slice(1).map(([o, y]) => [d.z1 - o, y])], first = position.length / 3, W = across.length;
    // The edge is not cut with a knife.
    const rough = (x, z) => .35 * Math.sin(x * 1.7 + z * .9) + .25 * Math.sin(z * 2.3 - x * .6);
    for (const [z, a] of rows) for (const [x, b] of across) {
      const low = Math.min(a, b), k = low < 0 ? rough(x, z) : 0;
      const slope = low < 0 ? 0 : (down(d, z - .3) - down(d, z + .3)) / .6, sx = b < 0 ? (x < d.x0 ? -1.6 : 1.6) : 0, sz = a < 0 ? (z < d.z0 ? -1.6 : 1.6) : slope, l = Math.hypot(sx, 1, sz);
      position.push(x + (b < 0 ? k * .6 : 0), LEVEL + down(d, z) + low * (1 + .3 * k), z + (a < 0 ? k * .6 : 0)); normal.push(sx / l, 1 / l, sz / l); lit.push(...light(x, z));
    }
    for (let j = 1; j < rows.length; j++) for (let i = 1; i < W; i++) { const a = first + (j - 1) * W + i - 1, c = a + W; index.push(a, c, a + 1, a + 1, c, c + 1); }
  }
  const geometry = new THREE.BufferGeometry(), set = (name, list, size) => geometry.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list), size));
  set("position", position, 3); set("normal", normal, 3); set("light", lit, 2);
  geometry.setIndex(new THREE.BufferAttribute(new Uint32Array(index), 1));
  return geometry;
}
