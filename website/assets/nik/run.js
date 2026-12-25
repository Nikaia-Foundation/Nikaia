// Nik on four paws. He bounds like a squirrel: both fore paws, gather, both hind
// paws, stretch. The bound hangs on the way covered, so no paw slides, and each
// leg is worked out from where its paw stands.
// All angles turn about x: positive is nose down.
const TAU = Math.PI * 2, GROUND = -2.5;
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const mix = (a, b, t) => a + (b - a) * t;
const ease = (t) => { t = clamp(t, 0, 1); return t * t * (3 - 2 * t); };
const wave = (at, top) => Math.cos(TAU * (at - top));

/** Model units covered by one bound at full speed. */
export const BOUND = 3.7;

// [y, z] of the joints at rest.
const REST = {
  hips: [-1.3, -0.95], spine: [-1.22, -0.5], chest: [-1.2, 0.05], neck: [-1, 0.55], head: [-0.65, 0.8],
  arm: [-1.4, 0.5], fore: [-1.84, 0.28], hand: [-2.26, 0.5],
  leg: [-1.45, -0.95], shin: [-1.84, -0.5], foot: [-2.12, -1.06], toe: [-2.3, -0.72],
};
const less = (a, b) => [a[0] - b[0], a[1] - b[1]];
const plus = (a, b) => [a[0] + b[0], a[1] + b[1]];
const spin = ([y, z], by) => { const c = Math.cos(by), s = Math.sin(by); return [y * c - z * s, y * s + z * c]; };
const angle = ([y, z]) => Math.atan2(z, y);
const wrap = (a) => a - TAU * Math.round(a / TAU);

function limb(upper, lower, end) {
  const u = less(REST[lower], REST[upper]), v = less(REST[end], REST[lower]);
  return { u: Math.hypot(...u), v: Math.hypot(...v), au: angle(u), av: angle(v), side: Math.sign(wrap(angle(u) - angle(plus(u, v)))) };
}
const ARM = limb("arm", "fore", "hand"), LEG = limb("leg", "shin", "foot");

// The absolute angles of the two bones that bring the end from `root` to `to`.
function reach(l, root, to) {
  const way = less(to, root), d = clamp(Math.hypot(...way), Math.abs(l.u - l.v) + 0.04, (l.u + l.v) * 0.995);
  const upper = angle(way) + l.side * Math.acos(clamp((l.u * l.u + d * d - l.v * l.v) / (2 * l.u * d), -1, 1));
  const knee = [l.u * Math.cos(upper), l.u * Math.sin(upper)], aim = angle(way);
  const lower = angle(less([d * Math.cos(aim), d * Math.sin(aim)], knee));
  return [wrap(upper - l.au), wrap(lower - l.av)];
}

// Where in its step a paw is: on the ground 0..1, or in the air 0..1.
function step(at, down, stay) {
  const t = (((at - down) % 1) + 1) % 1;
  return t < stay ? { on: true, t: t / stay } : { on: false, t: (t - stay) / (1 - stay) };
}

/**
 * Sets the bones.
 * at: which bound, and how far into it; go: 0 stands, 1 runs;
 * reachOf: how long the bound is, against a full one; breath: seconds, for standing;
 * lay(z): how much higher the ground lies at z than the plane he stands on.
 */
export function run(nik, at, go, reachOf, breath, lay = () => 0) {
  const { bones } = nik, set = (name, by) => bones[`run_${name}`].quaternion.set(Math.sin(by / 2), 0, 0, Math.cos(by / 2));
  const still = 1 - go, long = BOUND * reachOf;
  const f = ((at % 1) + 1) % 1;
  const curl = wave(f, 0.34);                       // 1 gathered, -1 stretched
  const nose = wave(f, 0.12) * 0.17 * go;           // down as the fore paws land
  const air = f > 0.7 ? Math.sin(((f - 0.7) / 0.3) * Math.PI) : 0;
  const hop = f > 0.24 && f < 0.42 ? Math.sin(((f - 0.24) / 0.18) * Math.PI) : 0;
  const bow = go * (curl > 0 ? curl * 0.42 : curl * 0.16);
  const breathe = Math.sin(breath * 2.4) * 0.012 * still;

  const high = go * (air * 0.42 + hop * 0.12 - wave(f, 0.12) * 0.06 - 0.04) + breathe;
  const A = {}, P = {};
  A.hips = nose - bow;
  A.spine = nose + bow * 0.25;
  A.chest = nose + bow * 0.75 - breathe;
  // The middle of the back keeps its place; hips and chest swing about it.
  const mid = plus(REST.spine, [high + go * Math.max(0, curl) * 0.12, 0]);
  P.spine = mid;
  P.hips = less(mid, spin(less(REST.spine, REST.hips), A.hips));
  P.chest = plus(mid, spin(less(REST.chest, REST.spine), A.spine));
  const root = bones.run_hips;
  root.position.y = P.hips[0];
  root.position.z = P.hips[1];
  set("hips", A.hips);
  set("spine", A.spine - A.hips);
  set("chest", A.chest - A.spine);
  // The head stays calm above it all.
  A.neck = A.chest * 0.45 - 0.05 * go;
  A.head = nose * 0.25 - 0.04 * go;
  set("neck", A.neck - A.chest);
  set("head", A.head - A.neck);

  const shoulder = plus(P.chest, spin(less(REST.arm, REST.chest), A.chest));
  const hip = plus(P.hips, spin(less(REST.leg, REST.hips), A.hips));
  for (const [s, lag] of [["l", 0], ["r", 0.055]]) {
    // fore paw
    const stay = 0.25, half = (long * stay) / 2, a = step(f, lag * 1.1, stay);
    let z, y, tip;
    if (a.on) { z = mix(half, -half, a.t); y = 0; tip = ease((a.t - 0.7) / 0.3) * 0.5; }
    else {
      const t = a.t;
      z = mix(-half, half, ease(t * 1.15)) - Math.sin(Math.PI * Math.min(1, t * 2)) * 0.18 + Math.sin(Math.PI * ease((t - 0.45) / 0.55)) * 0.32;
      y = Math.sin(Math.PI * Math.pow(t, 0.8)) * 0.62;
      tip = mix(0.5, 0, ease(t * 1.6)) + Math.sin(Math.PI * Math.min(1, t * 1.6)) * 0.7 - Math.sin(Math.PI * ease((t - 0.5) * 2)) * 0.35;
    }
    const fore = REST.hand[1] + 0.05 * go + z * go, hand = [REST.hand[0] + y * go + lay(fore), fore];
    const [au, af] = reach(ARM, shoulder, hand);
    set(`arm_${s}`, au - A.chest);
    set(`fore_${s}`, af - au);
    set(`hand_${s}`, tip * go - af);
    // hind paw: the toes stand, the heel comes up as he pushes off
    const push = 0.3, back = (long * push) / 2, b = step(f, 0.4 + lag * 0.7, push);
    if (b.on) { z = mix(back, -back, b.t); y = 0; tip = ease((b.t - 0.35) / 0.65) * 0.95; }
    else {
      const t = b.t;
      z = mix(-back, back, ease((t - 0.18) / 0.72)) - Math.sin(Math.PI * Math.min(1, t * 2.2)) * 0.5;
      y = Math.sin(Math.PI * Math.pow(t, 0.75)) * 0.55;
      tip = mix(0.95, -0.1, ease(t * 1.1)) + Math.sin(Math.PI * Math.min(1, t * 2.2)) * 0.55;
    }
    const hind = REST.toe[1] + (0.16 + z) * go, toe = [REST.toe[0] + y * go + lay(hind), hind], bent = tip * go;
    const heel = less(toe, spin(less(REST.toe, REST.foot), bent));
    const [lu, ll] = reach(LEG, hip, heel);
    set(`leg_${s}`, lu - A.hips);
    set(`shin_${s}`, ll - lu);
    set(`foot_${s}`, bent - ll);
  }
  // The tail streams behind and follows each bound a little later.
  let held = A.hips;
  for (let i = 0; i < 5; i++) {
    const want = go * (wave(f, 0.2 + i * 0.11) * (0.1 + i * 0.035) + [0.1, -0.05, -0.2, -0.2, -0.1][i]) + still * Math.sin(breath * 1.3 - i * 0.7) * 0.03 * i;
    set(`tail${i}`, want - (i ? 0 : held * 0.7));
  }
}
export { GROUND };
