/* The run. The evaluator works the program out node by node; here every node is
   given the time its machine needs, and the next one is worked out only then.
   What a machine does hangs on its kind alone: no line and no function is known.

   A cart rides the tracks and carries the values. A list or a text is a
   caterpillar, a named value is a small wagon behind the cart. Lengths are in
   the units of the network, places in the world. */
import { PUSH, FLOOR } from "./trains.js";
import { HIGH, MAST } from "./cranes.js";
import { SCALE, PITCH, TRAIN, longOf } from "./network.js";
import { HUB, HEAD, REACH, TOOTH, COG, ROLL, ARMS } from "./plant.js";
import { LEVEL, opName, shown } from "./plant.js";
import { evaluate, OPERATORS } from "./evaluate.js";
import { ways, Line, inWorld } from "./ways.js";

const S = SCALE, P = PITCH * S, SIDE = 0.56 * S, GAP = 0.36, FIRST = TRAIN.first * S, WAGON = TRAIN.next * S;
const COLOURS = ["#f2675c", "#f6b03c", "#58b368", "#4c9be8", "#a071d6"], NUMBER = "#e9d9b4", YES = "#35a35a", NO = "#c9402c";
const LIST = /^(ref )?(mut )?(Vec|Array|String|Bytes|Seq|str)/;
const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v)), mix = (a, b, k) => a + (b - a) * k, soft = (k) => { k = clamp(k); return k * k * (3 - 2 * k); };
const span = (k, a, b) => soft((k - a) / (b - a));
const isList = (v, type) => Array.isArray(v) || (typeof v === "string" && (LIST.test(type || "") || [...v].length > 1));
const letters = (v) => (Array.isArray(v) ? v : [...v]).map((c) => (typeof c === "string" ? c : say(c)));
const say = (v) => (v === undefined ? "" : v === null ? "nothing" : v === true ? "yes" : v === false ? "no" : v === " " ? "space" : v?.is ? v.is.split("::").pop() : Array.isArray(v) ? v.map(say).join("") || "empty" : String(v));
const read = (v) => { const s = say(v); return s.length > 12 ? s.slice(0, 11) + "…" : s; };

export function play({ THREE, make, works, nets, tree, given, bows, high }) {
  const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), group = new THREE.Group(), T = tree.functions;
  const { live, moving, movers, lamp } = works, M4 = THREE.Matrix4;
  const way = Object.fromEntries(Object.keys(nets).map((k) => [k, ways(nets[k])]));
  const spot = (net, x, y, z) => { const [X, Z] = net.at(x, z); return V(X, LEVEL + net.y(z) + y * S, Z); };
  const by = (s, x, y, z) => spot(s.net, s.x + x, y, s.z + z);

  // ---- drawing: every frame anew into three meshes
  const heap = (geometry, count) => {
    const mesh = new THREE.InstancedMesh(geometry, new THREE.MeshStandardMaterial({ roughness: 0.55 }), count); mesh.frustumCulled = false; mesh.userData.casts = true; group.add(mesh);
    const m = new M4(), q = new THREE.Quaternion(), up = V(0, 1, 0), size = V(), tone = new THREE.Color(); let n = 0;
    mesh.setColorAt(0, tone.set("#fff"));
    return { start() { n = 0; }, put(p, w, h, d, colour, turn = 0) { if (n >= count) return; mesh.setMatrixAt(n, m.compose(p, q.setFromAxisAngle(up, turn), size.set(w, h, d))); mesh.setColorAt(n++, tone.set(colour)); }, done() { mesh.count = n; mesh.instanceMatrix.needsUpdate = true; mesh.instanceColor.needsUpdate = true; } };
  };
  const blocks = heap(soften(THREE), 220), boxes = heap(cube(THREE), 460), balls = heap(new THREE.SphereGeometry(0.5, 14, 10), 160);
  const LEAN = 0.5, label = (p, w, words, kind, narrow = false) => { const h = narrow ? w : w / 2; moving.put([p.x, p.y, p.z], [w / 2, 0, 0], [0, h / 2 * Math.cos(LEAN), -h / 2 * Math.sin(LEAN)], live.cell(words, kind, false, narrow)); };
  const t1 = V(), t2 = V(), t3 = V();
  /** How far something turned reaches towards us: what is written on it stands before that. */
  const reach = (w, d, turn) => (w * Math.abs(Math.sin(turn)) + d * Math.abs(Math.cos(turn))) / 2;
  /** One block with what is written on it. */
  function block(p, words, colour, k = 1, turn = 0) {
    if (k < 0.02) return;
    blocks.put(p, SIDE * k, SIDE * k, SIDE * k, colour, turn);
    if (words !== "") label(t1.set(p.x, p.y + SIDE * 0.3 * k, p.z + SIDE * 0.06 * k + reach(SIDE, SIDE, turn) * k), SIDE * k * 1.05, words === " " ? "␣" : words, "tile", [...words].length < 2);
  }
  /** A value that is no list: a plate with the value on it. */
  function plate(p, v, k = 1, colour) {
    if (k < 0.02) return;
    if (typeof v === "string" && [...v].length < 2) return block(p, v, colour || COLOURS[3], k);
    if (typeof v === "number" && colour && String(v).length < 3) return block(p, String(v), colour, k);
    const words = read(v), w = SIDE * (words.length > 5 ? 2.5 : words.length > 2 ? 1.7 : 1.15) * k;
    blocks.put(p, w, SIDE * k, SIDE * 0.7 * k, v === true ? YES : v === false ? NO : NUMBER);
    // The words lean back; they start so far in front that the upper edge of the plate does not cover them.
    const wide = Math.min(w * 0.98, SIDE * 2.5), half = (words.length < 2 ? wide : wide / 2) / 2 * Math.cos(LEAN), over_ = Math.min(half, SIDE * 0.38 * k) * Math.tan(LEAN);
    label(t1.set(p.x, p.y + SIDE * 0.12 * k, p.z + SIDE * 0.36 * k + over_), wide, words, v === true || v === false ? "tile" : "dark", words.length < 2);
  }
  const rod = (a, b, thick, colour) => { t2.subVectors(b, a); const l = t2.length(); if (Math.abs(t2.y) > l * 0.7) boxes.put(t3.copy(a).add(b).multiplyScalar(0.5), thick, l, thick, colour); else boxes.put(t3.copy(a).add(b).multiplyScalar(0.5), l, thick, thick, colour, Math.atan2(-t2.z, t2.x)); };

  // ---- what rides: caterpillars and wagons, each at a place `s` of a line
  let frames = [], left = [], one = null, shut = new Set();
  const ride = V(), head = V(), hide = (it, s) => clamp((s - (it.from ?? -1e9)) / 0.25) * clamp(((it.till ?? 1e9) - s) / 0.25);
  // Which way it goes at a place of a line, and how steep it is there.
  let lean = 0;
  const turnAt = (line, s) => { line.at(s - 0.05, t2); line.at(s + 0.05, t3); lean = Math.atan2(t3.y - t2.y, Math.hypot(t3.x - t2.x, t3.z - t2.z)); return Math.atan2(-(t3.z - t2.z), t3.x - t2.x); };
  // A list that overtakes the small train climbs over it: nothing goes through anything.
  let train_ = [];
  const climb = (p) => { let most = 0; for (const q of train_) most = Math.max(most, clamp((0.75 - Math.abs(p.x - q.x)) / 0.45) * clamp((0.5 - Math.abs(p.z - q.z)) / 0.25)); return most * most * (3 - 2 * most) * 0.62; };
  function drawWorm(w, F) {
    const { line } = w, n = w.items.length;
    train_ = F && w.goal != null && !F.tail.includes(w) ? [F.trail.at(F.s, V()), F.trail.at(F.s - PUSH, V()), ...F.tail.filter((q) => !q.items && q.line).map((q) => q.line.at(q.s, V()))] : [];
    w.items.forEach((c, i) => { const s = w.s + (i + 0.5) * P, k = hide(w, s); if (k <= 0 || (w.gone && w.gone(i))) return; line.at(s, ride); ride.y += SIDE * 0.62 + Math.max(0, Math.sin(w.s * 9 + i * 0.9)) * 0.03 * w.pace + (w.hop?.(i) || 0) + climb(ride); block(ride, c.v, c.c, k, turnAt(line, s)); });
    const s = w.s + (n + 0.45 + (w.gap || 0)) * P, k = hide(w, s); if (k <= 0) return;
    line.at(s, ride); ride.y += SIDE * 0.72 + climb(ride); const a = turnAt(line, s), cx = Math.cos(a), sz = -Math.sin(a), r = SIDE * 1.1 * k;
    balls.put(ride, r, r, r, "#f6b03c", a);
    for (const e of [-1, 1]) {
      const x = cx * 0.05 - sz * e * 0.065, z = sz * 0.05 + cx * e * 0.065;
      // His face looks at us as well as along the track.
      balls.put(t3.set(ride.x + x + 0.02, ride.y + 0.05, ride.z + z + 0.1), 0.075 * k, 0.075 * k, 0.05 * k, "#ffffff"); balls.put(t3.set(ride.x + x + 0.028, ride.y + 0.05, ride.z + z + 0.125), 0.036 * k, 0.036 * k, 0.03 * k, "#20170f");
      boxes.put(t3.set(ride.x + e * 0.05, ride.y + r * 0.6, ride.z), 0.018, 0.1 * k, 0.018, "#5b3b12"); balls.put(t3.set(ride.x + e * 0.05, ride.y + r * 0.6 + 0.06, ride.z), 0.045 * k, 0.045 * k, 0.045 * k, "#f2675c");
    }
    if (w.count !== undefined) { const p = counterAt(w, V()); p.y += climb(p); boxes.put(p, 0.3 * k, 0.24 * k, 0.09, "#0f5a66", a); boxes.put(t3.set(ride.x + cx * 0.2, p.y, ride.z + sz * 0.2), 0.16 * k, 0.04, 0.05, "#2b3036", a); label(t1.set(p.x, p.y + 0.01, p.z + 0.06 + reach(0.3, 0.09, a)), 0.25 * k, String(w.count), "sign", w.count < 10); }
    if (w.name) { line.at(w.s + 0.02, ride); ride.y += climb(ride); label(t1.set(ride.x - 0.34, ride.y + 0.2, ride.z + 0.14), 0.62, w.name, "name"); }
  }
  /** The small counter a list carries before its head: how many blocks it has. */
  function counterAt(w, out) { const s = w.s + (w.items.length + 0.45 + (w.gap || 0)) * P; w.line.at(s, out); const a = turnAt(w.line, s); out.x += Math.cos(a) * 0.4; out.z -= Math.sin(a) * 0.4; out.y += SIDE * 0.72; return out; }
  // ---- the gears beside a list: one for each place that moves along it
  const WALK = new Map(), spinAt = new M4(), spinIn = new M4(); let spun = 0;
  /** Which names step along the list: a loop counts them on, or a crank does. */
  function walkers(net, name) {
    const key = net.name + " " + name; if (WALK.has(key)) return WALK.get(key);
    const all = [...net.all.values()], out = [], root = (n) => { while (n && n.kind !== "Variable") n = n.kids?.[0]; return n?.name; }, used = new Set(all.filter((n) => n.kind === "Index" && root(n.kids[0]) === name && n.kids[1].kind === "Variable").map((n) => n.kids[1].name));
    for (const n of all) {
      const it = n.kind === "For" && n.kids.find((k) => k.role === "iter");
      if (it && (used.has(n.name) || (it.kind !== "Range" && root(it) === name))) out.push({ name: n.name, id: it.kind === "Range" ? null : n.id });
      if (n.kind === "Assign" && n.name === "+=") { const own = n.kids.find((k) => k.role === "target")?.name; if (used.has(own) && !out.some((q) => q.name === own)) out.push({ name: own, id: null }); }
    }
    WALK.set(key, out); return out;
  }
  function drawGears(F, w, dt) {
    let lane = 0; for (const { name, id } of walkers(F.net, w.name)) {
      const at = id == null ? F.tail.find((q) => q.name === name && !q.empty)?.value ?? F.rolls?.get(w.name + name)?.aim : F.round?.get(id); const own = lane++;
      if (at == null || (id == null && !F.tail.some((q) => q.name === name)) || at < 0 || at > w.items.length) { F.rolls?.delete(w.name + name); continue; }
      const rolls = (F.rolls ||= new Map()), r = rolls.get(w.name + name) || { pos: Number(at) }; rolls.set(w.name + name, r); r.aim = Number(at); r.pos += clamp(r.aim - r.pos, -2.2 * dt, 2.2 * dt);
      const a = tag(w, 0), z = a.z - SIDE / 2 - 0.09 - own * 0.15, y = a.y - SIDE * 0.62, R = ROLL * S, n = Math.max(1, w.items.length);
      boxes.put(t3.set(a.x + (n - 1) * P / 2, y, z), n * P, 0.06, 0.09, "#59636b"); for (let j = 0; j <= n; j++) boxes.put(t3.set(a.x + (j - 0.5) * P, y + 0.045, z), 0.04, 0.05, 0.09, "#59636b");
      spinAt.makeRotationZ(-r.pos * Math.PI * 2 / 5).premultiply(spinIn.makeScale(S, S, S)).setPosition(a.x + r.pos * P, y + 0.03 + R, z); if (spun < 16) works.rollers.setMatrixAt(spun++, spinAt);
      label(t1.set(a.x + r.pos * P, y + 2 * R + 0.13, z), 0.36, name, "name");
    }
  }
  /** The locomotive pushes the car with the values at hand and pulls the wagons. */
  function engine(F) { const s = F.s - PUSH, k = hide(F, s); if (s < 0 || k <= 0) return; F.trail.at(s, ride); works.cars.put("loco", ride, turnAt(F.trail, s), s, k, lean); }
  /** Where a small cart stands: on the line, or beside it as long as it is on its way to its place in the train. */
  const stands = (w, out) => { const a = (w.aside || 0) * 0.42, turn = a ? turnAt(w.line, w.s) : 0; w.line.at(w.s, out); out.x += Math.sin(turn) * a; out.z += Math.cos(turn) * a; return out; };
  function drawWagon(w) {
    const k = hide(w, w.s); if (k <= 0) return; stands(w, ride);
    const turn = turnAt(w.line, w.s); works.cars.put("wagon", ride, turn, w.s, k, lean); head.set(ride.x, ride.y + FLOOR + SIDE * 0.5 + (w.lift || 0), ride.z);
    if (!w.empty && w.value !== null) plate(head, w.value, 0.92 * k * (1 + (w.lift || 0) * 0.6), w.c); label(t1.set(ride.x, ride.y + 0.15, ride.z + 0.03 + reach(0.4, 0.34, turn)), 0.42, w.name, "name");
  }

  // ---- time
  let act = null, line = "", from = "", rounds = 0, busy = 0, one_ = null;
  function* over(sec, fn) { for (let t = 0; t < sec;) { act = { fn, k: clamp(t / sec) }; t += yield; } act = { fn, k: 1 }; fn(1, true); act = null; for (const s of shut) { for (const m of PARTS[s.is] || []) movers[m]?.home(s); } shut.clear(); }
  const PARTS = { scales: ["beam", "panL", "panR"], points: [], crank: ["wheel"], flip: ["rocker", "slide"], stencil: ["arm"], strip: ["armB"], counter: ["wheelL", "wheelR", "wheelM"], card: ["stamp"], spare: ["turn"], barrier: [], lock: ["door"] };
  const move = (name, s, ...at) => { movers[name].set(s, works.at(...at)); shut.add(s); };

  // ---- riding
  const now_ = () => frames[frames.length - 1];
  const tail = (F) => { let d = FIRST; for (const it of F.tail) { if (it.items) { d += it.items.length * P + P * 0.95; it.want = d + 0.02; d += 0.86; } else { it.want = d; d += WAGON * room(F, F.s - d); } } };
  // Where the track runs towards us the small carts keep a longer distance: seen from the front one would hide the next.
  const room = (F, s) => { let most = 0; for (const o of [0.1, 0.45, 0.8, 1.1]) { F.trail.at(Math.max(0, s - o - 0.12), t1); F.trail.at(Math.max(0, s - o + 0.12), t2); most = Math.max(most, Math.abs(t2.z - t1.z) / Math.max(0.05, Math.hypot(t2.x - t1.x, t2.z - t1.z))); } return 1 + 0.85 * most; };
  function pull(F, dt) {
    for (const { joined: j, line: L } of F.tail) if (j) while (j.n < j.to.p.length) L.add(j.to.p[j.n++]);
    tail(F); for (const it of F.tail) {
      // A new cart is loaded beside the line, rolls along the train to its end and joins it there.
      if (it.fresh) { it.aside = Math.min(1, (it.aside || 0) + dt * 5); if (it.empty) { it.off = F.s - it.s; continue; } const d = it.want - it.off; it.off += clamp(d, -3 * dt, 3 * dt); it.s = F.s - it.off; it.aside = clamp(Math.abs(d) / 0.4); if (Math.abs(d) < 0.01) { it.fresh = 0; it.aside = 0; } continue; }
      it.off = it.off == null ? it.want : it.off + clamp(it.want - it.off, -3 * dt, 3 * dt); it.s = Math.max(it.s ?? -1e9, F.s + (it.joined?.by ?? 0) - Math.max(it.off, it.want > it.off ? it.off : it.want)); if (it.items) it.pace = F.pace; }
  }
  function creep(dt) { // caterpillars that ride by themselves
    let some = false;
    for (const w of [...frames.flatMap((F) => F.worms), ...left]) if (w.goal != null) { const d = Math.abs(w.goal - w.s), to = Math.sign(w.goal - w.s); if (d > 1e-4) { some = true; w.s += to * Math.min(d, clamp(d * 1.6, 0.5, 5) * dt); w.pace = to; } else { w.pace = 0; w.goal = null; w.done?.(); w.done = null; } }
    return some;
  }
  function* wait(test, most = 14) { for (let t = 0; t < most && test();) t += yield; }
  /** The cart rides on to the end of its line. */
  function* drive(F, to = F.trail.long, top = 5.5) { let v = 0; while (to - F.s > 1e-3) { const dt = yield, d = to - F.s; v = Math.min(v + 14 * dt, clamp(d * 3.2, 0.7, top)); F.s += Math.min(d, v * dt); F.pace = clamp(v / 2); } F.s = to; F.pace = 0; }
  const lost = new Set();
  function route(F, to) { const r = way[F.net.name](F.at, to); if (!r) lost.add(`${F.net.name} ${F.at}>${to}`); return r || [F.at, to]; }
  function* go(F, slot, past = 0) {
    const key = slot.id + "|" + past; if (F.on === key) return;
    const pts = route(F, [slot.x, slot.z]); call(F, slot, pts);
    if (past) pts.push([slot.x + past, slot.z]);
    F.trail.addAll(inWorld(THREE, F.net, pts)); F.at = [slot.x, slot.z]; F.on = key; F.slot = slot;
    yield* drive(F); yield* wait(() => F.worms.some((w) => w.goal != null));
  }
  /** The lists a station works on come to its yard. */
  function call(F, slot, pts) {
    const y = slot.yard; if (!y) return;
    y.lists.forEach((name, i) => {
      const w = F.worms.find((q) => q.name === name); if (!w || w.lent) return;
      const z = y.z + i * y.step, row = `${y.x},${z}`; if (w.row !== row) send(F, w, pts, slot, [y.x, z], row);
      if ((slot.is === "gripper" || slot.is === "putter") && works.cranes.list(slot) === name) under(w, slot);
    });
  }
  // A list whose blocks are out of the reach of a crane rolls along its siding until they are not.
  function under(w, slot, i) {
    const [x, z] = w.at, side = Math.sqrt(Math.max(0.2, works.cranes.sweep(slot) ** 2 - (z - slot.z - MAST) ** 2)) - 0.1, now = x + (w.goal ?? w.s) / S - w.first / S, a = now + ((i ?? 0) + 0.5) * PITCH, b = now + ((i ?? w.items.length - 1) + 0.5) * PITCH;
    const move = b - slot.x > side ? side - b + slot.x : a - slot.x < -side ? -side - a + slot.x : 0; if (Math.abs(move) > 0.01) w.goal = Math.max(w.first, (w.goal ?? w.s) + move * S);
  }
  function send(F, w, pts, slot, [x, z], row) {
    const long = w.items.length * P + P, net = F.net, start = [];
    if (w.line) { const cut = w.line.cut(w.s, w.s + long, V); start.push(...cut); }
    const road = new Line(spot(net, ...on(pts[0]))).addAll(inWorld(THREE, net, pts)), aim = spot(net, x - 0.9, 0.1, slot.z);
    if (!start.length) { start.push(road.p[0]); }
    const a = start[start.length - 1], s0 = Math.min(road.near(a.x + 0.7, a.z), road.long), s1 = Math.max(s0, road.near(aim.x, aim.z, s0));
    const L = new Line(start[0]).addAll(start.slice(1)).addAll(road.cut(s0, s1, V)), end = spot(net, x - 0.1, 0.1, z); L.add(end); const goal = L.long; L.add(spot(net, x + long / S + Math.max(14, slot.yard?.w ?? 0), 0.1, z));
    w.line = L; w.s = 0; w.goal = w.first = goal; w.row = row; w.at = [x, z]; w.lane = aim.z;
  }
  const on = ([x, z]) => [x, 0.1, z];
  const block_ = (w, i) => { const p = w.line.at(w.s + (i + 0.5) * P, V()); p.y += SIDE * 0.62; return p; };

  // ---- who still needs what
  const loops = (N, id) => { const out = []; for (let n = N.all.get(id); n; n = N.all.get(n.up)) if (n.kind === "While" || n.kind === "For") out.push(n); return out; };
  const holds = (n, id) => { if (n.id === id) return true; return n.kids.some((k) => holds(k, id)); };
  const reads = (N) => (N.reads ??= [...N.all.values()].filter((n) => n.kind === "Variable" && n.role !== "target" && n.role !== "func"));
  const needed = (F, name, id) => { const around = loops(F.net, id); return reads(F.net).some((n) => n.name === name && (n.id > id || around.some((l) => holds(l, n.id)))) || [...F.net.all.values()].some((n) => n.kind === "Assign" && n.name !== "=" && n.kids[0].name === name && (n.id > id || around.some((l) => holds(l, n.id)))); };
  function shed(F, id) { for (const w of [...F.tail]) if (!w.items && !needed(F, w.name, id)) { F.tail.splice(F.tail.indexOf(w), 1); w.leave = true; left.push(w); } }

  // ---- the deck of the cart
  const deckAt = (F, i = 0, n = Math.max(1, F.deck.size)) => { F.trail.at(F.s, head); return V(head.x + (i - (n - 1) / 2) * SIDE * (n > 2 ? 1.1 : 1.35), head.y + 0.13 + SIDE * 0.5, head.z); };
  const take = (F, id) => F.deck.delete(id);
  /** Where a value comes from: the deck, its wagon, or the machine it is written on. */
  function source(F, n, slot) {
    if (F.deck.has(n.id)) { const i = [...F.deck.keys()].indexOf(n.id); return deckAt(F, i); }
    if (n.kind === "Variable") { const w = F.tail.find((q) => q.name === n.name && !q.items); if (w) { const p = w.line.at(w.s, V()); p.y += 0.13 + SIDE * 0.5; return p; } }
    if (n.kind === "Cast" || n.kind === "Unary") return source(F, n.kids[0], slot);
    return by(slot, 0, 0.9, -0.55);
  }
  const lenOf = (F, n) => (n?.kind === "MethodCall" && n.name === "len" ? F.worms.find((w) => w.name === n.kids[0].name) : null);
  const origin = (F, n, s) => { const w = lenOf(F, n); return w ? counterAt(w, V()) : source(F, n, s); };
  const fly = (a, b, k, v, c, high_ = 0.35, size = 1) => { const p = V().lerpVectors(a, b, k); p.y += Math.sin(k * Math.PI) * high_; plate(p, v, size, c); return p; };
  const name = (n) => (n.kind === "Variable" ? n.name : shown(n));
  const written = (n) => n.kind.startsWith("Lit");

  /** The arm beside a machine that answers: up is yes. */
  const signal = (s, up) => move(s.is === "strip" ? "armB" : "arm", s, ...ARMS[s.is], 0.85 * up);
  const turnCog = (s, teeth) => movers.cog?.set(s, works.at(...COG, -teeth * Math.PI / 4));
  // ---- one act per kind of machine: takes what lies there, leaves its result on the deck
  const WHY = { "==": "Are they the same?", "!=": "Are they different?", "<": "Is the left one less?", "<=": "Is the left one no more?", ">": "Is the left one more?", ">=": "Is the left one no less?" };
  const WHY2 = (op, l, r) => `Is ${l} ${LESS[op] || (op === "==" ? "the same as" : "different from")} ${r}?`;
  const LESS = { "<": "less than", "<=": "at most", ">": "more than", ">=": "at least" };
  // A crane hangs in the frame of its machine; `up` is how far the hook is above the middle of what it holds.
  const lifts = works.cranes, { between } = lifts;
  const hook = (s, p, up = 0.14) => { const o = by(s, 0, 0, 0); return { x: (p.x - o.x) / S, y: (p.y + up - o.y) / S, z: (p.z - o.z) / S }; };
  const crane = (s, p, open) => { lifts.set(s, p.x, p.y, p.z, open); };
  const poseOf = (s) => ({ ...lifts.pose(s) }), loadOf = (s, p) => { const o = by(s, 0, 0, 0); return V(o.x + p.x * S, o.y + p.y * S - 0.14, o.z + p.z * S); };
  const ACT = {
    /** Nothing is counted here: the list carries its count, and the machine takes it over. */
    *gauge(F, s, n, e) {
      const w = F.worms.find((q) => q.name === n.kids[0].name), c = w ? counterAt(w, V()) : by(s, 0, 0.4, 0.8), win = by(s, 0, 0.74, -0.6), o = hook(s, c, 0), eye = { x: 0, y: 1.2, z: 1 };
      line = `${n.kids[0].name || "The list"} carries its count: ${read(e.value)}. The telescope reads it from here.`; if (w) one_ = () => c;
      yield* over(2.4, (k) => {
        const q = span(k, 0, 0.3) * (1 - span(k, 0.8, 1)); works.aim(s, mix(eye.x, o.x, q), mix(eye.y, o.y, q), mix(eye.z, o.z, q));
        if (k > 0.45) label(win, 0.42, read(e.value), "sign", String(e.value).length < 2);
        if (k > 0.68) fly(win, deckAt(F), span(k, 0.68, 1), e.value, null, 0.2, span(k, 0.68, 0.73));
      });
    },
    *gripper(F, s, n, e) {
      const [base, index] = n.kids, i = e.with.index, w = F.worms.find((q) => q.name === base.name), c = w?.items[i]?.c, v = say(e.value), from_ = poseOf(s);
      line = `The crane takes block ${i} from ${base.name}.`;
      if (w?.row) { under(w, s, i); yield* wait(() => w.goal != null); }
      const b = w && w.row ? block_(w, i) : by(s, 0, 0.6, 1), pick = hook(s, b), put = hook(s, deckAt(F)); if (w) one_ = () => b;
      yield* over(3, (k) => {
        const p = k < 0.4 ? between(from_, pick, span(k, 0, 0.36)) : k < 0.88 ? between(pick, put, span(k, 0.42, 0.84)) : { ...put, y: mix(put.y, HIGH, span(k, 0.9, 1)) };
        crane(s, p, k < 0.4 ? 1 - span(k, 0.35, 0.4) : span(k, 0.85, 0.89));
        if (k > 0.4) plate(k < 0.86 ? loadOf(s, p) : loadOf(s, put), v, 1, c);
        if (F.deck.has(index.id) && k < 0.3) return; take(F, index.id);
      }); F.tone.set(n.id, c);
    },
    *putter(F, s, n, e) {
      const t = n.kids.find((k) => k.role === "target"), [base, index] = t.kids, val = n.kids.find((k) => k.role === "value"), i = e.with.index, w = F.worms.find((q) => q.name === base.name), v = e.value, c = F.tone.get(val.id) || COLOURS[i % 5], p = source(F, val, s), from_ = poseOf(s);
      line = `The crane puts ${read(v)} at place ${i} of ${base.name}.`; take(F, val.id); take(F, index.id); if (w?.row) { under(w, s, i); yield* wait(() => w.goal != null); } const b = w ? block_(w, i) : by(s, 0, 0.6, 1), out = b.clone(); out.z += 0.5; const was = w?.items[i], pick = hook(s, p), put = hook(s, b); if (w) { one_ = () => b; w.gone = (j) => j === i; }
      yield* over(3.2, (k) => {
        const q = k < 0.36 ? between(from_, pick, span(k, 0, 0.32)) : k < 0.86 ? between(pick, put, span(k, 0.38, 0.82)) : { ...put, y: mix(put.y, HIGH, span(k, 0.88, 1)) };
        crane(s, q, k < 0.36 ? 1 - span(k, 0.31, 0.36) : span(k, 0.83, 0.87));
        if (was && k < 0.75) block(V().lerpVectors(b, out, span(k, 0.4, 0.58)), was.v, was.c, 1 - span(k, 0.6, 0.75));
        if (k < 0.36) block(p, say(v), c); else if (k < 1) block(k < 0.84 ? loadOf(s, q) : b, say(v), c);
      });
      if (w) { w.gone = null; w.items = w.items.map((q, j) => (j === i ? { v: say(v), c } : q)); }
    },
    *lock(F, s, n, e) {
      const k0 = n.kids.find((k) => k.role === "args"), p = deckAt(F); take(F, k0.id); line = "This must hold here. It does. The door opens.";
      yield* over(1.5, (k) => { fly(p, by(s, 0, 1.2, -0.6), span(k, 0, 0.35), true, null, 0.2, 1 - span(k, 0.35, 0.5)); if (k > 0.4) lamp(s, 1); door_(s, span(k, 0.4, 0.75)); });
      (F.opened ||= new Set()).add(s);
    },
    *stencil(F, s, n, e) {
      const other = n.kids.find((k) => written(k)), mine = n.kids.filter((k) => k !== other && !written(k)), to = by(s, 0, 1.27, -0.6), got = mine.map((k, i) => [k, i ? e.with.right : e.with.left, source(F, k, s), F.tone.get(k.id)]);
      line = other ? `Does it fit the opening ${shown(other)}?` : WHY[n.name]; const same = n.name === "==" ? e.value : !e.value; mine.forEach((k) => take(F, k.id));
      yield* over(1.7, (k) => {
        const a = span(k, 0, 0.4), back = same ? 0 : span(k, 0.55, 0.75);
        got.forEach(([, v, p, c], i) => { const q = to.clone(); if (got.length > 1) q.x += (i ? 1 : -1) * 0.16; const size = 1 - (same ? span(k, 0.6, 0.8) : span(k, 0.78, 0.92)); q.z += same ? -0.05 * span(k, 0.4, 0.5) : 0.22 * back; fly(p, q, a, v, c, 0.25, size); });
        if (k > 0.55) lamp(s, e.value ? 1 : 2); signal(s, e.value ? span(k, 0.52, 0.66) : 0); if (k > 0.75) plate(deckAt(F), e.value, span(k, 0.75, 1));
      });
      line = same ? "It fits." : "It does not fit.";
    },
    *strip(F, s, n, e) {
      const both = n.name === "&&", part = both ? n.kids[0] : n, a = part.kids[0], v = both ? e.seen?.left ?? F.vals.get(a.id) : e.with.left, lo = both || n.name.startsWith(">") ? shown(part.kids[1]) : null, hi = both ? shown(n.kids[1].kids[1]) : n.name.startsWith("<") ? shown(n.kids[1]) : null;
      const at = v == null ? 0 : typeof v === "string" ? v.codePointAt(0) : Number(v), A = lo?.codePointAt(0), B = hi?.codePointAt(0), x = lo && at < A ? -2.7 : hi && at > B ? 2.7 : lo && hi ? mix(-1.4, 1.4, (at - A) / (B - A || 1)) : 0;
      line = both ? `Does it lie between ${lo} and ${hi}?` : lo ? `Does it come after ${lo}, or is it ${lo}?` : `Does it come before ${hi}?`;
      const p = source(F, a, s), c = F.tone.get(a.id), to = by(s, x, 1.1, -0.55); if (typeof v === "string") a.id !== n.id && take(F, a.id);
      yield* over(1.7, (k) => { fly(p, to, span(k, 0, 0.45), v, c, 0.25, 1 - span(k, 0.8, 0.95)); if (k > 0.55) lamp(s, e.value ? 1 : 2); signal(s, e.value ? span(k, 0.52, 0.66) : 0); if (k > 0.75) plate(deckAt(F), e.value, span(k, 0.75, 1)); });
      line = e.value ? "Yes, it lies there." : "No, it lies outside.";
    },
    *scales(F, s, n, e) {
      const [a, b] = n.kids, { left: l, right: r } = e.with, pa = source(F, a, s), pb = source(F, b, s), x = Number(l), y = Number(r), tip = x === y ? 0 : x > y ? 0.2 : -0.2; take(F, a.id); take(F, b.id);
      line = `Is ${read(l)} ${LESS[n.name] || "the same as"} ${read(r)}? The scales tell.`;
      yield* over(2.7, (k) => {
        const t = tip * span(k, 0.4, 0.55) * (1 + 0.25 * Math.sin(k * 50) * (1 - span(k, 0.45, 0.75))), dy = Math.sin(t) * 0.88, w = Math.cos(t) * 0.88; move("beam", s, 0, 1.42, -0.72, t); move("panL", s, -w, 0.8 - dy, -0.72); move("panR", s, w, 0.8 + dy, -0.72);
        const off = 1 - span(k, 0.88, 1); fly(pa, by(s, -w, 0.8 - dy + 0.32, -0.6), span(k, 0, 0.24), l, F.tone.get(a.id), 0.3, 0.9 * off); fly(pb, by(s, w, 0.8 + dy + 0.32, -0.6), span(k, 0.1, 0.36), r, F.tone.get(b.id), 0.3, 0.9 * off);
        if (k > 0.58) lamp(s, e.value ? 1 : 2); if (k > 0.86) plate(deckAt(F), e.value, span(k, 0.86, 1));
      });
      line = e.value ? "Yes." : "No.";
    },
    /** Two racks on one gear: what has to be smaller turns it on, the other one turns it back.
        Once it is back past the start, the lever falls over and sets the points. */
    *racks(F, s, n, e) {
      const swap = n.name[0] === ">", or = swap ? "<" + n.name.slice(1) : n.name, long = n.kids.map((k) => lenOf(F, k)).find(Boolean), { left: l, right: r } = e.with, [a, b] = swap ? [n.kids[1], n.kids[0]] : n.kids, [u, v] = swap ? [r, l] : [l, r], x = Number(u), y = Number(v);
      const per = Math.max(1, Math.ceil(Math.max(x / 10, y / 10, -x / 4, -y / 4))), A = x / per, B = x === y ? A : x < y ? Math.max(y / per, A + 1) : Math.min(y / per, A - 1), pa = origin(F, a, s), pb = origin(F, b, s), was = s.out || [0, 0], TOO = 0.17; take(F, a.id); take(F, b.id);
      const headA = (o) => by(s, HEAD + o * TOOTH, HUB + REACH + 0.42, -0.66), headB = (o) => by(s, HEAD + o * TOOTH, HUB - REACH - 0.34, -0.66), show = (o, q) => { plate(headA(o), u, 0.9, F.tone.get(a.id)); plate(headB(q), v, 0.9, F.tone.get(b.id)); };
      line = long ? `${long.name} carries its count: ${long.items.length}. ${WHY2(n.name, read(l), read(r))}` : `${WHY2(n.name, read(l), read(r))} Each number pushes its rack.`; if (long) one_ = () => counterAt(long, V());
      yield* over(0.9, (k) => { const h = 1 - span(k, 0, 0.45); works.racked(s, was[0] * h, was[1] * h, or); fly(pa, headA(0), span(k, 0.1, 0.8), u, F.tone.get(a.id), 0.3, 0.9); fly(pb, headB(0), span(k, 0.25, 1), v, F.tone.get(b.id), 0.3, 0.9); });
      const step = (t) => { const f = Math.floor(t), g = t - f; return f + span(g, 0.1, 0.8); }, out = (N, k) => { const m = Math.abs(N) * k; return Math.sign(N) * Math.min(Math.abs(N), step(m)); };
      if (A) yield* over(0.15 + Math.abs(A) * TOO, (k) => { const o = k < 1 ? out(A, k) : A; works.racked(s, o, 0, or); show(o, 0); });
      yield* over(0.15, (k) => { works.racked(s, A, 0, or, k); show(A, 0); });
      if (B) yield* over(0.15 + Math.abs(B) * TOO, (k) => { const o = k < 1 ? out(B, k) : B; works.racked(s, A, o, or, 1); show(A, o); });
      s.out = [A, B]; one_ = null; lamp(s, e.value ? 1 : 2);
      if (n.role === "cond") { line = e.value ? "Yes. The lever pushes the rod, and the rod sets the points." : "No. The lever stays, and so do the points."; yield* over(0.7, () => show(A, B)); return; }
      line = e.value ? "Yes. The lever falls over." : "No. The lever stays."; yield* over(0.8, (k) => { show(A, B); plate(deckAt(F), e.value, span(k, 0.3, 0.8)); });
    },
    *counter(F, s, n, e) {
      const [a, b] = n.kids, pa = source(F, a, s), pb = source(F, b, s), { left: l, right: r } = e.with; take(F, a.id); take(F, b.id); line = `${read(l)} ${opName[n.name] || n.name} ${read(r)} makes ${read(e.value)}.`;
      // The wheels carry over what they are given, one number after the other: the window shows how far they are.
      const x = Number(l), y = Number(r), z = Number(e.value), sum = n.name[0] === "+" || n.name[0] === "-", big_ = Math.max(1, Math.abs(x), Math.abs(z)), way_ = (v) => (v / Math.max(big_, 6)) * Math.PI * 2, turns = sum ? 1 : Math.max(1, Math.min(6, Math.abs(y))), at_ = [0.42, 0.62, 0.8];
      yield* over(3, (k) => {
        const g = clamp((k - at_[0]) / 0.18), h = clamp((k - at_[1]) / 0.18), f = Math.floor(h * turns), hh = Math.min(1, (f + soft(h * turns - f)) / turns), shows = sum ? Math.round(h > 0 ? mix(x, z, hh) : x * soft(g)) : Math.round(h > 0 ? (n.name[0] === "*" ? z * hh : mix(x, z, hh)) : x * soft(g)), L_ = way_(x) * soft(g), R_ = way_(z - x) * hh;
        move("wheelL", s, -0.52, 1.55, -0.8, -L_ * 1.25); move("wheelR", s, 0.52, 1.55, -0.8, -R_ * 1.25); move("wheelM", s, 0, 1.55, -0.8, L_ + R_);
        if (g > 0 && k < 0.84 && Number.isSafeInteger(shows)) label(by(s, 0, 0.86, -0.46), 0.6, String(shows), "sign", String(shows).length < 2);
        const m = span(k, 0, 0.25), q = span(k, 0.27, 0.4); if (q < 1) { fly(pa, by(s, -0.62, 2.75 - q * 0.7, -0.9), m, l, null, 0.4, 0.9 * (1 - q)); fly(pb, by(s, 0.62, 2.75 - q * 0.7, -0.9), m, r, null, 0.4, 0.9 * (1 - q)); }
        if (k > 0.82) fly(by(s, 0, 0.8, -0.5), deckAt(F), span(k, 0.85, 1), e.value, null, 0.15, span(k, 0.82, 0.86));
      });
    },
    *barrier(F, s, n, e, open, first) {
      const p = deckAt(F), v = first; take(F, n.kids[0].id); line = open ? (n.name === "&&" ? "Yes so far. The barrier opens." : "Not yet. We ask the second question.") : n.name === "&&" ? "One no is enough. The rest is not asked." : "One yes is enough. The rest is not asked.";
      yield* over(1.1, (k) => { fly(p, by(s, 0, 1.2, -0.6), span(k, 0, 0.4), v, null, 0.2, 1 - span(k, 0.4, 0.55)); if (k > 0.4) lamp(s, open ? 1 : 2); if (open) { movers.bar.set(s, works.at(0, 0.95, -0.6, -1.35 * span(k, 0.4, 0.9), "X")); F.bars.add(s); } });
    },
    *hoop(F, s, n, e) {
      const k0 = n.kids[0], v = F.vals.get(k0?.id), p = k0 ? source(F, k0, s) : deckAt(F); take(F, k0?.id); line = `Now it counts as ${/^[ui]\d/.test(n.type) ? "a number" : n.type === "scalar" ? "a character" : n.type}.`;
      yield* over(1.1, (k) => { const q = by(s, 0, 1, 0), a = span(k, 0, 0.5); if (a < 1) fly(p, q, a, v, F.tone.get(k0?.id), 0.1); else fly(q, deckAt(F), span(k, 0.5, 1), e.value, null, 0.1); });
    },
    *coupler(F, s, n, e) {
      const w = F.worms.find((q) => q.name === e.with.target), k1 = n.kids[1], p = source(F, k1, s), c = F.tone.get(k1.id), add = letters([e.with.right]).map((v) => ({ v, c: c || COLOURS[(w?.items.length || 0) % 5] })); take(F, k1.id);
      line = `${e.with.target} gets one more block.`; if (!w) return; const i = w.items.length, to = block_(w, i); one_ = () => to;
      w.items = [...w.items, ...add]; w.gone = (j) => j >= i; yield* over(1.6, (k) => { if (k < 1) fly(p, to, span(k, 0.1, 0.8), add[0].v, add[0].c, 0.55); if (k > 0.8 && w.count !== undefined) w.count = w.items.length; }); w.gone = null;
    },
    *siding(F, s, n, e) {
      const own = s.keeps, v = n.kind === "Let" ? e.value : e.with.right; line = n.kind === "Let" ? `This list is now called ${own}.` : `${own} is a new list now.`;
      const lies = n.kids.find((k) => F.lits.has(k.id)); let w = F.loose, ready = false; F.loose = null; if (!w && lies) { w = F.lits.get(lies.id); F.lits.delete(lies.id); ready = true; } const old = F.worms.find((q) => q.name === own); if (old) { F.worms.splice(F.worms.indexOf(old), 1); old.name = ""; left.push(old); }
      if (!w) { w = { items: letters(v).map((c, i) => ({ v: c, c: COLOURS[i % 5] })), pace: 0, line: new Line(by(s, -0.9, 0.1, 0)).add(by(s, 4, 0.1, 0)), s: 0 }; if (!w.items.length) line = `${own} is a new list. It is still empty.`; const grow = w; w.gone = () => false; yield* over(0.8, (k) => { grow.from = undefined; grow.k = k; w.count = Math.floor(k * w.items.length + 1e-6); turnCog(s, k * w.items.length); drawWorm({ ...grow, from: grow.s + (1 - k) * (grow.items.length + 1) * P }); }); w.gone = null; }
      else if (!ready) F.tail.splice(F.tail.indexOf(w), 1);
      w.name = own; w.from = undefined; F.worms.push(w);
      const grown = w.count !== undefined && !ready, n_ = w.items.length; if (!grown) { w.count = 0; if (n_) line = `Every block turns the gear by one tooth: ${own} is counted.`; }
      const y = s.yard, i = y ? y.lists.indexOf(own) : -1; if (i >= 0) send(F, w, [[s.x - 1, s.z], [s.x, s.z], [s.x + 14, s.z]], s, [y.x, y.z + i * y.step], `${y.x},${y.z + i * y.step}`);
      const gear = by(s, COG[0], 0, 0), past = () => { let k = 0; for (let j = 0; j < n_; j++) { const a = w.line.at(w.s + (j + 0.5) * P, t1).x - gear.x; k += clamp(a / P + 0.5); } return k; };
      if (!grown) { const k0 = past(); yield* wait(() => { const k = past(); turnCog(s, k); w.count = Math.max(w.count, Math.floor(k - k0 * (1 - k / (n_ || 1)) + 0.02)); return w.goal != null; }); for (; w.count < n_; w.count++) yield* over(0.18, () => turnCog(s, w.count)); }
      else yield* wait(() => w.goal != null);
      if (n_) { line = `${own} has ${n_} ${n_ === 1 ? "block" : "blocks"}. It carries the count along.`; one_ = () => counterAt(w, V()); yield* over(1, () => {}); one_ = null; }
    },
    *base(F, s, n, e) {
      const own = n.kind === "Let" ? n.name : n.kids.find((k) => k.role === "target").name, val = n.kids.find((k) => k.role === "value"), v = n.kind === "Let" ? e.value : e.with.right, p = source(F, val, s), c = F.tone.get(val.id); take(F, val.id);
      line = `${own} is ${read(v)} now.`; let w = F.tail.find((q) => q.name === own); const old = !!w;
      const top = by(s, 0, 1.0, -0.7); if (!w) { w = { name: own, line: F.trail, empty: true, fresh: 1, value: v, off: 0.3, s: F.s - 0.3 }; F.tail.push(w); }
      yield* over(1.8, (k) => { const b = stands(w, V()); b.y += 0.13 + SIDE * 0.5; if (k < 0.45) fly(p, top, span(k, 0, 0.4), v, c, 0.25); else if (k < 1) fly(top, b, span(k, 0.5, 1), v, c, 0.3); if (old) w.lift = 0; });
      w.value = v; w.c = c; w.empty = false;
    },
    *crank(F, s, n, e) {
      const own = n.kids.find((k) => k.role === "target").name, w = F.tail.find((q) => q.name === own), val = n.kids.find((k) => k.role === "value"), { old, right } = e.with; take(F, val.id);
      line = `${own} goes from ${read(old)} to ${read(e.value)}.`; const c = by(s, 0, 1.75, -0.7);
      yield* over(1.7, (k) => { const b = w ? w.line.at(w.s, V()) : c.clone(); b.y += 0.13 + SIDE * 0.5; const wheel = span(k, 0.25, 0.65); move("wheel", s, 0, 0.82, -0.55, -wheel * Math.PI * 2); if (w) w.empty = k < 1; if (k < 0.45) fly(b, c, span(k, 0, 0.28), old); else fly(c, b, span(k, 0.68, 1), e.value); });
      if (w) { w.value = e.value; w.empty = false; }
    },
    *points(F, s, n, e) {
      const p = deckAt(F), v = F.vals.get(n.kids.find((k) => k.role === "cond").id); F.deck.clear(); line = n.kind === "While" ? (v ? "Yes: once more round." : "No: we go on.") : v ? "Yes: we take the side track." : "No: we go straight on.";
      const set = F.net.place.get(n.kids.find((k) => k.role === "cond").id)?.is === "racks"; // the rod has set them already
      if (!set) line = v ? "Yes. It presses the pedal, and the rod sets the points." : "No. The pedal stays up, and so do the points.";
      const was = s.thrown || 0, on_ = by(s, 0, 0.86, -0.42); s.thrown = v ? 1 : 0;
      yield* over(set ? 0.5 : 1.7, (k) => { if (set) return; const h = v ? Math.max(was * (1 - span(k, 0, 0.3)), span(k, 0.45, 0.75)) : was * (1 - span(k, 0, 0.3)); works.throw_(s, h); const q = on_.clone(); q.y -= (v ? span(k, 0.45, 0.75) : 0) * 0.2 * S; fly(p, q, span(k, 0, 0.42), v, null, 0.25, 1 - span(k, 0.86, 1)); });
    },
    /** The racks again: the pointer goes one tooth further with every round, and
        as long as it is before the end, the points lead into the loop. */
    *stepper(F, s, n, e) {
      const iter = n.kids.find((k) => k.role === "iter"), range = iter.kind === "Range", ends = range ? iter.kids : [], from_ = range ? Number(F.vals.get(ends[0].id)) : 0, per = Math.max(1, e.of / 9), base_ = range && from_ + e.of < 10 ? from_ : 0;
      const A = base_ + e.nth / per, B = base_ + e.of / per, first_ = e.nth === 0, was = s.out || [0, 0], a0 = A - 1 / per, put = (a, b, l = 1) => works.racked(s, a, b, "<", l, per);
      const top = (o, v) => plate(by(s, HEAD + o * TOOTH, HUB + REACH + 0.42, -0.66), v, 0.9, "#a071d6"), low = (o) => plate(by(s, HEAD + o * TOOTH, HUB - REACH - 0.34, -0.66), from_ + e.of, 0.9);
      F.deck.clear();
      if (first_) {
        const pa = range ? source(F, ends[0], s) : by(s, -0.9, 0.5, -0.4), pb = range ? source(F, ends[1], s) : by(s, 0.9, 0.5, -0.4); line = e.of ? `${n.name} goes from ${from_} up to ${from_ + e.of}. The racks hold both.` : "Nothing to go through. The lever stays.";
        yield* over(0.9, (k) => { const h = 1 - span(k, 0, 0.45); works.racked(s, was[0] * h, was[1] * h, "<", 0); fly(pa, by(s, HEAD, HUB + REACH + 0.42, -0.66), span(k, 0.1, 0.8), from_, "#a071d6", 0.3, 0.9); fly(pb, by(s, HEAD, HUB - REACH - 0.34, -0.66), span(k, 0.25, 1), from_ + e.of, null, 0.3, 0.9); });
        if (A) yield* over(0.15 + A * 0.12, (k) => { put(A * k, 0); top(A * k, from_); low(0); });
        if (B) yield* over(0.3 + B * 0.12, (k) => { const b = B * span(k, 0, 1); put(A, b); top(A, from_); low(b); });
      } else {
        line = e.done ? `${n.name} has come up to the end. The lever falls back: out of the loop.` : `One tooth further: ${n.name} is ${from_ + e.nth} now.`;
        yield* over(e.done ? 1.3 : 0.7, (k) => { const a = mix(a0, A, span(k, 0.1, 0.6)); put(a, B); top(a, from_ + (k > 0.4 ? e.nth : e.nth - 1)); low(B); });
      }
      s.out = [A, B]; lamp(s, e.done ? 2 : 1); (F.round ||= new Map()).set(n.id, e.done ? null : e.nth); if (e.done) { yield* over(0.3, () => { top(A, from_ + e.nth); low(B); }); return; }
      let w = F.tail.find((q) => q.name === n.name); F.deck.clear();
      if (!w) { w = { name: n.name, line: F.trail, empty: true, fresh: 1, off: 0.3, s: F.s - 0.3 }; F.tail.push(w); }
      yield* over(1.2, (k) => { const b = stands(w, V()); b.y += 0.13 + SIDE * 0.5; w.empty = k < 1; if (k < 1) fly(by(s, 0, 1.4, -0.4), b, span(k, 0.2, 1), e.turn, null, 0.3, span(k, 0, 0.2)); }); w.value = e.turn; w.empty = false;
    },
    *leave(F, s, n) { line = { Return: "Done here: straight home.", Break: "Out of the loop.", Continue: "Back to the start of the loop." }[n.kind]; yield* over(0.5, () => {}); },
    *card(F, s, n, e) {
      const kids = n.kids.map((k) => (k.kind === "FieldInit" ? k.kids[0] : k.kind === "Hole" ? k.kids[0] : k)).filter((k) => k && F.vals.get(k.id) !== undefined), got = kids.map((k) => [F.vals.get(k.id), source(F, k, s)]); kids.forEach((k) => take(F, k.id));
      line = n.kind === "Field" ? `The card tells ${n.name}.` : n.kind === "LitInterpolated" ? "The words are put together." : got.length ? `All goes on one card: ${say({ is: n.name })}.` : `The answer is: ${say({ is: n.name })}.`;
      const to = by(s, 0, 1.2, -0.7);
      yield* over(1.9, (k) => { move("stamp", s, 0, 0.86 - 0.42 * span(k, 0.36, 0.44) * (1 - span(k, 0.52, 0.62)), -0.42); if (k < 0.55) got.forEach(([v, p], i) => fly(p, to, span(k, i * 0.05, 0.4 + i * 0.05), v, null, 0.3, 1 - span(k, 0.42, 0.55))); else if (k < 1) fly(by(s, 0, 0.36, -0.4), deckAt(F), span(k, 0.6, 1), e.value, null, 0.2, span(k, 0.55, 0.65)); });
    },
    *crab(F, s, n, e) {
      const called = n.kind === "Call" ? n.kids[0].name : n.name, args = n.kind === "Call" ? n.kids.slice(1) : n.kids; let v = e.value; line = `The crab built ${called}. We cannot see inside.`;
      const inn = [], flat = []; for (const k of args) { const x = F.vals.get(k.id); isList(x, k.type) ? inn.push([k, x]) : k.kind !== "Range" && flat.push([k, x, source(F, k, s), F.tone.get(k.id)]); } args.forEach((k) => take(F, k.id));
      const mid = by(s, 0, 0, 0);
      for (const [k, x] of inn) {
        if (written(k) && n.kind !== "Call") continue; let w = F.loose; F.loose = null;
        if (w) F.tail.splice(F.tail.indexOf(w), 1);
        else if ((w = F.lits.get(k.id))) F.lits.delete(k.id);
        else { const old = F.worms.find((q) => q.name === k.name); w = { items: old ? old.items : letters(x).map((c, i) => ({ v: c, c: COLOURS[i % 5] })), pace: 0, s: 0 }; if (old?.line) { const cut = old.line.cut(old.s, old.s + (old.items.length + 1) * P, V); w.line = new Line(cut[0]).addAll(cut.slice(1)); w.copy = true; } else { const q = by(s, -s.w / 2 - 0.3 - longOf(letters(x)), 0.1, 0); w.line = new Line(q); } }
        const long = (w.items.length + 1.2) * P, cut = w.line.cut(w.s, w.s + long, V), L = new Line(cut[0]).addAll(cut.slice(1)); if (L.last.x < by(s, -1.6, 0, 0).x - 0.05) L.add(by(s, -1.6, 0.1, 0)); L.add(by(s, 0, 0.1, 0)); const till = L.long; L.add(by(s, 6, 0.1, 0)); w.line = L; w.s = 0; w.till = till; w.goal = till + 0.3; F.worms.push(w); w.name = ""; w.lent = true;
        if (e.happy) line = "The text rides in."; yield* wait(() => w.goal != null); F.worms.splice(F.worms.indexOf(w), 1);
      }
      const out = v !== undefined && isList(v, n.type) && !v?.is, shake = (k) => { for (const q of [0, 1, 2]) { const a = (k * 1.6 + q / 3) % 1; balls.put(V(mid.x + 0.3 + a * 0.1, mid.y + 0.85 + a * 0.5, mid.z - 0.1), 0.12 + a * 0.1, 0.12 + a * 0.1, 0.12 + a * 0.1, "#f3efe6"); } };
      const door = by(s, -1.5, 0.45, 0), exit = by(s, 1.0, 0.5, 0);
      yield* over(flat.length ? 1.9 : 1.1, (k) => { if (k < 0.5) flat.forEach(([, x, p, c], i) => { const d = door.clone(); d.x -= i * 0.3; const a = span(k, 0, 0.28); if (k < 0.28) fly(p, d, a, x, c, 0.4); else plate(V(d.x + (0.7 + i * 0.3) * span(k, 0.28, 0.45), d.y, d.z), x, 1 - span(k, 0.38, 0.45), c); }); if (k > 0.3 && k < 0.8) shake(k); if (!out && v !== undefined && k > 0.75) fly(exit, deckAt(F), span(k, 0.75, 1), v, null, 0.1, span(k, 0.75, 0.85)); });
      if (out) { const p = F.worms.find((w) => args[0] && w.name === args[0].name), w = { items: letters(v).map((c, i) => ({ v: c, c: COLOURS[i % 5] })), pace: 0, line: F.trail, from: F.trail.near(mid.x + 0.25, mid.z, Math.max(0, F.trail.long - 3)), off: null }; F.loose = w; F.tail.unshift(w); line = letters(v).length ? "Out comes a new list." : "Out comes an empty list."; w.off = undefined; w.s = undefined; }
      if (e.happy) yield* show(s, e);
    },
    *flip(F, s, n, e) {
      const k0 = n.kids[0], v = e.with.right, p = source(F, k0, s), cup = (d) => by(s, -0.68, 1.4 - d, -0.6), out = by(s, 0.5, 1.65, -0.74); take(F, k0.id); line = v ? "A yes is heavy. It presses the rocker down, and the rocker lifts the slide to no." : "A no weighs nothing. The rocker stays level, and the slide goes on showing yes.";
      yield* over(2.6, (k) => {
        const q = v ? span(k, 0.28, 0.42) + 0.12 * Math.sin(span(k, 0.42, 0.56) * 9) * (1 - span(k, 0.42, 0.56)) : 0.06 * Math.sin(span(k, 0.28, 0.5) * 12) * (1 - span(k, 0.28, 0.5)), a = 0.54 * q, d = Math.sin(a) * 0.56;
        move("rocker", s, -0.12, 1.17, -0.66, a); move("slide", s, 0.5, 1.63 + 0.62 * Math.sin(a), -0.84);
        if (k < 0.28) fly(p, cup(0), span(k, 0, 0.27), v, null, 0.35); else plate(cup(d), v, 1 - span(k, 0.9, 1));
        if (k > 0.6) fly(out, deckAt(F), span(k, 0.66, 0.96), e.value, null, 0.25, span(k, 0.6, 0.66));
      });
    },
    /** First the question, before the spare one is worked out at all. */
    *empty(F, s, n, v) {
      const k0 = n.kids[0], none = v === null; line = `${k0.kind === "Variable" ? `Is ${k0.name}` : "Is it"} empty?`;
      yield* over(1.1, (k) => { if (F.deck.has(k0.id) && none) F.deck.delete(k0.id); move("turn", s, -0.8, 1.42, -0.72, none ? -0.9 * span(k, 0.35, 0.7) : 0); if (k > 0.6) lamp(s, none ? 2 : 1); });
      if (none && n.kids[1].kind === "Return") line = "It is empty. Then we go home.";
    },
    *spare(F, s, n, e) {
      const [k0, k1] = n.kids, none = F.vals.get(k0.id) === null, from_ = none ? (F.deck.has(k1.id) ? source(F, k1, s) : by(s, 0.65, 0.75, -0.95)) : source(F, k0, s); take(F, k0.id); take(F, k1.id);
      line = none ? "It is empty. The spare one is loaded." : "It is full. It goes through as it is.";
      yield* over(1.5, (k) => { if (none) move("turn", s, -0.8, 1.42, -0.72, -0.9 * (1 - span(k, 0.8, 1))); fly(from_, deckAt(F), span(k, 0.1, 0.8), e.value, null, 0.35); });
    },
    *crate(F, s, n) { line = "This machine is not built yet."; yield* over(0.8, () => {}); },
  };
  // What println does to the outside: a screen beside the house.
  let shownText = "", screenAt = null, lightUp = 0;
  function* show(s, e) { shownText = String(e.args?.[0] ?? ""); line = "The crab writes it on the screen."; yield* over(0.9, (k) => { lightUp = k; }); line = "And there it is, on the screen."; rounds_ = true; yield* over(2.6, () => { lightUp = 1; }); }
  let rounds_ = false;

  // ---- one call of a function on its network
  function open(net, trail, args, gifts) {
    const F = { net, trail, s: trail.long, at: net.gate, vals: new Map(), deck: new Map(), tone: new Map(), tail: [], worms: [], bars: new Set(), lits: literal(net), pace: 0, loose: null };
    F.trail.name = net.name; const names = net.root != null ? net.all.get(net.root).kids.filter((k) => k.role === "args") : [];
    names.forEach((a, i) => { const v = args[i]; if (gifts?.has(a.name)) F.tail.push(gifts.get(a.name)); else if (isList(v, a.type)) { const w = { name: a.name, items: letters(v).map((c, j) => ({ v: c, c: COLOURS[j % 5] })), count: letters(v).length, pace: 1, line: F.trail, riding: true }; F.tail.push(w); } else F.tail.push({ name: a.name, value: v, line: F.trail }); });
    return F;
  }
  /** Texts that are written in the code lie at their place before anything runs. */
  function literal(net) {
    const out = new Map();
    for (const s of net.slots) { let x = -s.w / 2 - s.lead + 0.1; for (const k of s.texts || []) { if (s.is === "siding" || net.all.get(s.id).kind === "Call") out.set(k.id, { items: letters(k.items).map((c, i) => ({ v: c, c: COLOURS[i % 5] })), pace: 0, s: 0, line: new Line(by(s, x, 0.1, 0)).add(by(s, 12, 0.1, 0)) }); x += longOf(k.items) + 0.5; } }
    return out;
  }
  const door_ = (s, k) => move("door", s, 0, 0, -0.68, -1.45 * k, "Y");
  // ---- a list with the places that point into it: little flags over the caterpillar
  const POINT = new Map();
  /** Which arguments are places in the list `name`: they index it, they are held
      against its length, or they bound something that does. */
  function pointers(net, name) {
    const key = net.name + " " + name; if (POINT.has(key)) return POINT.get(key);
    const all = [...net.all.values()], is = new Set(), v = (n) => (n?.kind === "Variable" ? n.name : null), len = (n) => n?.kind === "MethodCall" && n.name === "len" && v(n.kids[0]) === name;
    for (const n of all) { if (n.kind === "Index" && v(n.kids[0]) === name) is.add(v(n.kids[1])); if (n.kind === "Binary" && n.kids.some(len)) for (const k of n.kids) is.add(v(k)); }
    for (let more = true; more;) {
      more = false; const tie = (some) => { const names = some.map(v).filter(Boolean); if (names.some((k) => is.has(k))) for (const k of names) if (!is.has(k)) is.add(k), more = true; };
      for (const n of all) { if (n.kind === "Let" && is.has(n.name)) tie([{ kind: "Variable", name: n.name }, n.kids.at(-1)]); if (n.kind === "For") { const r = n.kids.find((k) => k.role === "iter"); if (r?.kind === "Range") tie([{ kind: "Variable", name: n.name }, ...r.kids]); } if (n.kind === "Binary" && /^[<>]=?$/.test(n.name)) tie(n.kids); }
    }
    const args = net.root == null ? [] : net.all.get(net.root).kids.filter((k) => k.role === "args" && is.has(k.name)).map((k) => k.name); POINT.set(key, args); return args;
  }
  const tag = (w, i) => { const p = block_(w, 0); p.x += i * P; return p; };
  function flags(w, points, bad, front = 0.36) {
    // They lie before the caterpillar, so no gripper hides them and they hide no block.
    const put = [];
    for (const [name, i] of points) {
      const p = tag(w, i), off = bad === name, wide = bad === undefined ? 0.4 : 0.44; let row = 0; while (put.some(([x, r]) => r === row && Math.abs(x - p.x) < wide + 0.02)) row++;
      put.push([p.x, row]); const z = p.z + front + row * 0.24; boxes.put(t3.set(p.x, p.y - SIDE * 0.62 + 0.01, (p.z + SIDE / 2 + z) / 2), 0.03, 0.03, z - p.z - SIDE / 2, off ? NO : "#1d5a63");
      label(t1.set(p.x, p.y - SIDE * 0.62 + 0.1, z), wide, name, off ? "no" : "yes");
    }
  }
  // ---- the first thing that must hold: does it, with what this program really hands over?
  let claim = null;
  function claimed() {
    if (!works.by.lock) return null; let args = [], fn = given.start;
    const run = evaluate(T, given.start, given.calls[0].args || []);
    for (const e of run) {
      if (e.enter) { fn = e.enter; args = e.args.map((v) => (Array.isArray(v) ? [...v] : v)); }
      const net = nets[fn], slot = e.node.kind === "Call" && !e.enter && net.place.get(e.id); if (!slot || slot.is !== "lock") continue;
      const names = net.all.get(net.root).kids.filter((k) => k.role === "args"), at = names.findIndex((k, i) => isList(args[i], k.type)), list = names[at]?.name, yard = net.yards.filter((y) => y.lists.includes(list)).sort((a, b) => Math.abs(a.x - slot.x) + Math.abs(a.z - slot.z) - Math.abs(b.x - slot.x) - Math.abs(b.z - slot.z))[0];
      const points = pointers(net, list).map((name) => [name, Number(args[names.findIndex((k) => k.name === name)])]), size = args[at].length, bad = e.with.holds ? null : points.find(([, i]) => i < 0 || i >= size);
      const z = yard.z + yard.lists.indexOf(list) * yard.step, line = new Line(spot(net, yard.x - 0.1, 0.1, z)).add(spot(net, yard.x + 30, 0.1, z));
      return { slot, net, yard, holds: e.with.holds, points, bad: bad?.[0], size, list, k: 0, door: 0, far: bad ? Math.max(0, bad[1] - size + 1) : 0, step: bad ? (bad[1] < 0 ? bad[1] : bad[1] - size + 1) : 0, good: bad ? `Now ${bad[0]} is at ${bad[1] < 0 ? 0 : size - 1}. There is a block. The door opens.` : "", worm: { items: letters(args[at]).map((v, i) => ({ v, c: COLOURS[i % 5] })), line, s: 0, pace: 0, name: "" }, line: e.with.holds ? `The pointer ${points.at(-1)?.[0]} is at ${points.at(-1)?.[1]}. There is a block. The door opens.` : bad ? `The pointer ${bad[0]} is at ${bad[1]}. My list ends at ${size - 1}. There is nothing to grip, so the door stays shut.` : "This does not hold. The door stays shut." };
    }
    return null;
  }
  function drawClaim() {
    const { worm: w, slot, size, points, bad } = claim, far = Math.max(size - 1, ...points.map(([, i]) => i)), fade = 1 - claim.k, a = block_(w, 0); w.gap = claim.far * fade; drawWorm(w); flags(w, points.map(([n, i]) => [n, n === bad ? i - claim.step * claim.k : i]), claim.k > 0.98 ? null : bad, 0.68);
    // The rail before the list: one place for each block, and the one that is asked for.
    const y = a.y - 0.12, z = a.z + 0.36; boxes.put(t3.set(a.x + (size - 1) * P / 2, y - 0.03, z), size * P + 0.02, 0.05, 0.22, "#e9e2cf");
    for (let i = 0; i <= far; i++) { const x = a.x + i * P, out = i >= size; if (out && fade < 0.05) continue; if (out) { const e = SIDE / 2, u = 0.028, r = (dx, dy, sx, sy) => boxes.put(t3.set(x + 0.02 + dx, a.y + dy, a.z + e), sx * fade, sy * fade, u, NO); r(0, e, SIDE, u); r(0, -e, SIDE, u); r(-e, 0, u, SIDE); r(e, 0, u, SIDE); } if (out) boxes.put(t3.set(x + 0.02, y - 0.03, z), P * 0.94 * fade, 0.05, 0.22, NO); label(t1.set(x + (out ? 0.02 : 0), y + 0.07, z + 0.02), 0.22, String(i), out ? "no" : "dark", true); if (i < size) boxes.put(t3.set(x + P / 2, y - 0.002, z), 0.016, 0.03, 0.22, "#20242a"); }
  }
  let doors = null;
  /** Before a run: what is proved to hold stands open, all else is shut. */
  function gates(open) { if (doors === open) return; doors = open; for (const s of works.by.lock || []) { const yes = open && s.proved; if (yes) movers.door.set(s, works.at(0, 0, -0.68, -1.45, "Y")); else movers.door.home(s); lamp(s, !open ? 0 : yes ? 1 : s.refused ? 2 : 0); } }
  // A door that has opened stays open for as long as its train is in this place.
  let ajar = new Set();
  function standing() { const F = frames.at(-1), now = F?.opened || new Set(); for (const s of ajar) if (!now.has(s) && !shut.has(s)) movers.door.home(s); for (const s of now) movers.door.set(s, works.at(0, 0, -0.68, -1.45, "Y")); ajar = new Set(now); }
  const resting = Object.values(nets).flatMap((net) => [...literal(net).values()]).slice(0, 12);
  const first = nets[given.start], door = spot(first, -8, 0.1, first.gate[1]);
  const visible = (n, F) => { const v = F.vals.get(n.id); return v !== undefined && !isList(v, n.type) && !["Let", "Assign", "Expr", "If", "While", "For"].includes(n.kind); };

  // ---- one machine alone: the program runs up to it unseen, then it works before the visitor's eyes
  let trial = null;
  function* acts(is, F, s, n, e, ...more) {
    const at_ = trial?.slot === s && (is === s.is || is === "empty") && trial;
    if (at_) { if (!at_.here && at_.skips-- > 0) return yield* (ACT[is] || ACT.crate)(F, s, n, e, ...more); at_.here = true; if (is === s.is) e = asked(at_, F, s, n, e); }
    yield* (ACT[is] || ACT.crate)(F, s, n, e, ...more);
    if (at_ && trial === at_ && is === s.is) yield* ends(at_);
  }
  function* ends(at_) { at_.done = true; while (trial === at_) yield; }
  /** What a visitor may change at this machine, and what comes out then. */
  function asked(T_, F, s, n, e) {
    const out = [], put = T_.change, ask = (key, name, v) => out.push({ key, name, value: v }), w = { ...e.with };
    const part = (k, i) => (k && ["Variable", "Field", "FnArg", "MethodCall", "Call"].includes(k.kind) && /^\w+$/.test(shown(k)) ? shown(k).replace(/_/g, " ") : i === undefined ? "value" : i ? "right" : "left");
    if (s.is === "gripper") { const i = Number(put.index ?? w.index); if (i >= 0 && i < w.list.length) { w.index = i; e = { ...e, value: w.list[i], with: w }; } ask("index", part(n.kids[1]), w.index); }
    else if (s.is === "flip") { if ("right" in put) { w.right = put.right; e = { ...e, value: !w.right, with: w }; } ask("right", part(n.kids[0]), w.right); }
    else if (s.is === "points" && n.kind !== "For") { if ("value" in put) e = { ...e, value: put.value }; ask("value", "answer", e.value); }
    else if (["racks", "scales", "counter", "stencil", "strip"].includes(s.is) && OPERATORS[n.name] && n.kids.length === 2) {
      const open_ = n.kids.map((k, i) => [i ? "right" : "left", k]).filter(([key, k]) => !written(k) && !lenOf(F, k) && (["number", "bigint"].includes(typeof w[key]) || (typeof w[key] === "string" && [...w[key]].length === 1)));
      const next = { ...w }; for (const [key] of open_) if (key in put) next[key] = put[key];
      try { const value = OPERATORS[n.name](next.left, next.right); if (typeof value !== "bigint" || value >= 0n) { e = { ...e, value, with: next }; Object.assign(w, next); } } catch { /* The machine refuses what the type has no room for. */ }
      for (const [key, k] of open_) ask(key, part(k, key === "right" ? 1 : 0), w[key]);
    } else if (s.is === "strip" && n.name === "&&") {
      const a = n.kids[0].kids[0], v = put.seen ?? w.left_ ?? F.vals.get(a.id);
      if (typeof v === "string") { const lies = (q) => OPERATORS[q.name](v, shown(q.kids[1])); if ("seen" in put) e = { ...e, value: lies(n.kids[0]) && lies(n.kids[1]), seen: { left: v } }; ask("seen", part(a), v); }
    }
    T_.asks = out; return e;
  }
  /** One step up or down from a value: the next number, the next letter, or the other answer. */
  const other = (v, by_) => (typeof v === "boolean" ? !v : typeof v === "bigint" ? (v + BigInt(by_) < 0n ? v : v + BigInt(by_)) : typeof v === "number" ? v + by_ : String.fromCodePoint(Math.min(0x24f, Math.max(33, v.codePointAt(0) + by_))));
  /** Starts the program anew, unseen, until it stands before this machine for the `skips`-th time. False: it never comes by. */
  function attempt(slot, change = {}, skips = 0) {
    trial = null; anew(); const now_t = (trial = { slot, change, skips, here: false, done: false, asks: null }), begun = rounds;
    try { for (let i = 0; i < 200000 && !now_t.here && rounds - begun < given.calls.length; i++) { step(0.2); } } catch { trial = null; anew(); return false; }
    if (!now_t.here) { trial = null; anew(); return false; } return true;
  }
  function leaves() { if (trial) { trial = null; anew(); } }
  function anew() { for (const F of frames) for (const b of F.bars) movers.bar.home(b); for (const s of shut) for (const m of PARTS[s.is] || []) movers[m]?.home(s); shut.clear(); works.unrack(); lived = life(); homeward = null; frames = []; left = []; set_ = false; act = null; one_ = null; rounds = 0; lived.next(); }

  function* life() {
    for (let turn = 0; ; turn = (turn + 1) % given.calls.length) {
      const call_ = given.calls[turn], args = tree.functions[given.start].nodes[tree.functions[given.start].root] ? [call_.text, call_.signed].slice(0, first.all.get(first.root).kids.filter((k) => k.role === "args").length) : [];
      from = call_.file ? `This number stands in ${given.places?.find(([dir]) => call_.file.startsWith(dir))?.[1] ?? call_.file.split("/").pop()}, line ${call_.line}. The compiler reads it.` : ""; left = []; line = args.length ? "A new text comes in through the gate." : "The program starts."; shownText = ""; lightUp = 0;
      const trail = new Line(door.clone().setX(door.x - 3)).add(door).add(spot(first, ...on(first.gate)));
      let F = open(first, trail, args); F.s = 3; F.on = null; frames = [F]; for (const it of F.tail) it.from = 3; pull(F, 0); yield* drive(F);
      for (const e of evaluate(T, given.start, args)) {
        F = now_(); const N = F.net, n = N.all.get(e.id), s = N.place.get(e.id);
        settleArgs(F);
        if (e.enter) { yield* go(F, s); F = yield* across(F, s, n, e); if (trial?.slot === s) yield* ends(trial); continue; }
        if (n.kind === "Fn") { yield* home(F, e.value); if (frames.length) continue; break; }
        if ((e.turn !== undefined || e.done) && n.kind === "For") { yield* go(F, s); yield* acts("stepper", F, s, n, e); continue; }
        F.vals.set(e.id, e.value);
        // A block that got a name keeps its colour wherever the name is read.
        if (n.kind === "Variable") { const w = F.tail.find((q) => q.name === n.name && !q.items); if (w?.c) F.tone.set(e.id, w.c); else F.tone.delete(e.id); }
        const own = s.id === e.id && !["If", "While", "For", "Expr"].includes(n.kind);
        if (own && s.is !== "barrier") {
          if (n.kind === "Call" && s.is === "bow") { land(F, n, e.value); }
          else {
            if (s.is === "crab") { e.happy = n.kind === "Call" && n.kids[0].name === "println"; e.args = n.kids.slice(n.kind === "Call" ? 1 : 0).map((k) => F.vals.get(k.id)); }
            yield* go(F, s, s.is === "crab" ? s.w / 2 - 0.1 : 0); one_ = null; yield* acts(s.is, F, s, n, e); one_ = null;
            if (visible(n, F) && !["leave", "coupler"].includes(s.is) && !(s.is === "racks" && n.role === "cond")) F.deck.set(e.id, e.value);
          }
        }
        // The question at a barrier: may the second one be asked at all?
        const up = N.all.get(n.up);
        if (up?.kind === "Binary" && n.role === "lhs") { const b = N.place.get(up.id); if (b.is === "barrier" && b.id === up.id) { yield* go(F, b); yield* acts("barrier", F, b, up, e, up.name === "&&" ? e.value : !e.value, e.value); } }
        if (up?.kind === "Coalesce" && n.role === "value") { const b = N.place.get(up.id); if (b.is === "spare") { yield* go(F, b); yield* acts("empty", F, b, up, e.value); } }
        if (n.role === "cond" && up) { const p = N.place.get(up.id); yield* go(F, p); yield* acts("points", F, p, up, e); for (const b of F.bars) movers.bar.home(b); F.bars.clear(); shed(F, e.id); }
        if (["Expr", "Let", "Assign"].includes(n.kind)) { F.deck.clear(); shed(F, e.id); }
      }
      line = given.calls.length > 1 ? "That was all. The next one comes." : "That was the whole program."; rounds++; yield* over(1.6, () => {});
    }
  }
  /** Lists that came in with the call leave the cart when a station asks for them. */
  function settleArgs(F) { for (const w of F.tail.filter((q) => q.riding)) if (F.slot || F.s >= F.trail.long - 0.01) { if (F.slot) continue; } }
  /** A call: over the rainbow into the other function's land. */
  function* across(F, s, n, e) {
    const bow = bows.get(s), to = nets[e.enter]; if (trial?.slot === s) trial.here = true; line = `${e.enter} lives elsewhere. The rainbow leads there.`; yield* over(0.6, () => {});
    const args = n.kids.filter((k) => k.role === "args"); F.deck.clear();
    const L = new Line(F.trail.at(Math.max(0, F.s - 4), V())); L.addAll(F.trail.cut(Math.max(0, F.s - 4), F.s, V)); const at = L.long; L.addAll(bow.line.map(({ p }) => V(p.x, p.y + 0.04, p.z))).add(spot(to, ...on(to.gate)));
    // A list that the other function may change is not copied: the caterpillar itself goes along.
    const gifts = new Map(), sign = to.root == null ? [] : to.all.get(to.root).kids.filter((k) => k.role === "args");
    args.forEach((k, i) => { const w = /^mut /.test(sign[i]?.code || "") && k.kind === "Variable" && F.worms.find((q) => q.name === k.name && q.line); if (w) { F.worms.splice(F.worms.indexOf(w), 1); w.given = k.name; gifts.set(sign[i].name, w); } });
    for (const w of gifts.values()) lead(F, w, s, L, at);
    const G = open(to, L, e.args, gifts); G.s = at; G.bow = bow; G.back = s; G.fly = [at, L.long]; G.tail.forEach((it) => { if (it.given == null) it.from = at - 0.1; }); tail(G);
    for (const [name, w] of gifts) { (w.back ||= []).push({ to: G, name: w.given }); w.given = null; w.name = ""; w.param = name; w.off = Math.max(w.want, at + w.joined.by); }
    pull(G, 0); frames.push(G); yield* drive(G, L.long, 6.5); yield* wait(() => [...gifts.values()].some((w) => w.off > w.want + 0.02)); G.fly = null; return G;
  }
  /** The way of a caterpillar from its yard to the foot of the rainbow and on. */
  function lead(F, w, s, L, at) {
    const long = (w.items.length + 1) * P, body = w.line.cut(w.s, w.s + long, V), W = new Line(body[0]).addAll(body.slice(1)), foot = L.at(at, V()), h = W.last.clone(), low = foot.y;
    if (h.x < foot.x - 0.25) W.add(V(foot.x - 0.45, low, mix(h.z, foot.z, 0.7)));
    else W.addAll([V(h.x + 0.24, low, h.z - 0.16), V(h.x + 0.22, low, mix(h.z, foot.z, 0.62)), V(h.x - 0.05, low, mix(h.z, foot.z, 0.72)), V(foot.x + 0.3, low, mix(h.z, foot.z, 0.72))]);
    W.add(foot); W.addAll(L.cut(at, L.long, V).slice(1));
    Object.assign(w, { line: W, s: 0, goal: null, row: null, riding: true, from: undefined, till: undefined, pace: 0, joined: { to: L, n: L.p.length, by: W.long - L.long } });
  }
  const mine = (F, w) => w.back?.at(-1)?.to === F;
  /** A caterpillar that was handed on follows the cart home. */
  function follow(F, w, road) {
    const long = (w.items.length + 1) * P, body = w.line.cut(w.s, w.s + long, V), W = new Line(body[0]).addAll(body.slice(1)), h = W.last.clone(), z = w.lane ?? h.z, x = h.x + Math.max(0.4, Math.abs(z - h.z));
    let s = 0; while (s < road.long && road.at(s, t1).x < x && road.at(Math.min(road.long, s + 0.1), t2).x > t1.x) s += 0.1;
    if (road.at(0, t1).x > x) W.add(V(x, t1.y, z)); W.addAll(road.cut(Math.min(s, road.long), road.long, V));
    F.worms.splice(F.worms.indexOf(w), 1); F.tail.push(w); Object.assign(w, { line: W, s: 0, goal: null, row: null, param: w.name, name: "", riding: true, joined: { to: F.trail, n: F.trail.p.length, by: W.long - F.trail.long } });
    tail(F); w.off = Math.max(w.want, F.s + w.joined.by);
  }
  /** Back over the rainbow it goes to its yard and has its old name again. */
  function* back(C, s, w) {
    const { name } = w.back.pop(), W = new Line(w.line.at(w.s, V())).addAll(w.line.cut(w.s, w.line.long, V).slice(1)), y = s.yard, long = (w.items.length + 1) * P; w.joined = null; w.riding = false; w.param = undefined; w.s = 0; w.name = ""; C.worms.push(w);
    if (y) {
      const z = y.z + Math.max(0, y.lists.indexOf(name)) * y.step, lane = mix(s.z, y.z, 0.5), q = (a, b) => spot(C.net, a, 0.1, b);
      W.addAll([q(s.x - 0.3, s.z + 0.5), q(s.x - 1, lane), q(y.x - 0.6, lane), q(y.x - 1.1, mix(lane, z, 0.5)), q(y.x - 0.6, z), q(y.x - 0.1, z)]); w.goal = W.long; W.add(q(y.x + long / S + Math.max(14, y.w), z)); w.row = `${y.x},${z}`; w.lane = spot(C.net, 0, 0, s.z).z;
    }
    w.line = W; yield* wait(() => w.goal != null, 30); w.name = name;
  }
  function* home(F, v) {
    const pts = route(F, F.net.home), top = frames.length < 2, out = isList(v) && !v?.is; line = top ? (v === undefined ? "No more work. The cart rides home." : "The answer rides home.") : v === undefined ? "Done here. The way leads back." : `The answer rides back: ${read(v)}.`;
    for (const w of [...F.tail]) if (w !== F.loose && !mine(F, w)) { F.tail.splice(F.tail.indexOf(w), 1); if (!w.items) w.leave = true; left.push(w); }
    if (out && !F.loose) { const w = { items: letters(v).map((c, i) => ({ v: c, c: COLOURS[i % 5] })), pace: 1, line: F.trail, from: F.s - 0.1 }; F.tail.push(w); }
    F.deck.clear(); if (v !== undefined && !out) F.deck.set(0, v);
    const s1 = F.trail.long; F.trail.addAll(inWorld(THREE, F.net, pts));
    if (!top) { const way = F.trail.cut(Math.max(0, s1 - 0.01), F.trail.long, V), road = new Line(way[0]).addAll(way.slice(1)); for (const w of F.worms.filter((q) => mine(F, q))) follow(F, w, road); }
    if (top) for (const w of F.worms.filter((q) => q.back && q.name)) { line = `${w.name} comes back as ${w.items.map((b) => b.v).join(" ")}.${given.done ? ` ${given.done}` : ""}`; one_ = () => block_(w, w.items.length >> 1); yield* over(5, () => {}); one_ = null; }
    if (top) { F.trail.add(door); const end = F.trail.long; F.trail.add(door.clone().setX(door.x - 4)); F.till = end; for (const it of F.tail) it.till = end; left.push(...F.worms); yield* drive(F, end + 2); left.push(...F.tail.filter((w) => w.s < end)); frames.pop(); return; }
    yield* drive(F);
    homeward = F.bow;
    // The cart waits at the foot of the rainbow until the caterpillar is behind it.
    yield* wait(() => F.tail.some((w) => mine(F, w) && w.off > w.want + 0.6), 20);
    const line_ = F.bow.line.map(({ p }) => V(p.x, p.y + 0.04, p.z)).reverse(), s0 = F.trail.long; F.trail.addAll(line_); F.fly = [s0, F.trail.long]; yield* drive(F, F.trail.long, 6.5); homeward = null;
    left.push(...F.worms); frames.pop(); const C = now_(); C.s = C.trail.long; C.given = v; for (const q of F.tail.filter((w) => mine(F, w))) yield* back(C, F.back, q); const w = F.tail.find((q) => !q.back?.length && q === F.tail[0] && !C.worms.includes(q)); if (w) { w.till = undefined; C.loose = w; C.tail.unshift(w);
      // It rides on over the way it came, and on behind the cart: one line of both.
      const s0 = Math.max(0, F.s - (w.off ?? 1) - 1.5), way = F.trail.cut(s0, F.s, V), L = new Line(way[0]).addAll(way.slice(1));
      w.line = L; w.s = L.long - (w.off ?? 1); w.from = undefined; L.add(C.trail.last); w.joined = { to: C.trail, n: C.trail.p.length, by: L.long - C.trail.long }; }
  }
  function land(F, n, v) { if (isList(v, n.type) && !v?.is) return; line = v === undefined ? `Back again in ${F.net.name}.` : `Back again with ${read(v)}.`; if (visible(n, F)) F.deck.set(n.id, v); }

  let homeward = null;
  let lived = life(); lived.next();
  /** Arguments that are lists ride behind the cart; from the first yard on they are there. */
  const unhitch = call; call = function (F, slot, pts) { for (const w of F.tail.filter((q) => q.riding)) if (slot.yard?.lists.includes(w.param ?? w.name)) { F.tail.splice(F.tail.indexOf(w), 1); w.name = w.param ?? w.name; w.param = undefined; w.joined = null; w.riding = false; const cut = w.line.cut(w.s, w.s + (w.items.length + 1) * P, V); w.line = new Line(cut[0]).addAll(cut.slice(1)); w.s = 0; w.from = undefined; F.worms.push(w); } unhitch(F, slot, pts); };

  // ---- what the page asks for
  const seat = { p: V(), looks: V(), air: 0 }, eye = V(); let set_ = false;
  // With one line only he stands before the whole hill, not in the way.
  const alone = Object.keys(nets).length === 1;
  /** What runs needs no checker: he sits at the gate of the first function and looks on. */
  function seatNik() {
    const F = now_(); if (!F) return; F.trail.at(F.s, eye); seat.looks.copy(eye).y += 0.25; if (set_) return;
    const { net } = frames[0], [x, z] = net.at(net.gate[0] - 1.4, net.gate[1] + 2.6); seat.p.set(x, 0, z); set_ = true;
  }
  let lately = 0;
  function step(dt) {
    lately = dt;
    lived.next(dt); creep(dt); for (const F of frames) pull(F, dt); seatNik();
    for (const w of left) { if (w.leave) w.aside = Math.min(1, (w.aside || 0) + dt); }
    const F = now_(); if (F) { F.trail.at(F.s, eye); left = left.filter((w) => { w.line.at(w.s, t1); return t1.distanceTo(eye) < 13 && !(w.items && F.worms.some((q) => q !== w && q.line.at(q.s, t2).distanceTo(t1) < P * 2)); }); }
  }
  const PORTAL = "#8b7a63";
  function arch(p) { for (const z of [-0.42, 0.42]) boxes.put(t3.set(p.x, p.y + 0.42, p.z + z), 0.34, 0.95, 0.16, PORTAL); boxes.put(t3.set(p.x, p.y + 0.95, p.z), 0.4, 0.2, 1.06, "#a3907a"); boxes.put(t3.set(p.x - 0.12, p.y + 0.4, p.z), 0.1, 0.92, 0.72, "#17130f"); }
  function begin() { blocks.start(); boxes.start(); balls.start(); moving.start(); works.cars.start(); spun = 0; arch(door); }
  function end() { blocks.done(); boxes.done(); balls.done(); works.cars.done(); works.rollers.count = spun; works.rollers.instanceMatrix.needsUpdate = true; }
  /** The screen that shows what println has let out. */
  const prints = works.slots.find((s) => s.is === "crab" && s.node.kind === "Call" && s.node.kids[0]?.name === "println"); let onScreen = null, uvs = null;
  function drawScreen() {
    if (!prints) return; screenAt ??= by(prints, 4.3, 0, -1.0); const p = screenAt, W = 2.5, H = 1.25;
    if (onScreen !== (lightUp > 0.5 ? shownText : "")) { onScreen = lightUp > 0.5 ? shownText : ""; uvs = live.screen(onScreen); }
    for (const x of [-0.8, 0.8]) boxes.put(t3.set(p.x + x, p.y + 0.2, p.z), 0.07, 0.6, 0.07, "#2b3036"); boxes.put(t3.set(p.x, p.y + 1.15, p.z), W + 0.16, H + 0.16, 0.1, "#2b3036");
    const a = by(prints, 1.1, 0.25, -0.5); rod(a, V(p.x - 0.5, a.y, p.z), 0.05, "#2b3036"); moving.put([p.x, p.y + 1.15, p.z + 0.06], [W / 2, 0, 0], [0, H / 2, 0], uvs);
    if (lightUp > 0 && lightUp < 1) { const q = V().lerpVectors(a, V(p.x - 0.5, p.y + 0.4, p.z), lightUp); balls.put(q, 0.16, 0.16, 0.16, "#ffd84a"); }
  }
  function draw() {
    gates(false); standing(); begin(); drawScreen(); lying();
    const L = now_(); for (const F of frames) {
      if (F.till == null || F.s < F.till) { F.trail.at(F.s, ride); const p = ride.clone(), a = turnAt(F.trail, F.s); works.cars.put("flat", p, a, F.s, hide(F, F.s), lean); engine(F); let i = 0; const n = F.deck.size; for (const [id, v] of F.deck) { if (!(act && F === L && ACTIVE.has(id))) plate(deckAt(F, i, n), v, 1, F.tone.get(id)); i++; } }
      for (const it of F.tail) it.items ? drawWorm(it) : drawWagon(it); for (const w of F.worms) { drawWorm(w, F); if (w.row && w.goal == null) { const at = pointers(F.net, w.name).map((k) => [k, F.tail.find((q) => q.name === k)?.value]).filter(([, i]) => i != null && i >= -1 && i <= w.items.length); flags(w, at); drawGears(F, w, lately); } } for (const w of F.lits.values()) drawWorm(w);
    }
    for (const w of left) w.items ? drawWorm(w) : drawWagon(w);
    if (act) act.fn(act.k); end();
  }
  const ACTIVE = new Set();
  /** The spare ones lie ready beside the track, always. */
  const spares = works.slots.filter((s) => s.is === "spare" && written(s.node.kids[1])).map((s) => [by(s, 0.65, 0.75, -0.95), shown(s.node.kids[1])]);
  const lying = () => { for (const [p, v] of spares) plate(p, Number.isNaN(Number(v)) ? v : Number(v)); };
  function rest() { works.unrack(); for (const k of ["gripper", "putter"]) for (const s of works.by[k] || []) works.cranes.home(s); for (const s of works.by.siding || []) movers.cog.home(s); if (claim?.used) doors = null; gates(true); if (claim?.k > 0) { claim.used = true; lamp(claim.slot, claim.k > 0.98 ? 1 : 2); movers.door.set(claim.slot, works.at(0, 0, -0.68, -1.45 * claim.door, "Y")); } begin(); if (alarm) alarmed(); drawScreen(); lying(); for (const w of resting) drawWorm(w); if (claim) drawClaim(); end(); }
  claim = claimed();
  let alarm = 0;
  /** From far away the shut door shows by its big red ball. */
  function alarmed() { if (!claim || claim.holds || claim.k > 0) return; const p = by(claim.slot, 0, 3.6, -0.7), r = (0.75 + 0.2 * Math.sin(performance.now() / 260)) * alarm; balls.put(p, r, r, r, "#ff2a12"); rod(V(p.x, p.y - 2.6 * S, p.z), p, 0.07 * alarm, "#2b3036"); }
  /** Where the flag of the pointer lies that is wrong: the place to push it. */
  function wrongAt(p) { const i = claim.points.find(([n]) => n === claim.bad)[1], q = tag(claim.worm, i - claim.step * claim.k); return p.set(q.x, q.y - SIDE * 0.62 + 0.1, q.z + 0.68); }
  function shot(f) {
    const F = now_(); if (!F) { f.copy(door); return { dist: 9, yaw: 0.12, pitch: 0.62 }; }
    F.trail.at(F.s, f); const p = one_?.(); if (p) f.lerp(p, 0.5); f.y += 0.35; f.x -= 0.2; f.z += 0.2;
    return { dist: F.fly && F.s > F.fly[0] + 1 && F.s < F.fly[1] - 2 ? 14 : 8.4, yaw: 0.12, pitch: 0.62 };
  }
  return { group, step, bows, draw, rest, shot, claim, wrongAt, unit: P, alarm(v) { alarm = v; }, get riding() { return homeward; }, pointers, nik: seat, lost, frames: () => frames, get line() { return line; }, get from() { return from; }, get rounds() { return rounds; }, again: anew, attempt, leaves, other, get trial() { return trial; } };
}

/* A cube with its edges taken off, and a plain one: the library has none. */
function soften(THREE) { return cube(THREE, 0.1); }
function cube(THREE, cut = 0) {
  const at = [], no = [], h = 0.5, c = h - cut, face = (pts) => { const [a, b, d] = pts.map((p) => new THREE.Vector3(...p)), n = b.clone().sub(a).cross(d.clone().sub(a)).normalize(); if (n.dot(a.clone().add(b).add(d)) < 0) { pts = [...pts].reverse(); n.negate(); } for (let i = 1; i < pts.length - 1; i++) for (const p of [pts[0], pts[i], pts[i + 1]]) at.push(...p), no.push(n.x, n.y, n.z); };
  const put = (axis, v) => { const p = [0, 0, 0]; p[axis] = v[0]; p[(axis + 1) % 3] = v[1]; p[(axis + 2) % 3] = v[2]; return p; };
  for (const s of [-1, 1]) for (const a of [0, 1, 2]) face([[-c, -c], [c, -c], [c, c], [-c, c]].map(([u, v]) => put(a, [s * h, u, v])));
  if (cut) { for (const a of [0, 1, 2]) for (const s of [-1, 1]) for (const t of [-1, 1]) face([put(a, [-c, s * h, t * c]), put(a, [c, s * h, t * c]), put(a, [c, s * c, t * h]), put(a, [-c, s * c, t * h])]); for (const x of [-1, 1]) for (const y of [-1, 1]) for (const z of [-1, 1]) face([[x * h, y * c, z * c], [x * c, y * h, z * c], [x * c, y * c, z * h]]); }
  const g = new THREE.BufferGeometry(); g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(at), 3)); g.setAttribute("normal", new THREE.BufferAttribute(new Float32Array(no), 3)); return g;
}
