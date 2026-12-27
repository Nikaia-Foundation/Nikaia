// Plays actions. A script says who does what and when, an action (acts.json)
// says how its channels move. Nothing here knows a figure, a thing or a world.
const ease = (x) => x * x * x * (x * (6 * x - 15) + 10);

export class Play {
  constructor(actions, script) {
    this.tracks = {}; this.marks = {}; this.sounds = []; this.length = script.len;
    for (const [t, name, ...who] of [...(script.start ?? []).map((s) => [-9, ...s]), ...script.say]) this.add(actions[name], t, Object.fromEntries(actions[name].roles.map((role, i) => [role, who[i]])));
  }
  add(action, from, roles) {
    const name = (word) => (word === "." ? word : word.split(".").map((p) => roles[p] ?? p).join("."));
    for (const [channel, keys] of Object.entries(action.tracks)) {
      const old = this.tracks[name(channel)] ?? [], now = Play.at(old, from), list = old.filter(([t]) => t < from);
      if (now !== undefined) list.push([from, now]);
      for (const [t, given] of keys) {
        const word = typeof given === "string";
        if (given === ".") continue;
        list.push([from + t + (word && keys.length === 1 && now !== undefined ? 0.45 : 0), word ? name(given) : given]);
      }
      this.tracks[name(channel)] = list;
    }
    for (const [mark, t] of Object.entries(action.marks ?? {})) this.marks[name(mark)] = from + t;
    for (const [t, sound, loud, by] of action.sounds ?? []) if (from + t >= 0) this.sounds.push({ t: from + t, name: sound.split("-").map((p) => roles[p] ?? p).join("-"), loud, who: name(by) });
  }
  /** A number, a place, or [from, to, share] on the way between two places. */
  static at(keys, t) {
    if (!keys?.length) return undefined;
    if (t <= keys[0][0]) return keys[0][1];
    for (let i = 1; i < keys.length; i++) {
      const [a, u] = keys[i - 1], [b, v] = keys[i];
      if (t >= b) continue;
      const share = b > a ? ease((t - a) / (b - a)) : 1;
      if (typeof u === "number" && typeof v === "number") return u + (v - u) * share;
      return u === v || share <= 0 ? u : [u, v, share];
    }
    return keys[keys.length - 1][1];
  }
  get(channel, t, otherwise = 0) { return Play.at(this.tracks[channel], t) ?? otherwise; }
}
