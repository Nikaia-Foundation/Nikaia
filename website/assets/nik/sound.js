// What a check sounds like. Nothing here is random and nothing is a recording:
// the notes are worked out from what the checker works out, so the same check
// always sounds the same and another one sounds different.
//
//   1. What goes in   Every part of the expression is sung in turn. Its type
//                     gives the pitches, its text gives the rhythm.
//   2. The sum        Two types compared: the one found on the left, the one
//                     expected on the right, at the same moment. If they fit,
//                     a bright octave follows; if not, the right voice is off
//                     by a semitone and gives way.
//                     An operator: its two sides together, then its result.
//                     Branches that meet: one after the other, then the type
//                     they share. A field: from the whole down to its part.
//                     A type variable that is bound: a note slides to its type.
//                     Values set into a text: one short note each, rising.
//   3. What comes out The type found, held as a chord on the keynote.
//
// The function gives the keynote and the depth in the tree how high it all
// begins: the higher the mountain, the higher the voice.

const KEYS = [1, 9 / 8, 3 / 4, 4 / 3, 5 / 6].map((r) => 196 * r);
const SCALE = [1, 9 / 8, 5 / 4, 3 / 2, 5 / 3];
const PLAIN = {
  "()": [1], bool: [1, 2], Never: [1, 1 / 2],
  integer: [1, 3 / 2], i64: [1, 3 / 2, 9 / 4], f64: [1, 3 / 2, 15 / 8],
  scalar: [5 / 4], str: [1, 5 / 4], String: [1, 5 / 4, 3 / 2],
};
const HOLDS = { Vec: [1, 4 / 3], Seq: [1, 9 / 8, 4 / 3], Map: [1, 5 / 3] };

function hash(text) {
  let h = 2166136261;
  for (const c of text) h = Math.imul(h ^ c.codePointAt(0), 16777619) >>> 0;
  h = Math.imul(h ^ (h >>> 16), 0x85ebca6b) >>> 0;
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35) >>> 0;
  return (h ^ (h >>> 16)) >>> 0; // mixed well: one other letter changes every digit
}

// A type as a row of ratios. It is built the way the type is: a list of texts
// is the figure of a list with the figure of a text on its last note.
export function motif(type) {
  if (!type || type === "?" || type === "not known yet") return [9 / 8, 27 / 16]; // stays open
  if (type[0] === "&") return [3 / 4, ...motif(type.slice(1))]; // borrowed: leans on a lower note
  if (type.endsWith("?")) return [...motif(type.slice(0, -1)), 9 / 8]; // may be missing: ends open
  const inner = /^(\w+)\[(.*)\]$/.exec(type);
  if (inner) {
    const own = HOLDS[inner[1]] ?? [1, 3 / 2];
    return [...own.slice(0, -1), ...motif(inner[2]).map((r) => r * own.at(-1))];
  }
  if (PLAIN[type]) return PLAIN[type];
  // A type of the program's own is spelled from its name.
  let h = hash(type);
  return [0, 1, 2].map(() => {
    const step = h % 7;
    h = Math.floor(h / 7);
    return SCALE[step % 5] * (step > 4 ? 2 : 1);
  });
}

const BEAT = 0.115;

// The notes of one check: { hertz, at, strength, long, side, from }.
// `from` is where a sliding note begins, `side` is -1 (left) to 1 (right).
export function melody(node) {
  const key = KEYS[node.fn % KEYS.length], high = Math.min(node.depth - 1, 9);
  const base = key * SCALE[high % 5] * 2 ** Math.floor(high / 5), notes = [];
  const note = (hertz, at, strength, long, side = 0, from = 0) => {
    while (hertz > 1700) (hertz /= 2), (from /= 2);
    while (hertz < 110) (hertz *= 2), (from *= 2);
    notes.push({ hertz, at, strength, long, side, from });
  };
  let at = 0;

  // 1. What goes in. Many parts: each is sung more briefly.
  const parts = node.parts.length ? node.parts : [node], brief = Math.min(1, 9 / (parts.length * 3));
  parts.slice(0, 8).forEach((part, i) => {
    const tune = motif(part.type), pulses = Math.max(tune.length, parts.length > 3 ? 2 : 3);
    let h = hash(part.code + part.kind + node.code);
    for (let k = 0; k < pulses; k++) {
      note(base * tune[k % tune.length] * (k && h % 4 === 3 ? 2 : 1), at, k ? 0.5 : 0.72, 0.7, parts.length > 1 ? -0.5 + i / (parts.length - 1) : 0);
      at += BEAT * brief * [1, 1.5, 2, 0.75, 1.25, 2.5][(h >>> 2) % 6];
      h = Math.floor(h / 24);
    }
    at += BEAT * brief * 0.8;
  });

  // 2. The sum.
  // Types heard at the same time, each from its own side: [[motif, side], …].
  const chord = (tunes) => {
    const n = Math.max(...tunes.map(([tune]) => tune.length));
    for (let k = 0; k < n; k++) {
      for (const [tune, side, slide] of tunes) {
        const h = base * tune[k % tune.length];
        note(h, at, slide ? 0.5 : 0.55, 0.6, side, slide ? h * slide : 0);
      }
      at += BEAT * 0.8;
    }
  };
  // One note that glides to where the sum ends.
  const glide = (type, from) => {
    note(base * motif(type).at(-1), at, 0.7, 0.9, 0, base * from);
    at += BEAT * 1.1;
  };
  for (const step of node.calc ?? []) {
    if (step.is === "bind") glide(step.type, 9 / 8);
    else if (step.is === "field") glide(step.type, motif(step.of).at(-1) * 2);
    else if (step.is === "operator") {
      chord([[motif(step.left), -0.75], [motif(step.right), 0.75]]);
      glide(step.result, 1);
    } else if (step.is === "join") {
      step.types.slice(0, 6).forEach((type, i, all) => chord([[motif(type), all.length > 1 ? -0.75 + (1.5 * i) / (all.length - 1) : 0]]));
      glide(step.result, 1);
    } else if (step.is === "text") {
      step.parts.slice(0, 6).forEach((type, i) => {
        note(base * motif(type)[0] * SCALE[i % 5], at, 0.5, 0.35);
        at += BEAT * 0.5;
      });
    } else {
      const found = motif(step.found);
      chord([[found, -0.75], [motif(step.expected), 0.75, step.fits ? 0 : 16 / 15]]);
      if (step.fits) note(base * found[0] * 2, at, 0.4, 0.5);
    }
    at += BEAT * 1.3;
  }

  // 3. What comes out.
  const rest = key * (high >= 5 ? 2 : 1);
  at += BEAT * 0.6;
  for (const r of new Set([1, ...motif(node.type)])) note(rest * r, at + (r === 1 ? 0 : 0.03 * r), 0.6, 2);
  return notes;
}

// The same sum in words, for the panel: what is heard can be read.
export function sum(node) {
  const says = (type) => (type === "?" ? "any type" : type);
  if (!node.calc?.length) return node.parts.length ? `${node.parts.map((p) => says(p.type)).join(", ")} → ${says(node.type)}` : `known: ${says(node.type)}`;
  return node.calc.map((s) => {
    if (s.is === "bind") return `${s.variable} is ${says(s.type)}`;
    if (s.is === "field") return `${s.of}.${s.name}: ${says(s.type)}`;
    if (s.is === "operator") return `${says(s.left)} ${s.operator} ${says(s.right)} → ${says(s.result)}`;
    if (s.is === "join") return `${new Set(s.types).size === 1 && s.types.length > 2 ? `${s.types.length} times ${says(s.types[0])}` : s.types.map(says).join(" and ")} → ${says(s.result)}`;
    if (s.is === "text") return `${s.parts.map(says).join(", ")} into a text`;
    return `${says(s.found)} ${s.fits ? "fits" : "does not fit"} ${says(s.expected)}`;
  }).join(", ");
}

// A small music box with the echo of the mountains.
export function instrument(audio) {
  const out = audio.createGain(), wet = audio.createGain(), soft = audio.createBiquadFilter(), limit = audio.createDynamicsCompressor();
  out.gain.value = 0.5;
  wet.gain.value = 0.3;
  soft.type = "lowpass";
  soft.frequency.value = 1900;
  for (const [time, back] of [[0.31, 0.38], [0.47, 0.32]]) {
    const delay = audio.createDelay(1), again = audio.createGain();
    delay.delayTime.value = time;
    again.gain.value = back;
    out.connect(delay);
    delay.connect(soft);
    delay.connect(again).connect(delay);
  }
  soft.connect(wet).connect(limit);
  out.connect(limit).connect(audio.destination);

  function strike({ hertz, at, strength, long, side, from }, start) {
    const when = start + at, pan = audio.createStereoPanner();
    pan.pan.value = side;
    pan.connect(out);
    for (const [ratio, loud, life] of [[1, 1, 1], [2, 0.22, 0.6], [3.98, 0.08, 0.22]]) {
      const tone = audio.createOscillator(), gain = audio.createGain();
      tone.frequency.setValueAtTime((from || hertz) * ratio, when);
      if (from) tone.frequency.setTargetAtTime(hertz * ratio, when + 0.12, 0.05);
      gain.gain.setValueAtTime(0, when);
      gain.gain.linearRampToValueAtTime(0.2 * strength * loud, when + 0.006);
      gain.gain.exponentialRampToValueAtTime(0.0002, when + long * life);
      tone.connect(gain).connect(pan);
      tone.start(when);
      tone.stop(when + long * life + 0.02);
    }
  }
  // Plays a check and says how long it takes until its last chord.
  return {
    play(node, when = audio.currentTime + 0.02) {
      const notes = melody(node);
      for (const note of notes) strike(note, when);
      return notes.at(-1).at;
    },
  };
}
