/* The cranes: a lattice mast that stands behind the track, a jib that turns on
   it, a trolley that runs along the jib and lets its load down on two ropes.
   A crane reaches a point by turning, running out and letting down; no part of
   it ever changes its length. Everything is in the frame of a machine. */
const YELLOW = [.93, .56, .03], INK = [.05, .05, .06], GLASS = [.3, .52, .6], RED = [.75, .06, .04], PALE = [.9, .88, .82]
/** Where the mast stands, how high the jib lies, and how high a load hangs when it travels. */
export const MAST = -1.2, JIB = 3.4, HIGH = 2.4, REACH = 5.6
const REST = [.75, .1], LONG = 13 * .62, NEAR = .62, H = .115

/** The part that never moves: footing, mast, ladder, slewing ring. `from` is where the lattice starts. */
export function mast(s, { STEEL, IRON, STONE }, tone, from = .16) {
  s.box(0, .06, MAST, .84, .12, .66, STONE).box(0, .14, MAST, .5, .05, .5, IRON)
  for (const x of [-H, H]) for (const z of [-H, H]) { s.box(x, (from + JIB - .2) / 2, MAST + z, .042, JIB - .2 - from, .042, tone); s.box(x, from + .02, MAST + z, .1, .04, .1, IRON) }
  const n = Math.round((JIB - .25 - from) / .3), h = (JIB - .25 - from) / n, lean = Math.atan2(2 * H, h), l = Math.hypot(2 * H, h)
  for (let i = 0; i < n; i++) {
    const y = from + (i + .5) * h, e = i % 2 ? 1 : -1
    for (const z of [-H, H]) s.box(0, y, MAST + z, .02, l, .02, tone, undefined, undefined, e * lean).box(0, y + h / 2, MAST + z, 2 * H, .022, .022, tone)
    for (const x of [-H, H]) { s.box(x, y + h / 2, MAST, .022, .022, 2 * H, tone); s.beam([x, y - h / 2, MAST - e * H], [x, y + h / 2, MAST + e * H], .02, tone) }
  }
  for (const x of [-.045, .045]) s.box(x, (from + JIB) / 2 - .15, MAST - H - .06, .012, JIB - .4 - from, .012, STEEL)
  for (let y = from + .1; y < JIB - .4; y += .1) s.box(0, y, MAST - H - .06, .09, .01, .012, STEEL)
  s.post(0, JIB - .22, MAST, .2, .2, .05, IRON, 20).post(0, JIB - .17, MAST, .17, .17, .05, STEEL, 20)
}

/** All moving parts at once. `mover` puts up one form for every place of the kinds that carry a crane. */
export function cranes(THREE, mover, movers, tones) {
  const { STEEL, IRON, GOLD, STONE } = tones, M4 = THREE.Matrix4, KINDS = ['gripper', 'putter'], far = REACH + .25
  const flat = (s, x, y, z, r, d, tone, sides = 16) => s.turned(new M4().makeTranslation(x, y, z - d / 2).multiply(new M4().makeRotationX(Math.PI / 2)), (t) => t.post(0, 0, 0, r, r, d, tone, sides))
  const still = new M4()
  // The jib: three chords with a lattice between them, the counter jib with its weight, the peak and its stays, the cab.
  mover('jib', KINDS, still, (s) => {
    const y = JIB, w = .11, up = .2
    s.box(0, y - .06, 0, .4, .07, .36, IRON).post(0, y - .12, 0, .19, .19, .04, STEEL, 20)
    for (const z of [-w, w]) s.box((far - .7) / 2, y, z, far + .7, .036, .036, YELLOW)
    s.beam([.1, y + up, 0], [far, y + up * .5, 0], .034, YELLOW)
    const n = Math.round(far / .34)
    for (let i = 0; i < n; i++) {
      const x = i * far / n, m = (i + .5) * far / n, e = (i + 1) * far / n, top = (q) => y + up - up * .5 * (q - .1) / (far - .1)
      s.box(e, y, 0, .022, .022, 2 * w, YELLOW); s.beam([x, y, i % 2 ? w : -w], [e, y, i % 2 ? -w : w], .015, YELLOW)
      if (m > .1) for (const z of [-w, w]) s.beam([x, y, z], [m, top(m), 0], .018, YELLOW).beam([m, top(m), 0], [e, y, z], .018, YELLOW)
    }
    s.box(far, y + .05, 0, .04, .15, .28, RED).ball(far, y + .16, 0, .035, RED)
    // behind the mast: walkway, winch, weight
    s.box(-.55, y + .01, 0, .75, .02, .26, STEEL); for (const z of [-.13, .13]) { s.box(-.55, y + .17, z, .75, .012, .012, YELLOW); for (const x of [-.9, -.55, -.2]) s.box(x, y + .09, z, .012, .16, .012, YELLOW) }
    flat(s, -.42, y + .1, 0, .075, .16, IRON); for (const z of [-.09, .09]) flat(s, -.42, y + .1, z, .095, .014, GOLD)
    for (let i = 0; i < 3; i++) s.box(-.74 - i * .085, y - .1, 0, .075, .26, .3, STONE); s.box(-.83, y + .03, 0, .28, .03, .32, IRON)
    // the peak and the stays
    for (const z of [-1, 1]) for (const x of [-.09, .09]) s.beam([x, y, z * w], [0, y + .58, 0], .03, YELLOW)
    s.box(0, y + .4, 0, .06, .02, .08, YELLOW).ball(0, y + .6, 0, .035, RED)
    for (const z of [-.02, .02]) { s.beam([0, y + .57, z], [far * .45, y + up * .85, z], .012, IRON).beam([0, y + .57, z], [far * .85, y + up * .63, z], .012, IRON).beam([0, y + .57, z], [-.85, y + .03, z * 5], .012, IRON) }
    // the cab hangs beside the mast
    s.box(.2, y - .2, .25, .24, .05, .2, INK).box(.2, y - .04, .25, .26, .03, .22, YELLOW).box(.11, y - .12, .25, .05, .16, .2, YELLOW).box(.21, y - .11, .25, .2, .13, .17, GLASS); for (const z of [.155, .345]) s.box(.31, y - .12, z, .018, .16, .018, YELLOW)
  })
  // The trolley: a frame on four wheels under the chords, the sheaves for the ropes.
  mover('trolley', KINDS, still, (s) => {
    const y = JIB - .055
    for (const z of [-.11, .11]) { s.box(0, y - .02, z, .3, .04, .02, RED); for (const x of [-.11, .11]) flat(s, x, y + .012, z, .03, .03, STEEL, 12) }
    for (const x of [-.13, .13]) s.box(x, y - .02, 0, .025, .035, .24, RED); for (const x of [-.05, .05]) flat(s, x, y - .03, 0, .042, .05, GOLD, 14)
  })
  // The ropes are one unit long and are paid out by the crane.
  mover('ropes', KINDS, still, (s) => { for (const x of [-.05, .05]) s.post(x, -1, 0, .009, .009, 1, INK, 10) })
  const block = (s, y) => { s.box(0, y, 0, .18, .13, .035, YELLOW); for (const z of [-.028, .028]) s.box(0, y, z, .2, .15, .014, YELLOW).box(0, y, z * 1.3, .2, .03, .006, INK); flat(s, 0, y + .01, 0, .055, .075, STEEL); s.post(0, y - .13, 0, .022, .022, .07, IRON, 10) }
  // The grab: hook block, yoke and guides. The two jaws are parts of their own and close on the block.
  mover('grab', KINDS, still, (s) => {
    block(s, .3); s.box(0, .13, 0, .66, .07, .16, IRON).box(0, .175, 0, .5, .03, .1, YELLOW); for (const z of [-.085, .085]) s.box(0, .13, z, .68, .035, .012, YELLOW)
    for (const x of [-.24, .24]) { flat(s, x, .13, 0, .032, .2, GOLD, 12); s.turned(new M4().makeTranslation(x * .3, .185, 0).multiply(new M4().makeRotationZ(-Math.sign(x) * Math.PI / 2)), (t) => t.post(0, 0, 0, .025, .025, .14, STEEL, 10)) }
  })
  for (const e of [-1, 1]) mover(e < 0 ? 'jawL' : 'jawR', KINDS, still, (s) => {
    // Its pin lies at the origin.
    for (const z of [-.07, .07]) s.beam([0, 0, z], [e * .1, -.16, z], .035, YELLOW).beam([e * .1, -.16, z], [e * .1, -.44, z], .035, YELLOW)
    s.box(e * .1, -.36, 0, .03, .2, .24, IRON).box(e * .078, -.36, 0, .016, .17, .22, INK).box(e * .075, -.455, 0, .06, .025, .24, STEEL); flat(s, 0, 0, 0, .03, .19, STEEL, 12)
  })
  // The list a crane works on, and the jib that reaches it. A yard further away gets a longer jib;
  // LONG is the row of blocks that cannot roll closer because it stands at the head of its yard.
  const list = (s) => s.is === 'gripper' ? s.node?.kids[0]?.name : s.node?.kids.find((k) => k.role === 'target')?.kids[0]?.name
  const sweeps = new Map(), sweep = (s) => {
    if (!sweeps.has(s)) { const i = s.yard ? s.yard.lists.indexOf(list(s)) : -1, z = i < 0 ? 0 : s.yard.z + i * s.yard.step - s.z - MAST; const x = i < 0 ? 0 : s.yard.x + LONG - s.x; sweeps.set(s, Math.max(REACH, Math.hypot(z, Math.max(2.4, x)))) }
    return sweeps.get(s)
  }
  const poses = new Map(), rot = new M4(), m = new M4(), n = new M4()
  /** The hook of a crane at (x, y, z), its jaws open by 0 to 1. */
  const set = (s, x, y, z, open = .35) => {
    const r = Math.max(NEAR, Math.hypot(x, z - MAST)), turn = Math.atan2(-(z - MAST), x), hang = JIB - .1 - (y + .36)
    poses.set(s, { x, y, z, open })
    rot.makeRotationY(turn).setPosition(0, 0, MAST)
    movers.jib.set(s, m.copy(rot).multiply(n.makeScale((Math.max(r, sweep(s)) + .25) / far, 1, 1))); movers.trolley.set(s, m.copy(rot).multiply(n.makeTranslation(r, 0, 0)))
    m.copy(rot).multiply(n.makeTranslation(r, JIB - .1, 0)); movers.ropes.set(s, n.copy(m).multiply(new M4().makeScale(1, Math.max(.05, hang), 1)))
    // The load keeps its direction while the jib turns: the blocks stand along the track.
    n.makeTranslation(x, y, z)
    movers.grab.set(s, n)
    for (const e of [-1, 1]) movers[e < 0 ? 'jawL' : 'jawR'].set(s, new M4().makeTranslation(x + e * .24, y + .13, z).multiply(new M4().makeRotationZ(e * open * .55)))
  }
  const home = (s) => set(s, REST[0], HIGH, REST[1])
  const polar = (p) => [Math.atan2(p.z - MAST, p.x), Math.max(NEAR, Math.hypot(p.x, p.z - MAST))]
  const ease = (k) => k * k * (3 - 2 * k)
  /** From one point to another the way a crane goes: up, round and out at once, down. */
  const between = (a, b, k) => {
    const lift = .2, [ta, ra] = polar(a), [tb, rb] = polar(b), q = ease(Math.min(1, Math.max(0, (k - lift) / (1 - 2 * lift)))), t = ta + (tb - ta) * q, r = ra + (rb - ra) * q
    const y = k < lift ? a.y + (HIGH - a.y) * ease(k / lift) : k > 1 - lift ? HIGH + (b.y - HIGH) * ease((k - 1 + lift) / lift) : HIGH
    return { x: Math.cos(t) * r, y, z: MAST + Math.sin(t) * r }
  }
  return { set, home, between, list, sweep, pose: (s) => poses.get(s), reach: (p) => Math.hypot(p.x, p.z - MAST) }
}
