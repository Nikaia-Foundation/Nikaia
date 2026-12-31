// Nik, the crab and the dragon on a winter evening by the fire.
import * as THREE from "../js/vendor/three-0.187.0.min.js";
import { EYE_FRAGMENT, EYE_VERTEX, FUR_VERTEX, furFragment, hairTexture } from "./nik-parts.js";
import { ball, clay, sheet, tube } from "./shapes.js";
import { BALLS, LIGHT, PLACE, ROOM_FRAGMENT, ROOM_VERTEX } from "./light.js";
import { cast } from "./cast.js";
import { plates } from "./plates.js";
import { Play } from "./acts.js";
import { CHANNELS, HA, players } from "./figures.js";
import { things } from "./things.js";
import { noises } from "./noises.js";

const { sin, cos, PI, min, max, sqrt, pow, hypot, exp } = Math, TAU = 2 * PI;
const SHELLS = 28, SIZE = 0.3;
const clamp = (x, a = 0, b = 1) => max(a, min(b, x));

// The bundle carries no class for a lamp in one place, but the renderer knows
// what to do with one.
class Lamp extends Object.getPrototypeOf(THREE.DirectionalLight) {
  constructor(color, power, at) {
    super(color, power);
    Object.assign(this, { isPointLight: true, type: "PointLight", distance: 0, decay: 1.7 });
    this.position.fromArray(at);
  }
}

// From eight in the evening of the last day of the year until one in the
// afternoon of the first, by the reader's own clock, there are fireworks
// behind the window; `?fireworks` shows them on any day.
const SHOW = new URLSearchParams(location.search).has("fireworks");
const newYear = (now = new Date()) => SHOW || (now.getMonth() === 11 && now.getDate() === 31 && now.getHours() >= 20) || (now.getMonth() === 0 && now.getDate() === 1 && now.getHours() < 13);

// Opens the evening in its section of the page: `room` is the evening itself,
// `hands` lets the reader turn it and tap the three.
export async function open(section) {
  const canvas = section.querySelector("canvas"), still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const s = await room(canvas, still), part = (name) => section.querySelector(`#nik-${name}`), go = part("go"), again = part("again"), sound = part("sound");
  hands(canvas, s);
  if (!still) {
    go.addEventListener("click", () => { s.running = !s.running; go.textContent = s.running ? "Pause" : "Go on"; });
    again.addEventListener("click", () => { s.begin("story"); if (!s.running) go.click(); });
    let loud = false;
    sound.addEventListener("click", async () => {
      sound.disabled = true;
      try { await s.sound(!loud); loud = !loud; sound.textContent = loud ? "Sound off" : "Sound on"; }
      catch (error) { console.error(error); sound.textContent = "Sound did not load, try again"; }
      sound.disabled = false;
    });
    part("tools").hidden = false;
  }
  return s;
}

function hands(canvas, s) {
  const at = (e) => { const b = canvas.getBoundingClientRect(); return { x: (e.clientX - b.left) / b.width * 2 - 1, y: 1 - (e.clientY - b.top) / b.height * 2 }; };
  const held = new Map();
  let moved = 0, gap = 0, next = 0;
  canvas.addEventListener("pointerdown", (e) => { canvas.setPointerCapture(e.pointerId); held.set(e.pointerId, e); if (held.size === 1) moved = 0; gap = 0; s.look(at(e)); });
  canvas.addEventListener("pointermove", (e) => {
    s.look(at(e));
    const was = held.get(e.pointerId);
    if (!was) return;
    held.set(e.pointerId, e);
    if (held.size === 2) {
      const [a, b] = [...held.values()], d = hypot(a.clientX - b.clientX, a.clientY - b.clientY);
      if (gap) s.zoom(gap / d);
      gap = d; moved = 99;
      return;
    }
    const dx = e.clientX - was.clientX, dy = e.clientY - was.clientY;
    moved += hypot(dx, dy);
    if (moved > 6) s.turn(dx * 0.0012, dy * 0.001);
  });
  const up = (e) => {
    if (held.delete(e.pointerId) && moved <= 6 && e.type === "pointerup") { const p = at(e), who = s.hit(p.x, p.y); if (who) s.touch(who); }
    gap = 0;
    if (e.pointerType !== "mouse") setTimeout(() => s.look(null), 1500);
  };
  canvas.addEventListener("pointerup", up);
  canvas.addEventListener("pointercancel", up);
  canvas.addEventListener("pointerleave", () => s.look(null));
  // The wheel scrolls the page; only two fingers on a touchpad come closer.
  canvas.addEventListener("wheel", (e) => { if (e.ctrlKey) { e.preventDefault(); s.zoom(exp(e.deltaY * 0.01)); } }, { passive: false });
  canvas.addEventListener("keydown", (e) => {
    const k = { ArrowLeft: [0.04, 0], ArrowRight: [-0.04, 0], ArrowUp: [0, 0.03], ArrowDown: [0, -0.03] }[e.key];
    if (k) s.turn(...k);
    else if (e.key === "+" || e.key === "-") s.zoom(e.key === "+" ? 0.9 : 1.1);
    else if (e.key === "Enter" || e.key === " ") s.touch(["nik", "crab", "dragon"][next++ % 3]);
    else return;
    e.preventDefault();
  });
}

export async function room(canvas, still = false) {
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "high-performance" });
  renderer.toneMapping = 4;
  renderer.toneMappingExposure = 1.12;
  const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(30, 1, 0.1, 160);
  const shared = { time: { value: 0 }, glow: { value: 1 }, tall: { value: 600 }, tint: { value: new THREE.Vector3(1, 0.93, 0.84) } };
  const json = (name) => fetch(new URL(name, import.meta.url)).then((a) => a.json()), [actions, scripts] = await Promise.all([json("./acts.json"), json("./evening.json")]);
  const model = await fetch(new URL("./nik.glb.gz", import.meta.url)).then((a) => new Response(a.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());

  // Round shapes that take light from the floor and from each other.
  const balls = Array.from({ length: BALLS }, () => new THREE.Vector4());
  const place = await plates(THREE, shared, balls);
  place.balls = balls;
  place.material = new THREE.ShaderMaterial({ uniforms: { ...shared, balls: { value: balls } }, vertexShader: ROOM_VERTEX, fragmentShader: ROOM_FRAGMENT, side: THREE.DoubleSide });
  scene.add(place.group);
  const fire = new Lamp(0xff7a2c, 24, PLACE.fire), tree = new Lamp(0xffb866, 7, PLACE.tree), key = new THREE.DirectionalLight(0xffd9a8, 1.45);
  key.position.set(-0.35, 0.8, 0.78);
  const flash = new Lamp(0xff9a40, 0, [0, 1, 1]);
  scene.add(flash, fire, tree, new Lamp(0x7fa8ff, 2.2, PLACE.window), key, new THREE.HemisphereLight(0xe8b98c, 0x8a4a26, 0.55));
  scene.environment = around(THREE);
  scene.environmentIntensity = 0.36;

  // Something of wool for each of them.
  const dress = (make) => { const c = clay(THREE); make(c); const m = new THREE.Mesh(c.done(), place.material); m.matrixAutoUpdate = false; m.frustumCulled = false; return m; };
  const hat = (c, r, tall, lean, color = 0xb5120f) => {
    const line = (u) => [lean * r * 2.1 * pow(u, 2.2), tall * (u - 0.42 * pow(u, 3.2)), -0.12 * r * u], end = line(1);
    c.add(tube(line, (u) => r * pow(1 - u * 0.86, 0.9) * (1 + 0.05 * sin(u * 22) * u), 26, 20), { color, kind: 3 });
    c.add(tube((u) => [cos(u * TAU) * r * 1.0, 0.0, sin(u * TAU) * r * 1.0], () => r * 0.23, 34, 12), { color: 0xfbf3e4, kind: 8 });
    c.add(ball(r * 0.33, 12), { at: end, color: 0xfbf3e4, kind: 8 });
  };

  // Nik.
  const gltf = await new THREE.GLTFLoader().setMeshoptDecoder(THREE.MeshoptDecoder).parseAsync(model, "");
  const root = gltf.scene.getObjectByName("sit"), body = new THREE.Group(), pixel = { value: 0.002 }, eyes = [], bones = {}, parts = [];
  root.position.set(0, 0, 0);
  body.add(root);
  body.scale.setScalar(SIZE);
  body.position.set(0.5, 2.5 * SIZE + 0.045, 0.95);
  body.rotation.y = -0.06;
  scene.add(body);
  root.traverse((p) => { if (p.isMesh) parts.push(p); else if (p.name) bones[p.name] = p; });
  for (const part of parts) {
    part.frustumCulled = false;
    if (part.name.endsWith("_fell")) {
      const g = new THREE.InstancedBufferGeometry();
      g.index = part.geometry.index;
      for (const [key, value] of Object.entries(part.geometry.attributes)) g.setAttribute(key, value);
      g.setAttribute("shell", new THREE.InstancedBufferAttribute(new Float32Array(SHELLS).map((_, i) => i / (SHELLS - 1)), 1));
      g.instanceCount = SHELLS;
      part.geometry = g;
      part.material = new THREE.ShaderMaterial({ transparent: true, depthWrite: true, vertexColors: true, uniforms: { ...shared, hairs: { value: hairTexture(THREE) }, pixel }, vertexShader: FUR_VERTEX, fragmentShader: furFragment(LIGHT).replace("#include <colorspace", "#include <tonemapping_fragment>\n#include <colorspace") });
      part.renderOrder = 2;
    } else if (part.name.includes("_auge")) {
      part.material = new THREE.ShaderMaterial({ uniforms: { gaze: { value: new THREE.Vector3(0, 0, 1) }, closed: { value: 0 }, joy: { value: 0 }, lid: { value: new THREE.Color("#b59272") }, tint: shared.tint }, vertexShader: EYE_VERTEX, fragmentShader: EYE_FRAGMENT });
      eyes.push({ eye: part, lid: bones[part.name.replace("_auge", "_lid")] });
    } else if (part.name.endsWith("_haut")) part.material = new THREE.MeshPhysicalMaterial({ vertexColors: true, roughness: 0.5, clearcoat: 0.35, clearcoatRoughness: 0.35, side: THREE.DoubleSide });
    else { const c = !!part.geometry.attributes.color; part.material = new THREE.MeshStandardMaterial({ vertexColors: c, color: c ? 0xffffff : 0x4a3b38, roughness: 0.6 }); }
  }
  const mixer = new THREE.AnimationMixer(root), clips = {};
  for (const clip of gltf.animations) if (clip.tracks[0].name.startsWith("sit")) clips[clip.name] = mixer.clipAction(clip);
  let playing = null;
  const play = (name) => { const a = clips[name]; if (a === playing) return; a.reset().setEffectiveWeight(1).play(); if (playing) playing.crossFadeTo(a, 0.4, false); playing = a; };
  body.updateMatrixWorld(true);
  const headRest = bones.sit_head.matrixWorld.clone().invert(), nikHat = dress((c) => hat(c, 0.235, 0.52, 0.72));
  const hatAt = new THREE.Matrix4().compose(new THREE.Vector3(0.5, 1.06, 0.93), new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(1, 0, 0), -0.12), new THREE.Vector3(1, 1, 1));
  scene.add(nikHat);

  // The crab and the dragon.
  const { crab, dragon } = cast(THREE), crew = [
    { of: crab, at: [2.0, 0.045, 1.32], turn: -0.34, size: 0.98, r: 0.44, h: 0.42 },
    { of: dragon, at: [-0.98, 0.045, 0.62], turn: 0.24, size: 1.02, r: 0.44, h: 0.5 },
  ];
  for (const c of crew) {
    c.of.group.position.fromArray(c.at);
    c.of.group.rotation.y = c.turn;
    c.of.group.scale.setScalar(c.size);
    c.of.rig.gaze = { x: 0, y: 0 };
    scene.add(c.of.group);
  }
  const follow = (who, bone, mesh) => { mesh.matrix = who.rig.list[who.rig.names.indexOf(bone)]; who.group.add(mesh); };
  follow(crab, "body", dress((c) => {
    const inner = clay(THREE); hat(inner, 0.15, 0.36, -0.8);
    const g = inner.done(), at = (name, n) => { const a = g.attributes[name].array, out = []; for (let i = 0; i < a.length; i += n) out.push([...a.slice(i, i + n)]); return out; };
    const p = at("position", 3), n = at("normal", 3), k = at("kind", 2), t = at("tone", 3);
    // One piece for each colour and stuff.
    const kinds = new Map(); k.forEach(([a], i) => { const id = a; if (!kinds.has(id)) kinds.set(id, i); });
    for (const [kind, first] of kinds) { const map = new Map(), s = { p: [], n: [], i: [] }; p.forEach((v, i) => { if (k[i][0] === kind) { map.set(i, map.size); s.p.push(...v); s.n.push(...n[i]); } }); for (const i of g.index.array) if (map.has(i)) s.i.push(map.get(i)); c.add(s, { at: [0, 0.665, 0.0], turn: [0.02, 0, 0.05], kind, color: new THREE.Color(...t[first]) }); }
  }));
  follow(dragon, "body", dress((c) => {
    const band = (u) => { const a = u * TAU; return [cos(a) * 0.215, 0.70 + 0.02 * sin(a), 0.03 + sin(a) * 0.2]; }, stripes = 14;
    for (let i = 0; i < stripes; i++) c.add(tube((u) => band((i + u) / stripes), () => 0.075, 6, 12), { color: i % 2 ? 0xf4e6cc : 0xb5120f, kind: 3 });
    for (let i = 0; i < 6; i++) c.add(tube((u) => { const k = (i + u) / 6; return [0.1 + 0.045 * k, 0.68 - 0.34 * k, 0.245 + 0.12 * sin(k * 2.2)]; }, () => 0.078, 4, 10, 0.36), { color: i % 2 ? 0xf4e6cc : 0xb5120f, kind: 3 });
  }));

  // Who plays, what they hold, and the places an action can name.
  const make = players(THREE), hold = things(THREE, place.material, shared);
  const who = { nik: make.nik(body, bones, parts, eyes.map((e) => ({ eye: e.eye }))), crab: make.crab(crab), dragon: make.dragon(dragon) };
  const what = { cup: hold.cup(), biscuit: hold.biscuit(), cloth: hold.cloth() };
  const smoke = hold.smoke(), ash = hold.ash();
  for (const one of [...Object.values(what), smoke, ash]) scene.add(one.group);
  let play1 = new Play(actions, scripts.story), at1 = 0;
  const miss = (name) => { throw new Error(`no place ${name}`); };
  const spot = (name, me, out) => {
    const [a, ...rest] = name.split(".");
    out.d.set(0, 0, 0); out.rim = 0;
    if (a === "viewer") out.p.copy(goal);
    else if (a === "meet") {
      // Between the two, where both can reach.
      const [x, y] = rest.map((n) => who[n]), s = x.group.getWorldPosition(new THREE.Vector3()), e = y.group.getWorldPosition(new THREE.Vector3()), far = s.distanceTo(e);
      out.p.copy(s).lerp(e, (0.16 + x.reach) / (0.16 + x.reach + 0.3 + y.reach)); out.p.y = 0.56; out.p.z += 0.44; out.rim = what[rest[2]]?.rim ?? 0; out.p.x += Math.sign(s.x - e.x) * out.rim * 0.6;
    } else if (who[a]) out.p.fromArray(who[a].spots[rest.join(".")] ?? miss(name)).applyMatrix4(who[a].group.matrixWorld);
    else if (rest[0] === "left" || rest[0] === "right") { find(play1.get(a + ".at", at1, "nik.lap"), me, out); out.p.x += (rest[0] === "left" ? 1 : -1) * what[a].half[0]; out.p.y -= 0.012; out.p.z -= 0.02; return out; }
    else { find(play1.get(a + ".at", at1, "nik.pocket.left"), me, out); if (what[a].hold) out.p.y -= what[a].hold; out.rim = what[a].rim ?? 0; return out; }
    const dirs = me?.dirs; if (dirs) out.d.fromArray(dirs[a === "meet" ? "meet" : rest[0]] ?? dirs.rest);
    return out;
  };
  const find = (value, me, out) => {
    if (typeof value === "string") return spot(value, me, out);
    const b = point();
    find(value[0], me, out); find(value[1], me, b); out.p.lerp(b.p, value[2]); out.d.lerp(b.d, value[2]); out.rim += (b.rim - out.rim) * value[2];
    return out;
  };
  const point = () => ({ p: new THREE.Vector3(), d: new THREE.Vector3(), rim: 0 }), looks = point(), left = point(), right = point(), values = { ...CHANNELS };
  // What burns smokes and sheds ash, and a dragon smokes from the nose before
  // and after a sneeze.
  const pocket = point(), from = new THREE.Vector3(), way = new THREE.Vector3(), due = { flame: 0, smoke: 0, ash: 0, nose: 0 };
  let odd = 0;
  const often = (what, rate, dt, act) => { for (due[what] += rate * dt; due[what] >= 1; due[what]--) act(odd = (odd + 0.618034) % 1); };
  const smoulder = (one, burn, dt) => {
    if (burn <= 0.01 || burn >= 0.99) return;
    const early = 1 - burn;
    often("flame", 26 * early, dt, (r) => one.edge(r, from) && smoke.add(from, way.set(0.05 * (r - 0.5), 0.10, 0.03), 0.034 + 0.036 * early * r, 0.4 + 0.25 * r, 1, 1));
    often("smoke", 9 + 6 * early, dt, (r) => one.edge(r, from) && smoke.add(from, way.set(0.06 * (r - 0.5), 0.17 + 0.08 * r, 0.02), 0.04 + 0.025 * r, 2.8 + 1.4 * r, 0.8));
    often("ash", 9, dt, (r) => one.edge(r, from) && ash.add(from, 0.16));
  };
  const nose = (me, much, dt) => often("nose", 34 * much * much, dt, (r) => {
    from.fromArray(me.spots[r > 0.5 ? "nostril.left" : "nostril.right"]).applyMatrix4(me.group.matrixWorld);
    smoke.add(from, way.set((r > 0.5 ? 1 : -1) * 0.10, 0.04 + 0.1 * r, 0.34 * much).applyQuaternion(me.group.quaternion), 0.026 + 0.016 * r, 1.2 + 0.8 * r, 0.85);
  });
  // A stiff thing turns with the hand that holds it, and goes over into the
  // turn of the next hand.
  const turns = Object.fromEntries(Object.keys(what).map((n) => [n, new THREE.Quaternion()])), opened = {};
  const perform = (dt) => {
    for (const [name, me] of Object.entries(who)) {
      for (const c in CHANNELS) values[c] = play1.get(`${name}.${c}`, at1);
      values.shake = sin((at1 - (play1.marks[`${name}.laugh`] ?? 0)) / HA[name] * TAU);
      find(play1.get(name + ".look", at1, "viewer"), null, looks);
      for (const [side, out] of [["left", left], ["right", right]]) { find(play1.get(`${name}.${side}`, at1, `${name}.rest.${side}`), me, out); out.pinch = [play1.get(`${name}.${side}`, at1, "")].flat(9).every((v) => v === +v || what[v]) ? 1 : 0; if (!me.dirs) out.d = null; else { const h = play1.get(`${name}.${side}`, at1, ""), way = Array.isArray(h), key = name + side, to = out.rim > 0.01 ? (way ? 0.62 : 0.3) : way ? 0.3 : /rest/.test(h) || !h ? 0.06 : 0.02; out.open = opened[key] = (opened[key] ?? to) + (to - (opened[key] ?? to)) * (1 - exp(-dt * 11)); } }
      me.act(values, looks.p, { left, right }, clock);
      for (const side of ["left", "right"]) { const h = play1.get(`${name}.${side}`, at1, ""); if (what[h]?.rim) turns[h].slerp(me.turns[side], 1 - exp(-dt * 14)); }
      if (values.fume > 0.01) nose(me, values.fume, dt);
      left.d ??= new THREE.Vector3(); right.d ??= new THREE.Vector3();
    }
    for (const [name, one] of Object.entries(what)) {
      find(play1.get(name + ".at", at1, "nik.pocket.left"), null, looks);
      const c = { tip: 0, seen: 0, bite: 0, burn: 0, turn: 0 };
      for (const k in c) c[k] = play1.get(`${name}.${k}`, at1);
      if (one.wind) {
        const f = play1.get("dragon.fire", at1);
        one.wind.set(-0.3, 0.12, 1).applyQuaternion(dragon.group.quaternion).multiplyScalar(26 * f);
        flash.intensity = 1.6 * f; flash.position.fromArray(who.dragon.spots.sneezed).applyMatrix4(dragon.group.matrixWorld); flash.position.z += 0.7;
        puff = max(puff, f * 0.35);
      }
      const out = play1.get(name + ".from", at1, "");
      if (out) spot(out, null, pocket);
      one.set(looks.p, c, dt, clock, out ? pocket.p : null, turns[name]);
      if (one.edge) smoulder(one, c.burn, dt);
    }
  };
  const v = new THREE.Vector3(), q = new THREE.Quaternion(), goal = new THREE.Vector3(0, 1.6, 9);
  const rest = body.position.clone();
  // Side by side where there is room, else close together with the crab in front.
  const settle = (narrow) => {
    const spots = narrow ? [[-0.2, 1.1, 0], [0.98, 1.3, -0.3], [-1.38, 0.95, 0.3]] : [[0.5, 0.95, -0.02], [1.78, 1.22, -0.3], [-0.76, 0.82, 0.26]];
    body.position.set(spots[0][0], rest.y, spots[0][1]); body.rotation.y = spots[0][2];
    crew.forEach((c, i) => { const [x, z, turn] = spots[i + 1]; c.of.group.position.set(x, 0.045, z); c.of.group.rotation.y = turn; place.balls[2 + i].set(x, c.h * c.size, z, c.r); });
    place.balls[0].set(spots[0][0], 0.36, spots[0][1], 0.4); place.balls[1].set(spots[0][0], 0.95, spots[0][1], 0.34);
  };

  // The view: it may be turned a little, but it stays near the place the room
  // was seen from. On a narrow screen turning also looks along the room.
  const FROM = [0.29, 1.434, 6.844];
  const eye = { yaw: 0, pitch: 0.02, zoom: 1, y: 0, p: 0.02, z: 1 }, target = new THREE.Vector3();
  let tight = null, far = 6.3, wide = 1, high = 1;
  const size = () => {
    wide = canvas.clientWidth || 1; high = canvas.clientHeight || 1;
    const dense = min(devicePixelRatio || 1, 2, sqrt(3.2e6 / (wide * high)));
    renderer.setPixelRatio(dense);
    renderer.setSize(wide, high, false);
    shared.tall.value = high * dense * 0.5;
    camera.aspect = wide / high;
    // Wide pictures show the whole room, narrow ones the three of them with
    // the fire beside them.
    const narrow = camera.aspect < 1;
    if (narrow !== tight) settle(tight = narrow);
    const slope = narrow ? clamp(0.335 / camera.aspect, 0.3, 0.76) : clamp(0.5 / camera.aspect, 0.2, 0.40);
    camera.fov = 360 / PI * Math.atan(slope);
    target.set(narrow ? 0.02 : FROM[0], narrow ? 1.36 : 1.36, 0.5);
    far = FROM[2] - target.z;
    camera.updateProjectionMatrix();
    pixel.value = 2 * Math.tan(camera.fov * PI / 360) / (high * dense);
    drawn = false;
  };
  let begun = false, clock = 0, pointer = null, last = 0, drawn = false, puff = 0;
  function frame(dt) {
    clock += dt;
    shared.time.value = clock;
    const k = 1 - exp(-dt * 7);
    eye.y += (eye.yaw - eye.y) * k; eye.p += (eye.pitch - eye.p) * k; eye.z += (eye.zoom - eye.z) * k;
    const yaw = eye.y + (still ? 0 : 0.012 * sin(clock * 0.17)), d = far * eye.z, along = tight ? 5.5 * eye.y : 0;
    camera.position.set(target.x + sin(yaw) * d - along * 0.55, target.y + sin(eye.p) * d, target.z + cos(yaw) * d);
    v.copy(target); v.x -= along; v.y -= (1 - eye.z) * 0.55;
    camera.lookAt(v);
    // The fire is never quite the same.
    puff *= exp(-dt * 1.6);
    const flick = 1 + 0.10 * sin(clock * 9.1) * sin(clock * 5.3) + 0.07 * sin(clock * 14.7 + 2 * sin(clock * 3.1)) + 0.08 * sin(clock * 2.3) + puff;
    shared.glow.value = flick; fire.intensity = 24 * flick; place.heat.value = flick;
    place.rockets.visible = newYear();

    who.nik.before();
    mixer.update(dt);
    // They look at the pointer, and otherwise at whoever looks at them.
    if (pointer) goal.set(pointer.x, pointer.y, 0.5).unproject(camera).sub(camera.position).normalize().multiplyScalar(d * 0.62).add(camera.position); else goal.copy(camera.position);
    if (begun) at1 += dt;
    at1 = min(at1, play1.length);
    if (still) at1 = play1.length;
    perform(dt);
    smoke.step(dt); ash.step(dt);
    nikHat.matrix.copy(bones.sit_head.matrixWorld).multiply(headRest).multiply(hatAt);
    renderer.render(scene, camera);
  }
  const RADII = [["nik", () => body.position, 0.62, 0.62], ["crab", () => crab.group.position, 0.5, 0.75], ["dragon", () => dragon.group.position, 0.7, 0.6]];
  const hit = (x, y) => {
    let best = null, near = 1e9;
    for (const [name, at, up, r] of RADII) {
      v.copy(at()); v.y = up; const depth = v.distanceTo(camera.position); v.project(camera);
      const dx = (v.x - x) * camera.aspect, dy = v.y - y, reach = r / (depth * Math.tan(camera.fov * PI / 360)), d = hypot(dx, dy) / reach;
      if (d < 1 && d < near) { near = d; best = name; }
    }
    v.set(PLACE.fire[0], 0.5, -1.6).project(camera);
    if (!best && hypot((v.x - x) * camera.aspect, v.y - y) < 0.28) best = "fire";
    return best;
  };
  const touch = (name) => {
    if (name === "fire") { puff = 0.8; heard?.play("flare", 0.5, "fire"); }
    else if (at1 >= play1.length - 0.01 && scripts[name]) { play1 = new Play(actions, scripts[name]); at1 = 0; }
  };
  play("idle");
  new ResizeObserver(size).observe(canvas);
  size();
  await renderer.compileAsync(scene, camera);
  // The story waits until enough of the room is in view.
  let run = true, seen = false, heard = null;
  const PLACES = { nik: body.position, crab: crab.group.position, dragon: dragon.group.position, fire: new THREE.Vector3(...PLACE.fire), window: new THREE.Vector3(...PLACE.window) };
  const side = (place) => clamp(v.copy(PLACES[place]).project(camera).x * 0.6, -0.8, 0.8);
  new IntersectionObserver((all) => { const e = all.at(-1); seen = e.isIntersecting; if (e.intersectionRatio >= 0.5) begun = true; }, { threshold: [0, 0.5] }).observe(canvas);
  renderer.setAnimationLoop((now) => {
    const dt = min(0.05, (now - last) / 1000 || 0.016); last = now;
    const live = seen && run && !document.hidden;
    heard?.follow(play1, at1, live, side);
    if (!live) return;
    if (still && drawn) return;
    frame(still ? 0 : dt); drawn = true;
  });
  return {
    frame, eye, touch, who, what, get at() { return at1; }, set at(t) { at1 = t; }, begin(name) { play1 = new Play(actions, scripts[name]); at1 = 0; }, hit, hatAt, scene, camera, renderer, crew, body, bones, place, target, size, fire, tree, key,
    look(p) { pointer = p; },
    /** Turns the sound on or off. The noises are loaded the first time. */
    async sound(on) {
      if (heard) heard.on = on;
      else if (on) heard = await noises(["flare", ...Object.values(scripts).flatMap((s) => s.say ? new Play(actions, s).sounds : []).map((s) => s.name)], scripts.air);
    },
    get heard() { return heard; },
    turn(dx, dy) { eye.yaw = clamp(eye.yaw - dx, -0.1, 0.11); eye.pitch = clamp(eye.pitch + dy, -0.04, 0.08); drawn = false; if (still) frame(1); },
    zoom(f) { eye.zoom = clamp(eye.zoom * f, 0.5, 1.0); drawn = false; if (still) frame(1); },
    get running() { return run; }, set running(on) { run = on; },
  };
}

// What smooth skin and glaze see of the room: the fire on the left, the tree
// on the right, the blue window behind and a lamp above.
function around(THREE) {
  const w = 128, h = 64, data = new Uint16Array(w * h * 4), half = THREE.DataUtils.toHalfFloat;
  const from = [[0.3, 0.9, 0.9], [PLACE.fire, [30, 10.5, 2.4], 0.16], [PLACE.tree, [5, 3, 1.2], 0.42], [PLACE.window, [1.1, 1.9, 3.8], 0.22], [[-2.6, 4.6, 4.8], [13, 9.6, 6.2], 0.2]];
  for (let j = 0, i = 0; j < h; j++) for (let k = 0; k < w; k++, i += 4) {
    const up = Math.PI * ((j + 0.5) / h - 0.5), turn = 2 * Math.PI * ((k + 0.5) / w - 0.5), d = [Math.cos(up) * Math.cos(turn), Math.sin(up), Math.cos(up) * Math.sin(turn)];
    const low = Math.max(0, -d[1]), c = [0.30 + 0.16 * low, 0.19 + 0.05 * low, 0.115];
    for (const [at, colour, wide] of from.slice(1)) {
      const q = at.map((x, n) => x - from[0][n]), l = Math.hypot(...q), a = Math.acos(clamp((q[0] * d[0] + q[1] * d[1] + q[2] * d[2]) / l, -1, 1)), g = Math.exp(-((a / wide) ** 4));
      for (let n = 0; n < 3; n++) c[n] += colour[n] * g;
    }
    for (let n = 0; n < 3; n++) data[i + n] = half(c[n]);
    data[i + 3] = half(1);
  }
  const t = new THREE.DataTexture(data, w, h, THREE.RGBAFormat, THREE.HalfFloatType);
  t.mapping = 303; t.minFilter = t.magFilter = THREE.LinearFilter; t.needsUpdate = true;
  return t;
}
