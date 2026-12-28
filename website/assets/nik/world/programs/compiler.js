// One file of the compiler: what the page shows of it.
export default {
  async load(json) {
    const [land, tree, contracts, given, types, walk, outline] = await Promise.all(["data/land.json", "data/tree.json", "data/contracts.json", "data/run.json", "data/types.json", "data/walk.json", "data/range.json"].map(json));
    this.outline = outline;
    return { walk: walk.steps, land, tree, contracts, kinds: [["type", "Types"], ["index", "List places"], ["overflow", "Sums"]], more: { Types: types }, given: { start: given.function, calls: given.calls, places: given.places, file: given.caller.file }, checks: new Map(land.nodes.filter((n) => n.checks).map((n) => [n.id, n.checks])) };
  },
  cells: [320, 500], trees: [1500, 3600], beings: true,
  inside: "/parse_numbers.nika",
  whole: "This is the whole compiler. Each mountain is a file, each tower beside the rails a function. The flag stands on parse_numbers.nika.",
  world: "This is one file of the compiler. Each field of tracks is a function. Each rainbow is a call.",
};
