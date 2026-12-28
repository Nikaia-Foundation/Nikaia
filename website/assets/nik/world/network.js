/* The network of one function, made from its nodes in data/tree.json and from
   nothing else. Pure data: no three.js, no numbers for one function.

   x runs along the track, z towards the eye. A function is a chain of
   stations, one per statement, laid out in rows like the lines of a page: every
   row runs to the right, and a plain piece of track leads back to the next.
   An If is a pair of points: "no" goes straight on, "yes" down to its own lane
   on its own piece of land. A loop is a piece of land with a yard on it, where
   the lists it works on stand still. Every jump (return, break, continue) is a
   branch that is led there by itself through the free land. */

export const WIDE = {
  gauge: 2.2, gripper: 2.3, coupler: 2.4, stencil: 1.9, scales: 2.7, counter: 2.3, barrier: 1.3, strip: 5, racks: 2.7, hoop: 1.5,
  bow: 2.6, card: 2.2, base: 1.7, siding: 2.2, crank: 1.7, points: 1.8, stepper: 2.7, leave: 1.9, flip: 2, spare: 3, crate: 2, gate: 2.4, crab: 3, lock: 2.4, putter: 2.3,
}
/* A cart with its train: the first wagon behind it, the others behind that one. */
export const TRAIN = { first: 2.4, next: 1.24, most: 4 }
/* A list lies this far behind the machines of a loop, so that none stands before it. */
const CLEAR = 3.3
const GAP = .5, REST = 1.2, YARD = 1.25, BACK = 1.25, FRONT = 1.1, RETURN = 2.7, LANE = .75
const LIST = /^(ref )?(Vec|Array|String|Bytes|Seq)/
const same = ['==', '!='], amounts = ['<', '<=', '>', '>='], sums = ['+', '-', '*', '/', '%']

/** The nodes of one function with their children, in the order of the code. */
export function tree(fn) {
  const all = new Map()
  for (const [id, n] of Object.entries(fn.nodes)) all.set(+id, { id: +id, ...n, kids: [] })
  for (const n of [...all.values()].sort((a, b) => a.id - b.id)) if (n.up != null) all.get(n.up)?.kids.push(n)
  return { root: all.get(fn.root), all }
}
const part = (n, role) => n.kids.filter((k) => k.role === role)
const one = (n, role) => part(n, role)[0]
const isList = (n) => !!n && LIST.test(n.type || '')

/** Which machine a node needs: kind, operator and the types of what it takes.
    `with` names the children that are parts of the same machine. */
export function machineOf(n, own) {
  const [a, b] = n.kids
  const len = (k) => k?.kind === 'MethodCall' && k.name === 'len'
  const plain = (k) => k && (k.kind === 'Variable' || k.kind.startsWith('Lit'))
  if (n.kind === 'Binary') {
    if (n.name === '&&' || n.name === '||') {
      const range = n.name === '&&' && [a, b].every((k) => k.kind === 'Binary' && amounts.includes(k.name) && k.kids[0].kind === 'Variable' && k.kids[1].kind === 'LitChar')
      return range && a.kids[0].name === b.kids[0].name ? { is: 'strip', all: true } : { is: 'barrier' }
    }
    if (sums.includes(n.name)) return { is: 'counter' }
    if (same.includes(n.name)) return len(a) || len(b) ? { is: 'racks', with: [a, b].filter(len) } : { is: 'stencil' }
    if (amounts.includes(n.name)) {
      // A list carries its count with it: a length is a number like any other.
      if (len(a) || len(b)) return { is: 'racks', with: [a, b].filter(len) }
      if (a.type === 'scalar') return { is: 'strip' }
      // An answer that goes straight to the points: racks and a lever that set them.
      return { is: n.role === 'cond' && /^([iu]\d|int)/.test(a.type || '') ? 'racks' : 'scales' }
    }
  }
  if (n.kind === 'Unary' && n.name === '!') return { is: 'flip' }
  if (n.kind === 'Coalesce') return { is: 'spare' }
  if (n.kind === 'Index') return { is: 'gripper' }
  if (n.kind === 'Cast') return { is: 'hoop' }
  if (n.kind === 'MethodCall') {
    if (n.name === 'len') return { is: 'gauge' }
    if (n.name === 'push') return { is: 'coupler' }
    return { is: 'crab' } // its inside is not Nikaia: a closed machine with a contract on it
  }
  if (n.kind === 'Field' && n.name === 'bytes') return { is: 'in' }
  if (n.kind === 'Field' && isList(a)) return { is: 'crab' }
  if (n.kind === 'Field' && !isList(n)) return { is: 'card' }
  // What has to hold: a door on the track that only a yes opens.
  if (n.kind === 'Call' && a?.name === 'assert' && !own('assert')) return { is: 'lock', with: [a] }
  if (n.kind === 'Call') return { is: own(a?.name) ? 'bow' : 'crab' }
  if (['StructLit', 'Path', 'LitInterpolated'].includes(n.kind)) return { is: 'card' }
  if (plain(n) || ['ListLit', 'FieldInit', 'Hole', 'Text', 'Range'].includes(n.kind) || (n.kind === 'Field' && isList(n))) return { is: 'in' }
  if (n.kind === 'Let' || n.kind === 'Assign') {
    if (n.kind === 'Assign' && n.name !== '=') return { is: 'crank' }
    const v = one(n, 'value'), t = one(n, 'target')
    // A block of a list gets a new value: a gripper that puts down. The place is a part of it.
    if (t?.kind === 'Index') return { is: 'putter', with: [t] }
    return { is: isList(n) || isList(v) ? 'siding' : 'base' }
  }
  if (n.kind === 'If' || n.kind === 'While') return { is: 'points' }
  if (n.kind === 'For') return { is: 'stepper' }
  if (['Return', 'Break', 'Continue'].includes(n.kind)) return { is: 'leave' }
  if (n.kind === 'Fn') return { is: 'gate' }
  if (n.kind === 'FnArg') return { is: 'hoop' }
  return { is: 'crate', missing: true }
}

export const how = { nest: 36 }
/** How long a caterpillar with this many blocks is, its head included. */
export const PITCH = .62
export const longOf = (text) => ([...text].length + 1.35) * PITCH
export function network(name, fn, own, long = 60) {
  const { root, all } = tree(fn)
  const missing = [], place = new Map()
  /* one station: the machines of one expression, left to right as they are worked out */
  const station = (tops, last) => {
    const st = { nodes: [], slots: [], lists: new Set() }
    const add = (n, is, note) => {
      const s = { id: n.id, is, w: WIDE[is], nodes: [n.id], station: st, note }
      st.slots.push(s), place.set(n.id, s)
      return s
    }
    const belong = (n, s) => { s.nodes.push(n.id), place.set(n.id, s); if (n.kind === 'Variable' && isList(n)) { st.lists.add(n.name); (s.lists ??= []).push(n.name) } }
    const walk = (n) => {
      const m = machineOf(n, own)
      if (m.is === 'in') { const late = []; for (const k of n.kids) late.push(...walk(k)); return [n, ...late] }
      const loose = []
      if (m.all) { const deep = (k) => { loose.push(k), k.kids.forEach(deep) }; n.kids.forEach(deep) }
      else if (m.is === 'barrier' || m.is === 'spare') { // asked in between: the second part may never be worked out
        const l = walk(n.kids[0]), s = add(n, m.is), r = walk(n.kids[1])
        for (const k of [...l, ...r]) belong(k, s)
        return []
      } else for (const k of n.kids) {
        if (m.with?.includes(k)) { loose.push(k); for (const q of k.kids) loose.push(...walk(q)) } else loose.push(...walk(k))
      }
      const s = add(n, m.is)
      if (m.is === 'siding') { const own = n.kind === 'Let' ? n.name : one(n, 'target')?.name; if (own) st.lists.add(own), s.keeps = own }
      if (m.missing) missing.push({ id: n.id, line: n.line, what: `${n.kind} ${n.name || n.kids[0]?.name || ''}`.trim() })
      for (const k of loose) belong(k, s)
      return []
    }
    let over = []
    for (const t of tops) over.push(...walk(t))
    if (last) { const s = add(last.node, last.is, last.note); for (const k of [...over, ...(last.own || [])]) belong(k, s) }
    return st
  }

  /* blocks: { w, up, down, end: does the lane go on after it, draw(x, z, put) } in their own coordinates */
  const ofStation = (st, inLoop) => {
    let x = 0
    for (const s of st.slots) {
      // A text that is written in the code lies on the track before the machine that takes it.
      s.texts = s.is === 'crab' ? all.get(s.id).kids.filter((k) => k.kind === 'LitStr').map((k) => ({ id: k.id, items: [...k.value] })) : s.is === 'siding' ? all.get(s.id).kids.filter((k) => k.kind === 'ListLit' && k.kids.length && k.kids.every((q) => q.kind.startsWith('Lit'))).map((k) => ({ id: k.id, items: k.kids.map((q) => q.value) })) : []
      s.lead = s.texts.reduce((n, k) => n + longOf(k.items) + .5, 0)
      x += s.lead; s.at = x + s.w / 2; x += s.w + GAP
    }
    // Points that ask about a list stand far enough from it for the list to lie there.
    const last = st.slots[st.slots.length - 1], more = !inLoop && st.lists.size && last?.is === 'points' ? Math.max(0, 8 - x + GAP) : 0
    if (more) last.at += more
    const w = Math.max(.4, x - GAP + more)
    st.w = w
    return { w, up: BACK, down: FRONT + (inLoop ? 0 : YARD * st.lists.size), end: true, st }
  }
  let loop = null
  /* the named values that ride along into a loop: so long is the straight piece before its first machine */
  const reads = [...all.values()].filter((k) => k.kind === 'Variable' && k.role !== 'func')
  const train = (n) => {
    const names = new Set([...all.values()].filter((k) => ['Let', 'FnArg', 'For'].includes(k.kind) && k.id <= n.id && !isList(k) && !isList(one(k, 'value')) && reads.some((r) => r.name === k.name && r.id > n.id)).map((k) => k.name))
    return names.size ? TRAIN.first + TRAIN.next * (Math.min(names.size, TRAIN.most) - 1) : 0
  }
  const block = (list) => {
    const parts = list.map(statement)
    const most = Math.max(how.nest, ...parts.map((p) => p.w))
    const lines = [{ parts: [], w: -REST }]
    for (const p of parts) {
      let r = lines[lines.length - 1]
      if (r.w + REST + p.w > most && r.parts.length) lines.push(r = { parts: [], w: -REST })
      p.x = r.w + REST; r.w += p.w + REST; r.parts.push(p)
    }
    const b = { kind: 'seq', lines, w: Math.max(.5, ...lines.map((r) => r.w)), end: parts.every((p) => p.end) }
    let z = 0
    lines.forEach((r, i) => {
      const up = Math.max(BACK, ...r.parts.map((p) => p.up)), down = Math.max(FRONT, ...r.parts.map((p) => p.down))
      if (i) z += up; else b.up = up
      r.z = z, r.up = up, z += down + (i < lines.length - 1 ? RETURN : 0)
    })
    b.turns = lines.length > 1
    if (b.turns) { b.w += 1.8; b.inset = .9 }
    b.down = z
    return b
  }
  const statement = (n) => {
    if (n.kind === 'Expr') { const b = statement(n.kids[0]); if (!place.has(n.id)) place.set(n.id, place.get(n.kids[0].id)); return b }
    if (n.kind === 'If') {
      const c = ofStation(station(part(n, 'cond'), { node: n, is: 'points' }), loop)
      const yes = block(part(n, 'then_branch')), no = part(n, 'else_branch').length ? block(part(n, 'else_branch')) : null
      const z = Math.max(c.down, no?.down || 0) + .4 + yes.up, x = c.w + 1.6
      return { kind: 'if', node: n, c, yes, no, x0: x, z, w: x + Math.max(yes.w, no?.w || 0) + 1.8, up: Math.max(c.up, no?.up || 0), down: z + yes.down + .35, end: yes.end || !no || no.end }
    }
    if (n.kind === 'While' || n.kind === 'For') {
      const outer = loop
      const inside = loop || { lists: new Set(), node: n }
      loop = inside
      const head = station(n.kind === 'While' ? part(n, 'cond') : part(n, 'iter'), { node: n, is: n.kind === 'While' ? 'points' : 'stepper' })
      // A crane at the head of a loop has its list in front of it, not on the far side of the way in.
      const own = !outer && head.slots.some((s) => s.is === 'gripper'), c = ofStation(head, !own)
      const body = block(part(n, 'body'))
      loop = outer
      const deep = (q) => { if (q.kind === 'Variable' && isList(q)) inside.lists.add(q.name); q.kids.forEach(deep) }
      own ? n.kids.filter((k) => k.role !== 'cond' && k.role !== 'iter').forEach(deep) : deep(n)
      const yard = outer ? 0 : inside.lists.size * YARD + (inside.lists.size ? CLEAR : 0)
      const z = c.down + yard + (yard ? .2 : .4) + body.up, x = c.w + 1.6 + train(n)
      const w = Math.max(x + body.w + 2, outer ? 0 : x + 14) + 1.6
      return { kind: 'loop', node: n, c, body, z, x0: x, own, yard: outer || !inside.lists.size ? null : { lists: [...inside.lists], z: c.down + .2 }, w, up: BACK, down: z + body.down + 1.4, end: true, first: x }
    }
    if (['Return', 'Break', 'Continue'].includes(n.kind)) {
      const b = ofStation(station(n.kids, { node: n, is: 'leave', note: n.kind }), loop)
      return { kind: 'leave', node: n, c: b, w: b.w, up: b.up, down: b.down, end: false }
    }
    const st = ofStation(station([n]), loop)
    return { kind: 'plain', node: n, c: st, w: st.w, up: st.up, down: st.down, end: true }
  }

  const args = part(root, 'args'), says = part(root, 'body')
  const gate = ofStation(station(args, null), null)
  place.set(root.id, { id: root.id, is: 'gate', w: WIDE.gate, nodes: [root.id], at: 0 })
  const parts = says.map(statement)

  /* rows: as many statements as fit, then the track turns and runs back */
  const rows = [{ parts: [{ kind: 'gate', c: gate, w: gate.w, up: gate.up, down: gate.down, end: true, node: root }], w: gate.w }]
  const most = Math.max(long, ...parts.map((p) => p.w))
  for (const p of parts) {
    let r = rows[rows.length - 1]
    if (r.w + REST + p.w > most && r.parts.length) rows.push(r = { parts: [], w: -REST })
    r.parts.push(p), r.w += REST + p.w
  }
  const W = Math.max(...rows.map((r) => r.w))
  const slots = [], tracks = [], plots = [], yards = [], jumps = [], order = []
  const at0 = (s, d) => [s.x, s.z + d]
  const place_ = (x, dir, z) => (dx, dz = 0) => [x + dir * dx, z + dz]
  const setStation = (c, at, dir, lane, yard) => {
    const st = c.st
    st.dir = dir
    for (const s of st.slots) { [s.x, s.z] = at(s.at); s.dir = dir; s.yard = yard; slots.push(s); order.push(s)
      if (s.is === 'leave' && s !== st.slots[st.slots.length - 1]) jumps.push({ node: all.get(s.id), from: at0(s, FRONT), to: null }) }
    if (!yard && st.lists.size) {
      const [x, z] = at(0)
      const y = { lists: [...st.lists], still: false, x, dir, w: st.w, z: z + FRONT + YARD / 2 - .1, step: YARD }
      yards.push(y)
      for (const s of st.slots) s.yard = y
    }
    const [x0, z0] = at(-.25), [x1] = at(st.w + .25)
    if (st.slots.length) plots.push({ id: st.slots[0]?.id, kind: 'station', x0: Math.min(x0, x1), x1: Math.max(x0, x1), z0: z0 - c.up + .15, z1: z0 + c.down - .1, lane })
  }
  const track = (kind, node, pts) => { const t = { kind, node: node?.id, pts }; tracks.push(t); return t }
  const lay = (b, x, z, dir, yard, loops, lane) => {
    const at = place_(x, dir, z)
    if (b.kind === 'seq') {
      let last = null
      const k = b.inset || 0
      b.lines.forEach((r, i) => {
        const X = (q) => k + q, mid = z + r.z - r.up - RETURN + LANE
        let prev = null
        if (i && last.end) track('main', r.parts[0].node, [last.at, at(b.w, b.lines[i - 1].z), [at(b.w)[0], mid], [at(0)[0], mid], at(0, r.z), at(X(0), r.z)])
        else if (!i && k) track('main', r.parts[0]?.node, [at(0), at(k)])
        for (const p of r.parts) {
          lay(p, at(X(p.x))[0], z + r.z, dir, yard, loops, lane)
          if (prev?.end) track('main', p.node, [at(X(prev.x + prev.w), r.z), at(X(p.x), r.z)])
          prev = p
        }
        last = { end: prev?.end, at: prev && at(X(prev.x + prev.w), r.z) }
      })
      const z1 = b.lines[b.lines.length - 1].z
      if (b.end && b.turns) { track('main', null, [last.at, at(b.w, z1), at(b.w, 0)]); }
      else if (b.end && last.at) track('main', null, [last.at, at(b.w)])
      return
    }
    setStation(b.c, at, dir, lane, yard && { ...yard })
    if (b.kind === 'plain' || b.kind === 'gate') return void track('main', b.node, [at(0), at(b.w)])
    if (b.kind === 'leave') {
      track('main', b.node, [at(0), at(b.w)])
      return void jumps.push({ node: b.node, from: at(b.w), to: b.node.kind === 'Return' ? null : loops[loops.length - 1][b.node.kind] })
    }
    const plot = (p, dx, dz, kind) => { const [a, c] = at(dx - .9, dz), [e] = at(dx + p.w + .7, dz); plots.push({ id: b.node.id, kind, x0: Math.min(a, e), x1: Math.max(a, e), z0: c - p.up - .3, z1: c + p.down + .25 }) }
    if (b.kind === 'if') {
      const out = b.w
      track('main', b.node, [at(0), at(b.c.w)])
      track('case', b.node, [at(b.c.w), at(b.c.w + .8, 0), at(b.c.w + .8, b.z), at(b.x0, b.z)]).yes = true
      plot(b.yes, b.x0, b.z, 'yes')
      lay(b.yes, at(b.x0)[0], z + b.z, dir, yard, loops, b.node.id + 'y')
      if (b.yes.end) track('join', b.node, [at(b.x0 + b.yes.w, b.z), at(out - .7, b.z), at(out - .7, 0), at(out)])
      if (b.no) {
        track('case', b.node, [at(b.c.w), at(b.x0)])
        lay(b.no, at(b.x0)[0], z, dir, yard, loops, b.node.id + 'n')
        if (b.no.end) track('join', b.node, [at(b.x0 + b.no.w), at(out)])
      } else track('case', b.node, [at(b.c.w), at(out)])
      return
    }
    /* a loop */
    const mine = b.yard && { lists: b.yard.lists, still: true, x: at(b.first)[0], dir, w: b.w - b.first - 1, z: z + b.yard.z + YARD / 2, step: YARD, node: b.node.id }
    if (mine) yards.push(mine); if (mine && !b.own) b.c.st.slots.forEach((s) => (s.yard = mine))
    const use = yard || mine
    const back = b.z + b.body.down + .7
    track('main', b.node, [at(0), at(b.c.w)])
    track('case', b.node, [at(b.c.w), at(b.c.w + .8), at(b.c.w + .8, b.z), at(b.x0, b.z)]).yes = true
    track('case', b.node, [at(b.c.w), at(b.w)])
    const [x0] = at(-1.1), [x1] = at(b.w - .4)
    plots.push({ id: b.node.id, kind: 'loop', x0: Math.min(x0, x1), x1: Math.max(x0, x1), z0: z + b.c.down + .05, z1: z + b.down - .1 })
    const turn = b.x0 + b.body.w + .9
    if (b.body.end) track('back', b.node, [at(b.x0 + b.body.w, b.z), at(turn, b.z), at(turn, back), at(-.7, back), at(-.7, 0), at(0)])
    else track('back', b.node, [at(turn, back), at(-.7, back), at(-.7, 0), at(0)]).open = true
    lay(b.body, at(b.x0)[0], z + b.z, dir, use, [...loops, { Break: at(b.w), Continue: at(turn, back), id: b.node.id }], b.node.id + 'b')
  }
  let z = 0, prev = null
  rows.forEach((r, i) => {
    const dir = 1
    const up = Math.max(...r.parts.map((p) => p.up)), down = Math.max(...r.parts.map((p) => p.down))
    z += up
    let x = 0
    r.z = z
    if (prev) {
      const mid = z - up - RETURN + LANE
      if (prev.last.end) track('main', r.parts[0].node, [prev.end, [W + 2, prev.end[1]], [W + 2, mid], [-2, mid], [-2, z], [0, z]])
    }
    let before = null
    for (const p of r.parts) {
      if (before) track('main', p.node, [[before.x, z], [x, z]])
      lay(p, x, z, dir, null, [], 'top')
      before = p.end ? { x: x + dir * p.w } : null
      x += dir * (p.w + REST)
    }
    prev = { end: [x - dir * REST, z], last: r.parts[r.parts.length - 1] }
    r.down = down
    z += down + RETURN
  })
  tracks.push({ kind: 'main', pts: [[GATE, rows[0].z], [0, rows[0].z]] })
  if (prev.last.end) jumps.push({ node: { kind: 'End', id: root.id }, from: prev.end, to: null })
  const H = z
  const net = { name, root: root.id, all, slots, tracks, plots, yards, place, missing, order, w: W, h: H, gate: [GATE, rows[0].z] }
  leads(net, jumps)
  // All ways home join the track just inside the garden gate and leave through it.
  const [hx, hz] = net.home, g = net.gate
  if (jumps.some((J) => !J.to)) tracks.push({ kind: 'return', pts: [[hx, hz], [hx, g[1] + Math.sign(hz - g[1])], [hx - .9, g[1]]] }, { kind: 'return', pts: [[hx - .9, g[1]], g], lost: true })
  net.home = g
  return net
}

/** Where a track begins: just inside the garden gate, which stands in the fence. */
export const GATE = -4, FENCE = -4.4

/* The jumps look for their own way through the free land: never through a
   station, across another track only at a right angle, and on to a branch
   that already goes the same way. */
function leads(net, jumps) {
  const S = .5, m = 5, X = Math.ceil((net.w + 2 * m) / S), Z = Math.ceil((net.h + 2 * m) / S)
  const cell = (x, z) => [Math.round((x + m) / S), Math.round((z + m) / S)], back = (i, j) => [i * S - m, j * S - m]
  const shut = new Uint8Array(X * Z), lines = new Uint8Array(X * Z)
  for (const p of net.plots) if (p.kind === 'station') {
    const [a, b] = cell(p.x0, p.z0), [c, d] = cell(p.x1, p.z1)
    for (let j = b; j <= d; j++) for (let i = a; i <= c; i++) shut[j * X + i] = 1
  }
  for (const y of net.yards) if (y.still) {
    const [a, b] = cell(Math.min(y.x, y.x + y.dir * y.w), y.z - YARD / 2), [c, d] = cell(Math.max(y.x, y.x + y.dir * y.w), y.z + YARD * (y.lists.length - .5))
    for (let j = b; j <= d; j++) for (let i = a; i <= c; i++) shut[j * X + i] = 1
  }
  const rule = (pts) => {
    for (let k = 1; k < pts.length; k++) {
      const [a, b] = cell(...pts[k - 1]), [c, d] = cell(...pts[k])
      const n = Math.max(Math.abs(c - a), Math.abs(d - b)) || 1
      for (let q = 0; q <= n; q++) lines[Math.round(b + (d - b) * q / n) * X + Math.round(a + (c - a) * q / n)] |= a === c ? 2 : 1
    }
  }
  net.tracks.forEach((t) => rule(t.pts))
  // Home joins the track from the side the first way home comes along.
  let home = null
  const sides = [2.2, -2].map((o) => [GATE + 1.5, net.gate[1] + o])
  const joined = new Map()
  const D = [[1, 0], [0, 1], [-1, 0], [0, -1]]
  for (const J of jumps) {
    let to = J.to || home || sides[0]
    const key = J.to ? to.join() : 'home'
    const [gi, gj] = cell(...to), goal = gj * X + gi, [oi, oj] = J.to || home ? [gi, gj] : cell(...sides[1]), other = oj * X + oi
    const mine = joined.get(key) || new Map()
    joined.set(key, mine)
    const [si, sj] = cell(...J.from)
    const cost = new Float32Array(X * Z * 4).fill(1e9), from = new Int32Array(X * Z * 4).fill(-1)
    const buckets = [[]]
    const push = (c, s) => { c = Math.round(c); (buckets[c] ??= []).push(s) }
    for (let d = 0; d < 4; d++) { cost[(sj * X + si) * 4 + d] = 0; push(0, (sj * X + si) * 4 + d) }
    let end = -1
    for (let c = 0; c < buckets.length && end < 0; c++) for (let q = 0; q < (buckets[c]?.length || 0); q++) {
      const s = buckets[c][q], v = s >> 2, d = s & 3
      if (Math.round(cost[s]) !== c) continue
      if (v === goal || v === other || (mine.has(v) && v !== sj * X + si)) { end = s; break }
      const i = v % X, j = (v / X) | 0
      for (let e = 0; e < 4; e++) {
        if (e === ((d + 2) & 3)) continue
        const ni = i + D[e][0], nj = j + D[e][1]
        if (ni < 0 || nj < 0 || ni >= X || nj >= Z) continue
        const w = nj * X + ni, near = Math.abs(ni - si) + Math.abs(nj - sj) < 4 || Math.abs(ni - gi) + Math.abs(nj - gj) < 4 || Math.abs(ni - oi) + Math.abs(nj - oj) < 4
        if (shut[w] && !near) continue
        const along = e & 1 ? 2 : 1
        if (lines[w] & along && w !== goal && w !== other && !near && !mine.has(w)) continue
        const add = 1 + (e !== d ? 7 : 0) + (lines[w] && !mine.has(w) ? 6 : 0) + (shut[w] ? 8 : 0)
        const nc = cost[s] + add, t = w * 4 + e
        if (nc < cost[t]) { cost[t] = nc; from[t] = s; push(nc, t) }
      }
    }
    if (!J.to && !home) to = home = end >= 0 && end >> 2 === other ? sides[1] : sides[0]
    const kind = J.node.kind.toLowerCase()
    if (end < 0) { net.tracks.push({ kind, node: J.node.id, pts: [J.from, to], lost: true }); continue }
    let path = []
    for (let s = end; s >= 0; s = from[s]) path.push(s >> 2)
    path.reverse()
    const onto = mine.get(path[path.length - 1])
    const full = onto ? [...path, ...onto] : path
    full.forEach((v, k) => { if (!mine.has(v)) mine.set(v, full.slice(k + 1)) })
    const spots = full.map((v) => back(v % X, (v / X) | 0))
    const pts = [J.from]
    for (let k = 1; k < spots.length - 1; k++) {
      const [a, b, c] = [spots[k - 1], spots[k], spots[k + 1]]
      if ((b[0] - a[0]) * (c[1] - b[1]) !== (b[1] - a[1]) * (c[0] - b[0]) || (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1]) < 0) pts.push(b)
    }
    pts.push(to)
    const t = { kind, node: J.node.id, pts, shared: onto ? path.length : full.length }
    rule(pts)
    net.tracks.push(t)
  }
  net.home = home || sides[0]
}

/** All functions of the tree. */
export function networks(functions, long) {
  const own = (n) => Object.hasOwn(functions, n)
  return Object.fromEntries(Object.entries(functions).map(([name, fn]) => [name, network(name, fn, own, long?.[name])]))
}

/** Puts the networks on one plain: the largest in the middle, the others in the
    order of the code in a column on each side. In the world one step of a
    network is SCALE long. */
import { outline } from "./ground.js"
import { profile, rise, RIM } from "./terrace.js"
export const SCALE = .5

export function settle(functions) {
  const own = (n) => Object.hasOwn(functions, n), names = Object.keys(functions), size = (n) => Object.keys(functions[n].nodes).length
  const main = names.reduce((a, b) => (size(b) > size(a) ? b : a)), many = size(main) > 200
  const nets = Object.fromEntries(names.map((n) => [n, network(n, functions[n], own, n === main && many ? 110 : 60)]))
  // A large program is a hillside: every function gets its side view.
  for (const n of names) { const N = nets[n]; N.side = profile(N, SCALE, many); N.deep = N.side.to(N.h); N.bends = many ? N.side.bends : [] }
  // A few functions stand below each other, as they do in the file.
  if (names.length > 1 && names.length < 5) {
    const all = names.map((n) => nets[n]), gap = 3, high = all.reduce((k, N) => k + N.deep + gap, -gap), wide = Math.max(...all.map((N) => N.w)) * SCALE
    let z = -high / 2
    for (const N of all) { N.ox = -wide / 2; N.oz = z; z += N.deep + gap }
    return finish()
  }
  const others = names.filter((n) => n !== main), half = Math.ceil(others.length / 2), M = nets[main], Q = SCALE
  M.ox = -M.w * Q / 2; M.oz = -M.deep / 2
  const SIDE = many ? 7.5 : 4, LANE = 5.5
  for (const [side, list] of [[-1, others.slice(0, half)], [1, others.slice(half)]]) {
    const wide = Math.max(0, ...list.map((n) => nets[n].w)) * Q, free = M.deep - list.reduce((s, n) => s + nets[n].deep, 0)
    const gap = Math.max(3, Math.min(many ? 16 : 9, free / Math.max(1, list.length))), all = list.reduce((s, n) => s + nets[n].deep + gap, -gap)
    let z = -all / 2
    for (const n of list) { const N = nets[n]; N.ox = side < 0 ? M.ox - SIDE - LANE - wide : -M.ox + LANE + SIDE; N.oz = z; z += N.deep + gap; if (many) N.foot = Math.max(0, M.side.y(M.side.back((N.oz + N.deep / 2) - M.oz)) - N.side.y(N.side.back(N.deep / 2)) - 2.5) }
  }
  return finish()
  function finish() {
  const Q = SCALE
  let x0 = 1e9, x1 = -1e9, z0 = 1e9, z1 = -1e9
  for (const n of names) {
    const N = nets[n]; N.foot ??= 0
    N.at = (x, z) => [N.ox + x * Q, N.oz + N.side.to(z)]
    // Over the plain, and back from the land into the function.
    N.y = (z) => N.foot + N.side.y(z)
    N.in = (X, Z) => [(X - N.ox) / Q, N.side.back(Z - N.oz)]
    x0 = Math.min(x0, N.ox - 6); x1 = Math.max(x1, N.ox + N.w * Q + 3); z0 = Math.min(z0, N.oz - 2); z1 = Math.max(z1, N.oz + N.deep + 2)
  }
  const decks = many ? names.map((n) => { const N = nets[n], o = outline(N); return { x0: o.x0 - RIM.west, x1: o.x1 + RIM.east, z0: o.z0 - RIM.north, z1: o.z1 + RIM.south, line: N.side.line.map(([, z, y]) => [N.oz + z, N.foot + y]) } }) : []
  const top = Math.max(0, ...decks.flatMap((d) => d.line.map((p) => p[1])))
  return { nets, main, lift: (x, z) => (decks.length ? rise(decks, x, z) : 0), plain: { x0, x1, z0, z1, decks, top } }
  }
}
