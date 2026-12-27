// The openings: every type has one outline. The gate where a call lands has
// the outline cut out of its stone; the hoop at the start of the call has the
// same one as a ring of gold.
export function shapes(THREE) {
  const box = (x, y, w, h, r) => { const a = Math.abs(x) - w + r, b = Math.abs(y) - h + r; return Math.hypot(Math.max(a, 0), Math.max(b, 0)) + Math.min(0, Math.max(a, b)) - r; };
  const ball = (x, y, cx, cy, r) => Math.hypot(x - cx, y - cy) - r;
  const rod = (x, y, bx, by, r) => { const t = Math.min(1, Math.max(0, (x * bx + y * by) / (bx * bx + by * by))); return Math.hypot(x - bx * t, y - by * t) - r; };
  // One unit is half a block of a caterpillar.
  const FORM = {
    // a caterpillar from the front: head, feelers, feet
    list: (x, y) => Math.min(box(x, y, 1.12, 1.12, 0.34), rod(x, y, 0.78, 2.0, 0.13), rod(x, y, -0.78, 2.0, 0.13), ball(x, y, 0.8, 2.05, 0.3), ball(x, y, -0.8, 2.05, 0.3), ball(x, y, 0.62, -1.12, 0.36), ball(x, y, -0.62, -1.12, 0.36)),
    number: (x, y) => ball(x, y, 0, 0.1, 1.42),
    letter: (x, y) => box(x, y, 1.12, 1.12, 0.3),
    yes: (x, y) => Math.max(-y - 0.95, Math.abs(x) * 0.87 + y * 0.5 - 0.8),
  };
  const N = 200;
  const outline = (form) => Array.from({ length: N }, (_, i) => {
    const a = (i / N) * Math.PI * 2, s = Math.sin(a), c = Math.cos(a);
    let r = 3;
    while (r > 0.3 && form(s * r, c * r) > 0) r -= 0.01;
    return [s * r, c * r];
  });
  const lines = Object.fromEntries(Object.entries(FORM).map(([k, f]) => [k, outline(f)]));
  // The stone around it: an arch, flat below.
  const arch = (w, h) => outline((x, y) => Math.max(box(x, y - 0.3, w, h, w * 0.8), -1.75 - y));
  // A flat body between two outlines, `deep` thick.
  function frame(outer, inner, deep) {
    const at = [], normal = [], n = outer.length;
    const quad = (a, b, c, d, soft) => {
      const u = b.map((v, i) => v - a[i]), v = d.map((w, i) => w - a[i]), m = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], l = Math.hypot(...m) || 1;
      for (const p of [a, b, c, a, c, d]) { at.push(...p); normal.push(m[0] / l, m[1] / l, m[2] / l); }
    };
    const z = deep / 2;
    for (let i = 0; i < n; i++) {
      const j = (i + 1) % n, [ax, ay] = outer[i], [bx, by] = outer[j], [cx, cy] = inner[i], [dx, dy] = inner[j];
      quad([cx, cy, z], [ax, ay, z], [bx, by, z], [dx, dy, z]); quad([dx, dy, -z], [bx, by, -z], [ax, ay, -z], [cx, cy, -z]);
      quad([ax, ay, z], [ax, ay, -z], [bx, by, -z], [bx, by, z]); quad([dx, dy, z], [dx, dy, -z], [cx, cy, -z], [cx, cy, z]);
    }
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(at), 3));
    g.setAttribute("normal", new THREE.BufferAttribute(new Float32Array(normal), 3));
    return g;
  }
  const wider = (line, by) => line.map(([x, y]) => { const l = Math.hypot(x, y); return [x * (1 + by / l), y * (1 + by / l)]; });
  const of = (type) => /^(ref )?(mut )?(String|Array|Vec|str)/.test(type) ? "list" : type === "bool" ? "yes" : type === "scalar" ? "letter" : "number";
  const paint = (c, rough, metal = 0) => new THREE.MeshStandardMaterial({ color: c, roughness: rough, metalness: metal, side: THREE.DoubleSide });
  const stone = paint(0xa49c90, 0.9), gold = paint(0xf0a821, 0.35, 0.1), dark = paint(0x5d564e, 0.95);
  const cache = new Map();
  const kept = (key, build) => { if (!cache.has(key)) cache.set(key, build()); return cache.get(key); };
  const solid = (geometry, material) => { const one = new THREE.Mesh(geometry, material); one.userData.casts = true; return one; };
  // The gate of one parameter: stone with the opening, its edge in gold.
  function gate(type, wide = 2.35, high = 2.6) {
    const kind = of(type), one = new THREE.Group();
    one.add(solid(kept(`g${kind}${wide}`, () => frame(arch(wide, high), lines[kind], 0.7)), stone));
    one.add(solid(kept(`r${kind}`, () => frame(wider(lines[kind], 0.13), wider(lines[kind], -0.01), 0.86)), gold));
    return one;
  }
  // The announced type: a ring of the same outline.
  const hoop = (type) => solid(kept(`h${of(type)}`, () => frame(wider(lines[of(type)], 0.2), lines[of(type)], 0.22)), gold);
  return { gate, hoop, frame, outline, lines, of, box, stone, gold, dark, paint };
}
