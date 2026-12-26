// Nik's way through the mountains, in the order in which the checker enters
// the expressions.
//
// The rule: uphill Nik walks, because a flying squirrel only glides down.
// A short way down he walks too. From a point high above the next goal he
// glides, straight there when it lies lower, otherwise to the foot of the
// ridge that leads up to it.

const SMALL_DROP = 3.4;

export function plan(map, field) {
  const { heightAt } = field;
  const legs = [];
  const points = (list) => {
    const pts = [];
    for (let i = 1; i < list.length; i++) {
      const [ax, az] = list[i - 1], [bx, bz] = list[i];
      const steps = Math.max(1, Math.ceil(Math.hypot(bx - ax, bz - az) / 0.35));
      for (let k = i === 1 ? 0 : 1; k <= steps; k++) pts.push([ax + ((bx - ax) * k) / steps, 0, az + ((bz - az) * k) / steps]);
    }
    // Round off the bends.
    for (let round = 0; round < 6; round++) {
      for (let i = 1; i < pts.length - 1; i++) {
        pts[i][0] = (pts[i - 1][0] + 2 * pts[i][0] + pts[i + 1][0]) / 4;
        pts[i][2] = (pts[i - 1][2] + 2 * pts[i][2] + pts[i + 1][2]) / 4;
      }
    }
    for (const p of pts) p[1] = heightAt(p[0], p[2]);
    return pts;
  };
  const add = (kind, pts, to) => {
    const along = [0];
    for (let i = 1; i < pts.length; i++) along.push(along[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1], pts[i][2] - pts[i - 1][2]));
    legs.push({ kind, pts, along, length: along.at(-1), to });
  };
  const ground = (p) => [p.x, heightAt(p.x, p.z), p.z];
  const glide = (a, b) => {
    const from = ground(a), to = ground(b), dx = to[0] - from[0], dz = to[2] - from[2], flat = Math.hypot(dx, dz);
    if (from[1] - to[1] < Math.max(1.2, flat * 0.07)) return null;
    for (const bend of [0.12, -0.12, 0.3, -0.3, 0.5, -0.5]) {
      const pts = [];
      let clear = true;
      const steps = Math.ceil(flat / 0.4);
      for (let k = 0; k <= steps && clear; k++) {
        const t = k / steps, side = bend * 4 * t * (1 - t) * 0.5;
        const x = from[0] + dx * t - dz * side, z = from[2] + dz * t + dx * side;
        const y = from[1] + (to[1] - from[1]) * (0.72 * t + 0.28 * t * t * t);
        if (t > 0.12 && t < 0.93 && y < heightAt(x, z) + 1.1) clear = false;
        pts.push([x, Math.max(y, heightAt(x, z)), z]);
      }
      if (clear) return pts;
    }
    return null;
  };
  const walkTo = (node, to) => add("walk", points(node.ridge.map(([x, z]) => [x, z])), to);
  const climb = (from, node) => {
    // Up the ridges from an expression that holds `node`.
    const chain = [];
    for (let n = node; n !== from; n = n.parent) chain.unshift(n);
    chain.forEach((n) => walkTo(n, n === node ? node : null));
  };
  const down = (at, goal) => {
    const drop = heightAt(at.x, at.z) - heightAt(goal.x, goal.z);
    if (drop > SMALL_DROP) {
      const path = glide(at, goal);
      if (path) {
        add("glide", path, null);
        return;
      }
    }
    for (let n = at; n !== goal; n = n.parent) add("walk", points([...n.ridge].reverse().map(([x, z]) => [x, z])), null);
  };

  let here = map.feet[map.order[0].fn];
  const start = here;
  const holds = (a, b) => {
    for (let n = b; n; n = n.parent) if (n === a) return true;
    return false;
  };
  for (const node of map.order) {
    const before = legs.length;
    if (holds(here, node)) climb(here, node);
    else {
      const drop = heightAt(here.x, here.z) - heightAt(node.x, node.z);
      const direct = drop > SMALL_DROP * 0.6 ? glide(here, node) : null;
      if (direct) add("glide", direct, node);
      else if (here.fn !== node.fn) {
        const foot = map.feet[node.fn];
        const path = glide(here, foot);
        if (path) add("glide", path, null);
        else {
          down(here, map.feet[here.fn]);
          add("walk", points([[map.feet[here.fn].x, map.feet[here.fn].z], [0, 0], [foot.x, foot.z]]), null);
        }
        climb(foot, node);
      } else {
        let shared = here;
        while (!holds(shared, node)) shared = shared.parent;
        down(here, shared);
        climb(shared, node);
      }
    }
    // Back down at an expression that holds the last one: the way ends there too.
    if (legs.length === before) add("walk", [ground(node), ground(node)], node);
    else legs.at(-1).to = node;
    here = node;
  }
  const last = map.feet[here.fn];
  const home = glide(here, start);
  if (home) add("glide", home, null);
  else {
    down(here, last);
    add("walk", points([[last.x, last.z], [0, 0], [start.x, start.z]]), null);
  }
  return legs;
}
