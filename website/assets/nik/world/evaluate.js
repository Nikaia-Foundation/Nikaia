// Runs the functions of data/tree.json by their trees. Every node that is worked out is handed over as
// { id, node, fn, depth, value, with }: `with` holds the values it was made of. A call into another function
// of the tree hands over { id, node, fn, depth, enter, args } before that function starts. Whoever listens
// decides how long that takes, the next node is worked out only then.
//
// An i64 is a JavaScript number, a u64 a BigInt, so both are exact. The tree gives every whole number that
// is written out the type i64, also where a u64 is meant: such a number takes the type of what it meets.
// A kind of node the table does not know is an error, never a guess.
const SAFE = Number.MAX_SAFE_INTEGER, U64 = 1n << 64n;
const big = (v) => typeof v === "bigint", number = (v) => big(v) || typeof v === "number";
function whole(v) {
  if (big(v)) { if (v < 0n || v >= U64) throw new Error(`the u64 ${v} overflows`); return v; }
  if (!Number.isInteger(v) || Math.abs(v) > SAFE) throw new Error(`the number ${v} is too large for this evaluator`);
  return v;
}
const zero = (v) => { if (v == 0) throw new Error("division by zero"); return v; };
// A character is compared by its place in Unicode.
const rank = (v) => typeof v === "string" ? v.codePointAt(0) : v;
export const OPERATORS = {
  "+": (a, b) => whole(a + b), "-": (a, b) => whole(a - b), "*": (a, b) => whole(a * b), "%": (a, b) => whole(a % zero(b)),
  "/": (a, b) => whole(big(a) ? a / zero(b) : Math.trunc(a / zero(b))),
  "<": (a, b) => rank(a) < rank(b), "<=": (a, b) => rank(a) <= rank(b), ">": (a, b) => rank(a) > rank(b), ">=": (a, b) => rank(a) >= rank(b),
  "==": (a, b) => a === b, "!=": (a, b) => a !== b,
};
const checked = (v) => v < U64 ? v : null;
// What std gives the functions: fields and methods by name, and free functions.
const utf8 = new TextEncoder();
const FIELDS = { scalars: (text) => Array.from(text), bytes: (text) => Array.from(utf8.encode(text)) };
const METHODS = {
  collect: (list) => [...list], len: (list) => list.length, clone: (value) => Array.isArray(value) ? [...value] : value, is_empty: (list) => list.length === 0,
  replace: (text, from, to) => text.replaceAll(from, to), checked_mul: (a, b) => checked(a * b), checked_add: (a, b) => checked(a + b),
};
const FUNCTIONS = { println: () => undefined, slice: (list, from, to) => list.slice(from, to).join("") };
const CASTS = {
  i64: (v) => typeof v === "string" ? v.codePointAt(0) : whole(Number(v)), u64: (v) => whole(BigInt(rank(v))),
  u8: (v) => { if (v < 0 || v > 255) throw new Error(`${v} does not fit a u8`); return Number(v); }, scalar: (v) => String.fromCodePoint(v),
};
const own = (table, name, what) => { if (!Object.hasOwn(table, name)) throw new Error(`no ${what} for ${name}`); return table[name]; };

export function* evaluate(functions, start, given) {
  const roots = {};
  for (const [name, tree] of Object.entries(functions)) {
    const kids = roots[name] = { tree, map: new Map() };
    for (const [id, node] of Object.entries(tree.nodes)) {
      if (node.up === null) continue;
      const roles = kids.map.get(node.up) ?? kids.map.set(node.up, {}).get(node.up);
      (roles[node.role] ??= []).push(+id);
    }
  }
  return yield* run(start, given, 0);

  function* run(fn, args, depth) {
    const { tree, map } = own(roots, fn, "function");
    const at = (id) => tree.nodes[id], of = (id, role) => map.get(id)?.[role] ?? [], one = (id, role) => { const [k] = of(id, role); if (k === undefined) throw new Error(`node ${id} (${at(id).kind}) has no ${role}`); return k; };
    const names = new Map(), types = new Map();
    // What ends the block that is running: a return, a break or a continue.
    let result, leave = null;
    // A number that is written out becomes what it is wanted as.
    const fit = (value, type) => type?.startsWith("u64") && typeof value === "number" ? whole(BigInt(value)) : value;
    const meet = (id, l, a, r, b) => {
      if (!number(a) || !number(b) || big(a) === big(b)) return [a, b];
      if (at(big(a) ? r : l).kind !== "LitInt") throw new Error(`node ${id} mixes i64 and u64`);
      return [BigInt(a), BigInt(b)];
    };
    const all = function* (ids) { const made = []; for (const k of ids) made.push(yield* work(k)); return made; };
    const fields = function* (id) { const made = { is: at(id).name }; for (const k of of(id, "fields")) made[at(k).name] = yield* work(one(k, "value")); return made; };
    const KINDS = {
      *Fn(id) { of(id, "args").forEach((arg, i) => { const { name, type } = at(arg); types.set(name, type); names.set(name, args[i]); }); yield* block(id); return result?.value; },
      *Expr(id) { return yield* work(one(id, of(id, "value").length ? "value" : "expr")); },
      *If(id) {
        const yes = yield* work(one(id, "cond"));
        yield* block(id, yes ? "then_branch" : "else_branch");
      },
      *For(id) {
        const all = [...(yield* work(one(id, "iter")))], of = all.length; let nth = 0;
        for (const value of all) { names.set(at(id).name, value); yield { id, node: at(id), fn, depth, turn: value, nth: nth++, of }; yield* block(id); if (over()) return; }
        yield { id, node: at(id), fn, depth, done: true, nth, of };
      },
      *While(id) { while (yield* work(one(id, "cond"))) { yield* block(id); if (over()) return; } },
      *Break() { leave = "break"; },
      *Continue() { leave = "continue"; },
      *Range(id) {
        if (at(id).name !== "..<") throw new Error(`no rule for the range ${at(id).name}`);
        const from = yield* work(one(id, "start")), to = yield* work(one(id, "end"));
        return Array.from({ length: Math.max(0, to - from) }, (_, i) => from + i);
      },
      *Let(id) {
        const { name, type } = at(id), value = fit(yield* work(one(id, "value")), type);
        if (leave) return;
        types.set(name, type ?? (big(value) ? "u64" : undefined)); names.set(name, value); return value;
      },
      *Assign(id) {
        const target = at(one(id, "target"));
        if (target.kind === "Index") {
          // One place of a list gets a new value: whoever was handed the list sees it as well.
          const right = yield* work(one(id, "value")), t = one(id, "target"), list = yield* work(one(t, "base")), index = yield* work(one(t, "index"));
          if (index < 0 || index >= list.length) throw new Error(`place ${index} is outside a list of ${list.length}`);
          const old = list[index]; list[index] = at(id).name === "=" ? right : own(OPERATORS, at(id).name.slice(0, -1), "operator")(old, right);
          return [list[index], { old, right, index, target: at(one(t, "base")).name }];
        }
        if (target.kind !== "Variable") throw new Error(`no rule to assign to ${target.kind}`);
        const name = at(id).name, right = fit(yield* work(one(id, "value")), types.get(target.name)), old = names.get(target.name);
        const value = name === "=" ? right : own(OPERATORS, name.slice(0, -1), "operator")(old, right);
        names.set(target.name, value);
        return [value, { old, right }];
      },
      *Return(id) { const [k] = of(id, "value"), value = k === undefined ? undefined : yield* work(k); result = { value }; leave = "return"; return value; },
      *Binary(id) {
        const { name } = at(id), l = one(id, "lhs"), left = yield* work(l);
        if (name === "&&" && !left || name === "||" && left) return [left, { left }];
        const r = one(id, "rhs"), right = yield* work(r);
        return [name === "&&" || name === "||" ? right : own(OPERATORS, name, "operator")(...meet(id, l, left, r, right)), { left, right }];
      },
      *Unary(id) {
        if (at(id).name !== "!") throw new Error(`no rule for the sign ${at(id).name}`);
        const right = yield* work(one(id, "expr")); return [!right, { right }];
      },
      *Coalesce(id) {
        const left = yield* work(one(id, "value"));
        return left !== null ? left : fit(yield* work(one(id, "fallback")), at(id).type);
      },
      *Cast(id) { return own(CASTS, at(id).type, "cast")(yield* work(one(id, "expr"))); },
      *Index(id) {
        const list = yield* work(one(id, "base")), index = yield* work(one(id, "index"));
        if (index < 0 || index >= list.length) throw new Error(`place ${index} is outside a list of ${list.length}`);
        return [list[index], { list, index }];
      },
      *Field(id) {
        const base = yield* work(one(id, "base")), { name } = at(id);
        return base?.is ? own(base, name, "field") : own(FIELDS, name, "field")(base);
      },
      *MethodCall(id) {
        const { name } = at(id), r = one(id, "receiver"), on = yield* work(r), more = yield* all(of(id, "args"));
        if (name !== "push") return [own(METHODS, name, "method")(on, ...more), { left: on, right: more[0] }];
        if (at(r).kind !== "Variable") throw new Error(`no rule to push onto ${at(r).kind}`);
        // A list changes only here: whoever still holds the shorter one keeps it.
        const list = Array.isArray(on), value = list ? [...on, more[0]] : on + more[0];
        names.set(at(r).name, value);
        return [undefined, { target: at(r).name, old: on, right: more[0], list: value }];
      },
      *Call(id) {
        const { name } = at(one(id, "func")), more = yield* all(of(id, "args"));
        if (name === "assert" && !Object.hasOwn(roots, name)) {
          if (!more[0]) { yield { id, node: at(id), fn, depth, value: undefined, with: { holds: false } }; throw new Error(`what is asserted in line ${at(id).line} does not hold`); }
          return [undefined, { holds: true }];
        }
        if (!Object.hasOwn(roots, name)) return own(FUNCTIONS, name, "function")(...more);
        yield { id, node: at(id), fn, depth, enter: name, args: more };
        return [yield* run(name, more, depth + 1), { args: more }];
      },
      *Variable(id) { if (!names.has(at(id).name)) throw new Error(`no value for ${at(id).name}`); return names.get(at(id).name); },
      *LitInt(id) { const { value } = at(id), n = Number(value); return Math.abs(n) > SAFE ? whole(BigInt(value)) : whole(n); },
      *LitChar(id) { return at(id).value; },
      *LitStr(id) { return at(id).value; },
      *LitBool(id) { return own({ true: true, false: false }, at(id).value, "truth value"); },
      *LitNull() { return null; },
      *ListLit(id) { return yield* all(of(id, "items")); },
      *LitInterpolated(id) {
        let text = "";
        for (const k of of(id, "parts")) { const { kind, value } = at(k); text += kind === "Text" ? value : yield* work(one(k, "expr")); }
        return text;
      },
      *StructLit(id) { return yield* fields(id); },
      // A value of an enum that carries nothing.
      *Path(id) { return { is: at(id).name }; },
    };
    function over() { if (leave === "continue") leave = null; else if (leave === "break") { leave = null; return true; } return leave !== null; }
    function* work(id) {
      const node = at(id), made = yield* own(KINDS, node.kind, "rule")(id);
      const [value, parts] = Array.isArray(made) && made.length === 2 && made[1]?.constructor === Object && !made[1].is ? made : [made, {}];
      yield { id, node, fn, depth, value, with: parts };
      return value;
    }
    function* block(id, role = "body") { for (const k of of(id, role)) { yield* work(k); if (leave) return; } }
    return yield* work(tree.root);
  }
}
