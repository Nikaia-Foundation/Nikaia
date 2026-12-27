// The guard at the loop: a marmot, modelled as one body instead of single
// parts. Rounded shapes flow into each other, and rays from the middle find
// the skin, so the whole animal is grown on the page and nothing is loaded.
import { FUR_VERTEX, furFragment, EYE_VERTEX, EYE_FRAGMENT } from "../nik-parts.js";

// The fur is made for Nik, who is drawn at this size.
const NIK = 0.3, LAYERS = 16;
const BROWN = [0.36, 0.17, 0.072], CREAM = [0.72, 0.5, 0.28], SOOT = [0.075, 0.042, 0.03], BLUE = [0.035, 0.115, 0.34], CUFF = [0.6, 0.33, 0.05];
const step = (a, b, x) => { const k = Math.min(1, Math.max(0, (x - a) / (b - a))); return k * k * (3 - 2 * k); };
const mix = (a, b, k) => a.map((v, i) => v + (b[i] - v) * k);
const near = (p, c, r) => { const x = (p[0] - c[0]) / r[0], y = (p[1] - c[1]) / r[1], z = (p[2] - c[2]) / r[2], a = Math.hypot(x, y, z); return (a * (a - 1)) / (Math.hypot(x / r[0], y / r[1], z / r[2]) || 1); };
const join = (a, b, k) => { const h = Math.max(k - Math.abs(a - b), 0) / k; return Math.min(a, b) - h * h * k * 0.25; };
const flow = (k, ...list) => (p) => list.reduce((sum, [c, r]) => join(sum, near(p, c, r), k), 9);

// The skin of `far` around the line from `a` to `b`. `look(p, n)` gives the
// colour of a point and the length of its hair.
function skin(THREE, far, look, a, b, sides, rows, reach) {
  const A = new THREE.Vector3(...a), way = new THREE.Vector3(...b).sub(A), long = way.length(), turn = new THREE.Quaternion().setFromUnitVectors(new THREE.Vector3(0, 1, 0), way.normalize());
  const at = [], normal = [], color = [], comb = [], index = [], out = new THREE.Vector3(), from = new THREE.Vector3();
  const total = long + reach * 2;
  for (let i = 0; i <= rows; i++) {
    // Round at both ends, straight in between.
    const s = (i / rows) * total, v = s < reach ? (s / reach - 1) * Math.PI / 2 : s > reach + long ? ((s - reach - long) / reach) * Math.PI / 2 : 0;
    const up = Math.min(long, Math.max(0, s - reach));
    for (let k = 0; k <= sides; k++) {
      const u = (k / sides) * 2 * Math.PI;
      out.set(Math.cos(v) * Math.sin(u), Math.sin(v), Math.cos(v) * Math.cos(u)).applyQuaternion(turn);
      from.copy(A).addScaledVector(way, up);
      const on = (t) => [from.x + out.x * t, from.y + out.y * t, from.z + out.z * t];
      let t = reach;
      for (let n = 0; n < 60 && t > 0; n++) { const f = far(on(t)); if (f < 0.0008) break; t -= Math.max(0.0015, f * 0.75); }
      const p = on(Math.max(0, t)), e = 0.004;
      const n = [0, 1, 2].map((j) => far(p.map((q, m) => q + (m === j ? e : 0))) - far(p.map((q, m) => q - (m === j ? e : 0)))), l = Math.hypot(...n) || 1;
      n.forEach((q, j) => (n[j] = q / l));
      const { tone, hair, lie = [0, -1, -0.25] } = look(p, n), d = n[0] * lie[0] + n[1] * lie[1] + n[2] * lie[2];
      at.push(...p.map((q) => q / NIK)); normal.push(...n); color.push(...tone);
      comb.push(...lie.map((q, j) => (q - n[j] * d) * 0.75), hair);
      if (i && k) { const c = i * (sides + 1) + k, o = c - sides - 1; index.push(o - 1, o, c, o - 1, c, c - 1); }
    }
  }
  const one = new THREE.InstancedBufferGeometry();
  for (const [key, list, size] of [["position", at, 3], ["normal", normal, 3], ["color", color, 3], ["_fur", comb, 4]]) one.setAttribute(key, new THREE.BufferAttribute(new Float32Array(list), size));
  one.setIndex(index);
  return one;
}

const speck = (p, f) => { const s = Math.sin(p[0] * 91.7 * f + p[1] * 47.3 * f + p[2] * 73.1 * f) * 4375.5; return s - Math.floor(s); };
const furred = (p, tone, hair) => ({ tone: tone.map((v) => v * (0.86 + 0.28 * speck(p, 1))), hair });

const chest = flow(0.13, [[0, 0.4, 0], [0.31, 0.36, 0.285]], [[0, 0.62, -0.01], [0.23, 0.2, 0.2]]);
const head = flow(0.09, [[0, 0.96, -0.01], [0.27, 0.235, 0.25]], [[0.15, 0.865, 0.09], [0.15, 0.125, 0.14]], [[-0.15, 0.865, 0.09], [0.15, 0.125, 0.14]], [[0.055, 0.87, 0.235], [0.09, 0.072, 0.09]], [[-0.055, 0.87, 0.235], [0.09, 0.072, 0.09]], [[0, 0.93, 0.21], [0.075, 0.07, 0.11]], [[0, 0.8, 0.2], [0.075, 0.05, 0.08]]);
// The jacket stands open over the belly, wider towards the hem.
const open = (p) => 0.045 + 0.19 * step(0.7, 0.2, p[1]);
const dressed = (p) => step(0.13, 0.15, p[1]) * step(0.745, 0.725, p[1]) * (p[2] > 0 ? step(-0.012, 0.012, Math.abs(p[0]) - open(p)) : 1);
const folds = (p) => 0.007 * Math.sin(p[1] * 34 + Math.sin(Math.atan2(p[0], p[2]) * 3) * 2.2) * step(0.02, 0.25, Math.abs(p[0]));
const all = (p) => join(chest(p) - dressed(p) * (0.024 + folds(p)) - 0.018 * dressed(p) * step(0.68, 0.71, p[1]), head(p), 0.05);
function coat(p, n) {
  if (p[1] < 0.745 && dressed(p) > 0.5) {
    const edge = p[2] > 0 ? Math.abs(p[0]) - open(p) : 1, trim = Math.max(step(0.034, 0.022, edge), step(0.175, 0.165, p[1]), step(0.685, 0.695, p[1]));
    return { tone: mix(BLUE.map((v) => v * (0.9 + 0.2 * speck(p, 3))), CUFF, trim * 0.85), hair: 0 };
  }
  const front = p[2] > 0;
  if (p[1] < 0.72) return furred(p, front ? CREAM : BROWN, front ? 0.17 : 0.25);
  // Pale round the mouth and on the cheeks, dark on the bridge of the nose.
  const mouth = front ? step(0.05, -0.02, near(p, [0, 0.82, 0.24], [0.18, 0.1, 0.16])) : 0, ridge = front ? step(0.09, 0.04, Math.abs(p[0])) * step(0.9, 0.95, p[1]) * step(0.12, 0.2, p[2]) : 0;
  const cheek = step(0.12, 0.24, Math.abs(p[0])) * step(0.96, 0.84, p[1]) * step(-0.12, 0.08, p[2]);
  let tone = mix(BROWN, [0.6, 0.34, 0.15], cheek * 0.8);
  tone = mix(mix(tone, SOOT, ridge * 0.6), CREAM, mouth);
  const eye = Math.min(near(p, [0.125, 0.985, 0.215], [0.085, 0.085, 0.09]), near(p, [-0.125, 0.985, 0.215], [0.085, 0.085, 0.09]));
  const short = front ? step(0.16, 0.27, p[2]) : 0;
  return { ...furred(p, tone, (0.24 - 0.15 * short + 0.05 * cheek) * step(0, 0.05, eye) + 0.02), lie: [Math.sign(p[0]) * 0.45, -0.75, -0.7] };
}
const plain = (tone, hair, lie) => (p) => ({ ...furred(p, tone, hair), lie });

export function marmots(THREE, shared, light, fur, make) {
  const { tones: { STEEL, LEATHER, GOLD, IVORY, NAVY } } = make;
  const cloth = { ...shared, hairs: fur.hairs, pixel: fur.pixel };
  const coated = new THREE.ShaderMaterial({ transparent: true, vertexColors: true, uniforms: cloth, vertexShader: FUR_VERTEX, fragmentShader: furFragment(light) });
  const layers = new THREE.InstancedBufferAttribute(Float32Array.from({ length: LAYERS }, (_, i) => i / (LAYERS - 1)), 1);
  const paw = (c, r, lie) => skin(THREE, flow(0.03, [c, [r, r * 0.95, r * 1.05]], ...[-1, 0, 1].map((i) => [[c[0] + i * r * 0.55, c[1] - r * 0.25, c[2] + r * 0.75], [r * 0.32, r * 0.36, r * 0.42]])), plain(SOOT.map((v) => v * 1.7), 0.07, lie), c, [c[0], c[1] + 0.001, c[2]], 24, 18, r * 2.2);
  const sleeve = (a, b) => {
    const A = new THREE.Vector3(...a), B = new THREE.Vector3(...b), w = B.clone().sub(A), l = w.length(), q = new THREE.Vector3();
    const k = (p) => Math.min(1, Math.max(0, q.set(...p).sub(A).dot(w) / l / l));
    const far = (p) => { const t = k(p); return q.set(...p).sub(A).addScaledVector(w, -t).length() - 0.082 - 0.012 * t - 0.012 * step(0.8, 0.84, t) - 0.006 * Math.sin(t * 17 + p[0] * 25) * (1 - t * 0.6); };
    return skin(THREE, far, (p) => ({ tone: mix(BLUE.map((v) => v * (0.9 + 0.2 * speck(p, 3))), CUFF, 0.85 * step(0.82, 0.85, k(p)) * step(1, 0.96, k(p))), hair: 0 }), a, b, 28, 30, 0.16);
  };
  const parts = {
    body: [skin(THREE, all, coat, [0, 0.3, 0], [0, 0.95, 0], 88, 96, 0.42)],
    feet: [-1, 1].map((s) => skin(THREE, flow(0.04, [[s * 0.15, 0.06, 0.03], [0.1, 0.07, 0.15]], ...[-1, 0, 1].map((i) => [[s * 0.15 + i * 0.055, 0.045, 0.17], [0.036, 0.04, 0.06]])), plain(SOOT.map((v) => v * 1.6), 0.09, [0, -0.3, 1]), [s * 0.15, 0.06, -0.02], [s * 0.15, 0.06, 0.1], 24, 26, 0.17)),
    ears: [-1, 1].map((s) => skin(THREE, flow(0.02, [[s * 0.262, 1.105, -0.02], [0.062, 0.08, 0.042]]), (p, n) => furred(p, n[2] > 0.55 ? [0.5, 0.24, 0.15] : BROWN, n[2] > 0.55 ? 0.05 : 0.16), [s * 0.262, 1.1, -0.02], [s * 0.262, 1.11, -0.02], 20, 18, 0.13)),
    tail: [skin(THREE, flow(0.1, [[0, 0.16, -0.3], [0.1, 0.09, 0.13]], [[0, 0.13, -0.44], [0.08, 0.075, 0.12]]), plain(mix(BROWN, SOOT, 0.55), 0.34, [0, -0.2, -1]), [0, 0.16, -0.25], [0, 0.13, -0.46], 22, 24, 0.2)],
    left: [sleeve([-0.235, 0.63, 0.02], [-0.375, 0.35, 0.1]), paw([-0.392, 0.29, 0.13], 0.068, [0, -1, 0.4])],
    right: [sleeve([-0.06, 0.05, -0.05], [0.15, 0.17, 0.12]), paw([0.21, 0.205, 0.15], 0.075, [0, 1, 0.4])],
  };
  const put = (list, to) => list.map((one) => {
    const geometry = one.clone();
    geometry.setAttribute("shell", layers);
    const mesh = new THREE.Mesh(geometry, coated);
    mesh.scale.setScalar(NIK);
    mesh.frustumCulled = false;
    mesh.userData.casts = true;
    mesh.renderOrder = 2;
    to.add(mesh);
    return geometry;
  });
  const ball = new THREE.SphereGeometry(1, 24, 18);

  return () => {
    const whole = new THREE.Group(), body = new THREE.Group(), arm = new THREE.Group(), dial = new THREE.Group();
    arm.position.set(0.3, 0.58, 0.08);
    dial.position.set(0.36, 0.5, 0.2);
    whole.add(body); body.add(arm); arm.add(dial);
    const furs = [...put([...parts.body, ...parts.ears, ...parts.tail, ...parts.left], body), ...put(parts.feet, whole), ...put(parts.right, arm)];
    // Cap, buttons, nose and teeth.
    body.add(make((s) => {
      s.post(0, 1.12, -0.03, 0.247, 0.232, 0.09, NAVY, 32).post(0, 1.21, -0.03, 0.232, 0.27, 0.075, NAVY, 32).post(0, 1.285, -0.03, 0.27, 0.235, 0.022, NAVY, 32);
      s.post(0, 1.112, -0.03, 0.253, 0.253, 0.05, LEATHER, 32).post(0, 1.166, -0.03, 0.2475, 0.2475, 0.012, GOLD, 32).post(0, 1.28, -0.03, 0.275, 0.275, 0.01, GOLD, 32);
      s.sheet((u, v) => { const a = (u - 0.5) * 2.1, r = 0.24 + 0.15 * v * Math.sqrt(Math.max(0, Math.cos(a * 1.35))); return [Math.sin(a) * r, 1.128 - 0.05 * v * v, -0.03 + Math.cos(a) * r]; }, 20, 5, LEATHER, 0.012);
      s.ball(0, 1.235, 0.222, [0.042, 0.05, 0.014], GOLD).ball(0, 1.235, 0.235, [0.018, 0.022, 0.01], STEEL);
      for (const y of [0.3, 0.43, 0.56]) for (const e of [-1, 1]) {
        const p = [e * (open([0, y, 1]) + 0.05), y, 0.4];
        while (all(p) > 0.002 && p[2] > 0) p[2] -= 0.003;
        s.ball(...p, [0.02, 0.02, 0.012], GOLD);
      }
      s.ball(0, 0.925, 0.318, [0.04, 0.028, 0.026], LEATHER);
      for (const e of [-1, 1]) s.box(e * 0.0175, 0.785, 0.297, 0.031, 0.062, 0.016, IVORY);
    }));
    const eyes = [-1, 1].map((e) => {
      const eye = new THREE.Mesh(ball, new THREE.ShaderMaterial({ uniforms: { gaze: { value: new THREE.Vector3(-e * 0.04, 0, 1).normalize() }, closed: { value: 0 }, lid: { value: new THREE.Color(...BROWN) }, tint: shared.tint }, vertexShader: EYE_VERTEX, fragmentShader: EYE_FRAGMENT }));
      eye.scale.set(0.076, 0.082, 0.07);
      eye.position.set(e * 0.118, 0.99, 0.192);
      eye.rotation.y = e * 0.22;
      body.add(eye);
      return eye;
    });
    // The hand counter: a steel case with a milled rim and a brass button.
    const drum = make((s) => {
      s.post(0, -0.07, 0, 0.3, 0.345, 0.03, STEEL, 40).post(0, -0.04, 0, 0.345, 0.345, 0.1, STEEL, 40).post(0, 0.06, 0, 0.345, 0.318, 0.035, STEEL, 40).post(0, 0.0, 0, 0.356, 0.356, 0.04, GOLD, 40);
      for (let i = 0; i < 40; i++) { const a = (i / 40) * 2 * Math.PI; s.ball(Math.sin(a) * 0.352, 0.02, Math.cos(a) * 0.352, [0.012, 0.022, 0.012], GOLD); }
    });
    drum.rotation.x = Math.PI / 2;
    const stem = make((s) => s.post(0.06, 0.325, 0, 0.034, 0.034, 0.06, STEEL, 14));
    const knob = make((s) => s.post(0, -0.03, 0, 0.055, 0.055, 0.045, GOLD, 18).post(0, 0.015, 0, 0.055, 0.03, 0.018, GOLD, 18));
    knob.position.set(0.06, 0.41, 0);
    dial.add(drum, stem, knob);
    return {
      whole, body, arm, knob, dial, page: 0.62, front: 0.099,
      // As many layers of fur as the distance shows, and a wink now and then.
      live(time, far) {
        const n = far < 9 ? LAYERS : far < 12 ? 8 : far < 20 ? 5 : 1;
        for (const one of furs) one.instanceCount = n;
        const k = (time * 0.31 + whole.position.x) % 1, wink = k < 0.05 ? Math.sin((k / 0.05) * Math.PI) : 0;
        for (const eye of eyes) eye.material.uniforms.closed.value = wink;
      },
    };
  };
}
