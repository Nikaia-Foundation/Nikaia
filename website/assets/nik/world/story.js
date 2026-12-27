// A program that is refused, and the same one put right: which of the two stands
// in the landscape, and when. What does not hold, how far the pointer is off and
// what is new in the good one all come from the programs; this file knows none.
//
//   see     the whole landscape; Nik flies to the red door
//   gate    he looks; the visitor may push the pointer, or Nik does it
//   open    it holds now, the door opens
//   grow    the good program: what is new in it comes up where it stands
//   run     it runs
//   end     back to the landscape, and from the start
const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x)), ease = (t) => { t = clamp(t); return t * t * (3 - 2 * t); };
const WAITS = 6, DOES = { "-": (n) => `takes ${n} away`, "+": (n) => `adds ${n}` };

export function story({ made, stage, button, calm, op, shown }) {
  const [bad, good] = made, { claim } = bad.run, name = claim.bad, back = claim.step > 0 ? "back" : "on", steps = Math.abs(claim.step);
  // New is what the good program has more of, place by place and kind by kind.
  const kind = (s) => [s.net.name, s.is, s.node.name].join(), had = new Map(), fresh = [];
  for (const s of bad.works.slots) had.set(kind(s), (had.get(kind(s)) || 0) + 1);
  for (const s of good.works.slots) { const n = had.get(kind(s)) || 0; if (n) had.set(kind(s), n - 1); else fresh.push(s); }
  const lit = fresh.flatMap((s) => s.node.kids).find((k) => k.kind.startsWith("Lit")), what = fresh[0] ? `${op[fresh[0].node.name] || fresh[0].node.name || ""} ${lit ? shown(lit) : ""}`.trim().replace("-", "−") : "";
  let phase = "", t = 0, auto = true, from = 0, held = null, line = null, nik = null, grown = false;
  button.setAttribute("aria-label", `Push ${name} ${back} ${steps === 1 ? "one place" : `${steps} places`}`);

  const enter = (next) => {
    const was = nik; phase = next; t = 0; line = null; nik = next === "push" || next === "open" ? was : null;
    if (next === "see") { stage.swap(0); claim.k = 0; claim.door = 0; for (const s of fresh) good.works.grow(s, 0); if (calm) return enter("gate"); if (auto) stage.go("world"); }
    if (next === "gate" && auto && stage.view !== "gate") stage.go("gate");
    if (next === "push") { from = claim.k; line = !mine ? null : `I push ${name} ${back} ${steps === 1 ? "by one" : `by ${steps}`}.`; }
    if (next === "open") { claim.k = 1; line = claim.good; }
    if (next === "grow") { stage.swap(1); grown = false; if (!fresh.length) return enter("run"); if (auto) stage.fly(fresh[0]); line = DOES[fresh[0].node.name] && lit ? `A new machine in ${fresh[0].net.name}: it ${DOES[fresh[0].node.name](shown(lit))}.` : `This is new in ${fresh[0].net.name}: ${what}.`; nik = stage.beside(fresh[0]); }
    if (next === "run") { for (const s of fresh) good.works.grow(s, 1); good.run.again(); if (auto) stage.go("run"); }
    if (next === "end") { line = "And once more from the start."; if (auto) stage.go("world"); }
  };
  const push = () => { if (phase === "gate") { mine = false; enter("push"); } };
  /** If nobody pushes, he goes to the flag and pushes it himself. */
  let mine = true;
  function walk(dt) { if (phase === "push" && !mine) return; nik ??= { p: bad.tour.nik.p.clone(), looks: null }; const to = stage.behind(), d = to.p.clone().sub(nik.p), far = d.length(), pace = 1.6 * dt; nik.looks = far > 0.1 ? null : to.looks; nik.p.addScaledVector(d, far > pace ? pace / far : 1); }

  // ---- the button lies on the flag; it can be dragged along the list, tapped, or pressed with the keys
  let drag = null;
  button.addEventListener("pointerdown", (e) => { if (phase !== "gate") return; button.setPointerCapture(e.pointerId); const a = stage.spot(0), b = stage.spot(1); drag = { x: e.clientX, y: e.clientY, dx: b.x - a.x, dy: b.y - a.y, far: false }; });
  button.addEventListener("pointermove", (e) => {
    if (!drag) return; const x = e.clientX - drag.x, y = e.clientY - drag.y; if (Math.hypot(x, y) > 4) drag.far = true; if (!drag.far) return;
    claim.k = clamp((x * drag.dx + y * drag.dy) / (drag.dx ** 2 + drag.dy ** 2)); t = 0; held = true;
  });
  const let_ = (e) => { if (!drag) return; const { far } = drag; drag = null; if (!far) return; swallow = true; setTimeout(() => { swallow = false; }); held = null; if (e.type === "pointerup" && claim.k > 0.4) push(); };
  let swallow = false;
  button.addEventListener("pointerup", let_); button.addEventListener("pointercancel", let_);
  button.addEventListener("click", () => { if (!swallow) push(); });
  button.addEventListener("keydown", (e) => { if (e.key === (claim.step > 0 ? "ArrowLeft" : "ArrowRight")) { e.preventDefault(); push(); } });

  const self = {
    get phase() { return phase; }, get line() { return line; }, get nik() { return nik; }, fresh,
    get runs() { return phase === "run"; }, get busy() { return ["push", "open", "grow"].includes(phase) || drag != null || claim.k > 0 && phase === "gate"; },
    get auto() { return auto; }, set auto(v) { auto = v; },
    start() { enter("see"); }, push,
    /** The visitor asks for the running program: first it has to be put right. */
    ask() { auto = true; if (phase === "run") return "run"; if (phase === "see" || phase === "end") { if (phase === "end") enter("see"); enter("gate"); } return phase === "gate" || phase === "push" || phase === "open" ? (stage.view === "gate" ? null : "gate") : null; },
    step(dt) {
      // While he shows the machines nothing changes under his feet.
      if (stage.view === "machines" && phase !== "run") return;
      t += dt;
      if (phase === "see") { bad.run.alarm(ease(t)); if (!nik && t > 1.2) { nik = bad.tour.nik; bad.tour.step(0, true); line = `A red light at ${claim.net.name}. I fly there.`; if (stage.view === "world") stage.hop(3.4); } if (t > 5) enter("gate"); }
      else if (phase === "gate") {
        bad.run.alarm(stage.view === "world" ? 1 : 0);
        if (!drag && claim.k > 0) claim.k = Math.max(0, claim.k - dt * 4);
        if (stage.flying || drag || button.matches(":focus-visible")) t = 0;
        if (t > WAITS - 1.4 && !claim.k) walk(dt); else nik = null;
        if (t > WAITS) { mine = true; enter("push"); }
      }
      else if (phase === "push") { walk(dt); const k = ease(t / 1.2); claim.k = from + (1 - from) * k; if (k >= 1) enter("open"); }
      else if (phase === "open") { claim.door = ease((t - 0.4) / 1.4); if (t > 4.2) enter("grow"); }
      else if (phase === "grow") { if (stage.flying) t = 0; const k = ease((t - 0.4) / 2.4); if (!grown) for (const s of fresh) good.works.grow(s, k); grown = k >= 1; if (t > 5.4) enter("run"); }
      else if (phase === "run") { if (good.run.rounds > 0 && ["world", "run"].includes(stage.view)) enter("end"); }
      else if (phase === "end" && t > (stage.view === "world" ? 4 : 1.5) && !stage.flying) enter("see");
      const at = phase === "gate" && stage.view === "gate" && !stage.flying ? stage.spot(claim.k) : null; button.hidden = !at?.on;
      if (at?.on) button.style.transform = `translate(${Math.round(at.x)}px,${Math.round(at.y)}px) translate(-50%,-50%)`;
    },
  };
  return self;
}
