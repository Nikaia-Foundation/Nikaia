/* The works: the networks of network.js built up on the plain. What stands
   where comes from the network, what it looks like from the kind of machine,
   what is written on it from the node. Nothing here knows a program.

   Every kind is one form, put up at all its places in one go. In the frame of
   a machine x runs along the track, y up and z towards the eye; the track runs
   at z = 0, the machine stands behind it, the lists lie in front. */
import { SCALE, FENCE, PITCH } from './network.js'
import { bent } from './terrace.js'
import { outline } from './ground.js'
import { labels, sheetOf } from './labels.js'
import { monitors } from './monitor.js'
import { mast, cranes, MAST } from './cranes.js'
import { trains } from './trains.js'

export const LEVEL = .625
const YELLOW = [.93, .6, .05], ORANGE = [.93, .27, .04], TEAL = [.03, .36, .42], INK = [.05, .05, .06], RED = [.8, .05, .05], PALE = [.9, .88, .82], BLUE = [.05, .3, .75], GREEN = [.08, .55, .2]
const list = (t) => /^(ref )?(mut )?(Vec|Array|String|Bytes|Seq|str)/.test(t || '')
export const ARMS = { stencil: [.84, 1.72, -.78], strip: [2.42, 1.72, -.78] }
export const opName = { '&&': 'and', '||': 'or', '*': '×', '/': '÷', '<=': '≤', '>=': '≥', '!=': '≠', '==': '=' }
export const shown = (n) => n == null ? '' : n.kind === 'LitNull' ? 'nothing' : n.kind === 'LitStr' ? `"${n.value ?? n.name ?? ''}"` : String(n.value ?? n.name ?? '').replace(/^'(.+)'$/, '$1')

/** The contract of something whose inside is not Nikaia, as lines of a sign. */
export function contractOf(contracts, name, types) {
  const heads = types.map((t) => (/^(ref )?(mut )?(Vec|Array)/.test(t || '') ? 'Vec' : (t || '').replace(/^(ref )?(mut )?/, '').replace(/\W.*$/, '')))
  const key = [name, ...heads.map((h) => `${h}::${name}`)].find((k) => contracts?.[k])
  const c = key && contracts[key]
  if (!c) return { name, known: false, lines: [['', 'No contract is'], ['', 'written down for it.']] }
  const m = /^(?:\[[^\]]*\])?\((.*)\)(?: -> (.*))?$/.exec(c.signature) || []
  const takes = (m[1] || '').replace(/\?/g, 'anything').replace(/ref (mut )?/g, ''), gives = m[2] || 'nothing'
  return { name, known: true, lines: [['takes', takes || 'nothing'], ['gives', gives.replace(/\?$/, ' or nothing')], ['throws', (c.throws || []).join(', ') || 'nothing'], ['touches', (c.touches || []).join(', ') || 'nothing']] }
}

export function plant(THREE, { make, forms, settled, contracts, checks, small, ballast, rows }) {
  const { nets } = settled, all = Object.values(nets), group = new THREE.Group()
  const { STEEL, IRON, GOLD, WOOD, PLANK, STONE, DARK } = make.tones
  const text = small ? labels(THREE, 1024, 1024, 256) : labels(THREE, 2048, 2048, 768)
  const live = labels(THREE, 1024, 512)
  const written = (map) => new THREE.MeshStandardMaterial({ map, transparent: true, roughness: .75, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2, depthWrite: false })
  const slots = all.flatMap((net) => net.slots.map((s) => Object.assign(s, { net, node: net.all.get(s.id) })))
  const signs = sheetOf(THREE, written(text.map), small ? 60 : 1500), moving = sheetOf(THREE, written(live.map), 420)
  signs.mesh.renderOrder = 1; moving.mesh.renderOrder = 2
  group.add(signs.mesh, moving.mesh)
  const M4 = THREE.Matrix4, base = (s, dx = 0, dy = 0, dz = 0) => { const [x, z] = s.net.at(s.x + dx, s.z + dz); return new M4().makeTranslation(x, LEVEL + s.net.y(s.z + dz) + dy * SCALE, z).scale(new THREE.Vector3(SCALE, SCALE, SCALE)) }
  /** A sign: middle in the frame of the machine, width, words, style, how far it leans back. */
  const sign = (net, x, y, z, w, words, kind = 'sign', lean = .25, narrow = false) => {
    const [X, Z] = net.at(x, z), h = (narrow ? w : w / 2) / 2 * SCALE
    signs.put([X, LEVEL + net.y(z) + y * SCALE, Z], [w / 2 * SCALE, 0, 0], [0, h * Math.cos(lean), -h * Math.sin(lean)], Array.isArray(words) ? words : text.cell(words, kind, true, narrow))
  }
  const on = (s, x, y, z, ...rest) => sign(s.net, s.x + x, y, s.z + z, ...rest)
  const many = (build, places) => { if (!places.length) return null; const m = make.many(build, places); m.frustumCulled = false; group.add(m); return m }
  const flat = (t, r) => { t.turned(new M4().makeRotationX(Math.PI / 2), r) }

  /* ---- the machines ---- */
  const legs = (s, h, w = .7) => { for (const x of [-w, w]) s.box(x, h / 2, -.85, .11, h, .11, TEAL).box(x, .04, -.85, .26, .08, .3, IRON) }
  // The opening of a machine that takes everything: wide, with every shape over it.
  const wide = [], WIDE_X = -1.55
  const everyShape = (s) => { for (const z of [-.8, .8]) s.box(WIDE_X, .85, z, .16, 1.7, .16, STONE).box(WIDE_X, .05, z, .4, .1, .4, STONE); s.box(WIDE_X, 1.76, 0, .22, .16, 1.9, GOLD) }
  // A length comes from the crab: a small mark says so.
  const measures = (n) => n?.name === 'len' || !!n?.kids?.some(measures)
  let rackBoard;
  const pole = (s, x) => s.box(x, .04, -.84, .3, .08, .3, IRON).post(x, .08, -.84, .05, .04, 1.72, PALE, 12).ball(x, 1.84, -.84, .07, GOLD)
  const KIND = {
    // Takes over the count a list carries: a shaft that couples to it and a window for the number.
    gauge: { build: (s) => { s.box(0, .5, -.95, 1.5, 1, .5, TEAL).box(0, 1.03, -.95, 1.6, .07, .56, STEEL).box(0, .74, -.69, 1, .46, .04, INK); for (const x of [-.6, .6]) s.ball(x, .74, -.68, .05, GOLD); s.box(0, .74, -.72, 1.12, .56, .03, GOLD) },
      signs: (s, n) => { on(s, -.12, .26, -.66, 1, 'length', 'name'); on(s, .58, .26, -.66, .42, '', 'crab') } },
    gripper: { build: (s) => { mast(s, make.tones, YELLOW); s.box(0, .3, -.82, 1.24, .6, .12, TEAL).box(0, .61, -.82, 1.3, .04, .16, STEEL).box(0, .03, -.82, 1.34, .06, .3, IRON) },
      signs: (s, n) => on(s, 0, .28, -.72, 1.15, `${n.kids[0]?.name ?? ''}[ ]`, 'name') },
    putter: { build: (s) => { mast(s, make.tones, YELLOW); s.box(0, .3, -.82, 1.4, .6, .12, GREEN).box(0, .61, -.82, 1.46, .04, .16, STEEL).box(0, .03, -.82, 1.5, .06, .3, IRON) },
      signs: (s, n) => on(s, 0, .28, -.72, 1.3, `${n.kids.find((k) => k.role === 'target')?.kids[0]?.name ?? ''}[ ] =`, 'name') },
    // A door over the track. It opens for a yes and for nothing else.
    lock: { build: (s) => { for (const z of [-.8, .8]) s.box(0, .9, z, .2, 1.8, .2, STONE).box(0, .05, z, .44, .1, .44, STONE); s.box(0, 1.86, 0, .26, .2, 1.95, INK) },
      signs: (s) => on(s, 0, 2.3, -.1, 1.5, 'must hold', 'name', .15) },
    coupler: { build: (s) => { s.box(0, .35, -.85, 1.7, .7, .45, TEAL).box(0, .74, -.85, 1.8, .07, .5, STEEL); s.box(-.55, .95, -.6, .5, .16, .16, ORANGE).box(.55, .95, -.6, .5, .16, .16, ORANGE).box(-.32, .85, -.6, .1, .32, .16, IRON).box(.32, 1.02, -.6, .1, .32, .16, IRON) },
      signs: (s) => { on(s, -.2, .37, -.61, 1.1, 'push', 'name'); on(s, .62, .4, -.6, .55, '', 'crab') } },
    stencil: { build: (s) => { legs(s, 1.1, .55); pole(s, .84); s.box(0, 1.25, -.86, 1.36, 1.06, .12, BLUE).box(0, .66, -.8, 1.5, .1, .24, STEEL) },
      signs: (s, n) => { const lit = n.kids.find((k) => k.kind.startsWith('Lit')), t = lit ? shown(lit) || ' ' : opName[n.name]; on(s, 0, 1.27, -.79, t.length > 1 ? 1.24 : .9, t, 'hole', 0, t.length < 2); if (n.name === '!=') on(s, 0, .38, -.76, .9, 'not', 'name') } },
    strip: { build: (s) => { pole(s, 2.42); for (const x of [-2, 2]) s.box(x, .5, -.85, .12, 1, .12, TEAL).box(x, .04, -.85, .3, .08, .3, IRON); s.box(0, 1.02, -.86, 4.7, .6, .12, BLUE).box(0, .68, -.8, 4.7, .1, .2, STEEL); for (let i = 0; i < 11; i++) s.box(-1.4 + i * .28, .78, -.78, .03, .1, .04, PALE) },
      signs: (s, n) => { const two = n.name === '&&', a = two ? n.kids[0].kids[1] : n.kids[1], down = !two && n.name.startsWith('<')
        if (two || !down) on(s, -1.95, 1.04, -.78, .55, shown(a), 'hole', 0, true)
        if (two || down) on(s, 1.95, 1.04, -.78, .55, shown(two ? n.kids[1].kids[1] : a), 'hole', 0, true)
        on(s, 0, .34, -.78, 1.5, two ? 'between' : down ? 'up to' : 'from', 'name') } },
    scales: { build: (s) => { s.box(0, .08, -.8, 1.1, .16, .5, WOOD).post(0, .16, -.8, .09, .06, 1.25, GOLD, 14).ball(0, 1.46, -.8, .11, GOLD) }, signs: (s, n) => on(s, 0, .5, -.66, .8, opName[n.name] || n.name) },
    counter: { build: (s) => { s.box(0, .55, -.88, 1.8, 1.1, .5, TEAL).box(0, 1.13, -.88, 1.9, .07, .56, STEEL).box(0, .8, -.62, 1.3, .5, .05, INK).box(0, 1.6, -.98, 1.7, .9, .08, TEAL).box(0, 2.07, -.95, 1.8, .06, .2, STEEL); for (const x of [-.62, .62]) s.post(x, 2.1, -.9, .13, .2, .26, ORANGE, 14) },
      signs: (s, n) => on(s, 0, 2.28, -.86, .56, opName[n.name] || n.name) },
    barrier: { build: (s) => { s.box(0, .75, -.72, .2, 1.5, .2, PALE).box(0, .06, -.72, .5, .12, .4, IRON) }, signs: (s, n) => on(s, 0, 1.72, -.68, .85, opName[n.name], 'name') },
    hoop: { build: (s) => { for (const z of [-.72, .72]) s.box(0, .8, z, .16, 1.6, .16, STONE).box(0, .05, z, .4, .1, .4, STONE); s.box(0, 1.66, 0, .2, .16, 1.75, GOLD) },
      signs: (s, n) => { on(s, 0, 1.85, .9, 1.3, String(n.type || n.name || '').replace(/^ref /, '').slice(0, 10), 'sign', .15); if (n.name && n.kind === 'FnArg') on(s, 0, .3, .82, .9, n.name, 'name') } },
    bow: { build: (s) => { s.box(0, .06, -.2, 2.3, .12, 1.4, STONE); for (const x of [-1, 1]) s.post(x, .1, -.75, .1, .08, .9, GOLD, 14).ball(x, 1.08, -.75, .14, GOLD) }, signs: (s, n) => on(s, 0, .62, -.72, 1.7, n.kids[0]?.name ?? '', 'name') },
    card: { build: (s) => { legs(s, 1.4, .75); s.box(0, 1.35, -.8, 1.75, .5, .5, TEAL).box(0, 1.0, -.6, 1.2, .2, .3, STEEL).box(0, 1.65, -.8, .5, .14, .3, ORANGE) }, signs: (s, n) => on(s, 0, 1.36, -.53, 1.5, n.kind === 'LitInterpolated' ? 'words' : n.name || n.kids[0]?.name || 'result', 'sign', 0) },
    base: { build: (s) => s.post(0, 0, -.8, .5, .42, .34, STONE, 20).post(0, .34, -.8, .46, .46, .07, GOLD, 20), signs: (s, n) => on(s, 0, .44, -.26, 1.1, nameOf(n), 'name', .3) },
    siding: { build: (s) => { for (const z of [-.4, -1]) s.box(.75, .3, z, .12, .6, .12, WOOD); s.box(.75, .5, -.7, .14, .22, .9, RED).box(.05, .05, -.7, 1.3, .07, .5, PLANK).box(COG[0], .5, -.72, .1, 1, .1, IRON).box(COG[0], .98, -.66, .52, .34, .2, TEAL).box(COG[0], .98, -.555, .42, .25, .02, INK) }, signs: (s, n) => on(s, .1, .36, -.62, 1.1, nameOf(n), 'name') },
    crank: { build: (s) => { s.box(0, .6, -.88, .8, 1.2, .5, TEAL).box(0, 1.23, -.88, .9, .07, .56, STEEL) }, signs: (s, n) => { on(s, 0, .3, -.6, 1.1, `${nameOf(n)} ${n.name}`, 'name') } },
    // Two racks on one gear: a board with a mark for every tooth, rollers to run on.
    racks: { build: rackBoard = (s) => { for (const x of [-1.1, 1.1]) s.box(x, .95, -1.02, .1, 1.9, .1, TEAL).box(x, .04, -.98, .26, .08, .3, IRON); s.box(0, HUB, -1.02, 2.3, 1.16, .06, PALE); for (let i = 0; i <= 10; i++) for (const e of [-1, 1]) s.box(HEAD + i * TOOTH - .02, HUB + e * .47, -.98, .022, i % 5 ? .1 : .2, .02, INK); flat(s, (t) => t.post(0, -1.02, HUB, .07, .07, .5, IRON, 14)) },
      signs: (s, n) => { on(s, -.85, .3, -.7, .8, opName[n.name] || n.name); if (measures(n)) on(s, .85, .3, -.7, .5, '', 'crab') } },
    points: { build: (s) => { s.box(0, .08, -.75, .7, .16, .5, IRON).post(0, .16, -.75, .06, .05, 1.1, IRON, 12) }, signs: (s, n) => on(s, 0, .45, -.5, .8, n.kind === 'While' ? 'as long' : 'if') },
    // The same racks: one tooth for each round, until the pointer has come up to the end.
    stepper: { build: (s) => rackBoard(s), signs: (s, n) => on(s, -.55, .3, -.7, 1.3, `each ${n.name || ''}`.trim(), 'name') },
    leave: { build: (s) => s.post(0, 0, -.8, .08, .06, 1.2, WOOD, 12).box(0, .04, -.8, .4, .08, .4, STONE), signs: (s, n) => on(s, .1, 1.1, -.7, 1.4, { Return: 'home', Break: 'out', Continue: 'again' }[n.kind], 'home', .1) },
    // The switch: a leaf on an axle, yes on one side and no on the other. It turns every answer over.
    flip: { build: (s) => { s.box(0, .3, -.86, 1.5, .6, .4, TEAL).box(0, .62, -.86, 1.6, .06, .46, STEEL).post(-.12, .64, -.72, .1, .06, .5, GOLD, 12).ball(-.12, 1.17, -.72, .09, GOLD); s.box(.5, 1.2, -.98, .62, 1.2, .06, STEEL); for (const x of [.2, .8]) s.box(x, 1.45, -.86, .06, 1.7, .3, TEAL); s.box(.5, 1.33, -.76, .56, .26, .05, TEAL).box(.5, 1.95, -.76, .56, .3, .05, TEAL).box(.5, 2.3, -.86, .72, .08, .36, STEEL) },
      signs: (s) => on(s, 0, .34, -.63, .9, 'not', 'name') },
    // Points with a spare: what comes full goes straight on, for an empty one the spare lies ready beside the track.
    spare: { build: (s) => { s.box(-.8, .08, -.75, .7, .16, .5, IRON).post(-.8, .16, -.75, .06, .05, 1.1, IRON, 12); s.box(.65, .2, -.95, 1.1, .4, .7, WOOD).box(.65, .43, -.95, 1.2, .06, .8, PLANK); s.box(.65, .47, -.62, 1.2, .1, .06, WOOD) },
      signs: (s, n) => { const k = n.kids[1], home = k.kind === 'Return'; on(s, -.8, .42, -.48, .9, 'if empty'); on(s, .65, home ? .8 : .24, -.56, home ? 1 : .8, home ? 'home' : 'spare', home ? 'home' : 'name', home ? .1 : .25) } },
    crate: { build: (s) => { s.box(0, .6, -.5, 1.4, 1.2, 1.1, PLANK); for (const x of [-.66, .66]) s.box(x, .6, -.5, .14, 1.26, 1.18, WOOD); s.box(0, 1.2, -.5, 1.46, .1, 1.18, WOOD) }, signs: (s, n) => { on(s, 0, .78, .07, 1.2, 'not built', 'sign', 0); on(s, 0, .3, .07, .8, n.kind, 'name', 0) } },
    crab: { build: (s) => {
      // A closed red house over the track: an opening in, an opening out, and nothing to see inside.
      s.box(0, .75, -.72, 2.1, 1.5, .3, RED).box(0, .75, .62, 2.1, 1.5, .16, RED).box(0, 1.5, -.05, 2.3, .16, 1.7, RED).box(0, .78, -.05, .3, 1.4, 1.2, INK)
      for (const x of [-1.04, 1.04]) s.box(x, 1.3, -.05, .14, .3, 1.3, IRON).box(x, .7, -.62, .14, 1.4, .14, IRON).box(x, .7, .56, .14, 1.4, .14, IRON)
      for (const x of [-.8, -.27, .27, .8]) s.ball(x, 1.3, .71, .045, GOLD).ball(x, .16, .71, .045, GOLD)
      // the crab on its roof
      const y = 1.86, z = -.1, x0 = -.72
      s.ball(x0, y, z, [.3, .2, .24], [.72, .1, .03])
      for (const e of [-1, 1]) { s.ball(x0 + e * .11, y + .26, z + .1, .075, PALE).ball(x0 + e * .11, y + .27, z + .165, .035, INK).ball(x0 + e * .42, y + .16, z + .1, [.13, .15, .1], [.72, .1, .03]); s.box(x0 + e * .34, y + .02, z + .08, .2, .08, .08, [.72, .1, .03]); for (const k of [0, 1, 2]) s.box(x0 + e * .32, y - .14, z - .12 + k * .12, .2, .05, .05, [.5, .06, .02], undefined, undefined, -e * .5) }
    }, signs: (s, n) => {
      const called = n.kind === 'Call' ? n.kids[0]?.name : n.name
      const c = contractOf(contracts, called, [n.kids[0]?.type]); s.contract = c
      on(s, .42, 2.32, -.35, 2.5, text.board(called, c.lines), '', .2)
      on(s, 0, .72, .71, 1.4, called, 'sign', 0)
      if (c.known && c.lines[0][1].includes('anything')) { wide.push(s); on(s, WIDE_X, 2.28, .1, 1.5, 'any shape', 'sign', .15) }
    } },
    gate: {},
  }
  function nameOf(n) { return n.kind === 'Let' ? n.name : n.kids.find((k) => k.role === 'target')?.name ?? n.name }
  const by = {}
  for (const s of slots) (by[s.is] ??= []).push(s)
  const bodies = {}
  signs.start()
  for (const [is, places] of Object.entries(by)) {
    places.forEach((s, i) => { s.nth = i })
    bodies[is] = many(KIND[is].build, places.map((s) => base(s)))
    for (const s of places) { const n = signs.n; KIND[is].signs?.(s, s.node); s.signs = [n, signs.n] }
  }

  many(everyShape, wide.map((s) => base(s)))

  /* ---- moving parts: one form per kind, one place per machine ---- */
  const movers = {}
  const mover = (name, is, rest, build, material) => {
    const places = [].concat(is).flatMap((k) => by[k] || []), nth = new Map(places.map((s, i) => [s, i]))
    if (!places.length) return
    const mesh = material ? new THREE.InstancedMesh(build, material, places.length) : many(build, places.map(() => new M4()))
    if (material) { mesh.frustumCulled = false; group.add(mesh) }
    const m = new M4(), set = (s, local) => { mesh.setMatrixAt(nth.get(s), base(s).multiply(local)); mesh.instanceMatrix.needsUpdate = true }
    movers[name] = { mesh, set, home: (s) => set(s, rest) }
    for (const s of places) set(s, rest)
    return m
  }
  const at = (x, y, z, turn = 0, axis = 'Z', k = 1) => new M4().makeTranslation(x, y, z).multiply(new M4()['makeRotation' + axis](turn)).multiply(new M4().makeScale(k, k, k))
  const lift = cranes(THREE, mover, movers, make.tones)
  for (const k of ['gripper', 'putter']) for (const s of by[k] || []) lift.home(s)
  // The telescope on the gauge turns to the list and reads its count from afar. Its eye looks along +z.
  mover('scope', 'gauge', at(0, 1.36, -.86), (s) => {
    const tube = (y, r, top, long, z, tone) => s.turned(new M4().makeRotationX(Math.PI / 2).setPosition(0, 0, z), (t) => t.post(0, 0, 0, r, top, long, tone, 20))
    tube(0, .085, .1, .42, -.2, YELLOW); tube(0, .12, .13, .13, .2, INK); tube(0, .135, .135, .025, .32, GOLD); tube(0, .105, .105, .012, .325, [.25, .5, .62]); tube(0, .06, .06, .12, -.31, INK); tube(0, .07, .07, .03, -.33, GOLD); tube(0, .095, .095, .025, -.02, GOLD)
    s.box(0, .13, 0, .03, .05, .22, INK); for (const x of [-.12, .12]) s.box(x, -.06, 0, .03, .2, .07, STEEL).ball(x * 1.15, 0, 0, [.02, .045, .045], GOLD)
    s.box(0, -.15, 0, .28, .03, .12, STEEL)
  })
  const aim = (s, x, y, z) => { const dx = x, dy = y - 1.36, dz = z + .86; movers.scope.set(s, new M4().makeRotationY(Math.atan2(dx, dz)).multiply(new M4().makeRotationX(-Math.atan2(dy, Math.hypot(dx, dz)))).setPosition(0, 1.36, -.86)) }
  mover('door', 'lock', at(0, 0, -.68), (s) => { for (const y of [.3, .62, .94]) for (let i = 0; i < 4; i++) s.box(0, y, .2 + i * .33, .09, .2, .33, i % 2 ? PALE : RED); for (const z of [.1, 1.26]) s.box(.01, .62, z, .13, .9, .09, IRON) })
  mover('beam', 'scales', at(0, 1.42, -.72), (s) => s.box(0, 0, 0, 1.9, .08, .1, GOLD).ball(0, 0, .04, .09, GOLD))
  for (const e of [-1, 1]) mover(e < 0 ? 'panL' : 'panR', 'scales', at(e * .88, .8, -.72), (s) => { s.post(0, 0, 0, .3, .38, .07, GOLD, 18); for (const a of [-.28, .28]) s.box(a, .32, 0, .02, .62, .02, IRON) })
  const rack = (up) => (s) => { const n = 13; s.box(HEAD - n * TOOTH / 2, up * .13, 0, n * TOOTH, .1, .12, up > 0 ? BLUE : GREEN); for (let i = 0; i < n; i++) s.box(HEAD - (i + .5) * TOOTH, up * .045, 0, TOOTH * .5, .09, .12, STEEL); s.box(HEAD, up * .2, .02, .08, .3, .2, up > 0 ? BLUE : GREEN) }
  const RACKED = ['racks', 'stepper']
  mover('rackA', RACKED, at(0, HUB + REACH, -.82), rack(1)); mover('rackB', RACKED, at(0, HUB - REACH, -.82), rack(-1))
  mover('gear', RACKED, at(0, HUB, -.82), (s) => { flat(s, (t) => t.post(0, 0, -.07, REACH - .05, REACH - .05, .14, GOLD, 24).post(0, 0, .06, .1, .1, .06, IRON, 14)); for (let i = 0; i < 12; i++) { const a = i * Math.PI / 6; s.box(Math.sin(a) * (REACH - .015), Math.cos(a) * (REACH - .015), 0, .075, .1, .13, GOLD, undefined, undefined, a) } s.box(0, REACH * .55, .08, .06, .2, .03, INK) })
  mover('lever', RACKED, at(0, HUB, -.62), (s) => { s.box(0, (1.05 - HUB + .22) / 2, 0, .1, 1.05 + HUB - .22, .06, ORANGE).ball(0, 1.05, 0, .13, ORANGE); flat(s, (t) => t.post(0, 0, -.05, .12, .12, .1, IRON, 14)) })
  mover('bar', 'barrier', at(0, .72, -.6), (s) => { for (let i = 0; i < 5; i++) s.box(0, 0, .16 + i * .28, .1, .13, .28, i % 2 ? PALE : RED); s.ball(0, 0, 0, .13, IRON) })
  mover('arrow', 'points', at(0, 1.42, -.72), (s) => { s.box(0, 0, 0, .7, .16, .08, GOLD); for (let i = 0; i < 5; i++) s.box(.4 + i * .06, 0, 0, .06, .44 - i * .09, .08, GOLD) })
  mover('turn', 'spare', at(-.8, 1.42, -.72), (s) => { s.box(0, 0, 0, .7, .16, .08, GOLD); for (let i = 0; i < 5; i++) s.box(.4 + i * .06, 0, 0, .06, .44 - i * .09, .08, GOLD) })
  const cogwheel = (teeth, r, thick, tone) => (s) => { flat(s, (t) => t.post(0, 0, -thick / 2, r * .86, r * .86, thick, tone, 24).post(0, 0, -thick * .7, r * .22, r * .22, thick * 1.4, IRON, 12)); for (let i = 0; i < teeth; i++) { const a = i * Math.PI * 2 / teeth; s.box(Math.sin(a) * r * .95, Math.cos(a) * r * .95, 0, r * Math.min(.3, 2.2 / teeth), r * .3, thick, tone, undefined, undefined, -a) } s.box(0, r * .5, thick * .55, r * .13, r * .5, .02, INK) }
  // The switch that turns an answer over is a rocker with a cup on one side and a slide on the
  // other. Behind the window the slide shows green; a yes in the cup is heavy and lifts it to red.
  mover('rocker', 'flip', at(-.12, 1.17, -.66), (s) => { s.box(.04, 0, 0, 1.28, .07, .08, GOLD).post(-.56, .03, 0, .2, .27, .1, ORANGE, 18).box(-.56, .02, 0, .1, .08, .1, IRON); flat(s, (t) => t.post(0, 0, -.06, .1, .1, .14, IRON, 14)) })
  mover('slide', 'flip', at(.5, 1.63, -.84), (s) => s.box(0, 0, 0, .5, .32, .05, GREEN).box(0, -.32, 0, .5, .32, .05, RED).box(0, -.47, .1, .08, .08, .22, IRON))
  // An arm as on a railway: up is yes, level is no.
  const arm = (s) => s.box(.24, 0, 0, .5, .13, .05, RED).box(.42, 0, .03, .07, .13, .02, PALE).ball(0, 0, .02, .07, IRON)
  mover('arm', 'stencil', at(...ARMS.stencil), arm); mover('armB', 'strip', at(...ARMS.strip), arm)
  // The counter turns three wheels: one for each number, and the one between them for the sum.
  mover('wheelL', 'counter', at(-.52, 1.55, -.8), cogwheel(8, .24, .1, ORANGE)); mover('wheelR', 'counter', at(.52, 1.55, -.8), cogwheel(8, .24, .1, ORANGE)); mover('wheelM', 'counter', at(0, 1.55, -.8), cogwheel(10, .3, .1, GOLD))
  mover('stamp', 'card', at(0, .86, -.42), (s) => s.post(0, .05, 0, .06, .06, .5, IRON, 12).box(0, 0, 0, .7, .1, .42, STEEL).box(0, .08, 0, .5, .08, .3, ORANGE))
  mover('wheel', 'crank', at(0, .82, -.55), (s) => { for (let i = 0; i < 20; i++) { const a = i / 20 * Math.PI * 2; s.ball(Math.sin(a) * .36, Math.cos(a) * .36, 0, .06, ORANGE) } for (const a of [0, Math.PI / 3, -Math.PI / 3]) s.box(0, 0, 0, .05, .7, .05, ORANGE, undefined, undefined, a); s.box(0, .36, .12, .07, .07, .26, WOOD) })
  // A yes falls on this plate, and its weight pushes the rod.
  mover('pedal', 'points', PEDAL(at, 0), (s) => s.box(0, 0, 0, .66, .07, .42, ORANGE).box(0, .06, .2, .66, .1, .04, IRON).box(0, -.22, 0, .1, .4, .1, IRON))
  // The gear a new list rides over: every block turns it one tooth on.
  mover('cog', 'siding', at(...COG), cogwheel(8, .27, .1, GOLD))
  // Gears that roll beside a list that stands in its yard: one block, one tooth.
  const rollers = many(cogwheel(5, ROLL, .12, GOLD), Array.from({ length: 16 }, () => new M4())); rollers.count = 0
  const cars = trains(THREE, make, group)
  const lampAt = { racks: [-1.1, 2.02, -1.02], stencil: [0, 1.92, -.86], strip: [2.2, 1.5, -.86], scales: [0, 1.75, -.8], barrier: [0, 2.1, -.72], lock: [0, 2.1, .8], spare: [-.8, 1.8, -.72] }
  const lit = new Map(), lampSlots = slots.filter((s) => lampAt[s.is])
  let lamps = null
  if (lampSlots.length) {
    lamps = new THREE.InstancedMesh(new THREE.SphereGeometry(.13, 12, 8), new THREE.MeshStandardMaterial({ roughness: .3 }), lampSlots.length); lamps.frustumCulled = false
    lampSlots.forEach((s, i) => { lit.set(s, i); lamps.setMatrixAt(i, base(s, ...lampAt[s.is])); lamps.setColorAt(i, new THREE.Color(0x59636b)) }); group.add(lamps)
  }
  const lampColour = [0x59636b, 0x35c95f, 0xe0402a].map((c) => new THREE.Color(c))
  const lamp = (s, k) => { const i = lit.get(s); if (i == null) return; lamps.setColorAt(i, lampColour[k]); lamps.instanceColor.needsUpdate = true }

  /* ---- what was proved: a golden flag; what stays open: a post for the guard ---- */
  const proved = [], open = [], refused = []
  for (const s of slots) {
    let yes = false, no = false, never = false
    for (const id of s.nodes) for (const [, ok] of checks.get(id) || []) ok < 0 ? (never = true) : ok ? (yes = true) : (no = true)
    if (never) s.refused = true, refused.push(s)
    if (yes) s.proved = true, proved.push(s)
    if (no) s.open = true, open.push(s)
  }
  const yellow = many((s) => { s.post(0, 0, 0, .04, .03, 1.9, WOOD).ball(0, 1.92, 0, .07, GOLD); s.sheet((u, v) => [.03 + u * .72, 1.86 - v * .44 * (1 - u * .12) - u * .05, Math.sin(u * 6) * .06 * u], 10, 3, YELLOW, .02) }, proved.map((s) => base(s, -s.w / 2 + .12, 0, -1.12)))
  many((s) => { s.box(0, .75, 0, .8, 1.5, .5, PALE).roof(0, 1.5, 0, 1, .4, .7, RED); for (const y of [.35, .85, 1.3]) s.box(0, y, .02, .82, .16, .5, RED); s.box(0, .6, .24, .5, 1.1, .06, INK) }, open.map((s) => base(s, -s.w / 2 + .3, 0, -1.1)))

  // Shown to be wrong: a crossed board bars the way, whatever comes.
  many((s) => { for (let i = 0; i < 5; i++) s.box(1.35, .72, -.64 + i * .32, .1, .24, .32, i % 2 ? PALE : RED); for (const z of [-.86, .86]) s.box(1.35, .55, z, .16, 1.1, .16, WOOD); for (const e of [-1, 1]) s.box(1.35, 1.35, .9, .95, .2, .08, RED, undefined, undefined, e * .785) }, refused.filter((s) => s.is !== 'lock').map((s) => base(s)))

  /* ---- land, tracks ---- */
  const G = { at: [], tone: [], no: [], ix: [] }
  const face = (pts, tone, n = [0, 1, 0]) => { const k = G.at.length / 3; for (const p of pts) G.at.push(...p), G.tone.push(...tone), G.no.push(...n); for (let i = 1; i < pts.length - 1; i++) G.ix.push(k, k + i, k + i + 1) }
  // The sleepers say which way it goes: brown on, blue once more, yellow home.
  const TIE = { main: [.24, .15, .08], back: [.13, .33, .5], continue: [.13, .33, .5], return: [.72, .48, .07], end: [.72, .48, .07], break: [.62, .27, .08] }
  const H = { at: [], no: [], ix: [] }
  /* A low fence runs round each function; only the garden gate is open. */
  const PALEWOOD = [.62, .47, .29], DARKWOOD = [.40, .28, .16], round = all.reduce((n, net) => { const o = outline(net); return n + 2 * (o.x1 - o.x0 + o.z1 - o.z0) }, 0), pitch = Math.max(.8, Math.min(1.6, round / 520))
  function fence(net) {
    const { x0, z0, x1, z1 } = outline(net), z = net.at(0, net.gate[1])[1], y = LEVEL - .03
    const slab = (x, z, ux, uz, long, wide, y0, y1, tone) => {
      const p = (a, b, y) => [x + ux * a * long - uz * b * wide, y, z + uz * a * long + ux * b * wide]
      face([p(-1, -1, y1), p(-1, 1, y1), p(1, 1, y1), p(1, -1, y1)], tone)
      for (const s of [-1, 1]) face([p(-1, s, y0), p(1, s, y0), p(1, s, y1), p(-1, s, y1)], tone.map((v) => v * .85), [-uz * s, 0, ux * s])
    }
    // Over the ramps the rails lean with the ground; the posts stay upright.
    const run = ([ax, az], [bx, bz]) => {
      const l = Math.hypot(bx - ax, bz - az), ux = (bx - ax) / l, uz = (bz - az) / l, n = Math.max(1, Math.round(l / pitch)), up = (z) => net.y(net.in(0, z)[1])
      const cuts = (net.bends || []).map((q) => net.at(0, q)[1]).filter((q) => (q - az) * (q - bz) < -1e-6).sort((p, q) => (p - q) * (bz > az ? 1 : -1)), marks = [az, ...cuts, bz]
      for (let i = 1; i < marks.length; i++) {
        const [q, r] = [marks[i - 1], marks[i]], [p, o] = marks.length === 2 ? [ax, bx] : [ax, ax], h0 = up(q) + y, h1 = up(r) + y
        for (const h of [.10, .19]) {
          const top = [h0 + h + .035, h1 + h + .035], low = [h0 + h, h1 + h], w = .012, at_ = (e, s, v) => [(e ? o : p) - uz * s * w, v[e], (e ? r : q) + ux * s * w]
          face([at_(0, -1, top), at_(0, 1, top), at_(1, 1, top), at_(1, -1, top)], PALEWOOD)
          for (const s of [-1, 1]) face([at_(0, s, low), at_(1, s, low), at_(1, s, top), at_(0, s, top)], PALEWOOD.map((v) => v * .85), [-uz * s, 0, ux * s])
        }
      }
      for (let i = 0; i < n; i++) { const X = ax + (bx - ax) * i / n, Z = az + (bz - az) * i / n, g = y + up(Z); slab(X, Z, ux, uz, .035, .03, g, g + .28, DARKWOOD); slab(X, Z, uz, ux, .03, .035, g, g + .28, DARKWOOD) }
    }
    run([x0, z + GATE_S * SCALE], [x0, z1]); run([x0, z1], [x1, z1]); run([x1, z1], [x1, z0]); run([x1, z0], [x0, z0]); run([x0, z0], [x0, z - GATE_N * SCALE])
  }
  const Y = .045, condOf = (net, t) => { const c = net.all.get(t.node)?.kids.find((k) => k.role === 'cond'); return c && net.place.get(c.id) }
  /** The machine that sets these points: the racks of the question, or the points with their pedal. */
  const keyOf = (net, t) => { const n = net.all.get(t.node), c = condOf(net, t); return c?.is === 'racks' ? c : n && net.slots.find((q) => q.id === n.id && (q.is === 'points' || q.is === 'stepper')) }
  const hinged = (net, t) => t.kind === 'case' && !!keyOf(net, t) && net.tracks.some((q) => q.kind === 'case' && q.yes && !q.lost && q.node === t.node)
  for (const net of all) for (const t of net.tracks) {
    if (t.lost) continue
    const line = bent(net, rounded(cutTo(t.pts, t.shared ? (t.shared - 1) * .5 : Infinity), .5)).map(([x, z]) => [...net.at(x, z), LEVEL + net.y(z)]), tone = TIE[t.kind] || TIE.main
    // Where the points can be set the first piece is not laid: the tongue lies there.
    const open = hinged(net, t) ? TONGUE * SCALE : 0
    let run = 0, tie = 0, arrow = 1.2
    for (let i = 1; i < line.length; i++) {
      const [ax, az, ay] = line[i - 1], [bx, bz, by] = line[i], l = Math.hypot(bx - ax, bz - az), hang = (by - ay) / l
      if (l < 1e-4) continue
      const ux = (bx - ax) / l, uz = (bz - az) / l, nx = -uz, nz = ux
      const strip = (a, b, off, wide, y, tone) => { const p = (k, s) => [ax + ux * k + nx * (off + s * wide), ay + hang * k + y, az + uz * k + nz * (off + s * wide)]; face([p(a, -1), p(a, 1), p(b, 1), p(b, -1)], tone) }
      // The heap of gravel: flat under the sleepers, sloping to the ground at both sides.
      { const k = H.at.length / 3, up = Y - .004; for (const [x, z, h] of [[ax, az, ay], [bx, bz, by]]) for (const [o, y, n] of [[-.36, -.028, -.8], [-.25, up, -.3], [.25, up, .3], [.36, -.028, .8]]) { H.at.push(x + nx * o, h + y, z + nz * o); H.no.push(nx * n - ux * hang, 1, nz * n - uz * hang) } for (const q of [0, 1, 2]) H.ix.push(k + q, k + q + 1, k + q + 4, k + q + 1, k + q + 5, k + q + 4) }
      for (const e of [-.16, .16]) { const f = Math.max(0, open - run); if (f >= l) continue; strip(f, l, e, .022, Y + .03, [.75, .78, .8]); const o = e + .022, fx = ax + ux * f, fz = az + uz * f, fy = ay + hang * f + Y; face([[fx + nx * o, fy + .03, fz + nz * o], [fx + nx * o, fy, fz + nz * o], [bx + nx * o, by + Y, bz + nz * o], [bx + nx * o, by + Y + .03, bz + nz * o]], [.35, .36, .38], [nx, 0, nz]) }
      for (; tie < run + l; tie += .25) strip(tie - run - .04, tie - run + .04, 0, .22, Y + .012, tone)
      for (; arrow < run + l; arrow += 2.6) { const k = arrow - run, p = (a, s) => [ax + ux * (k + a) + nx * s, ay + hang * (k + a) + Y + .034, az + uz * (k + a) + nz * s]; for (const e of [-1, 1]) { const q = [p(.1, 0), p(.02, 0), p(-.08, e * .12), p(0, e * .12)]; face(e > 0 ? q : q.reverse(), [.95, .93, .85]) } }
      run += l
    }
  }
  for (const net of all) fence(net)
  /* ---- the points: lever, rod, crank, link and a tongue that bends, all one chain ---- */
  const chains = new Map()
  for (const net of all) for (const t of net.tracks) if (t.yes && !t.lost && hinged(net, t)) chains.set(keyOf(net, t), t)
  const tuned = new Map(), throw_ = (s, k) => { if (tuned.has(s)) tuned.get(s)(k); else if (s.is === 'points') { movers.pedal.set(s, PEDAL(at, k)); movers.arrow.set(s, at(0, 1.42, -.72, -.9 * k)) } }
  if (chains.size) {
    const PART = 8, EACH = PART * 2 + 6, parts = new THREE.InstancedMesh(cube(THREE), new THREE.MeshStandardMaterial({ roughness: .45 }), chains.size * EACH), M = new M4(), X = new THREE.Vector3(), U = new THREE.Vector3(), W = new THREE.Vector3(), C = new THREE.Color()
    parts.frustumCulled = false; parts.userData.casts = true; group.add(parts)
    // A straight piece between two places on the plain, in the frame of the function.
    const piece = (i, net, a, b, y, wide, high) => { const [ax, az] = net.at(...a), [bx, bz] = net.at(...b), l = Math.hypot(bx - ax, bz - az) || 1e-4; X.set(bx - ax, 0, bz - az); W.set(-(bz - az) / l * wide * SCALE, 0, (bx - ax) / l * wide * SCALE); U.set(0, high * SCALE, 0); M.makeBasis(X, U, W).setPosition((ax + bx) / 2, LEVEL + net.y((a[1] + b[1]) / 2) + y * SCALE, (az + bz) / 2); parts.setMatrixAt(i, M) }
    let nth = 0
    for (const [s, t] of chains) {
      const from = nth++ * EACH, [x0, z0] = t.pts[0], bent = along(rounded(t.pts, .5), TONGUE, PART)
      for (let i = 0; i < EACH; i++) parts.setColorAt(from + i, C.setRGB(...(i < PART * 2 ? [.82, .85, .88] : i === EACH - 1 ? IRON_ : ORANGE)))
      const turns = s.net.slots.find((q) => q.is === 'points' && q.id === t.node)
      const px = x0 + 1.02 + ARM, pz = z0 - 1.1, tip = 5 // the link holds the tongue at its fifth joint
      tuned.set(s, (k) => {
        const p = bent.map(([x, z], i) => [mixed(x0 + i * TONGUE / PART, x, k), mixed(z0, z, k)])
        for (const e of [-1, 1]) for (let i = 0; i < PART; i++) {
          const side = (j) => { const a = p[Math.max(0, j - 1)], b = p[Math.min(PART, j + 1)], l = Math.hypot(b[0] - a[0], b[1] - a[1]); return [p[j][0] - (b[1] - a[1]) / l * e * .32, p[j][1] + (b[0] - a[0]) / l * e * .32] }
          piece(from + (e + 1) / 2 * PART + i, s.net, side(i), side(i + 1), .13, .07, .08)
        }
        // The crank turns the way of the rod into the way of the link.
        const a = (2 * k - 1) * SWING, c = Math.cos(a), q = Math.sin(a), n = from + PART * 2
        const one = [px + .5 * q, pz + .5 * c], two = [px - ARM * c, pz + ARM * q], foot = [s.x + .5 * q, z0 - .6]
        piece(n, s.net, foot, one, .24, .08, .08); piece(n + 1, s.net, [px, pz], one, .24, .11, .07); piece(n + 2, s.net, [px, pz], two, .24, .11, .07); piece(n + 3, s.net, two, p[tip], .1, .08, .05)
        { const a = p[tip - 1], b = p[tip + 1], l = Math.hypot(b[0] - a[0], b[1] - a[1]), u = -(b[1] - a[1]) / l * .4, v = (b[0] - a[0]) / l * .4; piece(n + 4, s.net, [p[tip][0] - u, p[tip][1] - v], [p[tip][0] + u, p[tip][1] + v], .1, .1, .05) }
        piece(n + 5, s.net, [px - .12, pz], [px + .12, pz], .12, .24, .24)
        parts.instanceMatrix.needsUpdate = true
        if (turns) movers.arrow.set(turns, at(0, 1.42, -.72, -.9 * k))
        if (s.is === 'points') movers.pedal.set(s, PEDAL(at, k))
      })
    }
  }
  /** The racks stand `a` and `b` teeth out; gear, lever and points follow from that. */
  const racked = (s, a, b, op, lift = 0, per = 1) => {
    const net = a - b, d = net * per
    movers.rackA.set(s, at(a * TOOTH, HUB + REACH + lift * .07, -.82)); movers.rackB.set(s, at(b * TOOTH, HUB - REACH, -.82)); movers.gear.set(s, at(0, HUB, -.82, -net * Math.PI / 6))
    const far = clamp1(op === '==' ? 1 - Math.abs(d) : op === '!=' ? Math.abs(d) : op[1] === '=' ? 1 - d : -d), k = far * far * (3 - 2 * far)
    movers.lever.set(s, at(0, HUB, -.62, Math.asin(.5 * Math.sin((2 * k - 1) * SWING) / (HUB - .24)))); throw_(s, k)
  }
  const opOf = (s) => (s.is === 'stepper' ? '<' : s.node.name)
  // Where racks set the points nothing has to fall on a pedal.
  const driven = new Set([...chains].filter(([k]) => k.is === 'racks').map(([k, t]) => k.net.slots.find((q) => q.is === 'points' && q.id === t.node)))
  const unrack = () => { for (const k of RACKED) for (const s of by[k] || []) { s.out = null; racked(s, 0, 0, opOf(s)) } for (const s of by.points || []) { s.thrown = 0; if (driven.has(s)) movers.pedal.set(s, at(0, .5, -.3, 0, 'Z', 1e-4)); else throw_(s, 0) } }
  unrack()
  const land = new THREE.BufferGeometry()
  land.setAttribute('position', new THREE.BufferAttribute(new Float32Array(G.at), 3)); land.setAttribute('normal', new THREE.BufferAttribute(new Float32Array(G.no), 3)); land.setAttribute('color', new THREE.BufferAttribute(new Float32Array(G.tone), 3)); land.setIndex(new THREE.BufferAttribute(new Uint32Array(G.ix), 1))
  const heap = new THREE.BufferGeometry()
  heap.setAttribute('position', new THREE.BufferAttribute(new Float32Array(H.at), 3)); heap.setAttribute('normal', new THREE.BufferAttribute(new Float32Array(H.no), 3)); heap.setIndex(new THREE.BufferAttribute(new Uint32Array(H.ix), 1))
  group.add(new THREE.Mesh(heap, ballast))
  // A hair nearer to the eye than the gravel it lies on. The card's own offset
  // goes wrong here: it grows without bounds where a face reaches past the eye.
  const plate = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: .92, side: THREE.DoubleSide })
  plate.userData.nearer = .9992
  group.add(new THREE.Mesh(land, plate))
  // Which way at the points; whose list lies where; what the function is called.
  const posts = [], beds = []
  for (const net of all) {
    for (const t of net.tracks) if (t.kind === 'case') { const [x, z] = t.pts[0]; if (t.yes) sign(net, x - 1, .35, z + 1.15, .8, 'yes', 'yes', .5); else sign(net, x + 1.5, .35, z - .95, .8, 'no', 'no', .5) }
    for (const y of net.yards) y.lists.forEach((name, i) => { const mid = net.at(y.x + (y.dir ?? 1) * y.w / 2, y.z + i * y.step); beds.push(new M4().makeTranslation(mid[0], LEVEL + net.y(y.z + i * y.step), mid[1]).scale(new THREE.Vector3(Math.max(y.w, 3.4) * SCALE, SCALE, 1.1 * .56 * SCALE))); sign(net, y.x - .1, .14, y.z + i * y.step, 1.1, name, 'name', 1.25) })
    { const [X, Z] = net.at(FENCE - AWAY, net.gate[1] + MID), w = 1.2 * SCALE, h = w / 2, c = Math.cos(TURN), s = Math.sin(TURN), o = .1 * SCALE
      signs.put([X - s * o, LEVEL + net.y(net.gate[1]) + 4.42 * SCALE, Z + c * o], [w * c, 0, w * s], [0, h, 0], text.cell(net.name, 'word')); posts.push([net, FENCE, net.gate[1]]) }
  }
  many(garden, posts.map(([net, x, z]) => { const [X, Z] = net.at(x, z); return new M4().makeTranslation(X, LEVEL + net.y(z), Z).scale(new THREE.Vector3(SCALE, SCALE, SCALE)) }))
  // The small screen beside the gate: how many of the checks in here are passed.
  // High enough that the first sign on the track stands below its lines.
  const HIGH = 1.95
  const told = all.filter((net) => rows?.get(net.name)?.length).map((net) => ({ name: net.name, rows: rows.get(net.name), x: net.at(-1.1, 0)[0], z: outline(net).z0 + .12 * SCALE, up: net.y(0) }))
  many((s) => { for (const x of [-1.1, 1.1]) s.box(x, (HIGH - .8) / 2, 0, .16, HIGH - .8, .16, WOOD); s.box(0, HIGH, 0, 2.7, 1.74, .16, DARK).box(0, HIGH + .93, .08, 2.86, .12, .4, WOOD) }, told.map((m) => new M4().makeTranslation(m.x, LEVEL + m.up, m.z).scale(new THREE.Vector3(SCALE, SCALE, SCALE))))
  const screens = monitors(THREE, told.map((m) => ({ ...m, y: LEVEL + m.up + HIGH * SCALE, z: m.z + .09 * SCALE, w: 2.52 * SCALE, h: 1.575 * SCALE })), small); group.add(screens.mesh)
  // Each list has a bed of its own to lie on.
  many((s) => { s.box(0, .02, 0, 1, .04, 1, WOOD).box(0, .05, 0, .985, .03, .86, STONE) }, beds)
  const written_ = signs.done()
  /** A machine comes up out of the ground: 0 is not there yet, 1 is its full size. */
  const whole = signs.mesh.geometry.attributes.position, before = whole.array.slice()
  const grow = (s, k) => {
    k = Math.max(k, 1e-4); const foot = base(s), up = foot.clone().multiply(new M4().makeScale(k, k, k)).multiply(foot.clone().invert()), m = new M4(), v = new THREE.Vector3(), put = (mesh, i, home) => { mesh.setMatrixAt(i, m.multiplyMatrices(up, home)); mesh.instanceMatrix.needsUpdate = true }
    if (bodies[s.is]) put(bodies[s.is], s.nth, foot)
    if (lit.has(s)) put(lamps, lit.get(s), base(s, ...lampAt[s.is]))
    if (yellow && s.proved) put(yellow, proved.indexOf(s), base(s, -s.w / 2 + .12, 0, -1.12))
    for (let i = s.signs[0] * 4; i < s.signs[1] * 4; i++) { v.fromArray(before, i * 3).applyMatrix4(up); whole.setXYZ(i, v.x, v.y, v.z) }
    whole.needsUpdate = true
  }
  group.traverse((o) => { if (o.isMesh && o !== signs.mesh && o !== moving.mesh && o.geometry !== land) o.userData.casts = true })
  if (lamps) lamps.userData.casts = false

  /** Which machine lies under a point of the plain. */
  const find = (x, z) => {
    for (const net of all) { const [a, b] = net.in(x, z); for (const s of net.slots) if (Math.abs(a - s.x) < s.w / 2 + .1 && b > s.z - 1.6 && b < s.z + .9) return s }
    return null
  }
  return { group, grow, screens, slots, by, movers, racked, unrack, throw_, rollers, cars, cranes: lift, aim, lamp, text, live, moving, signs, sign, find, base, at, proved, open, refused, nets, written: written_, contract: (s) => s.contract }
}

/* The racks: height of the gear, its reach, one tooth, where a rack that is in
   ends; the tongue of the points: how long it is, and the arm that moves it. */
export const HUB = 1.25, TOOTH = .16, REACH = 12 * TOOTH / Math.PI / 2, HEAD = .3
/* The gear at a siding; the pedal of the points, up or pressed down by k; the
   gears beside a list: five teeth, one for each block. */
export const COG = [-.8, .36, -.42], ROLL = 5 * PITCH / Math.PI / 2
const PEDAL = (at, k) => at(0, .62 - .2 * k, -.42)
const TONGUE = 1.25, ARM = .4, SWING = .45, IRON_ = [.2, .22, .25]
const mixed = (a, b, k) => a + (b - a) * k, clamp1 = (k) => Math.min(1, Math.max(0, k))
/** A box of one by one by one around the origin. */
function cube(THREE) {
  const at = [], turned = []
  for (const axis of [0, 1, 2]) for (const e of [-.5, .5]) {
    const [u, v] = [(axis + 1) % 3, (axis + 2) % 3], c = [[-.5, -.5], [.5, -.5], [.5, .5], [-.5, .5]].map(([a, b]) => { const p = [0, 0, 0]; p[axis] = e; p[u] = a; p[v] = b; return p })
    for (const i of e > 0 ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2]) { at.push(...c[i]); turned.push(...[0, 1, 2].map((k) => k === axis ? e * 2 : 0)) }
  }
  const g = new THREE.BufferGeometry()
  g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(at), 3)); g.setAttribute('normal', new THREE.BufferAttribute(new Float32Array(turned), 3))
  return g
}
/** `n` + 1 places on a line, evenly over its first `long`. */
function along(pts, long, n) {
  const out = [pts[0]]; let i = 1, gone = 0
  for (let j = 1; j <= n; j++) {
    const want = long * j / n
    for (; i < pts.length; i++) { const l = Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]); if (gone + l >= want) { const f = (want - gone) / l; out.push([mixed(pts[i - 1][0], pts[i][0], f), mixed(pts[i - 1][1], pts[i][1], f)]); break } gone += l }
  }
  return out
}

/* The garden gate: the opening to the north and south of the track, the arch with
   its board turned to where one looks from, both leaves open to the inside. */
const GATE_N = 1.15, GATE_S = 1.6, MID = (GATE_S - GATE_N) / 2, TURN = .3, AWAY = .5
function garden(s) {
  const POST = [.40, .28, .16], PALE_ = [.70, .55, .35], R = (GATE_N + GATE_S) / 2, c = Math.cos(TURN), q = Math.sin(TURN)
  for (const z of [-GATE_N, GATE_S]) s.box(0, 1, z, .2, 2.1, .2, POST).box(0, 2.05, z, .3, .08, .3, PALE_)
  const ring = (a) => [[-.09, 0], [.09, 0], [.09, .16], [-.09, .16]].map(([x, o]) => [x, 2 + (.45 + o) * Math.sin(a), MID + (R + o * .4) * Math.cos(a)])
  for (let i = 0; i < 6; i++) s.loft(ring(i / 6 * Math.PI), ring((i + 1) / 6 * Math.PI), PALE_)
  // The back of the board, turned like the board.
  const back = (y) => [[-1.16, -.03], [1.16, -.03], [1.16, .05], [-1.16, .05]].map(([a, b]) => [a * c - b * q - AWAY, y, MID + a * q + b * c])
  s.loft(back(3.9), back(4.94), POST)
  // Two arms carry it, from the bow up to its lower edge.
  for (const o of [-.6, .6]) { const at = (x, y, z) => [[-.05, -.05], [.05, -.05], [.05, .05], [-.05, .05]].map(([a, b]) => [x + a, y, z + b]); s.loft(at(0, 2.4, MID + o * .9), at(-AWAY - o * q, 4, MID + o * c), POST) }
  for (const [z, o] of [[-GATE_N, -1], [GATE_S, 1]]) {
    for (let i = 0; i < 4; i++) s.box(.24 + i * .3, .52 + .07 * Math.sin(i / 3 * Math.PI), z + o * .05, .17, .9 + .14 * Math.sin(i / 3 * Math.PI), .05, PALE_)
    for (const y of [.3, .75]) s.box(.7, y, z + o * .1, 1.25, .1, .05, POST)
  }
}

/** The way with its corners taken round. */
export function rounded(pts, r) {
  const out = [pts[0]]
  for (let i = 1; i < pts.length - 1; i++) {
    const a = pts[i - 1], b = pts[i], c = pts[i + 1], la = Math.hypot(b[0] - a[0], b[1] - a[1]), lc = Math.hypot(c[0] - b[0], c[1] - b[1]), k = Math.min(r, la / 2, lc / 2)
    if (la < 1e-3 || lc < 1e-3) continue
    const p = [b[0] + (a[0] - b[0]) / la * k, b[1] + (a[1] - b[1]) / la * k], q = [b[0] + (c[0] - b[0]) / lc * k, b[1] + (c[1] - b[1]) / lc * k]
    if (Math.abs((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])) < 1e-4) { out.push(b); continue }
    for (let j = 0; j <= 4; j++) { const t = j / 4, u = 1 - t; out.push([u * u * p[0] + 2 * u * t * b[0] + t * t * q[0], u * u * p[1] + 2 * u * t * b[1] + t * t * q[1]]) }
  }
  out.push(pts[pts.length - 1])
  return out
}
function cutTo(pts, long) {
  const out = [pts[0]]
  for (let i = 1; i < pts.length; i++) {
    const [ax, az] = pts[i - 1], [bx, bz] = pts[i], l = Math.hypot(bx - ax, bz - az)
    if (l > long) { out.push([ax + (bx - ax) * long / l, az + (bz - az) * long / l]); return out }
    long -= l; out.push([bx, bz])
  }
  return out
}
