// The small screens beside the garden gates: what was checked inside one
// function, passed of all. What a guard watches has passed too, and is told
// apart. The counters on top of the page are the sum of these screens.
const WIDE = 256, HIGH = 160, COLS = 4;

/** Per function its rows, counted from the compiler's own data; `own` is [node, 1 proved | 0 guarded | -1 broken].
    kinds: what each check is called; more: numbers the compiler gives for a whole function only. */
export function tallies(land, checks, kinds, more = {}) {
  const out = new Map(land.functions.map((f) => [f.name, []]));
  kinds.forEach(([kind, label], nth) => land.functions.forEach((f, fn) => {
    const own = land.nodes.filter((n) => n.fn === fn).sort((a, b) => a.id - b.id).flatMap((n) => (checks.get(n.id) || []).filter((c) => c[0] === kind).map((c) => [n.id, Math.sign(c[1])]));
    const all = more[label]?.[f.name] ?? own.length;
    if (all) out.get(f.name).push({ label, nth, all, own: more[label] ? null : own });
  }));
  return out;
}
/** What is known of one row: proved, guarded, broken. Without `seen` all of it is. */
const known = (row, seen) => row.own ? [1, 0, -1].map((k) => row.own.filter((c) => c[1] === k && (!seen || seen.has(c[0]))).length) : [seen ? 0 : row.all, 0, 0];

export function monitors(THREE, list, small) {
  const rows = Math.ceil(list.length / COLS) || 1, k = small ? 1 : 2, canvas = Object.assign(document.createElement("canvas"), { width: COLS * WIDE * k, height: rows * HIGH * k }), pen = canvas.getContext("2d");
  const map = new THREE.CanvasTexture(canvas); map.colorSpace = "srgb"; map.anisotropy = 8; map.minFilter = THREE.LinearMipmapLinearFilter;
  const at = [], uv = [], ix = [], state = list.map(() => "");
  list.forEach(({ x, y, z, w, h }, i) => {
    const c = i % COLS, r = Math.floor(i / COLS), u0 = c / COLS, u1 = (c + 1) / COLS, v1 = 1 - r / rows, v0 = 1 - (r + 1) / rows, b = i * 4;
    at.push(x - w / 2, y - h / 2, z, x + w / 2, y - h / 2, z, x + w / 2, y + h / 2, z, x - w / 2, y + h / 2, z); uv.push(u0, v0, u1, v0, u1, v1, u0, v1); ix.push(b, b + 1, b + 2, b, b + 2, b + 3);
  });
  const geometry = new THREE.BufferGeometry(); geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(at), 3)); geometry.setAttribute("uv", new THREE.BufferAttribute(new Float32Array(uv), 2)); geometry.setIndex(ix);
  const mesh = new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ map, toneMapped: false }));
  const last = list.map((l) => l.rows.map((r) => known(r)));
  /** seen: the nodes the checker has looked at so far, or nothing when all is checked. */
  function show(i, seen) {
    const { rows: lines } = list[i], now = lines.map((l) => known(l, seen)), whole = !seen, bad = now.some((n) => n[2]), key = `${now} ${whole}`;
    if (state[i] === key) return; state[i] = key; last[i] = now;
    const [paper, edge] = bad ? ["#7d1712", "#ff8a73"] : whole ? ["#0f5a2f", "#7ff0a4"] : ["#12303a", "#8ecbdc"];
    pen.setTransform(k, 0, 0, k, (i % COLS) * WIDE * k, Math.floor(i / COLS) * HIGH * k);
    pen.fillStyle = paper; pen.fillRect(0, 0, WIDE, HIGH); pen.fillStyle = edge; pen.fillRect(0, 0, WIDE, 8); pen.textBaseline = "middle";
    // A row with guards has a second, smaller line for them.
    const more = lines.map((l) => (l.own?.some((c) => !c[1]) ? 0.62 : 0)), unit = Math.min((HIGH - 12) / Math.max(2, lines.length), (HIGH - 12) / (lines.length + more.reduce((a, b) => a + b, 0)));
    let y = 10 + (HIGH - 12 - unit * (lines.length + more.reduce((a, b) => a + b, 0))) / 2;
    lines.forEach((l, j) => {
      const [ok, watched] = now[j], count = `${ok + watched}/${l.all}`, big = Math.min(38, unit * 0.86);
      pen.fillStyle = "#fff"; pen.textAlign = "right"; pen.font = `700 ${big}px system-ui, sans-serif`; pen.fillText(count, WIDE - 10, y + unit / 2); const room = WIDE - 28 - pen.measureText(count).width;
      pen.textAlign = "left"; pen.font = `600 ${Math.min(29, big)}px system-ui, sans-serif`; pen.fillText(l.label, 10, y + unit / 2, room);
      y += unit;
      if (watched) { const h = unit * 0.6, text = `${watched} guarded`; pen.font = `700 ${h * 0.86}px system-ui, sans-serif`; const w = pen.measureText(text).width + 14; pen.fillStyle = "#fdf6ec"; pen.fillRect(WIDE - 10 - w, y - 1, w, h); pen.fillStyle = "#a8321c"; pen.fillText(text, WIDE - 3 - w, y - 1 + h / 2 + 1); }
      y += more[j] * unit;
    });
    map.needsUpdate = true;
  }
  list.forEach((_, i) => show(i));
  /** What all screens say together: per kind its label, all, proved, guarded, broken, and whether single places are known. */
  function sum() {
    const out = new Map();
    list.forEach((l, i) => l.rows.forEach((r, j) => { const o = out.get(r.label) ?? { nth: r.nth, sum: [r.label, 0, 0, 0, 0, !!r.own] }; o.sum[1] += r.all; last[i][j].forEach((v, k) => { o.sum[k + 2] += v; }); out.set(r.label, o); }));
    return [...out.entries()].sort((a, b) => a[1].nth - b[1].nth).map((e) => e[1].sum);
  }
  return { mesh, show, sum, find: (name) => list.findIndex((l) => l.name === name), state };
}
