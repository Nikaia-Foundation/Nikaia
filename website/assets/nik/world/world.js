// One landscape for one program: its mountains, on the plain its networks of
// tracks and machines, over them its rainbows. What stands where comes from the
// program's tree; this file knows no program.
import * as THREE from "../../js/vendor/three-0.187.0.min.js";
import { deckAt, sheets as terraces } from "./terrace.js";
import { heightsOf, mesh, aired, clearTo, LEVEL as FLOOR, GRAIN_SIZE, GROUND_VERTEX, GROUND_FRAGMENT, SKY_VERTEX, SKY_FRAGMENT } from "./terrain.js";
import { film } from "./film.js";
import { stuff } from "./stuff.js";
import { plant as spotsOf, forest } from "./trees.js";
import { sunlight } from "./sunlight.js";
import { meadow } from "./meadow.js";
import { laying, ballast } from "./ground.js";
import { landmarks } from "./landmarks.js";
import { bridges } from "./bridges.js";
import { hairTexture } from "../nik-parts.js";
import { DAY, NIGHT, toSun, shared, isDark, LIT, trails, sizes, wake } from "./parts.js";
import { shapes } from "./shapes.js";
import { settle, SCALE, GATE, FENCE } from "./network.js";
import { plant, opName, shown } from "./plant.js";
import { play } from "./play.js";
import { checking, BESIDE } from "./check.js";
import { tallies } from "./monitor.js";
import { story as telling } from "./story.js";
import { run as bound, BOUND } from "./run.js";

Object.assign(NIGHT, { hemi: 3.1, power: 1.75, open: 1.15, exposure: 1.4 }); DAY.done = 0xc8a06c; NIGHT.done = 0xc49a66;
// Everything of the page this file touches is called `nik-…`.
const $ = (id) => document.getElementById(`nik-${id}`);
const ask = new URLSearchParams(location.search), calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
const small = navigator.deviceMemory < 4, HAND = matchMedia("(max-width: 700px), (pointer: coarse)").matches;
const clamp = (x, a, b) => Math.min(b, Math.max(a, x)), mix = (a, b, t) => a + (b - a) * t, ease = (t) => { t = clamp(t, 0, 1); return t * t * (3 - 2 * t); };
const turn = (a, b) => Math.atan2(Math.sin(b - a), Math.cos(b - a));
const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z);
const SIZE = 0.2, FEET = 2.5 * SIZE, SHELLS = 28;
const near = (name) => new URL(name, import.meta.url);
const breath = () => new Promise((r) => setTimeout(r));
const need = async (name) => { const a = await fetch(near(name)); if (!a.ok) throw new Error(`${name}: ${a.status}`); return a; };
const bar = (k) => { $("bar").value = k; };

const raise = (data, cells) => new Promise((done, fail) => {
  const worker = new Worker(near("grow.js"), { type: "module" });
  worker.onmessage = ({ data: land }) => { worker.terminate(); land.field.heightAt = heightsOf(land.field); done(land); };
  worker.onerror = (e) => { worker.terminate(); fail(new Error(`grow.js: ${e.message ?? "could not be loaded"}`)); };
  worker.postMessage({ data, cells, toSun: { x: toSun.x, y: toSun.y, z: toSun.z } });
});

export async function open(section) {
  const canvas = $("world"), { default: program } = await import(`./programs/${section.dataset.world}.js`);
  const model = need("../nik.glb.gz").then((a) => new Response(a.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());
  // One program, or two states of the same one. The land is made for the last: the one that runs.
  const versions = [await program.load(async (name) => (await need(name)).json())].flat(), { land: data, tree, given } = versions.at(-1);
  const settled = settle(tree.functions);
  let { nets } = settled, all = Object.values(nets), entry = nets[given.start];
  data.plain = settled.plain;
  for (const node of data.nodes) if (Object.hasOwn(nets, data.functions[node.fn].name)) node.bare = true;
  let told = "";
  // The counters on top are what the screens at the gates say, added up.
  const tally = (rows) => {
    if (!$("counts") || told === String(rows)) return; told = String(rows);
    $("counts").replaceChildren(...rows.map(([name, all, ok, watched, broken, single]) => { const d = document.createElement("div"), bit = (n, word, tag) => (n ? ` <span><${tag}>${n} ${word}</${tag}></span>` : ""); d.innerHTML = `<dt>${name}</dt><dd class="n">${ok + watched}/${all}</dd><dd class="s">${single ? `<span><b>${ok} proved</b></span>${bit(watched, "guarded", "i")}${bit(broken, "broken", "i")}` : `<span><b>${ok < all ? ok : "all"} fit</b></span>`}</dd>`; return d; }));
  };
  bar(0.15);
  const { map, field, shape, noise } = await raise(data, program.cells[small ? 0 : 1]), { plain } = map;
  bar(0.5);
  // On a terrace the exact height counts, not that of the coarse land under it.
  const { lift } = settled, { decks, top } = plain;
  if (decks.length) { const coarse = field.heightAt; field.top = top; field.exact = (x, z) => deckAt(decks, x, z); field.heightAt = (x, z) => (deckAt(decks, x, z) ? FLOOR + lift(x, z) : coarse(x, z)); }
  const high = (x, z) => field.heightAt(x, z), WIDE = Math.max(plain.x1 - plain.x0, plain.z1 - plain.z0), MOST = WIDE * 1.9 + 60;

  const renderer = new THREE.WebGLRenderer({ canvas, antialias: false, powerPreference: "high-performance" });
  const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(38, 1, 0.3, 900);
  const grain = new THREE.Data3DTexture(noise, GRAIN_SIZE, GRAIN_SIZE, GRAIN_SIZE);
  grain.wrapS = grain.wrapT = grain.wrapR = THREE.RepeatWrapping;
  grain.magFilter = THREE.LinearFilter; grain.minFilter = THREE.LinearMipmapLinearFilter; grain.generateMipmaps = grain.needsUpdate = true;
  const reel = film(THREE, renderer, shared), sheets = stuff(THREE, renderer, small ? 512 : 1024);

  // One along each row of gates, a spur to each gate.
  function lanesOf(all) {
    const lane = (from, to) => ({ ridge: Array.from({ length: 12 }, (_, i) => { const x = mix(from[0], to[0], i / 11), z = mix(from[1], to[1], i / 11); return [x, z, high(x, z)]; }) });
    const out = [], rows = Map.groupBy ? Map.groupBy(all, (n) => Math.round(n.ox)) : all.reduce((m, n) => m.set(Math.round(n.ox), [...(m.get(Math.round(n.ox)) || []), n]), new Map()), south = plain.z1 + 0.8, heads = [];
    for (const row of rows.values()) {
      const x = row[0].ox - 3.1, first = Math.min(...row.map((n) => n.at(0, n.gate[1])[1])) - 1.5; heads.push(x);
      out.push(lane([x, first], [x, south])); for (const n of row) { const z = n.at(0, n.gate[1] + BESIDE)[1]; out.push(lane([x, z], [n.ox - 1, z])); }
    }
    out.push(heads.length > 1 ? lane([Math.min(...heads), south], [Math.max(...heads), south]) : lane([heads[0], south], [heads[0] - 0.4, south + 4]));
    return out;
  }
  // The program itself comes in from outside: the first function has a piece of track before its gate.
  function entered(s, start) { const net = s.nets[start]; net.tracks.push({ kind: "main", pts: [[-8, net.gate[1]], net.gate] }); return s; }
  // ---- what the networks do to the ground: one picture for each state of the program
  const laidWide = WIDE + 24, settles = versions.map((v) => entered(v === versions.at(-1) ? settled : settle(v.tree.functions), v.given.start)), nets_ = settles.map((s) => Object.values(s.nets));
  const lanes = lanesOf(all), beds = nets_.map((n) => laying(THREE, n, lanes, laidWide, small || HAND, SCALE));
  Object.assign(shared, { laid: { value: beds[0] }, laidWide: { value: laidWide }, gravelMap: sheets.gravel });
  const free_ = (x, z, d) => x < plain.x0 - d || x > plain.x1 + d || z < plain.z0 - d || z > plain.z1 + d;
  const spots = spotsOf(field, program.trees[small ? 0 : 1]).filter(([x, , z]) => free_(x, z, 2.5));
  const woods = forest(THREE, renderer, shared, LIT, spots, small), shade = sunlight(THREE, renderer, shared, map, field, shape.light, spots);
  const ground = new THREE.Mesh(mesh(THREE, shape), new THREE.ShaderMaterial({ uniforms: { ...shared, snowLine: { value: 10.5 + top }, grain: { value: grain }, rockMap: sheets.rock, turfMap: sheets.turf, snowMap: sheets.snow }, vertexShader: GROUND_VERTEX, fragmentShader: GROUND_FRAGMENT }));
  ground.frustumCulled = false;
  if (decks.length) {
    const { half, n, step } = field, own = new THREE.Mesh(terraces(THREE, decks, (x, z) => { const k = Math.round((z + half) / step) * n + Math.round((x + half) / step); return [shape.light[k * 2], shape.light[k * 2 + 1]]; }), ground.material);
    own.frustumCulled = false; ground.add(own);
  }
  const plants = meadow(THREE, shared, LIT, { value: grain }, sheets.rock, small, 10.5 + top);
  const sky = new THREE.Mesh(new THREE.SphereGeometry(1, 32, 20), new THREE.ShaderMaterial({ uniforms: shared, vertexShader: SKY_VERTEX, fragmentShader: SKY_FRAGMENT, side: THREE.BackSide, depthWrite: false }));
  sky.frustumCulled = false; sky.renderOrder = 9;
  bar(0.6); await breath();

  const coat = { hairs: { value: hairTexture(THREE) }, pixel: { value: 0.002 } };
  const { things, make } = landmarks(THREE, map, field, shared, LIT), { kit } = bridges(THREE, map, field, shared, LIT);
  const forms = shapes(THREE), props = new THREE.Group();
  // ---- which rainbow a result rides back on, and how far its triangles have turned
  const turned = { value: V(1e4, 1e4, 0) }, drift = { value: 0 };
  const point_ = (dt) => { const on = live_() && run.riding, k = turned.value; if (!calm) drift.value += dt * 0.55; if (on && (k.z <= 0 || k.x === on.id)) k.set(on.id, on.flat, calm ? 1 : Math.min(1, k.z + dt * 1.4)); else k.z = calm ? 0 : Math.max(0, k.z - dt * 1.4); if (k.z <= 0 && !on) k.set(1e4, 1e4, 0); };
  const live_ = () => !stuck && (!story || story.runs);
  // ---- the networks and their machines
  const LIFT = 0.12;
  const heap = ballast(THREE, shared, sheets, LIT);
  function build({ land, tree, contracts, checks, given, kinds = [], more, walk }, settled) {
    const { nets } = settled, all = Object.values(nets), entry = nets[given.start], group = new THREE.Group(); props.add(group);
    const works = plant(THREE, { make, forms, settled, contracts, checks, small, ballast: heap, rows: tallies(land, checks, kinds, more) }); group.add(works.group);
    // ---- the calls: from each bridgehead a rainbow to the gate of the called one
    const strip = kit.lists(), bows = new Map(), landed = new Map(), carpets = new Map();
    for (const slot of works.slots) if (slot.is === "bow") {
      const name = slot.node.kids[0].name, to = nets[name], n = landed.get(name) || 0; landed.set(name, n + 1);
      const [x, z] = slot.net.at(slot.x, slot.z), [X, Z] = to.at(FENCE - 3.2, to.gate[1]), foot = { x: X, y: FLOOR + to.y(to.gate[1]) + 0.01 + LIFT, z: Z };
      if (!carpets.has(name)) carpets.set(name, { id: -1 - carpets.size, line: kit.carpet(foot, to.at(GATE, 0)[0], LIFT, strip, -1 - carpets.size) });
      const flat = carpets.get(name);
      bows.set(slot, { line: [...kit.rainbow({ x, z }, foot, strip, n, bows.size), ...flat.line.slice(1)], to, name, id: bows.size, flat: flat.id });
    }
    if (bows.size) {
      const bow = kit.band(strip);
      // The bows are there, but quiet: what rides over them must be seen.
      bow.material = new THREE.ShaderMaterial({ uniforms: { ...shared, turned, drift }, transparent: true, depthWrite: false, side: THREE.DoubleSide, vertexShader: bow.material.vertexShader.replace("push*(1.+far*1.1)", "push*(.6+far*.5)"), fragmentShader: bow.material.fragmentShader.replace("min(a,.95)*", "min(a,.95)*.5*").replace("c=c*(.62", "c=c*(.75") });
      bow.renderOrder = 2; group.add(bow);
    }
    const run = play({ THREE, make, kit, forms, works, nets, tree, given, bows, high }), { claim } = run; group.add(run.group);
    return { group, settled, nets, all, entry, works, run, claim, stuck: claim && !claim.holds, tour: checking({ walk, THREE, works, entry, FLOOR, lift, SCALE, claim, south: plain.z1 + 0.8 }), codes: new Map(land.nodes.map((n) => [n.id, n])) };
  }
  const made = [];
  for (const v of versions) { made.push(build(v, settles[made.length])); bar(0.6 + 0.2 * made.length / versions.length); await breath(); }
  let works, run, claim, stuck, tour, codes, shows = -1;
  const swap = (v) => { if (v === shows) return; made.forEach((m, i) => { m.group.visible = i === v; }); shared.laid.value = beds[v]; ({ nets, all, entry, works, run, claim, stuck, tour, codes } = made[v]); tally(works.screens.sum()); shows = v; };
  swap(0);
  // ---- the footpaths, where only Nik walks
  const paths = trails({ ...map, order: lanes }, field, sheets);

  // ---- what is not proved keeps a guard: the nearest boxes are manned
  const men = [];
  const guards = Math.max(...made.map((m) => m.works.open.length));
  if (guards) { const { marmots } = await import("./marmot.js"), marmot = marmots(THREE, shared, LIT, coat, make); for (let i = 0; i < Math.min(3, guards); i++) { const man = marmot(); man.whole.scale.setScalar(0.62); props.add(man.whole); men.push(man); } }
  const manned = () => { const list = works.open.map((s) => { const [x, z] = s.net.at(s.x - s.w / 2 + 0.3, s.z - 0.55); return { x, z, d: (x - at.target.x) ** 2 + (z - at.target.z) ** 2 }; }).sort((a, b) => a.d - b.d); men.forEach((m, i) => { m.idle = !list[i]; if (list[i]) m.whole.position.set(list[i].x, FLOOR + lift(list[i].x, list[i].z) + 0.03, list[i].z); }); };
  // ---- those who wait for their chapters
  const waiting = [];
  if (program.beings) {
    const { cast } = await import("../cast.js"), some = cast(THREE);
    const wait = (name, x, z, s, pose, to) => { const one = some[name], g = one.group; g.position.set(x, high(x, z), z); g.scale.setScalar(s); g.rotation.y = to; g.userData.casts = true; props.add(g); one.pose(pose, 0, 0); waiting.push([one, pose]); };
    const { ox, h } = entry, w = entry.w * SCALE, z = entry.oz + h * SCALE;
    wait("tablet", ox + w * 0.35, z + 4.5, 1.5, "reading", 0.2); wait("crab", ox + w * 0.55, z + 4.2, 1.5, "draw", 0); wait("dragon", ox + w * 0.75, z + 5, 1.6, "sleep", -0.4); wait("egg", ox + w * 0.9, z + 4.2, 1.5, "glow", 0);
  }
  bar(0.85); await breath();

  scene.add(sky, ground, woods.group, plants.group, paths, ...things, props);
  scene.traverse(({ material }) => { if (material?.isMeshStandardMaterial) aired(material, shared); });
  const hemi = new THREE.HemisphereLight(0xffffff, 0xffffff, 2), sun = new THREE.DirectionalLight(0xffffff, 2);
  sun.position.copy(toSun); scene.add(hemi, sun);
  const nik = await wake(await model, scene, SIZE);
  shared.reached.value.set(map.order.length, 0, 0); shared.since.value.setScalar(9); shared.hazeFar.value = clearTo(200);
  bar(0.95);

  let whole_ = null;
  function dress() {
    const look = isDark() ? NIGHT : DAY;
    for (const key in look) if (shared[key]?.value?.isColor) shared[key].value.setHex(look[key]);
    shared.sunColour.value.multiplyScalar(look.power); shared.skyLight.value.multiplyScalar(look.open);
    reel.exposure.value = look.exposure; shared.stars.value = look.stars;
    for (const [hemi, sun] of whole_ ? [[whole_.hemi, whole_.sun]] : []) { hemi.color.setHex(look.sky); hemi.groundColor.setHex(look.earth); hemi.intensity = look.hemi * look.open; sun.color.setHex(look.sunColour); sun.intensity = look.power * Math.PI; }
    hemi.color.setHex(look.sky); hemi.groundColor.setHex(look.earth); hemi.intensity = look.hemi * look.open; sun.color.setHex(look.sunColour); sun.intensity = look.power * Math.PI;
  }
  new MutationObserver(dress).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });

  // ---- the whole program, of which this land is one file
  if (program.whole) {
    const { range } = await import("./range.js"), white = new THREE.WebGLRenderTarget(2, 2, { depthBuffer: false }), was = renderer.getClearColor(new THREE.Color()), much = renderer.getClearAlpha();
    renderer.setRenderTarget(white); renderer.setClearColor(0xffffff, 1); renderer.clear(); renderer.setRenderTarget(null); renderer.setClearColor(was, much);
    const open_ = { ...shared, hillMap: { value: white.texture }, castAt: { value: new THREE.Matrix4().makeTranslation(9, 9, 9) }, nik: { value: V(0, -99, 0) } };
    whole_ = range(THREE, { shared, sheets, data: program.outline, small: small || HAND, inside: program.inside, wood: (spots) => forest(THREE, renderer, open_, LIT, spots, small) });
    const air = sky.clone(); whole_.scene.add(air); whole_.sun.position.copy(toSun).normalize().multiplyScalar(420);
    whole_.scene.traverse(({ material }) => { if (material?.isMeshStandardMaterial && !material.onBeforeCompile.length) aired(material, shared); });
    shade.draw(scene, V());
    renderer.shadowMap.enabled = true; renderer.shadowMap.type = 1; renderer.shadowMap.autoUpdate = false; renderer.shadowMap.needsUpdate = true;
    await breath();
  }

  dress();

  // ---- the places to look from
  const tall = () => canvas.clientWidth < canvas.clientHeight, wideBy = () => (tall() ? 1.45 : 1);
  // So far off that a field of this size is in the picture.
  const frameOf = (w, d, pitch) => { const f = 2 * Math.tan((camera.fov * Math.PI) / 360), r = canvas.clientWidth / Math.max(1, canvas.clientHeight); return Math.max(w / (f * r), (d * Math.sin(pitch) + 2) / f) + (d / 2) * Math.cos(pitch); };
  const midst = (n) => { const [x, z] = n.at((n.w - 2) / 2, n.h / 2); return V(x, FLOOR + lift(x, z), z); };
  const SLOPE = 0.62, one = all.length === 1, whole = () => ({ target: midst(entry).add(V(tall() ? 1.5 : 0, 0.4, 0)), dist: frameOf((entry.w * SCALE + 4.6) * (tall() ? 0.95 : 1), entry.h * SCALE + 3, 0.5), yaw: tall() ? 0.5 : -0.24, pitch: tall() ? 0.5 : 0.42 });
  // The whole hillside, from its foot to its summit, as large as the window allows.
  const hillside = (pitch) => {
    const up = Math.tan((camera.fov * Math.PI) / 360) * 0.92, side = up * canvas.clientWidth / Math.max(1, canvas.clientHeight), s = Math.sin(pitch), c = Math.cos(pitch), half = (plain.x1 - plain.x0) / 2 + 1, z = (plain.z0 + plain.z1) / 2;
    // How far a corner is to the side, up and towards the camera, seen from the middle.
    const ends = [[half, 0, plain.z1 - z], [half, top + 3, plain.z0 - z]].map(([x, y, d]) => [x, y * c - d * s, y * s + d * c]);
    let dist = 0, lift_ = 0;
    for (let i = 0; i < 12; i++) { dist = Math.max(...ends.map(([x, y, d]) => d + Math.max(x / side, Math.abs(y - lift_) / up))); lift_ += ends.reduce((sum, [, y, d]) => sum + (y - lift_) / (dist - d), 0) * dist / 2; }
    return { target: V((plain.x0 + plain.x1) / 2, lift_ * c, z - lift_ * s), dist, yaw: 0, pitch };
  };
  const VIEWS = {
    ...(whole_ && { all: { look: () => { const up = tall(), { wide, deep } = whole_; return { target: V(0, 0, 0), dist: frameOf(up ? deep : wide, up ? wide : deep, 0.75) * 0.89, yaw: up ? Math.PI / 2 : 0, pitch: 0.75 }; } } }),
    world: { look: () => one ? whole() : all.length < 5 ? { target: V((plain.x0 + plain.x1) / 2, 0, (plain.z0 + plain.z1) / 2 + (tall() ? 1 : 0.6)), dist: frameOf(plain.x1 - plain.x0 - (tall() ? 4 : 2), plain.z1 - plain.z0 + (tall() ? 4 : 0), 0.82), yaw: tall() ? 0 : -0.1, pitch: 0.82 } : hillside(tall() ? 0.5 : 0.42) },
    gate: { look: () => { if (claim) { const a = claim.yard.x - 1.1, b = claim.slot.x + 1.4, [x, z] = claim.net.at((a + b) / 2, claim.yard.z - 0.7); return { target: V(x, FLOOR + 0.45, z), dist: frameOf((b - a) * SCALE * (tall() ? 0.68 : 0.9), 1, 0.5), yaw: tall() ? -0.72 : 0.1, pitch: tall() ? 0.55 : 0.5 }; } const net = tour.gate, [x, z] = net.at(tall() ? -0.6 : 1, net.gate[1]); return { target: V(x, FLOOR + lift(x, z) + 0.6, z), dist: 7.5 * wideBy(), yaw: 0.3, pitch: 0.42 }; } },
    machines: { look: () => one ? whole() : ({ target: tour.eye.clone(), dist: 6.6 * wideBy(), yaw: 0.12, pitch: SLOPE }) },
    run: { look: () => one ? whole() : ({ target: at.target.clone(), dist: at.dist, yaw: at.yaw, pitch: at.pitch }) },
  };
  let saying = "", saidAt = -9, now = 0;
  // A sentence stands long enough to be read, however fast the machines work.
  const say = (line, must) => { if (!line || line === saying || (!must && now - saidAt < 2)) return; saying = line; saidAt = now; $("say").textContent = line; };
  let shows_ = false, view = "world", follow = false, flight = null, hop = null, first = true;
  const at = {}, eye = V(), body = { p: V(), heading: 0, bounds: 0, go: 0 }; let story = null;
  Object.assign(at, VIEWS.world.look());
  const seen = (s, out) => out.set(s.target.x + Math.sin(s.yaw) * Math.cos(s.pitch) * s.dist, s.target.y + Math.sin(s.pitch) * s.dist, s.target.z + Math.cos(s.yaw) * Math.cos(s.pitch) * s.dist);
  // In the air he flies in front of the camera, a little to the right.
  const aloft = (out) => { const e = camera.matrixWorld.elements, w = tall() ? 1.6 : all.length > 1 && all.length < 5 ? 4.6 : -4.2; return out.copy(camera.position).addScaledVector(tmp.set(-e[8], -e[9], -e[10]), 15).addScaledVector(tmp.set(e[0], e[1], e[2]), w).addScaledVector(tmp.set(e[4], e[5], e[6]), tall() ? -2 : -3.1); };
  // From the whole program into the one file, and out again: down to its
  // mountain, and there one picture gives way to the other.
  let after = null;
  const beside_ = () => { const h = whole_.home; return { target: V(h.x, h.high * 0.6, h.z), dist: 14, yaw: at.yaw, pitch: 0.5 }; };
  function fade(then) { if (calm) return then(); canvas.style.transition = "opacity .28s"; canvas.style.opacity = 0; setTimeout(() => { then(); canvas.style.opacity = 1; }, 290); }
  function cross(name) {
    if (after) { after = name; return; }
    if (name === "all") { fade(() => { go("all", true); const to = { ...at, target: at.target.clone() }; Object.assign(at, beside_(), { yaw: to.yaw }); fly(to, true, 4); }); return; }
    after = name; fly(beside_(), true, 3.4);
  }
  function go(name, jump = calm) {
    if (whole_ && !jump && (name === "all") !== (view === "all")) return cross(name);
    if (whole_) { (name === "all" ? whole_.scene : scene).add(nik.body); after = null; if (name === "all" || view === "all") hop = null; }
    const to = VIEWS[name].look();
    section.querySelectorAll("[data-view]").forEach((b) => b.setAttribute("aria-pressed", b.dataset.view === name));
    $("from").hidden = true; $("code").hidden = true; if (tried) tries(null);
    { const more = !one && (name === "machines" || (name === "gate" && !claim && all.length > 1)); for (const [b, word] of [[$("prev"), "Previous"], [$("next"), "Next"]]) { b.hidden = !more; b.setAttribute("aria-label", `${word} ${name === "gate" ? "gate" : "machine"}`); } }
    mine.dist = 1; mine.yaw = mine.pitch = 0;
    const was = view; view = name; follow = name === "run" && !one; flight = null; hold = null;
    if (name !== was) { if ((name === "machines" && !(shows_ && tour.done)) || name === "gate" && !shows_) tour.begin(); if (name === "gate") tour.step(0, true); if (one && name === "run") run.again(); }
    if (name === "machines") Object.assign(to, VIEWS.machines.look());
    if (jump) { if (follow) chase(0, true); else Object.assign(at, to); hop = null; return; }
    fly(to, !follow, name === "gate" ? 2.8 : 5.5);
  }
  function fly(to, moves = true, most = 5.5) {
    hop = { from: body.p.clone(), t: 0, last: 1 };
    const from = { ...at, target: at.target.clone() }, long = Math.hypot(from.target.distanceTo(to.target), Math.abs(Math.log(to.dist / from.dist)) * 30);
    hop.last = clamp(1.6 + long * 0.045, 2, most);
    if (moves) flight = { from, to, t: 0, last: hop.last };
  }
  // The camera goes with what runs: its target is that thing plus a distance
  // that only ever changes softly.
  // Whoever zooms or turns on the way keeps that distance and that side.
  let hold = null;
  const mine = { dist: 1, yaw: 0, pitch: 0 };
  const focus = V(), was = V(), tmp = V(), tmp2 = V(), tmp3 = V(), q = new THREE.Quaternion();
  function chase(dt, jump = false) {
    const s = run.shot(focus); if (top) { s.dist *= 1.5; s.pitch *= 0.8; } s.dist = clamp(s.dist * wideBy() * mine.dist, 2, MOST); s.yaw += mine.yaw; s.pitch = clamp(s.pitch + mine.pitch, 0.03, 1.5);
    if (!hold || jump) { hold = { off: at.target.clone().sub(focus), v: V(), dist: 0, yaw: 0, pitch: 0 }; if (jump) { hold.off.set(0, 0, 0); Object.assign(at, { dist: s.dist, yaw: s.yaw, pitch: s.pitch }); } }
    else if (focus.distanceTo(was) > 1.2) hold.off.add(was).sub(focus);
    was.copy(focus);
    for (let left = dt; left > 0; left -= 0.02) {
      const h = Math.min(left, 0.02), w = 1.7, soft = (x, v, to) => (w * w * (to - x) - 2 * w * v) * h;
      for (const c of ["x", "y", "z"]) { hold.v[c] += soft(hold.off[c], hold.v[c], 0); hold.off[c] += hold.v[c] * h; }
      hold.dist += soft(at.dist, hold.dist, s.dist); at.dist += hold.dist * h;
      hold.yaw += (w * w * turn(at.yaw, s.yaw) - 2 * w * hold.yaw) * h; at.yaw += hold.yaw * h;
      hold.pitch += soft(at.pitch, hold.pitch, s.pitch); at.pitch += hold.pitch * h;
    }
    at.target.copy(focus).add(hold.off);
  }
  let pose = "";
  const wear = (name) => { if (pose !== name) { for (const k in nik.poses) nik.poses[k].visible = k === name; pose = name; } };
  function moveNik(dt) {
    const b = nik.body; b.rotation.order = "YXZ";
    const want = tmp3; let turnTo = body.heading, looks = null, fly = false, speed = 0;
    const from = story?.nik ?? (view === "run" ? run.nik : (view === "world" && !one) || view === "all" ? null : tour.nik);
    // While a machine is tried he looks on from beside it, clear of the card.
    const aside = run.trial && view === "machines" && from ? run.trial.slot : null;
    if (!from) { aloft(want); fly = true; turnTo = at.yaw + Math.PI - 0.35; }
    else {
      want.copy(from.p); if (aside) { const [x, z] = aside.net.at(aside.x, aside.z); want.set(x + (tall() ? 0.95 : 1.75), 0, z + (tall() ? 0.5 : 0.85)); } want.y = Math.max(high(want.x, want.z), FLOOR + 0.02) + (from.air || 0) * 1.3; if (from.air > 0.1) fly = true;
      const d = Math.hypot(want.x - body.p.x, want.z - body.p.z);
      if (!hop && dt && d > 0.004) { speed = Math.min(d / dt, 6); turnTo = Math.atan2(want.x - body.p.x, want.z - body.p.z); }
      looks = speed > 0.25 ? null : from.looks; if (speed <= 0.25) speed = 0;
    }
    if (looks) {
      // He sits side on to the eye, so one sees his face, and turns his head to the thing.
      const to = Math.atan2(looks.x - want.x, looks.z - want.z), lens = Math.atan2(camera.position.x - want.x, camera.position.z - want.z), off = turn(lens, to);
      turnTo = lens + clamp(off, -1.0, 1.0);
    }
    if (hop) {
      hop.t = Math.min(1, hop.t + dt / hop.last);
      const k = ease(hop.t), far_ = hop.from.distanceTo(want), p = hop.from.clone().lerp(want, k); p.y += Math.sin(k * Math.PI) * Math.min(10, far_ * 0.14); p.y = Math.max(p.y, high(p.x, p.z));
      if (far_ > 1.5 && k < 0.985) fly = true; tmp.subVectors(p, body.p); if (fly && tmp.lengthSq() > 1e-5) turnTo = Math.atan2(tmp.x, tmp.z);
      want.copy(p); if (hop.t >= 1) hop = null;
    }
    const gone = want.distanceTo(body.p); body.p.copy(want);
    body.heading += turn(body.heading, turnTo) * (dt && !first ? 1 - Math.exp(-dt * 7) : 1);
    b.position.copy(body.p); b.position.y += FEET;
    if (fly) {
      wear("glide"); nik.move("glide", dt || 0.016);
      b.rotation.set(0.35, body.heading, Math.sin(now * 0.9) * 0.05); nik.poses.glide.rotation.x = 0.35; nik.bend("glide_neck", "x", -0.35); nik.bend("glide_head", "x", -0.6);
    } else if (speed) {
      wear("run"); const size = clamp(speed / 2.2, 0.45, 1); body.bounds += gone / SIZE / (BOUND * size); body.go = mix(body.go, 1, 1 - Math.exp(-dt * 8));
      bound(nik, body.bounds, body.go, size, now); b.rotation.set(0, body.heading, 0);
    } else {
      body.go = 0; wear("sit"); nik.move("sit", dt || 0.016); b.rotation.set(0, body.heading, 0);
      const goal = looks ?? camera.position, side = turn(body.heading, Math.atan2(goal.x - body.p.x, goal.z - body.p.z)), rise = Math.atan2(goal.y - body.p.y - 1, Math.hypot(goal.x - body.p.x, goal.z - body.p.z));
      nik.bend("sit_head", "y", clamp(side, -0.8, 0.8)); nik.bend("sit_head", "x", -clamp(rise, -0.4, 0.75) * 0.8);
      // Startled he leans back, his head goes up and his eyes stay open.
      const jolt = from?.startled ? 1 : 0; if (jolt || body.jolt) { body.jolt = jolt; nik.bend("sit_spine", "x", -0.4 * jolt); nik.bend("sit_neck", "x", -0.3 * jolt); }
      b.updateMatrixWorld(true);
      for (const { eye: e, pose: owner } of nik.eyes) if (owner === "sit") { e.getWorldQuaternion(q).invert(); e.getWorldPosition(tmp); tmp.subVectors(goal, tmp).normalize().applyQuaternion(q); if (tmp.z < 0.8) { const w = Math.hypot(tmp.x, tmp.y) || 1; tmp.set(tmp.x / w * 0.6, tmp.y / w * 0.6, 0.8); } e.material.uniforms.gaze.value.copy(tmp); e.material.uniforms.closed.value = !jolt && (now % 4.3) > 4.12 ? 1 : 0; }
    }
    first = false; shared.nik.value.set(b.position.x, b.position.y - FEET, b.position.z);
    b.updateMatrixWorld(true);
  }

  // ---- names over the fields
  const names = one ? [] : all.map((n) => { const e = document.createElement("span"); e.textContent = n.name; $("names").append(e); const p = midst(n); p.y += 2.5; return { e, p, w: 0, h: 0, much: n.w * n.h }; }).sort((a, b) => b.much - a.much);
  const NEAR = 34;
  function nameThem() {
    const w = canvas.clientWidth, h = canvas.clientHeight, put = [];
    if (view !== "world") { for (const n of names) n.e.style.opacity = 0; return; }
    // Only those one stands before: from afar they would hide the land.
    for (const n of names) n.far = n.p.distanceTo(camera.position);
    for (const n of names) {
      if (n.far > NEAR || put.length > 5) { n.e.style.opacity = 0; continue; }
      tmp.copy(n.p).project(camera); n.w ||= n.e.offsetWidth; n.h ||= n.e.offsetHeight;
      const x = (tmp.x + 1) * w / 2, y = (1 - tmp.y) * h / 2, box = [x - n.w / 2 - 3, y - n.h - 2, x + n.w / 2 + 3, y + 2];
      const ok = tmp.z < 1 && box[0] > 4 && box[2] < w - 4 && box[1] > 4 && box[3] < h - 4 && put.every((p) => box[2] < p[0] || box[0] > p[2] || box[3] < p[1] || box[1] > p[3]);
      if (ok) { put.push(box); n.e.style.transform = `translate(${Math.round(x - n.w / 2)}px,${Math.round(y - n.h)}px)`; }
      n.e.style.opacity = ok ? 1 : 0;
    }
  }

  // ---- size
  let ratio = Math.min(devicePixelRatio || 1, HAND ? 1.75 : 2);
  if (ask.has("ratio")) ratio = +ask.get("ratio");
  function fit() {
    const w = canvas.clientWidth, h = canvas.clientHeight; if (!w || !h) return;
    renderer.setPixelRatio(ratio); renderer.setSize(w, h, false); reel.size(Math.round(w * ratio), Math.round(h * ratio));
    camera.aspect = w / h; camera.fov = w < h ? 46 : 38; camera.updateProjectionMatrix(); sizes.value = (h * ratio) / (2 * Math.tan((camera.fov * Math.PI) / 360));
    for (const n of names) n.w = n.h = 0;
  }
  let share = HAND ? program.grass ?? 0.6 : 1;
  // From afar fewer layers of fur look the same.
  let combed = 0, thick = 0;
  const comb = (layers = thick) => { thick = layers; const n = Math.round(layers * Math.min(1, Math.max(0.4, 9 / camera.position.distanceTo(nik.body.position)))); if (Math.abs(n - combed) > 1 || n === thick && n !== combed) nik.comb(combed = n); };
  plants.thin(share); comb(HAND && program.grass ? 14 : Math.round(mix(14, SHELLS, share)));
  const steps = [() => { ratio = Math.min(ratio, 1.5); }, () => { plants.thin(Math.min(0.3, share * 0.7)); comb(16); }, () => { reel.rich = false; }, () => { ratio = Math.min(ratio, 1); }, () => { ratio = 0.75; }];
  let first_ = true;
  new ResizeObserver(() => { fit(); if (!first_) frame(0); first_ = false; if (!flight && !touched && view !== "run") Object.assign(at, VIEWS[view].look()); }).observe(canvas);
  fit();

  // The running program and the eye that follows it go at one fixed pace.
  const PACE = program.pace ?? 4.5, GOES = Math.ceil(PACE), EACH = PACE / GOES;
  let rested = 0, idle = 0, ran = 0;
  const LASTS = { all: 11, world: 9, gate: 6, machines: 70, run: 100 };
  // The whole program, seen from the air.
  function drawAll(dt) {
    if (shows_ && !flight && !after && (rested += dt) > LASTS.all) { rested = 0; go("world"); }
    seen(at, eye); eye.y = Math.max(eye.y, whole_.high(eye.x, eye.z) + 1.2);
    camera.near = Math.max(0.3, Math.min(14, (at.dist - 12) * 0.2)); camera.far = 2600; camera.updateProjectionMatrix();
    camera.position.copy(eye); camera.lookAt(at.target); camera.updateMatrixWorld();
    say(program.whole, true); $("from").hidden = true; shared.rider.value.w = 0;
    moveNik(dt); { const pixel = ((2 * Math.tan((camera.fov * Math.PI) / 360)) / (canvas.clientHeight * renderer.getPixelRatio())) / SIZE; nik.pixel.value = coat.pixel.value = pixel; } comb();
    whole_.woods.sort(camera);
    reel.take(whole_.scene, camera, camera.position.distanceTo(nik.body.position));
    nameThem();
  }
  function frame(dt) {
    now += dt; shared.time.value = now;
    if (flight) {
      flight.t = Math.min(1, flight.t + dt / flight.last);
      const k = ease(flight.t), { from, to } = flight;
      at.target.lerpVectors(from.target, to.target, k); at.dist = Math.exp(mix(Math.log(from.dist), Math.log(to.dist), k)); at.yaw = from.yaw + turn(from.yaw, to.yaw) * k; at.pitch = mix(from.pitch, to.pitch, k);
      if (flight.t >= 1) flight = null;
    }
    if (after && after !== "…" && !flight) { const name = after; after = "…"; fade(() => { const to = name; after = null; go(to, true); if (!follow) { const end = { ...at, target: at.target.clone() }; at.dist *= 1.35; at.pitch = Math.min(1.2, at.pitch + 0.25); fly(end, true, 2); } }); }
    if (whole_ && view === "all") return drawAll(dt);
    // Seen alone, the one line first is looked at, then runs, then rests, in turn.
    if (one && view === "machines" && tour.round > 0 && !touched) go("run", false);
    if (one && view === "run" && run.rounds > 0 && !touched && (rested += dt) > 3) { rested = 0; go("machines", false); }
    // Whoever looked round by hand and lets go is taken along again.
    if (story && touched && !fingers.size && (idle += dt) > 40) { touched = false; idle = 0; story.auto = true; go(story.runs ? "run" : ["see", "end"].includes(story.phase) ? "world" : "gate"); }
    story?.step(dt);
    // As long as nobody steers, the page shows one after the other: the land, its gate, Nik on
    // the checker's way, and the program running.
    if (shows_ && !flight && !hop) {
      if ((rested += dt) > LASTS[view] || (view === "run" && run.rounds > ran)) { rested = 0; go({ world: "gate", gate: "machines", machines: "run", run: whole_ ? "all" : "world" }[view]); ran = run.rounds; }
    }
    const live = !stuck && (view === "run" || (view === "world" && !one));
    if (!stuck && (live || !one) && (!story || story.runs)) for (let i = 0; i < GOES; i++) { run.step(dt * EACH); if (follow) chase(dt * EACH); }
    if (run.trial && view === "machines") { run.step(dt * 1.25); $("what").textContent = run.line; offers(); }
    else if (view === "machines" || view === "gate") { if (!hop) tour.step(dt, view === "gate"); if (view === "machines" && !flight && !touched && !one) { const k = 1 - Math.exp(-dt * 2.2); at.target.lerp(tour.eye, k); } }
    seen(at, eye); eye.y = Math.max(eye.y, high(eye.x, eye.z) + 0.8); if (camera.far !== 900) { camera.far = 900; camera.updateProjectionMatrix(); }
    const close = Math.max(0.3, Math.min(14, (at.dist - 20) * 0.12)); if (Math.abs(close - camera.near) > 0.02) { camera.near = close; camera.updateProjectionMatrix(); }
    camera.position.copy(eye); camera.lookAt(at.target); camera.updateMatrixWorld();
    if (story?.line) say(story.line, true); else if (view === "world") say(program.world, true); else if (view === "run") { say(run.line); const where = run.from || (all.length < 5 ? run.frames().map((F) => F.net.name).join(" › ") : ""); $("from").textContent = where; $("from").hidden = one || !where; } else { say(tour.line, true); const where = view === "machines" ? tour.place : ""; if (where) $("from").textContent = where; $("from").hidden = !where; };
    const on = live && run.frames().at(-1); if (on) { on.trail.at(on.s, tmp); shared.rider.value.set(tmp.x, tmp.y + 0.3, tmp.z, 1); } else shared.rider.value.w = 0;
    { const close_ = clamp((34 - at.dist) / 12, 0, 1); shared.gaze.value.set(at.target.x, at.target.z, Math.max(2.5, at.dist * 0.5), close_); }
    if (live || (run.trial && view === "machines")) run.draw(); else run.rest(tour);
    for (const net of all) { const i = works.screens.find(net.name); if (i >= 0) works.screens.show(i, view === "machines" ? tour.seen(net) : null); }
    tally(works.screens.sum());
    works.moving.done(); moveNik(dt); point_(dt);
    const pixel = ((2 * Math.tan((camera.fov * Math.PI) / 360)) / (canvas.clientHeight * renderer.getPixelRatio())) / SIZE;
    nik.pixel.value = coat.pixel.value = pixel;
    if (men.length) manned();
    comb();
    for (const man of men) { const d = camera.position.distanceTo(man.whole.position); man.whole.visible = d < 60 && !man.idle; man.live(now, d); }
    for (const [one, name] of waiting) one.pose(name, name === "sleep" || name === "glow" ? now : 1, now);
    woods.sort(camera); plants.move(camera, high(camera.position.x, camera.position.z));
    shade.draw(scene, at.target);
    reel.take(scene, camera, camera.position.distanceTo(nik.body.position));
    nameThem();
  }

  // ---- moving freely
  let touched = false; const R = WIDE / 2 + 20, edge = () => (view === "all" ? whole_.wide * 0.6 : R);
  // Following the data, a finger turns around them and two bring them nearer.
  // Elsewhere it is as on a map: one finger moves over the land, two bring it nearer, turn and
  // tilt it. A mouse turns, and moves with the right button or Shift.
  const fingers = new Map();
  const free = (moves = false) => { idle = 0; if (follow && !moves) return; flight = null; follow = shows_ = false; touched = true; if (story) story.auto = false; };
  const pan = (dx, dy) => { const k = (at.dist * 2 * Math.tan((camera.fov * Math.PI) / 360)) / canvas.clientHeight, s = Math.sin(at.yaw), c = Math.cos(at.yaw); dy /= Math.max(0.4, Math.sin(at.pitch)); at.target.x = clamp(at.target.x - (dx * c + dy * s) * k, -edge(), edge()); at.target.z = clamp(at.target.z + (dx * s - dy * c) * k, -edge(), edge()); at.target.y = mix(at.target.y, high(at.target.x, at.target.z) + 1, top ? 0.4 : 0.12); };
  const spin = (dx, dy) => { const { yaw, pitch } = at; at.yaw -= dx * 0.005; at.pitch = clamp(at.pitch + dy * 0.004, 0.03, 1.5); if (follow) { mine.yaw += at.yaw - yaw; mine.pitch += at.pitch - pitch; } };
  const zoom = (k) => { const { dist } = at; at.dist = clamp(at.dist * k, 2, view === "all" ? whole_.wide * 2.6 : MOST); if (follow) mine.dist *= at.dist / dist; };
  canvas.addEventListener("pointerdown", (e) => { canvas.setPointerCapture(e.pointerId); fingers.set(e.pointerId, { x: e.clientX, y: e.clientY, sx: e.clientX, sy: e.clientY, pan: e.pointerType === "touch" || e.button === 2 || e.shiftKey }); });
  canvas.addEventListener("pointermove", (e) => {
    const f = fingers.get(e.pointerId); if (!f) return;
    const dx = e.clientX - f.x, dy = e.clientY - f.y;
    if (Math.hypot(e.clientX - f.sx, e.clientY - f.sy) < 5 && fingers.size < 2) return;
    const moves = fingers.size < 2 && f.pan && (!follow || e.pointerType !== "touch"); free(moves);
    if (fingers.size === 2) { const o = [...fingers.values()].find((x) => x !== f), was = Math.hypot(f.x - o.x, f.y - o.y), is = Math.hypot(e.clientX - o.x, e.clientY - o.y); zoom(was / Math.max(is, 1)); spin(-200 * turn(Math.atan2(f.y - o.y, f.x - o.x), Math.atan2(e.clientY - o.y, e.clientX - o.x)), dy / 2); }
    else if (moves) pan(dx, dy); else spin(dx, dy);
    f.x = e.clientX; f.y = e.clientY; f.far = true;
  });
  const ray = new THREE.Raycaster(), point = new THREE.Vector2();
  // What stands where one tapped: a file, and one of its functions.
  let chosen = null;
  function pointed(hit) {
    $("code").hidden = !hit; if (!hit) { whole_.mark(null); chosen = null; return; }
    const { hill, tower } = hit, again = chosen === hill, n = whole_.mark(hill), here = hill === whole_.home, many = (k, one) => `${k.toLocaleString("en")} ${one}${k === 1 ? "" : "s"}`; chosen = hill;
    if (again && here && !tower) return go("world");
    $("line").textContent = tower ? `fn ${tower.fn}` : hill.file.split("/").pop();
    $("what").textContent = tower ? `${many(tower.lines, "line")} in ${hill.file.split("/").pop()}, from line ${tower.line}. Its expressions are nested ${many(tower.storeys.length / 2, "level")} deep, so the tower has ${many(tower.storeys.length / 2, "storey")}.`
      : `${many(hill.lines, "line")}, ${many(hill.towers.length, "function")}. ${n.calls ? `It calls functions of ${many(n.calls, "other file")}${n.by ? `, and ${many(n.by, "file")} ${n.by === 1 ? "calls" : "call"} it: the paler rainbow${n.by === 1 ? "" : "s"}.` : "."}` : n.by ? `It needs no other file. ${many(n.by, "file")} ${n.by === 1 ? "calls" : "call"} it: the pale rainbow${n.by === 1 ? "" : "s"}.` : "It is called from outside this landscape, by the Rust part of the compiler or its grammar."}${here ? " Tap the mountain again to go inside." : ""}`;
    touched = true; shows_ = false; if (!again) fly({ target: V(hill.x, hill.high * 0.45, hill.z), dist: (hill.R * 3.4 + 9) * wideBy(), yaw: at.yaw, pitch: 0.55 }, true, 2.6);
  }
  function tap(x, y) {
    const r = canvas.getBoundingClientRect(); point.set(((x - r.left) / r.width) * 2 - 1, 1 - ((y - r.top) / r.height) * 2);
    ray.setFromCamera(point, camera);
    if (view === "all") return pointed(whole_.find(ray.ray));
    // Along the ray, as high as the machines are: the first one it meets.
    const { origin: o, direction: d } = ray.ray; let slot = null;
    for (let k = 0, over = 1; !slot && k < 600 && over > -0.05 && (d.y < 0 || o.y + d.y * k < FLOOR + top + 1); k += Math.max(0.1, (over - 1.6 * SCALE) * 0.5)) { const X = o.x + d.x * k, Z = o.z + d.z * k; over = o.y + d.y * k - FLOOR - lift(X, Z); if (over < 1.6 * SCALE) slot = works.find(X, Z); }
    $("code").hidden = !slot;
    if (slot) { visit(slot); card(slot, true); } else tries(null);
  }
  /** The card of a machine: what it is, its line if it was tapped, and the button that lets it work. */
  function card(slot, whole) {
    const told = tour.about(slot, landOf(slot)); $("line").textContent = whole ? landOf(slot).code || told.code : ""; $("line").hidden = !whole; $("what").textContent = told.text; $("code").hidden = false;
    tries(view === "machines" ? slot : null);
  }
  // One machine at work, with the values of the program or with others that the visitor sets.
  let tried = null, change = {}, turns = 0, drawn = "", away = null;
  function tries(slot) { run.leaves(); tried = slot; change = {}; turns = 0; drawn = ""; away = null; $("try").hidden = !slot || (story && !story.runs); if (slot) offers(); }
  function attempt() {
    const found = run.attempt(tried, change, turns) || (turns && run.attempt(tried, change, turns = 0));
    away = null; if (!found) away = [...new Set(tour.stops.map((s) => s.slot))].filter((s) => s.is === tried.is && s !== tried).find((s) => run.attempt(s)); if (away) run.leaves();
    if (found) { const [x, z] = tried.net.at(tried.x, tried.z); if (Math.hypot(at.target.x - x, at.target.z - z) > 1.2 || Math.abs(at.pitch - 0.72) > 0.3) fly({ target: V(x, FLOOR + lift(x, z) + 0.62, z), dist: 4.4 * wideBy(), yaw: 0.1, pitch: 0.72 }, true, 1.6); touched = true; shows_ = false; if (story) story.auto = false; } else $("what").textContent = Object.keys(change).length ? "With this value the program never gets here." : "None of the calls that run here comes by this machine.";
    drawn = ""; offers();
  }
  function offers() {
    const T_ = run.trial, state = T_ ? `${T_.done}|${(T_.asks || []).map((a) => String(a.value)).join()}` : away ? "away" : "still"; if (state === drawn) return; drawn = state;
    const box = $("try"), had = box.contains(document.activeElement) && document.activeElement.dataset.is, put = (word, is, act, label) => { const b = document.createElement("button"); b.type = "button"; b.textContent = word; b.dataset.is = is; if (label) b.setAttribute("aria-label", label); b.addEventListener("click", act); return b; };
    const parts = [];
    for (const a of T_?.asks || []) {
      const set = (v) => { change = { ...change, [a.key]: v }; attempt(); }, row = document.createElement("span"), said = document.createElement("b"); said.textContent = `${a.name}: ${a.value === true ? "yes" : a.value === false ? "no" : a.value}`;
      if (typeof a.value === "boolean") row.append(said, put(a.value ? "make it no" : "make it yes", a.key, () => set(!a.value)));
      else row.append(put("−", a.key + "-", () => set(run.other(a.value, -1)), `${a.name} smaller`), said, put("+", a.key + "+", () => set(run.other(a.value, 1)), `${a.name} larger`));
      parts.push(row);
    }
    if (away) { const to = away; parts.push(put("Go to one like it that runs", "go", () => { visit(to); card(to, false); attempt(); })); }
    else parts.push(put(T_ ? "Next values of the program" : "Let it work", "go", () => { if (run.trial) { turns++; change = {}; } attempt(); }));
    if (T_) parts.push(put("Again", "again", attempt));
    box.replaceChildren(...parts); if (had) [...box.querySelectorAll("button")].find((b) => b.dataset.is === had)?.focus();
  }
  // Nik goes to the machine that is tapped, or to the next one, and stays there.
  function visit(slot) {
    if (one || view === "run") return;
    const k = tour.stops.findIndex((s) => s.slot === slot);
    shows_ = touched = false; if (story) story.auto = false;
    if (view !== "machines") go("machines");
    if (k >= 0) { tour.stand(k, true); return fly(VIEWS.machines.look(), true, 3); }
    touched = true; const [x, z] = slot.net.at(slot.x, slot.z); fly({ ...VIEWS.machines.look(), target: V(x, FLOOR + lift(x, z) + 0.5, z) }, true, 3);
  }
  function turnTo(by) {
    shows_ = touched = false; if (story) story.auto = false;
    if (view === "gate") { const nets_ = all.filter((n) => n.gate); tour.gate = nets_[(nets_.indexOf(tour.gate) + by + nets_.length) % nets_.length]; tour.step(0, true); }
    else { const n = tour.stops.length; if (!n) return; tour.stand((tour.done + by + n) % n, true); }
    $("code").hidden = true; if (view === "machines" && tour.slot) card(tour.slot, false); const to = VIEWS[view].look(); if (calm) { Object.assign(at, to); flight = hop = null; frame(0); } else fly(to, true, 3);
  }
  $("prev").addEventListener("click", () => turnTo(-1)); $("next").addEventListener("click", () => turnTo(1));
  const landOf = (slot) => { let n = slot.node; while (n && !codes.get(n.id)?.code) n = slot.net.all.get(n.up); return codes.get(n?.id) ?? { code: "" }; };
  const up = (e) => { const f = fingers.get(e.pointerId); fingers.delete(e.pointerId); if (e.type === "pointerup" && f && !f.far && !fingers.size) tap(e.clientX, e.clientY); };
  canvas.addEventListener("pointerup", up); canvas.addEventListener("pointercancel", up); canvas.addEventListener("contextmenu", (e) => e.preventDefault());
  // The wheel scrolls the page, until the landscape has been clicked.
  canvas.addEventListener("pointerleave", (e) => { if (e.pointerType === "mouse") canvas.blur(); });
  canvas.addEventListener("wheel", (e) => { if (document.activeElement !== canvas && !e.ctrlKey) return; e.preventDefault(); free(); zoom(Math.exp(clamp(e.deltaY, -120, 120) * 0.0016)); }, { passive: false });
  canvas.addEventListener("keydown", (e) => {
    const k = { ArrowLeft: () => spin(-20, 0), ArrowRight: () => spin(20, 0), ArrowUp: () => (follow ? spin(0, 20) : pan(0, 40)), ArrowDown: () => (follow ? spin(0, -20) : pan(0, -40)), "+": () => zoom(0.85), "=": () => zoom(0.85), "-": () => zoom(1.18) }[e.key];
    if (k) { e.preventDefault(); free(); k(); }
  });
  for (const b of section.querySelectorAll("[data-view]")) b.addEventListener("click", () => {
    touched = shows_ = false; let to = b.dataset.view;
    if (story) { if (to === "run" || (to === "gate" && !story.runs)) { to = story.ask(); if (!to) return; } else story.auto = false; }
    go(to);
  });
  $("shut").addEventListener("click", () => { $("code").hidden = true; tries(null); });

  // For a picture of a later moment the program runs on without being drawn.
  const skip = (sec) => { if (stuck || (story && !story.runs)) return; for (let t = 0; t < sec; t += 1 / 30) { run.step(1 / 30); if (follow) chase(1 / 30); } };
  if (ask.has("t")) { view = "run"; skip(Math.max(0, +ask.get("t") - 6)); view = "world"; }
  if (ask.has("t") && one) { view = "run"; }
  go(VIEWS[ask.get("view")] ? ask.get("view") : one ? "machines" : whole_ ? "all" : "world", true);
  if (ask.has("t")) skip(Math.min(6, +ask.get("t")));
  if (ask.has("stop")) { tour.stand(+ask.get("stop")); Object.assign(at, VIEWS.machines.look()); }
  if (ask.has("rest")) for (let t = 0; t < +ask.get("rest"); t += 1 / 30) { tour.step(1 / 30, view === "gate"); moveNik(1 / 30); }
  if (ask.has("rest") && !one && view === "machines") at.target.copy(tour.eye);
  // Refused and put right, both are here: then the page tells how one becomes the other.
  if (made.length > 1 && claim && !claim.holds) {
    const screen = V(), stage = {
      go, swap, get view() { return view; }, get flying() { return !!(flight || hop); },
      hop: (last) => { hop = { from: body.p.clone(), t: 0, last }; },
      fly: (slot) => { const [x, z] = slot.net.at(slot.x - 0.3, slot.z); const to = { target: V(x, FLOOR + lift(x, z) + 0.5, z), dist: 6.2 * wideBy(), yaw: 0.12, pitch: 0.5 }; if (calm) Object.assign(at, to); else fly(to); },
      beside: (slot) => { const [x, z] = slot.net.at(slot.x - 1.15, slot.z + 1.9), [X, Z] = slot.net.at(slot.x, slot.z - 0.6); return { p: V(x, FLOOR + lift(x, z), z), looks: V(X, FLOOR + lift(X, Z) + 0.7, Z) }; },
      behind: () => { made[0].run.wrongAt(screen); const y = FLOOR + lift(screen.x, screen.z); return { p: V(screen.x + 0.55, y, screen.z + 0.05), looks: V(screen.x - 0.3, y + 0.5, screen.z - 0.2) }; },
      /** Where on the screen the flag lies when it is pushed so far. */
      spot: (k) => { const was = claim.k; claim.k = k; made[0].run.wrongAt(screen); claim.k = was; screen.project(camera); const w = canvas.clientWidth, h = canvas.clientHeight, x = (screen.x + 1) * w / 2, y = (1 - screen.y) * h / 2; return { x, y, on: screen.z < 1 && x > 0 && x < w && y > 0 && y < h }; },
    };
    story = telling({ made, stage, button: $("push"), calm, op: opName, shown }); $("push").hidden = true;
    if (!ask.has("view")) story.start(); else { story.auto = false; story.start(); }
  }
  else if (!one && !calm && !ask.has("view")) shows_ = true;
  frame(0); frame(0.02);
  let near_ = true; new IntersectionObserver(([e]) => { near_ = e.isIntersecting; }).observe(canvas);
  let last = 0, slow = 0, count = 0;
  const tick = (ms) => {
    if (ask.has("still")) return;
    requestAnimationFrame(tick);
    const dt = Math.min(0.05, (ms - last) / 1000);
    if (document.hidden || !near_) { last = ms; return; }
    if (count++ > 20 && !ask.has("ratio")) { slow = slow * 0.95 + (ms - last) * 0.05; if (slow > 34 && steps.length && count % 40 === 0) { steps.shift()(); fit(); slow = 20; } }
    last = ms; frame(calm && !flight && !hop && view !== "run" && !story ? 0 : dt);
  };
  requestAnimationFrame(tick);
  // For pictures: one frame of one place, at a moment that is given.
  window.world = { get whole() { return whole_; }, renderer, scene, swap, go: (name) => { touched = false; go(name, true); frame(0); frame(0.02); }, frame, at, camera, THREE, skip, body, get run() { return run; }, get works() { return works; }, get nets() { return nets; }, get tour() { return tour; }, get claim() { return claim; }, get view() { return view; }, story, info: () => renderer.info.render };
}
