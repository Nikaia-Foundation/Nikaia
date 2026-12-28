// The program at rest: Nik walks along the track of one function and looks at
// what can be checked there. No data is known, so none is shown. What he says
// comes from the kind of the machine and from its node.
import { shown } from "./plant.js";

/** A type in simple words. */
export function plain(type) {
  const t = String(type || "").replace(/^(ref )?(mut )?/, "");
  if (/^(String|str)\b/.test(t)) return "a text";
  if (/^(Vec|Array)\[scalar/.test(t)) return "a list of letters";
  if (/^(Vec|Array)/.test(t)) return "a list";
  return { scalar: "a letter", i64: "a whole number", i32: "a whole number", u64: "a number without a minus", bool: "a yes or a no", f64: "a number with a point" }[t] ?? (t ? `${/^[aeiou]/.test(t) ? "an" : "a"} ${t}` : "a value");
}

const LOOKS = {
  hoop: (s) => `Only ${plain(s.node.type)} fits through here. That is what comes. It fits.`,
  gripper: (s) => s.open ? "Is there always a block for this gripper? Nobody could show it. A guard stays." : "Can this gripper reach into nothing? No, a block is always there. A flag!",
  counter: (s) => s.open ? "This number might grow too large. Nobody could show it does not. A guard stays." : s.proved ? "Can this number grow too large? No. A flag!" : null,
  crank: (s) => s.open ? "This wheel might turn too far. A guard stays." : s.proved ? "Can this wheel turn too far? No. A flag!" : null,
  bow: (s) => s.refused ? `This call to ${s.node.kids[0]?.name} breaks what must hold there. It is barred.` : `Over this rainbow lies ${s.node.kids[0]?.name}. What I send has the shape of its gate.`,
  crab: (s) => s.contract?.known ? `The crab built ${s.contract.name}. The sign says what goes in: ${s.contract.lines[0][1].replace(/^\(|\)$/g, "").replace(/^\w+: /, "")}. It fits.` : "The crab built this one. Nobody wrote a sign for it yet.",
  card: () => "Here the answer is put together. Each part has its shape.",
  flip: () => "Only a yes or a no fits into this switch. That is what comes. It fits.",
  spare: (s) => `Full or empty, what leaves here is ${plain(s.node.type)}. It fits.`,
  lock: (s) => s.refused ? "This does not hold. The door stays shut." : s.proved ? "This must hold here. Does it always? Yes. A flag!" : "This must hold here. Otherwise the door stays shut.",
  putter: (s) => s.open ? "Is there always a place for this block? Nobody could show it. A guard stays." : "Can this gripper put a block beside the list? No, the place is always there. A flag!",
  crate: () => "This machine is not built yet.",
};
const ABOUT = {
  gauge: "The count reader. A list carries its count at its head; this takes the number over.", gripper: "The gripper. It lifts a copy of one block out of the list.", coupler: "The coupling. It hangs a new block on the list.",
  stencil: "The stencil. Only what has its shape fits.", strip: "The strip of letters, in order. It shows whether a letter lies between two others.", scales: "The scales. They compare two amounts.", racks: "Two toothed racks on one gear. Each number pushes its rack, and the lever shows the answer.",
  counter: "The counter. It works with two numbers.", barrier: "Two questions in a row. The second is asked only if the first one opens the bar.", hoop: "The opening. It has the shape of what may come in.",
  bow: "Here a rainbow begins. It goes to another function.", card: "Here the parts of an answer are put on one card.", base: "A value gets its name here.", siding: "A list lies here. When it rides out, a gear counts its blocks, one tooth for each.",
  lock: "The door. It opens only if what is asked before it holds.", putter: "This gripper puts a block down in the list. The old one makes way.",
  crank: "The crank. It turns a number on.", points: "The points. A yes presses the pedal, and the rod sets them.", stepper: "One tooth for each round. When the pointer comes up to the end, the points let us out.", flip: "The switch. It turns the answer over: a yes becomes a no, a no becomes a yes.", spare: "Points with a spare. If nothing came, the spare one is taken.", leave: "From here the way goes home.", crate: "This machine is not built yet.",
};

/** The footpath goes in through each garden gate beside the track. */
export const BESIDE = 0.95;

export function checking({ THREE, works, entry, FLOOR, lift = () => 0, SCALE, claim, south, walk: taken = [] }) {
  // At which step of its walk the checker first comes to a node, and so to a machine.
  const first = new Map(); taken.forEach((id, k) => { if (id && !first.has(id)) first.set(id, k + 1); });
  const stepAt = (slot) => first.get(slot.id) ?? Math.min(...slot.nodes.map((id) => first.get(+id) ?? Infinity));
  const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), high = (x, z) => FLOOR + lift(x, z), on = (x, z) => V(x, high(x, z), z), eyes = () => eye.setY(high(eye.x, eye.z) + 0.5), spot = (s, dx, dz) => { const [x, z] = s.net.at(s.x + dx, s.z + dz); return on(x, z); };
  const stops = [], alone = works.slots.every((s) => s.net === entry);
  const front = (p) => { if (alone) p.z = entry.at(0, entry.gate[1] + 3.9)[1]; return p; };
  // All are looked at in the order in which the checker comes to them.
  const all = Object.values(works.nets), inside = (net) => works.slots.filter((s) => s.net === net).map((s) => [s, stepAt(s)]).sort(([, a], [, b]) => (a === b ? 0 : a - b)).map(([s]) => s);
  const mine = all.flatMap(inside);
  for (const slot of mine) {
    const lit = slot.is === "crab" && slot.node.kids.find((k) => k.kind === "LitStr");
    if (lit) stops.push({ slot, line: "A text lies here. It is written in the program.", at: front(spot(slot, -slot.w / 2 - 2.7, 1.9)), looks: spot(slot, -slot.w / 2 - 1.2, 0).add(V(0, 0.3, 0)), stay: 5, lit });
    const line = LOOKS[slot.is]?.(slot);
    if (!line) continue;
    const anything = slot.contract?.known && slot.contract.lines[0][1].includes("anything");
    stops.push({ slot, line: anything ? `${slot.contract.name} takes anything. So the text fits.` : line, at: front(spot(slot, -Math.min(1.7, slot.w / 2 + 0.5), (lit ? 2.1 : 1.75) + (slot.yard ? slot.yard.lists.length * slot.yard.step : 0))), looks: spot(slot, 0, 0).add(V(0, 0.6, 0)), stay: 6, happy: anything });
  }
  // Along the footpath: out through one garden gate, down the path, in through the next.
  const door = (net) => on(net.at(-1.6, 0)[0], net.at(0, net.gate[1] + BESIDE)[1]), out = (net) => on(net.ox - 3.1, door(net).z);
  const road = (a, b) => { const p = out(a), q = out(b), way = [door(a), p]; if (Math.abs(p.x - q.x) > 1) way.push(on(p.x, south), on(q.x, south)); return [...way, q, door(b)]; };
  const start = () => alone ? front(V(entry.at(-3.2, 0)[0], FLOOR, 0)) : on(out(all[0]).x, out(all[0]).z - 1.8);
  const net_ = (k) => stops[k]?.slot.net, leads = (k) => alone ? [stops[k].at] : k < 0 ? [] : [...(net_(k) !== net_((k || stops.length) - 1) ? road(net_((k || stops.length) - 1), net_(k)) : []), stops[k].at];
  const nik = { p: start(), looks: null }, eye = V(), d = V(), WALKS = alone ? "I look at the program before it runs." : "I walk along the track. No program runs, so it is empty.";
  let i = 0, t = 0, walk = true, way = [], line = WALKS;
  const looked = new Set();
  const self = {
    nik, eye, round: 0, stops, /** The garden gate he shows. */ gate: entry, halt: false,
    get line() { return line; }, /** The step of the checker he stands at, of all its steps. */
    get place() { const s = stops[i]?.slot, k = s ? stepAt(s) : Infinity; return walk || !Number.isFinite(k) ? "" : `${s.net.name}, step ${k} of ${taken.length}`; },
    get slot() { return walk ? null : stops[i]?.slot; }, get t() { return t; }, get stop() { return walk ? null : stops[i]; }, get done() { return i; },
    /** What he has looked at in one function; nothing means: all of it. */
    seen(net) { if (self.round || !stops.length) return null; const now = all.indexOf(net_(i)), k = all.indexOf(net); return k < now || (net !== net_(i) && !stops.some((s) => s.slot.net === net)) ? null : looked; },
    begin() { i = 0; self.halt = false; self.gate = entry; looked.clear(); way = alone ? [stops[0]?.at] : [out(net_(0) ?? entry), door(net_(0) ?? entry), stops[0]?.at]; nik.air = 0; t = 0; walk = true; self.round = 0; line = WALKS; nik.p.copy(start()); nik.looks = null; eye.copy(nik.p); eye.x += 1; eyes(); },
    /** He stands at one machine, and `halt` keeps him there. */
    stand(k, halt = false) { self.halt = halt; i = Math.min(k, stops.length - 1); t = 1; walk = false; for (let j = 0; j <= i; j++) for (const id of stops[j].slot.nodes) looked.add(id); nik.p.copy(stops[i].at); nik.looks = stops[i].looks; line = stops[i].line; eye.copy(stops[i].looks); eyes(); },
    step(dt, still) {
      // What must hold, with the list and the places that are really handed over.
      if (still && claim) { const { net, yard, slot } = claim, [x, z] = net.at((yard.x + claim.size * 0.62 + slot.x) / 2 - 0.2, yard.z + 0.75), [X, Z] = net.at(yard.x + claim.size * 0.62, yard.z); line = claim.k > 0.98 ? claim.good : claim.line; nik.p.set(x, high(x, z), z); nik.looks = d.set(X, high(X, Z) + 0.5, Z); nik.startled = !claim.holds && claim.k < 0.5; return; }
      nik.startled = false;
      if (!stops.length) return;
      if (still) { line = `This is the gate of ${self.gate.name}. What comes in must have the shapes behind it.`; const at = self.gate, [x, z] = at.at(-1.2, at.gate[1] + 1.8); nik.p.set(x, high(x, z), z); const [X, Z] = at.at(0, at.gate[1]); nik.looks = d.set(X, high(X, Z) + 0.6, Z); return; }
      const s = stops[i];
      if (walk) {
        d.subVectors(way[0], nik.p); const far = d.length(), last = way.length < 2, pace = (last ? Math.min(1.9, 0.5 + far * 2) : 2.6) * dt;
        if (!last && far <= pace) { nik.p.copy(way.shift()); nik.looks = null; }
        else if (far < 0.05) { walk = false; for (const id of s.slot.nodes) looked.add(id); t = 0; nik.looks = s.looks; line = s.line; } else { nik.p.addScaledVector(d, Math.min(1, pace / far)); nik.p.y = high(nik.p.x, nik.p.z); nik.looks = null; }
        eye.copy(nik.p).lerp(s.looks, way.length > 1 ? 0 : 0.65 * Math.max(0, 1 - nik.p.distanceTo(s.at) / 6)); eyes();
      } else { eye.copy(s.looks); eyes(); if ((t += dt) > s.stay && !self.halt) { t = 0; walk = true; if (++i >= stops.length) { self.round++; i = 0; } way = leads(i); } }
    },
    about(slot) {
      const of = slot.contract, code = slot.node;
      if (slot.is === "crab") return { text: of.known ? `The inside of ${of.name} is Rust, not Nikaia. Its sign says what goes in and what comes out.` : `The inside of ${of.name} is Rust, not Nikaia. No contract is written down for it.`, code: shown(code) };
      return { text: (ABOUT[slot.is] ?? "") + (slot.open ? " It is not proved, so a guard stays." : slot.proved ? " It is proved: a golden flag." : ""), code: shown(code) };
    },
  };
  self.begin();
  return self;
}
