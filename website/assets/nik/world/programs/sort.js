// Quicksort: once with the call the compiler refuses, once with the call it takes.
// The tree is the parser's, what holds is what `nikaia check --bounds` said.
async function one(json, state) {
  const [tree, facts, contracts, walk] = await Promise.all([`data/sort-${state}-tree.json`, `data/sort-${state}-facts.json`, "data/contracts.json", `data/sort-${state}-walk.json`].map(json));
  const names = Object.keys(tree.functions), nodes = [], checks = new Map(), tell = (id, ...what) => checks.set(+id, [...(checks.get(+id) || []), what]);
  const { refused } = facts; let barred = null;
  const each = (fn) => names.forEach((name, i) => { for (const [id, n] of Object.entries(tree.functions[name].nodes)) fn(id, n, i, Object.values(tree.functions[name].nodes).filter((k) => k.up === +id)); });
  each((id, n, fn) => { if (n.kind !== "Fn") nodes.push({ id: +id, up: n.up === tree.functions[names[fn]].root ? null : n.up, fn, line: n.line, code: n.code, kind: n.kind.toLowerCase(), type: n.type }); });
  each((id, n, fn, kids) => { if (n.kind === "Call" && n.line === refused?.line && names.includes(kids[0].name)) barred = kids[0].name; });
  each((id, n, fn, kids) => {
    for (const f of facts.places) if (f.line === n.line && f.code === n.code) tell(id, n.kind === "Index" ? "place" : "sum", f.proved ? 1 : 0, f.code);
    if (n.kind !== "Call") return; const called = kids[0].name;
    if (called === "assert") { const no = names[fn] === barred; tell(id, "assert", no ? -1 : 1, n.code); }
    else if (facts.calls[called]?.includes(n.line)) tell(id, "contract", n.line === refused?.line ? -1 : 1, n.code);
  });
  const land = { source: tree.source, functions: names.map((name) => { const { root, nodes } = tree.functions[name]; return { name, line: nodes[root].line, params: [], main: name === "main", sign: `fn ${name}`, word: "fn" }; }), nodes, calls: [] };
  return { walk: walk.steps, land, tree, contracts, checks, kinds: [["assert", "Asserts"], ["place", "List places"], ["sum", "Sums"]], given: { start: "main", calls: [{ args: [] }], file: tree.source, done: "Now it is in order." } };

}

export default {
  /** Two programs: the one that is refused and the one put right. `?state=` shows one alone. */
  async load(json) {
    const only = new URLSearchParams(location.search).get("state"), states = ["bad", "good"].filter((s) => !["bad", "good"].includes(only) || s === only);
    return Promise.all(states.map((state) => one(json, state)));
  },
  cells: [160, 220], trees: [500, 900], beings: false, pace: 1.6, grass: 0.33,
  world: "Three functions sort a list. The rainbows are the calls.",
};
