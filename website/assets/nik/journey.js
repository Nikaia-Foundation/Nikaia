// The way from the source text to the running program: what comes before Nik's
// first walk and after his last one. crab.json (tools/nik_crab) holds the
// program's text, the Rust text `nikaia lower` writes for it, how deep Rust's
// syntax tree goes in each of its lines, the steps rustc made and its plan of
// one function. The figures are cast.js; land.js calls in from its own frame.
import { HAZE, fractal } from "./terrain.js";

const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const mix = (a, b, t) => a + (b - a) * t;
const ease = (t) => { t = clamp(t); return t * t * (3 - 2 * t); };
const span = (t, a, b) => clamp((t - a) / (b - a));
const turn = (from, to) => Math.atan2(Math.sin(to - from), Math.cos(to - from));

// The border lies far outside Nik's valley: here his land ends and the crab's
// begins. Nothing of the valley is in sight from there.
const EDGE = { x: 1000, y: 100, z: 0 };
const FADE = 0.35;
const SOURCE = "Reading the source", REST = "From Rust text to a program";

// What rustc's steps do, said plainly.
const WORK = {
  typeck_root: "Works out the types",
  thir_body: "Writes every step out in full",
  check_match: "Checks that each match covers all cases",
  mir_built: "Draws the plan of the function",
  mir_borrowck: "Checks who owns and who borrows",
  optimized_mir: "Tidies up the plan",
  items_of_instance: "Notes what the function calls",
};

export function journey(THREE, { data, map, field, scene, ground, shared, view, one, limbs, small, keep, second }) {
  const { nika, rust, items, kinds, steps, plan } = data;
  const nikaText = nika.map((line) => line.replaceAll("\t", "  ")), rustText = rust.map(([, line]) => line.replaceAll("    ", "  "));
  const lineIn = (line) => map.feet.findIndex((foot) => foot.name === line);
  const itemAt = (line) => { let i = items.length - 1; while (i && items[i].from > line) i--; return i; };
  const feet = map.feet.map((foot) => Math.atan2(foot.x, foot.z));

  // ---- the mountains rise one function after another
  // Between two functions lies a valley; `cuts` holds its direction.
  const wide = map.feet.map((_, fn) => {
    const turns = map.points.filter((node) => node.fn === fn).map((node) => turn(feet[fn], Math.atan2(node.x, node.z)));
    return [feet[fn] + Math.min(0, ...turns), feet[fn] + Math.max(0, ...turns)];
  });
  const rise = { value: wide.map(() => 1) }, cuts = { value: wide.map(([, to], i) => to + turn(to, wide[(i + 1) % wide.length][0]) / 2) }, risen = { value: 1 };
  const N = wide.length, look = ground.material, main = look.vertexShader.indexOf("void main(){");
  look.uniforms = { ...look.uniforms, rise, cuts, risen };
  look.vertexShader = `uniform float rise[${N}],cuts[${N}],risen;
    float grownAt(vec3 p){if(risen>.999)return 1.; float r=length(p.xz),a=atan(p.x,p.z),g=0.;
    for(int i=0;i<${N};i++){float from=cuts[(i+${N - 1})%${N}],w=mod(cuts[i]-from,6.2832),d=mod(a-from+3.1416-w*.5,6.2832)-3.1416+w*.5;
    g+=rise[i]*smoothstep(-.07,.07,d)*smoothstep(-.07,.07,w-d);}
    return mix(g,1.,smoothstep(88.,104.,r));}
    ${look.vertexShader.slice(0, main)}void main(){float up=grownAt(position);
    vec3 grown=vec3(position.x,min(position.y,1.2)+max(0.,position.y-1.2)*up,position.z),upright=normalize(mix(vec3(0.,1.,0.),normal,max(up,.02)));
    ${look.vertexShader.slice(main + 12).replace(/\bposition\b/g, "grown").replace(/\bnormal\b/g, "upright")}`;
  look.needsUpdate = true;

  // ---- the crab's land: a massif for each item of the Rust text, its ridge as
  // high at each line as the tree is deep there
  const far = steps.length, deepest = Math.max(...items.flatMap((item) => item.deep));
  const GAP = 3, long = rust.length + GAP * (items.length - 1), WIDE = 60;
  const ridge = [];
  items.forEach((item, i) => item.deep.forEach((deep, k) => {
    const at = item.from + k + i * GAP, near = item.deep.slice(Math.max(0, k - 1), k + 2);
    ridge.push({ item: i, x: WIDE * (0.5 - at / long), z: 62 + 9 * Math.sin(at * 0.21) + 5 * Math.sin(i * 2.4), y: 1.5 + 21 * (near.reduce((a, b) => a + b) / near.length / deepest) });
  }));
  const BASE = -7, HALF = 78, CELLS = small ? 170 : 230, STEP = (2 * HALF) / CELLS;
  // Nik's side: a meadow with hills behind, and in front the drop to the river.
  const ours = (x, z) => {
    const out = Math.hypot(x, Math.min(0, z)), back = ease((out - 9) / 40);
    const meadow = 0.12 * Math.sin(x * 0.9) * Math.sin(z * 0.7 + 1) * ease((out - 3) / 5) + back * (1 + 15 * fractal(x * 0.04 + 9, z * 0.04 + 2));
    return mix(meadow, BASE - 5, ease((z + 0.8 * Math.sin(x * 0.7) - 4.5) / 9));
  };
  let edge = null;
  const heights = new Float32Array((CELLS + 1) ** 2);
  const heightAt = (x, z) => {
    const u = clamp((x + HALF) / STEP, 0, CELLS - 0.001), v = clamp((z + 64) / STEP, 0, CELLS - 0.001);
    const i = Math.floor(u), j = Math.floor(v), f = u - i, g = v - j, at = j * (CELLS + 1) + i;
    return mix(mix(heights[at], heights[at + 1], f), mix(heights[at + CELLS + 1], heights[at + CELLS + 2], f), g);
  };
  const theirs = { value: items.map(() => 1) };
  function border() {
    const n = CELLS + 1, position = new Float32Array(n * n * 3), item = new Float32Array(n * n), index = [];
    for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) {
      const x = i * STEP - HALF, z = j * STEP - 64, at = j * n + i;
      let y = ours(x, z), own = 0;
      if (z > 16) {
        const floor = BASE - 3 + 3 * ease((z - 20) / 14) + 2.5 * fractal(x * 0.06, z * 0.06) + 13 * ease((z - 74) / 22) * fractal(x * 0.05 + 3, z * 0.03);
        let top = -99;
        if (z > 24) for (const p of ridge) {
          const d = Math.abs(x - p.x) + Math.abs(z - p.z) * 0.4 > 34 ? 99 : Math.hypot(x - p.x, z - p.z), h = p.y - 1.05 * d;
          if (h > top) [top, own] = [h, p.item];
        }
        const rough = ease((14 - Math.abs(top - 2)) / 12);
        top += (fractal(x * 0.35, z * 0.35, 3) - 0.5) * 3.2 * rough;
        y = Math.max(mix(y, floor, ease((z - 16) / 5)), BASE + top);
      }
      position.set([x, y, z], at * 3);
      item[at] = own;
      heights[at] = y;
      if (i < CELLS && j < CELLS) index.push(at, at + n, at + 1, at + 1, at + n, at + n + 1);
    }
    const geometry = new THREE.BufferGeometry();
    geometry.setAttribute("position", new THREE.BufferAttribute(position, 3));
    geometry.setAttribute("item", new THREE.BufferAttribute(item, 1));
    geometry.setIndex(index);
    geometry.computeVertexNormals();
    const mesh = new THREE.Mesh(geometry, new THREE.ShaderMaterial({
      uniforms: { ...shared, theirs },
      vertexShader: `attribute float item; uniform float theirs[${items.length}]; varying vec3 vW,vN; varying vec2 vP; varying float vR;
        void main(){float up=theirs[int(item+.5)],low=${(BASE + 0.5).toFixed(1)}; vec3 p=position; vN=normal;
        if(p.z>20.&&p.z<82.&&p.y>low){p.y=low+(p.y-low)*up;vN=normalize(mix(vec3(0.,1.,0.),normal,max(.05,up)));}
        vP=p.xz;vR=p.y;vec4 w=modelMatrix*vec4(p,1.);vW=w.xyz;gl_Position=projectionMatrix*viewMatrix*w;}`,
      fragmentShader: `varying vec3 vW,vN; varying vec2 vP; varying float vR; uniform vec3 meadow,meadowDry,rock,rockDark,skyLight; ${HAZE}
        float spot(vec2 p){p=fract(p*vec2(.1031,.1130));p+=dot(p,p.yx+33.33);return fract((p.x+p.y)*p.x*p.y*9.);}
        float soft(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(spot(i),spot(i+vec2(1,0)),f.x),mix(spot(i+vec2(0,1)),spot(i+vec2(1,1)),f.x),f.y);}
        void main(){vec3 N=normalize(vN); float big=soft(vP*.35)*.6+soft(vP*.9)*.4, fine=soft(vP*3.1)*.6+soft(vP*7.3)*.4;
        float steep=smoothstep(.62,.9,N.y+.12*(fine-.5));
        vec3 own=mix(mix(rockDark,rock,fine),mix(meadow,meadowDry,big)*(.82+.36*fine),steep);
        // Rust's rock is red, in bands like sandstone.
        float band=soft(vec2(vR*1.5+big*2.,3.));
        vec3 red=mix(vec3(.50,.13,.07),vec3(.80,.31,.15),band*.7+fine*.3);
        red=mix(red,vec3(.88,.55,.34),steep*(.55+.3*big));
        vec3 c=mix(own,red,smoothstep(12.,17.,vP.y+2.*big));
        vec2 mist=vec2(soft(vP*.12+3.),soft(vP*.2));
        c*=sunColour*max(dot(N,toSun)*.85+.15,0.)*1.05+skyLight*(.42+.38*N.y);
        c=mix(c,mix(hazeLow,hazeHigh,.3),smoothstep(-7.5,-11.5,vR+2.*mist.x)*.85);
        gl_FragColor=vec4(withHaze(c,vW,cameraPosition),1.);
        #include <colorspace_fragment>
        }`,
    }));
    mesh.position.set(EDGE.x, EDGE.y, EDGE.z);
    mesh.frustumCulled = false;
    return mesh;
  }

  // ---- the plan rustc drew: each block below the ones that lead to it
  function drawn({ blocks, links }) {
    const out = new Map(blocks.map((b) => [b, []])), level = new Map(), open = new Set(), back = new Set();
    links.forEach((link) => out.get(link[0]).push(link));
    const visit = (b, deep) => {
      if (level.has(b) && level.get(b) >= deep) return;
      level.set(b, deep);
      open.add(b);
      for (const link of out.get(b)) open.has(link[1]) ? back.add(link) : visit(link[1], deep + 1);
      open.delete(b);
    };
    visit(blocks[0], 0);
    const known = blocks.filter((b) => level.has(b)), rows = [];
    for (const b of known) (rows[level.get(b)] ??= []).push(b);
    const x = new Map();
    for (const row of rows.filter(Boolean)) {
      const wish = (b) => { const from = links.filter((l) => l[1] === b && !back.has(l) && x.has(l[0])).map((l) => x.get(l[0])); return from.length ? from.reduce((p, q) => p + q) / from.length : 0; };
      row.sort((a, b) => wish(a) - wish(b));
      row.forEach((b, i) => x.set(b, (i - (row.length - 1) / 2) * 1.4));
    }
    const sorted = [...known].sort((a, b) => level.get(a) - level.get(b) || x.get(a) - x.get(b)), at = new Map(sorted.map((b, i) => [b, i]));
    return { blocks: sorted.map((b) => ({ x: x.get(b), y: level.get(b), w: 1 })), links: links.filter(([a, b]) => at.has(a) && at.has(b)).map(([a, b]) => [at.get(a), at.get(b)]) };
  }
  // Two blocks that only follow each other are one: the first tidying of LLVM.
  function straight({ blocks, links }) {
    let left = [...blocks], ways = links.map((link) => [...link]);
    for (;;) {
      const way = ways.find(([a, b]) => a !== b && b !== blocks[0] && ways.filter((l) => l[0] === a).length === 1 && ways.filter((l) => l[1] === b).length === 1);
      if (!way) return { blocks: left, links: ways };
      const [a, b] = way;
      left = left.filter((one) => one !== b);
      ways = ways.filter((l) => l !== way).map((l) => (l[0] === b ? [a, l[1]] : l));
    }
  }
  const short = straight(plan), paper = drawn(plan), tidy = drawn(short);

  // ---- the crab's way: rustc's steps, one place after another
  const stops = [];
  steps.forEach(([kind, line], number) => {
    const last = stops.at(-1);
    if (last?.line === line) last.until = number;
    else stops.push({ line, kind, number, until: number });
  });

  // ---- the figures come when they are first needed; each is built when it is
  // first asked for, those of the next scene while this one is on
  let figures = null, young = null, waiting = null;
  const ready = new Map();
  const fetchCast = () => (waiting ??= import("./cast.js").then(({ cast }) => { figures = cast(THREE); }));
  function figure(name) {
    if (!ready.has(name)) {
      ready.set(name, figures[name]);
      ready.get(name).group.visible = false;
      scene.add(ready.get(name).group);
    }
    return ready.get(name);
  }
  const idle = globalThis.requestIdleCallback ?? ((then) => setTimeout(then, 200));
  function prepare(next) {
    if (!next || closed) return;
    if (next.place === "edge") land();
    const name = next.cast.find((one) => !ready.has(one));
    if (name) figure(name), idle(() => prepare(next));
    if (next === scenes.at(-1)) askYoung();
  }
  const seen = new Set();
  // Puts a figure on the ground of the border (or of the valley) and poses it.
  function put(name, x, z, heading, size, pose, t = 0, time = clock, lift = 0) {
    if (!figures) return null;
    const one = figure(name);
    const { group } = one;
    seen.add(name);
    group.visible = true;
    if (here.place === "edge") group.position.set(EDGE.x + x, EDGE.y + heightAt(x, z) + lift, EDGE.z + z);
    else group.position.set(x, field.heightAt(x, z) + lift, z);
    group.rotation.set(0, heading, 0);
    group.scale.setScalar(size);
    one.pose(pose, clamp(t), time);
    return one;
  }
  // The text on the tablet changes 15 times a second, not with every picture.
  const write = (tablet, lines, done, hue) => tablet?.show(lines, Math.min(1, Math.round(done * here.seconds * 15) / (here.seconds * 15)), hue);

  // ---- where Nik is
  const legs = new Map();
  function sit(x, z, heading) {
    const key = `${here.place} ${x} ${z} ${heading}`;
    if (!legs.has(key)) {
      const at = here.place === "edge" ? [EDGE.x + x, EDGE.y + heightAt(x, z), EDGE.z + z] : [x, field.heightAt(x, z), z];
      legs.set(key, { kind: "walk", pts: [at, [at[0] + Math.sin(heading) * 0.6, at[1], at[2] + Math.cos(heading) * 0.6]], along: [0, 0.6], length: 0.6, to: null });
    }
    one.legs = [legs.get(key)];
    Object.assign(one.at, { leg: 0, gone: 0, rest: 1, station: -1 });
  }

  // ---- the ways he walks here
  // Round the valley, past the foot of each function, in the order of the Rust text.
  const START = -1.62;
  const rows = (() => {
    const parts = [];
    for (const [i, item] of items.entries()) {
      const name = item.name === "__nikaia_main" ? "main" : item.name, fn = lineIn(name);
      if (fn < 0 || parts.at(-1)?.fn === fn) { if (parts.length) parts.at(-1).to = item.from + item.deep.length; continue; }
      parts.push({ fn, from: parts.length ? item.from : 0, to: item.from + item.deep.length, item: i });
    }
    let last = START;
    for (const [i, part] of parts.entries()) {
      const mid = last + ((turn(last, feet[part.fn]) + 6.2832) % 6.2832), next = parts[i + 1];
      part.a = last;
      part.b = next ? mid + ((turn(mid, feet[next.fn]) + 6.2832) % 6.2832) / 2 : mid + 0.35;
      last = part.b;
    }
    const whole = parts.at(-1).b - START;
    let sum = 0;
    for (const part of parts) sum += part.long = (part.b - part.a) / whole * 0.75 + (part.to - part.from) / rust.length * 0.25;
    let from = 0;
    for (const part of parts) { part.t0 = from; from += part.long / sum; part.t1 = from; }
    return parts;
  })();
  const RING = 11.2;
  const round = (() => {
    const pts = [], along = [0], end = rows.at(-1).b;
    for (let a = START; a <= end; a += 0.03) pts.push([Math.sin(a) * RING, field.heightAt(Math.sin(a) * RING, Math.cos(a) * RING), Math.cos(a) * RING]);
    for (let i = 1; i < pts.length; i++) along.push(along[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1], pts[i][2] - pts[i - 1][2]));
    return { kind: "walk", pts, along, length: along.at(-1), to: null };
  })();

  const shot = { at: new THREE.Vector3(), yaw: 0, pitch: 0.3, far: 7 };
  // The camera looks at a place, from a side, a height and a distance.
  const from = (x, up, z, yaw, pitch, far) => {
    if (here.place === "edge") shot.at.set(EDGE.x + x, EDGE.y + up, EDGE.z + z);
    else shot.at.set(x, field.heightAt(x, z) + up, z);
    Object.assign(shot, { yaw, pitch, far });
  };
  const NX = 1.15, NZ = -0.2; // where he hands the tablet over
  const HOME = -0.45; // where Nik sits while he reads
  const scenes = [
    {
      name: "Read the source", cast: ["tablet"], group: SOURCE, place: "valley", seconds: 10.5, still: 9.3, lit: false,
      about: "Nik reads the program. Out of its text he builds the land he will walk.",
      move(t) {
        sit(0, 0, HOME);
        const done = span(t, 0.4, 8.2), line = Math.min(nika.length - 1, Math.floor(done * nika.length));
        // A function's mountains rise while its lines are read.
        for (const [fn, foot] of map.feet.entries()) {
          const lines = map.order.filter((node) => node.fn === fn).map((node) => node.line), first = Math.min(...lines) - 1, last = Math.max(...lines, first + 6);
          rise.value[fn] = ease(span(done * nika.length, first - 2, last + 5));
          foot.risen = rise.value[fn];
        }
        risen.value = Math.min(...rise.value);
        const tablet = put("tablet", Math.sin(HOME) * 0.62, Math.cos(HOME) * 0.62, HOME + Math.PI - 0.55, 1.2, "reading", 1, clock, 0.16);
        write(tablet, nikaText, done, "nikaia");
        const out = ease(span(t, 2.2, 4.4)) * (1 - ease(span(t, 8.3, 10)));
        from(0, mix(0.72, 7, out), 0, HOME + Math.PI - mix(1.05, 0.1, out) + t * 0.02, mix(0.32, 0.46, out), mix(3.9, 50, out));
        return { fn: data.source, count: `Line ${line + 1} of ${nika.length}`, code: nika[line].trim() || nika[Math.max(0, line - 1)].trim(), type: `The tree of this text gives the mountains`, sum: "Real source, real tree. Nik and his tablet are drawn", done };
      },
      // Woods, buildings and lights stand again once the last mountain is up.
      bare: (t) => t < 8.6,
    },
    {
      name: "Write it down in Rust", cast: ["tablet"], group: REST, place: "valley", seconds: 12, still: 7, lit: true,
      about: "Everything is checked. Nik walks past it once more and writes it down in Rust.",
      move(t, dt, playing) {
        const u = span(t, 0.3, 11.7), part = rows.find((one) => u <= one.t1) ?? rows.at(-1), k = span(u, part.t0, part.t1);
        const angle = mix(part.a, part.b, k), line = Math.min(rust.length - 1, Math.floor(mix(part.from, part.to, k)));
        one.legs = [round];
        Object.assign(one.at, { leg: 0, gone: round.length * clamp((angle - START) / (rows.at(-1).b - START), 0, 0.999), rest: t > 0.3 && t < 11.7 ? 0 : 1, station: -1 });
        const r = RING - 1.1, side = angle + 0.09;
        const tablet = put("tablet", Math.sin(side) * r, Math.cos(side) * r, angle + Math.PI + 0.12, 1.75, "held", 1, clock, 0.5);
        write(tablet, rustText, (rust.slice(0, line).reduce((sum, _, i) => sum + rustText[i].length + 1, 0)) / whole, "rust");
        from(Math.sin(angle) * (RING - 0.5), 1.05, Math.cos(angle) * (RING - 0.5), angle + Math.PI + 0.22, 0.13, 5.4);
        const [own, text] = rust[line];
        return { fn: `Rust, written for line ${own} of the source`, count: `Line ${line + 1} of ${rust.length}`, code: text.trim(), type: `Out of ${map.feet[part.fn].word} ${map.feet[part.fn].name}`, sum: "The text is what nikaia lower writes", done: u };
      },
    },
    {
      name: "Hand it to the crab", cast: ["tablet", "crab"], group: REST, place: "edge", seconds: 8, still: 3.4, lit: true,
      about: "Here Nik's land ends. The Rust compiler, a crab, takes the text.",
      move(t) {
        sit(NX, NZ, -Math.PI / 2);
        theirs.value.fill(0);
        const came = ease(span(t, 0, 1.6)), give = span(t, 1.8, 3.6), took = t > 3.6, away = span(t, 5.2, 8);
        const cx = mix(-3.4, -1.05, came) - 2.6 * away;
        put("crab", cx, 0, took ? (away ? 0 : mix(Math.PI / 2, Math.PI * 0.85, ease(span(t, 3.8, 4.4)))) : came < 1 ? 0 : Math.PI / 2, 1.05, came < 1 || away ? "scuttle" : took ? "read" : "take", give, away ? -clock : clock);
        const x = took ? cx + (away ? 0 : 0.35) * 0.4 : mix(NX - 0.72, -0.28, ease(give));
        const tablet = put("tablet", x, took ? 0.05 - 0.55 * (away ? -1 : 1) : -0.1, took ? (away ? 0 : Math.PI * 0.85 + Math.PI) : Math.PI / 2, 1.1, took ? "reading" : "handed", give, clock, 0.22);
        tablet?.show(rustText, 1, "rust");
        from(mix(0.1, -0.2, away), 0.72, 0, Math.PI + 0.32 - 0.1 * ease(span(t, 0, 8)), 0.16, 4.9);
        return { fn: "The end of Nik's land", count: `${rust.length} lines`, code: rust.find(([, line]) => line.includes("fn main("))[1].trim(), type: "The Rust text goes over to rustc", sum: "The text is real, the handover is drawn", done: t / 8 };
      },
    },
    {
      name: "The crab walks its own land", cast: ["crab"], group: REST, place: "edge", seconds: 12, still: 8, lit: true,
      about: "The crab builds a land of its own from the text and walks it many times.",
      move(t) {
        sit(-0.2, 0.9, 0);
        const built = span(t, 0.2, 2.8) * items.length;
        items.forEach((_, i) => { theirs.value[i] = ease(built - i + (built >= items.length ? 1 : 0)); });
        const walk = span(t, 2.8, 11.7) * (stops.length - 1), i = Math.floor(walk), a = stops[i], b = stops[Math.min(stops.length - 1, i + 1)];
        const p = spot(a.line), q = spot(b.line), k = ease(walk - i), x = mix(p.x, q.x, k), z = crest(x, mix(p.z, q.z, k));
        const goes = q.x - p.x, home = ease(span(t, 2.6, 3));
        // It leans with the slope it is on.
        const crab = home > 0 && put("crab", x, z, Math.PI, 3 * home, "scuttle", 0, clock * (goes > 0 ? -1 : 1), Math.sin(k * Math.PI) * 0.4 - 0.5);
        if (crab) crab.group.rotation.z = -0.75 * Math.atan((heightAt(x + 1.4, z) - heightAt(x - 1.4, z)) / 2.8);
        from(-0.9, 2.1, 14, Math.PI + 0.1 * Math.sin(t * 0.2), 0.03, 21);
        const step = Math.min(far - 1, Math.round(mix(a.number, b.number, walk - i))), [kind, line] = steps[step], item = items[itemAt(line)];
        const rule = /rule (\w+)/.exec(rust[line][1])?.[1];
        if (built < items.length) {
          const now = items[Math.min(items.length - 1, Math.floor(built))];
          return { fn: `${now.word} ${now.name}`, count: `${Math.min(items.length, Math.floor(built) + 1)} of ${items.length}`, code: rust[now.from][1].trim(), type: "Its mountains rise from the Rust text", sum: "Heights from Rust's own syntax tree", done: t / 12 };
        }
        return { fn: rule ? `rule ${rule}` : `${item.word} ${item.name}`, count: `Step ${step + 1} of ${far}`, code: kinds[kind], type: WORK[kinds[kind]] ?? kinds[kind], sum: "The order is rustc's own, recorded and played in fast motion", done: t / 12 };
      },
    },
    {
      name: "The plan", cast: ["crab", "plan", "dragon"], group: REST, place: "edge", seconds: 8, still: 6, lit: true,
      about: "The crab comes back with a plan. Only the ways through the code are left.",
      move(t) {
        sit(2.05, -0.35, -Math.PI * 0.72);
        theirs.value.fill(1);
        put("dragon", -2.5, 0.5, Math.PI * 0.86, 1.05, "sleep");
        const came = ease(span(t, 0, 1.2)), roll = span(t, 1.3, 3), show = span(t, 2.2, 6);
        put("crab", mix(4, 1.0, came), -0.15, Math.PI, 1.05, came < 1 ? "scuttle" : "unroll", roll, came < 1 ? -clock : clock);
        const sheet = came >= 1 && put("plan", -0.45, 0.6, Math.PI, 1.65, "unroll", roll, clock, 0.12);
        if (sheet) sheet.show(paper, show);
        from(-0.15, 1.05, 0, Math.PI - 0.02 + 0.08 * Math.sin(t * 0.3), 0.1, 6);
        return { fn: `fn ${plan.fn}`, count: `${Math.round(show * paper.blocks.length)} of ${paper.blocks.length} blocks`, code: `${paper.blocks.length} blocks, ${paper.links.length} ways between them`, type: "Each box runs straight through, each arrow is a jump", sum: "The plan rustc draws for this function", done: t / 8 };
      },
    },
    {
      name: "The dragon and the egg", cast: ["dragon", "egg", "plan", "crab"], group: REST, place: "edge", seconds: 10.5, still: 7.6, lit: true,
      about: "LLVM, a dragon, burns the detours out of the plan and hatches the program.",
      move(t) {
        sit(2.05, -0.35, -Math.PI * 0.72);
        theirs.value.fill(1);
        const wake = t < 1, first = span(t, 2, 4.8), then = span(t, 5.6, 9), toEgg = ease(span(t, 4.8, 5.6)), burnt = t > 3.6;
        put("dragon", -1.95, 0.35, mix(Math.PI * 0.62, Math.PI * 0.76, toEgg), 1.05, wake ? "look" : t < 2 ? "look" : t < 4.8 ? "breathe" : t < 5.6 ? "look" : t < 9 ? "breathe" : "proud", wake ? t : t < 4.8 ? (t < 2 ? 1 : first) : t < 5.6 ? 1 : t < 9 ? then : span(t, 9, 10.5));
        put("crab", 1.35, 0.75, Math.PI, 1, "idle");
        const sheet = put("plan", 0.05, 0.35, Math.PI, 1.3, "unroll", 1);
        if (sheet) sheet.show(burnt ? tidy : paper, 1);
        put("egg", -0.75, -0.95, Math.PI, 0.85, then > 0.3 ? "glow" : "rest", span(then, 0.3, 0.8));
        from(-0.1, 0.85, -0.1, Math.PI - 0.12 + 0.05 * Math.sin(t * 0.3), 0.12, 5.4);
        return { fn: `fn ${plan.fn}`, count: burnt ? `${paper.blocks.length} blocks, now ${tidy.blocks.length}` : `${paper.blocks.length} blocks`, code: `${paper.blocks.length} blocks become ${tidy.blocks.length}`, type: t < 4.9 ? "Boxes that only follow each other become one" : "What is left becomes machine code", sum: "The plan is real, joined by this page. LLVM does far more", done: t / 10.5 };
      },
    },
    {
      name: "The program hatches", cast: ["chick", "egg", "crab", "dragon"], group: REST, place: "edge", seconds: 8, still: 6.4, lit: true,
      about: "Out of the egg comes the finished program. From now on it runs by itself.",
      move(t) {
        sit(1.75, -0.2, -Math.PI * 0.62);
        theirs.value.fill(1);
        put("dragon", -1.95, 0.45, Math.PI * 0.76, 1.05, "proud", 1);
        put("crab", 0.95, 1.15, Math.PI, 1, t > 4 ? "unroll" : "idle", 1);
        put("egg", -0.25, -0.75, Math.PI, 0.95, t < 1.4 ? "wobble" : t < 2.6 ? "crack" : "open", t < 1.4 ? t / 1.4 : t < 2.6 ? (t - 1.4) / 1.2 : span(t, 2.6, 3.6));
        if (t > 3.1) put("chick", -0.25, -0.75 - 0.95 * (figures?.chick.nest ?? 0), Math.PI, 0.95, t < 5.4 ? "hatch" : t < 6.8 ? "shake" : "idle", t < 5.4 ? span(t, 3.6, 5.4) : span(t, 5.4, 6.8));
        from(-0.2, 0.65, -0.4, Math.PI + 0.12 - 0.1 * span(t, 0, 8), 0.14, 4.6);
        return { fn: "The finished program", count: "Machine code", code: `nikaia build --project ${data.source.split("/src/")[0]}`, type: t < 3 ? "The last parts are joined" : "One file that runs without a compiler", sum: "Drawn, not measured", done: t / 8 };
      },
    },
    {
      name: "The program runs", cast: ["chick"], group: REST, place: "valley", seconds: 10, still: 4, lit: true,
      about: "Now the values really cross the rainbows. Nik only watches.",
      move(t) {
        const a = RUN + t * 0.42, r = 5.6;
        sit(1.2, 0, RUN + 1.6);
        put("chick", Math.sin(a) * r, Math.cos(a) * r, a + Math.PI / 2, 1.9, "run", 0, clock * 2.1);
        from(Math.sin(a) * 3, 2.1, Math.cos(a) * 3, a + Math.PI * 0.86, 0.14, 11);
        return { fn: "The finished program", count: "Running", code: nika.findLast((line) => line.includes("print"))?.trim() ?? "", type: "Texts, numbers and Json values are on their way", sum: "The calls are real, the pace is drawn", done: t / 10 };
      },
    },
    {
      name: "The program is the compiler", cast: ["egg", "tablet", "crab", "dragon"], group: REST, place: "edge", seconds: 9.5, still: 7.6, lit: true,
      about: "Much of Nikaia's compiler is written in Nikaia. When it builds itself, a new Nik hatches.",
      move(t, dt) {
        sit(1.35, -0.1, -Math.PI * 0.62);
        theirs.value.fill(1);
        put("dragon", -2.5, 0.9, Math.PI * 0.8, 1.05, "proud", 1);
        put("crab", 2.9, 1.1, Math.PI, 1, "idle");
        const out = ease(span(t, 2.6, 3.6)), x = -0.55, z = -0.5;
        put("egg", x, z + 0.1, Math.PI, 1.5, t < 1.2 ? "wobble" : t < 2.5 ? "crack" : "open", t < 1.2 ? t / 1.2 : t < 2.5 ? (t - 1.2) / 1.3 : span(t, 2.5, 3.8));
        const hop = ease(span(t, 3.4, 4.4)), nx = x - 0.1 * hop, nz = z + 0.1 - 1.05 * hop, h = Math.PI - 0.15 + 1.1 * hop;
        hatch(nx, nz, h, out, hop, t, dt);
        if (t > 4.6) {
          const tablet = put("tablet", nx + 0.62 * Math.sin(h), nz + 0.62 * Math.cos(h), h + Math.PI + 0.55, 1.05 * ease(span(t, 4.6, 5.2)) + 0.01, "reading", 1, clock, 0.16);
          write(tablet, nikaText, span(t, 5, 20), "nikaia");
        }
        from(mix(0.1, -0.35, ease(span(t, 4.4, 8))), 0.72, mix(-0.3, -1.2, ease(span(t, 4.4, 8))), Math.PI - 0.1 - 0.55 * ease(span(t, 4.4, 8.6)), 0.2, mix(4.9, 4.2, ease(span(t, 4.4, 8))));
        return { fn: "The compiler", count: "Builds itself", code: "crates/nikaia-compiler/src/*.nika", type: t < 4.6 ? "The same way, for the compiler's own text" : "The new Nik picks up a text, and it all starts again", sum: "Drawn. The parts written in Nikaia go this way", done: t / 9.5 };
      },
    },
  ];
  const RUN = 0.4, whole = rustText.reduce((sum, line) => sum + line.length + 1, 0) - 1;
  // The highest place in sight from Nik's side, on the near slope of a ridge.
  const crest = (x, back) => {
    let best = back, up = -9;
    for (let z = back; z > back - 14; z -= 0.7) {
      const high = (heightAt(x, z) - 3) / (z + 7);
      if (high > up) [best, up] = [z, high];
    }
    return best;
  };
  const spot = (line) => { const { x, z } = ridge[line]; return { x, z }; };
  for (const one of scenes) Object.assign(one, { scene: true, order: map.order, legs: [] });

  function askYoung() {
    if (young) return;
    young = "asked";
    second().then((nik) => { young = nik; nik.body.visible = false; });
  }
  // A second Nik, from the same model, is only made for the last scene.
  function hatch(x, z, heading, out, hop, t, dt) {
    askYoung();
    if (!young.body) return;
    const { body, poses, pixel } = young;
    body.visible = out > 0;
    if (!body.visible) return;
    for (const key in poses) poses[key].visible = key === "sit";
    body.scale.setScalar(limbs.size * mix(0.45, 1, out));
    const leap = Math.sin(hop * Math.PI) * 0.9;
    body.position.set(EDGE.x + x, EDGE.y + heightAt(x, z) + limbs.feet * mix(0.45, 1, out) + leap, EDGE.z + z);
    body.rotation.set(t > 5 ? 0.12 : 0, heading, 0);
    young.move("sit", dt);
    pixel.value = one.nik.pixel.value;
    for (const { eye, lid } of young.eyes) {
      eye.material.uniforms.gaze.value.set(0, t > 5 ? -0.35 : 0.05, 0.93).normalize();
      eye.material.uniforms.closed.value = lid ? 1 - Math.min(1, lid.scale.y) : 0;
    }
  }

  // ---- what belongs to the valley, and the border
  const valley = new THREE.Group();
  valley.add(...scene.children.filter((child) => !keep.includes(child)));
  scene.add(valley);
  let here = scenes[0], on = false, t = 0, clock = 0, moment = false, told = "", said = null;
  let closed = false;
  function land() {
    if (edge) return;
    scene.add(edge = border());
    edge.visible = false;
  }
  function hide(bare, edgeNow) {
    valley.visible = !bare && !edgeNow;
    ground.visible = !edgeNow;
    if (edgeNow) land();
    if (edge) edge.visible = edgeNow;
  }
  function clear() {
    for (const { group } of ready.values()) group.visible = false;
    if (young?.body) young.body.visible = false;
    rise.value.fill(1);
    risen.value = 1;
    hide(false, false);
  }

  const story = {
    before: scenes.slice(0, 1), after: scenes.slice(1),
    get on() { return on; },
    /** The next stage begins; `playing` says whether anything moves. */
    enter(stage, playing) {
      on = !!stage.scene;
      canvas().style.opacity = "";
      if (!on) return clear();
      here = stage;
      fetchCast().then(() => {
        story.wake?.();
        idle(() => prepare(scenes[scenes.indexOf(stage) + 1]));
      });
      if (here.place === "edge" && !edge) hide(false, true);
      moment = !playing;
      t = moment ? here.still : 0;
      told = "";
      said = here.move(t, 0, playing);
      shot.last = null;
      Object.assign(view, { yaw: shot.yaw, pitch: shot.pitch, lift: 0, distance: shot.far * wider(), wish: shot.far * wider(), touched: -99 });
    },
    /** One picture on. Says whether the scene is over. `away` while the camera follows a value or sits by the fire. */
    step(dt, playing, away) {
      if (!on) return false;
      if (moment && playing) { moment = false; t = 0; shot.last = null; }
      clock += dt;
      if (away) {
        clear();
        canvas().style.opacity = "";
        shot.back = true;
        return false;
      }
      t += dt;
      const over = t >= here.seconds;
      t = Math.min(t, here.seconds);
      seen.clear();
      hide(!!here.bare?.(t), here.place === "edge");
      if (young?.body && here !== scenes.at(-1)) young.body.visible = false;
      said = here.move(t, dt, playing);
      for (const [name, one] of ready) if (!seen.has(name)) one.group.visible = false;
      canvas().style.opacity = moment ? "" : Math.min(1, ease(t / FADE), ease((here.seconds - t) / FADE)).toFixed(2);
      return over;
    },
    /** The camera of a scene; a hand on it is left alone for a while. */
    look(dt, now, jump, camera, target) {
      // Back from a value or from the fire, the scene's own distance counts again.
      if (shot.back) {
        shot.back = false;
        view.wish = view.distance = shot.far * wider();
      }
      const { last } = shot, k = jump ? 1 : 1 - Math.exp(-dt * 4);
      if (now - view.touched > 3.5) {
        view.yaw += turn(view.yaw, shot.yaw) * k;
        view.pitch += (shot.pitch - view.pitch) * k;
        // Whoever has zoomed keeps the distance until the scene itself moves on.
        if (last === null || Math.abs(shot.far - last) > 0.001) view.wish = view.distance = mix(view.distance, shot.far * wider(), jump ? 1 : 1 - Math.exp(-dt * 6));
      }
      shot.last = shot.far;
      view.distance *= Math.pow(view.wish / view.distance, jump ? 1 : 1 - Math.exp(-dt * 2.2));
      const far = Math.min(view.distance, here.place === "edge" ? 34 : 150), edgeNow = here.place === "edge";
      target.copy(shot.at);
      const high = (x, z) => (edgeNow ? EDGE.y + heightAt(x - EDGE.x, z - EDGE.z) : field.heightAt(x, z) * (risen.value < 0.99 ? 0.4 : 1));
      for (let pitch = clamp(view.pitch, -0.2, 1.45); pitch < 1.46; pitch += 0.04) {
        camera.position.set(Math.sin(view.yaw) * Math.cos(pitch), Math.sin(pitch), Math.cos(view.yaw) * Math.cos(pitch)).multiplyScalar(far).add(target);
        if (camera.position.y > high(camera.position.x, camera.position.z) + 0.45) break;
      }
      camera.lookAt(target);
      shared.hazeFar.value = edgeNow ? 190 : 150 + far * 2.2;
      return far;
    },
    /** What the panel says, only where it has changed. */
    panel($) {
      if (!said) return;
      $("done").style.transform = `scaleX(${clamp(said.done)})`;
      const key = [said.fn, said.count, said.code, said.type, said.sum].join("\n");
      if (key === told) return;
      told = key;
      for (const id of ["fn", "count", "code", "type", "sum"]) $(id).textContent = said[id];
      $("code").title = said.code;
      $("sum").title = said.sum;
    },
    close() {
      closed = true;
      canvas().style.opacity = "";
    },
  };
  const canvas = () => limbs.canvas(), wider = () => Math.max(1, Math.min(1.5, 0.95 / limbs.aspect()));
  return story;
}
