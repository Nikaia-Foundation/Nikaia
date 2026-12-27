// Plain shapes, collected into one mesh: every part of the room is one of
// these, with its colour and the kind of stuff it is made of.
const { sin, cos, PI, max, min, hypot } = Math;

/** A box with soft edges. */
export function box(w, h, d, r = 0.03) {
  const half = [w / 2, h / 2, d / 2], e = min(r, ...half), p = [], n = [], i = [];
  const steps = (s) => [-s, -s + e * 0.32, -s + e, s - e, s - e * 0.32, s];
  for (let axis = 0; axis < 3; axis++) for (const side of [-1, 1]) {
    const u = (axis + 1) % 3, v = (axis + 2) % 3, from = p.length / 3;
    for (const a of steps(half[u])) for (const b of steps(half[v])) {
      const at = [0, 0, 0], inner = [0, 0, 0];
      at[axis] = side * half[axis]; at[u] = a; at[v] = b;
      for (let k = 0; k < 3; k++) inner[k] = max(-half[k] + e, min(half[k] - e, at[k]));
      const o = at.map((x, k) => x - inner[k]), l = hypot(...o) || 1;
      for (let k = 0; k < 3; k++) { p.push(inner[k] + o[k] / l * e); n.push(o[k] / l); }
    }
    for (let a = 0; a < 5; a++) for (let b = 0; b < 5; b++) {
      const k = from + a * 6 + b, q = [k, k + 6, k + 1, k + 6, k + 7, k + 1];
      i.push(...(side > 0 ? q : q.reverse()));
    }
  }
  return { p, n, i };
}

/** A surface from a function of two numbers; its normals are measured. */
export function sheet(at, nu, nv) {
  const p = [], n = [], i = [], s = 1e-3;
  for (let a = 0; a <= nu; a++) for (let b = 0; b <= nv; b++) {
    const u = a / nu, v = b / nv, u0 = u < 0.5 ? u : u - s, v0 = v < 0.5 ? v : v - s;
    const o = at(u, v), q = at(u0, v0), x = at(u0 + s, v0).map((c, k) => c - q[k]), y = at(u0, v0 + s).map((c, k) => c - q[k]);
    const m = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]], l = hypot(...m) || 1;
    p.push(...o); n.push(...m.map((c) => c / l));
    if (a < nu && b < nv) { const k = a * (nv + 1) + b, r = k + nv + 1; i.push(k, r, k + 1, r, r + 1, k + 1); }
  }
  return { p, n, i };
}

/** A profile of [radius, height] points, bottom to top, turned round. */
export function lathe(points, seg = 20) {
  const m = points.length - 1, p = [], n = [], i = [];
  points.forEach(([r, y], a) => {
    const b = points[max(0, a - 1)], c = points[min(m, a + 1)], dr = c[0] - b[0], dy = c[1] - b[1], l = hypot(dr, dy) || 1;
    for (let s = 0; s <= seg; s++) {
      const t = s / seg * 2 * PI;
      p.push(cos(t) * r, y, sin(t) * r); n.push(cos(t) * dy / l, -dr / l, sin(t) * dy / l);
      if (a < m && s < seg) { const k = a * (seg + 1) + s, q = k + seg + 1; i.push(k, q, k + 1, q, q + 1, k + 1); }
    }
  });
  return { p, n, i };
}
export const ball = (r = 1, seg = 14) => lathe(Array.from({ length: seg + 1 }, (_, k) => [sin(k / seg * PI) * r, -cos(k / seg * PI) * r]), seg + 4);

/** A tube along a line; `thick(u)` is its radius there. */
export function tube(line, thick, n = 24, seg = 10, flat = 1) {
  const p = [], nn = [], ix = [], s = 1e-3;
  let side = null;
  for (let a = 0; a <= n; a++) {
    const u = a / n, o = line(u), e = u > 0.5 ? line(u - s).map((c, k) => o[k] - c) : line(u + s).map((c, k) => c - o[k]), l = hypot(...e) || 1, t = e.map((c) => c / l);
    side ??= Math.abs(t[1]) > 0.8 ? [1, 0, 0] : [0, 1, 0];
    const d = side[0] * t[0] + side[1] * t[1] + side[2] * t[2];
    side = side.map((c, k) => c - d * t[k]);
    const w = hypot(...side) || 1;
    side = side.map((c) => c / w);
    const up = [t[1] * side[2] - t[2] * side[1], t[2] * side[0] - t[0] * side[2], t[0] * side[1] - t[1] * side[0]], r = thick(u);
    for (let b = 0; b <= seg; b++) {
      const q = b / seg * 2 * PI, c = cos(q), f = sin(q);
      const m = side.map((x, k) => x * c + up[k] * f);
      for (let k = 0; k < 3; k++) { p.push(o[k] + (side[k] * c + up[k] * f * flat) * r); nn.push(m[k]); }
      if (a < n && b < seg) { const k = a * (seg + 1) + b, z = k + seg + 1; ix.push(k, k + 1, z, z, k + 1, z + 1); }
    }
  }
  return { p, n: nn, i: ix };
}

/** Takes shapes and hands back one geometry. */
export function clay(THREE) {
  const p = [], n = [], c = [], l = [], k = [], ix = [];
  const q = new THREE.Quaternion(), one = new THREE.Quaternion(), v = new THREE.Vector3(), colour = new THREE.Color();
  const axes = [new THREE.Vector3(1, 0, 0), new THREE.Vector3(0, 1, 0), new THREE.Vector3(0, 0, 1)];
  return {
    add(shape, { at = [0, 0, 0], turn = [0, 0, 0], size = 1, color = 0xffffff, kind = 0, seed = 0 } = {}) {
      const s = typeof size === "number" ? [size, size, size] : size, from = p.length / 3;
      q.set(0, 0, 0, 1);
      for (const a of [1, 0, 2]) q.multiply(one.setFromAxisAngle(axes[a], turn[a]));
      colour.set(color);
      for (let i = 0; i < shape.p.length; i += 3) {
        const x = shape.p[i] * s[0], y = shape.p[i + 1] * s[1], z = shape.p[i + 2] * s[2];
        v.set(x, y, z).applyQuaternion(q);
        p.push(v.x + at[0], v.y + at[1], v.z + at[2]);
        l.push(x, y, z);
        v.set(shape.n[i] / s[0], shape.n[i + 1] / s[1], shape.n[i + 2] / s[2]).normalize().applyQuaternion(q);
        n.push(v.x, v.y, v.z);
        c.push(colour.r, colour.g, colour.b);
        k.push(kind, seed);
      }
      for (const i of shape.i) ix.push(i + from);
      return this;
    },
    done() {
      const g = new THREE.BufferGeometry(), put = (name, list, w) => g.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list), w));
      put("position", p, 3); put("normal", n, 3); put("tone", c, 3); put("loc", l, 3); put("kind", k, 2);
      g.setIndex(ix);
      return g;
    },
  };
}
