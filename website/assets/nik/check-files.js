// The files `nikaia check --tree` and `--walk` write, read in the browser.
// Every byte is described in ADR-check-tree-v1 (D9) and ADR-check-walk-v1 (D10).
const utf8 = new TextDecoder("utf-8", { fatal: true });
const VERSION = 1;

class Bytes {
  constructor(buffer, letters) {
    this.b = new Uint8Array(buffer); this.i = 0;
    for (const c of letters) if (this.byte() !== c.charCodeAt(0)) throw new Error(`not a ${letters} file`);
    const v = this.byte();
    if (v !== VERSION) throw new Error(`${letters}: version ${v}, this page reads ${VERSION}`);
  }
  byte() {
    if (this.i >= this.b.length) throw new Error("the file ends too early");
    return this.b[this.i++];
  }
  num() {
    let n = 0, m = 1, c;
    do { c = this.byte(); n += (c & 127) * m; m *= 128; } while (c > 127);
    return n;
  }
  diff() { const n = this.num(); return n % 2 ? -(n + 1) / 2 : n / 2; }
  raw(n) {
    if (this.i + n > this.b.length) throw new Error("the file ends too early");
    return this.b.subarray(this.i, this.i += n);
  }
  text() { return utf8.decode(this.raw(this.num())); }
  list(one) { const n = this.num(), out = new Array(n); for (let k = 0; k < n; k++) out[k] = one(k); return out; }
  sha() { return Array.from(this.raw(32), (x) => x.toString(16).padStart(2, "0")).join(""); }
  end() { if (this.i !== this.b.length) throw new Error(`${this.b.length - this.i} bytes are left over`); }
}

const index = (letters) => (buffer) => { const b = new Bytes(buffer, letters), files = b.list(() => b.text()); b.end(); return files; };
export const treeIndex = index("NTIX");
export const walkIndex = index("NWIX");

const functions = (b, T) => b.list(() => { const name = T[b.num()], rule = b.num(); return { name, rule: rule ? T[rule - 1] : null }; });

// One file's syntax tree: { file, sha256, functions, nodes }, a node with the fields of D2.
export function readTree(buffer) {
  const b = new Bytes(buffer, "NTRE"), file = b.text(), sha256 = b.sha();
  let at = 0;
  const lines = b.list(() => { const from = at; at += b.num(); return from; });
  const T = b.list(() => b.text()), fns = functions(b, T);
  const forms = b.list(() => { const part = T[b.num()], kind = T[b.num()], role = b.num(); return { part, kind, role: role ? T[role - 1] : null, bits: b.num() }; });
  const orNull = () => { const n = b.num(); return n ? T[n - 1] : null; };
  const holds = [() => true, () => T[b.num()], () => b.list(() => T[b.num()]), () => b.list(() => b.diff()), () => b.list(orNull), () => b.list(() => (b.num() ? true : null))];
  const words = b.list(() => {
    const more = {};
    for (let k = b.num(); k > 0; k--) {
      const name = T[b.num()], kind = holds[b.num()];
      if (!kind) throw new Error("a further word of an unknown kind");
      more[name] = kind();
    }
    return more;
  });
  const lineOf = (p) => { let a = 0, z = lines.length; while (a < z) { const m = (a + z) >> 1; if (lines[m] <= p) a = m + 1; else z = m; } return Math.max(1, a); };
  let node = 0, start = 0, fn = null;
  const open = [], counts = [];
  const nodes = b.list((k) => {
    const f = forms[b.num()], level = b.num(), has = (bit) => (f.bits & bit) !== 0;
    if (level > 0 && level >= open.length + 1) throw new Error(`node ${k} lies outside of the file`);
    open.length -= level; counts.length = open.length + 1;
    const up = open.length ? open[open.length - 1] : null, d = open.length;
    counts[d] = (counts[d] ?? -1) + 1;
    const n = { at: k, up, nth: counts[d], role: f.role, part: f.part, kind: f.kind, name: null, value: null, more: null, node: null, fn: null, line: 0, start: null, end: null };
    if (has(1)) n.node = node += b.diff();
    if (has(2)) { n.start = start += b.diff(); n.end = start + b.num(); }
    if (has(4)) n.name = T[b.num()];
    if (has(8)) n.value = T[b.num()];
    if (has(16)) n.more = words[b.num()];
    if (has(32)) { const v = b.num(); fn = v ? v - 1 : null; }
    n.fn = fn;
    n.line = has(64) ? b.num() : n.start !== null ? lineOf(n.start) : up === null ? 1 : up.line;
    n.up = up === null ? null : up.at;
    open.push(n);
    return n;
  });
  b.end();
  return { file, sha256, functions: fns, nodes };
}

// One file's walks: { file, sha256, functions, places, walks }. A walk's `steps`
// are { step, up, place }, `up` the step it lies in.
export function readWalk(buffer) {
  const b = new Bytes(buffer, "NWLK"), file = b.text(), sha256 = b.sha();
  const T = b.list(() => b.text()), fns = functions(b, T);
  let node = 0, start = 0;
  const places = b.list(() => {
    const n = b.num();
    if (n) { const v = n - 1; node += v % 2 ? -(v + 1) / 2 : v / 2; return { node, start: null, end: null, kind: null, fn: null, made: null }; }
    start += b.diff();
    const end = start + b.num(), kind = T[b.num()], fn = b.num(), made = b.num();
    return { node: null, start, end, kind, fn: fn ? fn - 1 : null, made };
  });
  const ways = b.list(() => {
    const open = []; let place = -1;
    return b.list((step) => {
      const n = b.num(); let above = n % 8;
      if (above === 7) above += b.num();
      const v = Math.floor(n / 8); place += 1 + (v % 2 ? -(v + 1) / 2 : v / 2);
      if (above > open.length) throw new Error(`step ${step} lies outside of the walk`);
      open.length -= above;
      const up = open.length ? open[open.length - 1] : null;
      open.push(step);
      return { step, up, place };
    });
  });
  let began = 0;
  const walks = b.list(() => {
    const steps = ways[b.num()], what = T[b.num()], marks = b.num(), worker = b.num();
    began += b.num();
    return { for: what, prover: !!(marks & 1), searched: !!(marks & 2), through_loops: !!(marks & 4), opened: !!(marks & 8), worker, began, ended: began + b.num(), steps };
  });
  b.end();
  return { file, sha256, functions: fns, places, walks };
}

// What was worked out on the ways. Fills the places of `walk` and returns, for a
// walk's number, its record: the checker's { type, calculations } a step, the
// prover's { step, asked, solver, proved } a question. A record is read when it is asked for.
export function readFacts(buffer, walk) {
  const b = new Bytes(buffer, "NFCT");
  let at = 0, start = 0;
  const lines = b.list(() => (at += b.num()));
  const T = b.list(() => b.text());
  for (const p of walk.places) {
    if (p.node === null) continue;
    p.start = start += b.diff(); p.end = start + b.num(); p.kind = T[b.num()];
    const fn = b.num(); p.fn = fn ? fn - 1 : null;
  }
  const records = b.list(() => b.raw(b.num()));
  const which = walk.walks.map(() => b.num());
  b.end();
  const name = (r) => T[r.num()], maybe = (r) => { const n = r.num(); return n ? T[n - 1] : null; };
  const sorts = [
    (r) => ({ is: "compare", found: name(r), expected: name(r), fits: r.num() === 1 }),
    (r) => ({ is: "bind", variable: name(r), type: name(r) }),
    (r) => ({ is: "operator", left: name(r), operator: name(r), right: name(r), result: maybe(r) }),
    (r) => ({ is: "join", types: r.list(() => name(r)), result: maybe(r) }),
    (r) => ({ is: "field", of: name(r), name: name(r), type: name(r) }),
    (r) => ({ is: "text", parts: r.list(() => name(r)) }),
  ];
  const record = (k) => {
    const r = Object.create(Bytes.prototype); r.b = records[which[k]]; r.i = 0;
    let out;
    if (walk.walks[k].prover) { let step = -1; out = r.list(() => ({ step: step += 1 + r.num(), asked: r.num(), solver: r.num(), proved: r.num() })); }
    else out = walk.walks[k].steps.map((_, step) => {
      const n = r.num();
      return { type: T[Math.floor(n / 2)], calculations: n % 2 ? r.list(() => { const s = sorts[r.num()]; if (!s) throw new Error("a calculation of an unknown sort"); const after = r.num() + step; return { after, ...s(r) }; }) : [] };
    });
    r.end();
    return out;
  };
  return { lines, record };
}
