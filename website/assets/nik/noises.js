// What an evening sounds like. Which noise belongs to an action and when stands
// with the action (acts.json), so whoever plays the action in another world is
// heard there too. This file only plays: it knows no figure and no story.
// Nothing is loaded before the reader turns the sound on.

/** Sound for a room. `air` lists what is always there: [name, loud, place, length of the round]. */
export async function noises(names, air) {
  const ear = new AudioContext(), out = ear.createGain(), even = ear.createDynamicsCompressor(), kept = {};
  out.gain.value = 0;
  Object.assign(even.threshold, { value: -10 }); even.ratio.value = 4;
  out.connect(even).connect(ear.destination);
  const waking = ear.resume();
  await Promise.all([...new Set([...names, ...air.map(([name]) => name)])].map(async (name) => {
    const a = await fetch(new URL(`./sounds/${name}.mp3`, import.meta.url));
    if (!a.ok) throw new Error(`${name}: ${a.status}`);
    kept[name] = await ear.decodeAudioData(await a.arrayBuffer());
  }));
  await waking;

  const going = new Set();
  let on = true, live = false, before = null, was = 0, later = 0;
  const start = (name, loud, skip = 0, round = 0) => {
    const from = ear.createBufferSource(), gain = ear.createGain(), side = ear.createStereoPanner(), one = { from, gain, side };
    from.buffer = kept[name]; gain.gain.value = loud;
    from.connect(gain).connect(side).connect(out);
    if (round) Object.assign(from, { loop: true, loopStart: 0.1, loopEnd: 0.1 + round });
    from.start(0, skip);
    return one;
  };
  const always = air.map(([name, loud, place, round]) => ({ ...start(name, loud, 0, round), place }));
  const hush = () => { for (const one of going) { one.gain.gain.setTargetAtTime(0, ear.currentTime, 0.04); one.from.stop(ear.currentTime + 0.25); } going.clear(); };
  const flow = () => {
    const wanted = on && live && !document.hidden;
    clearTimeout(later);
    if (wanted) ear.resume(); else later = setTimeout(() => ear.suspend(), 150);
    out.gain.setTargetAtTime(wanted ? 1 : 0, ear.currentTime, wanted ? 0.15 : 0.03);
  };
  document.addEventListener("visibilitychange", flow);

  return {
    ear, out,
    get on() { return on; }, set on(yes) { on = yes; flow(); },
    /** One noise now, from a place. */
    play(name, loud, place, skip = 0) {
      const one = { ...start(name, loud, skip), place };
      going.add(one); one.from.onended = () => going.delete(one);
    },
    /** Keeps up with a play at the time `t`. `side(place)` says how far left or right a place is, -1 to 1. */
    follow(play, t, running, side) {
      if (running !== live) { live = running; flow(); }
      if (!running) return;
      if (play !== before || t < was) {
        hush();
        // Whoever joins halfway hears the long noises from where they are.
        if (play !== before) was = -1; else was = t;
        for (const s of play.sounds) { const gone = t - s.t; if (gone > 0.1 && gone < kept[s.name].duration - 0.3) this.play(s.name, s.loud, s.who, gone); }
        was = Math.max(was, t - 0.1); before = play;
      }
      if (t > was) for (const s of play.sounds) if (s.t > was && s.t <= t) this.play(s.name, s.loud, s.who);
      was = t;
      for (const one of [...always, ...going]) one.side.pan.setTargetAtTime(side(one.place), ear.currentTime, 0.05);
    },
  };
}
