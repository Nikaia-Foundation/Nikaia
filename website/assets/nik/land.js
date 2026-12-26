// Nik in the mountains. route.json holds what the checker did: every
// expression of a program, in the order in which the checker entered it, with
// its place in the tree and the type found. terrain.js turns the tree into
// mountains, route.js the order into a way, and here Nik goes along it.
import * as THREE from "../js/vendor/three-0.187.0.min.js";
import { FUR_VERTEX, furFragment, EYE_VERTEX, EYE_FRAGMENT, hairTexture } from "./nik-parts.js";
import { forest, plant } from "./trees.js";
import { heightsOf, mesh, aired, GRAIN_SIZE, HAZE, NOISE, GROUND_VERTEX, GROUND_FRAGMENT, SKY_VERTEX, SKY_FRAGMENT, clearTo } from "./terrain.js";
import { plan } from "./route.js";
import { instrument, sum } from "./sound.js";
import { landmarks, typeBoard, PICK } from "./landmarks.js";
import { weights } from "./weight.js";
import { bridges } from "./bridges.js";
import { together, CODE } from "./async.js";
import { gates, guards } from "./guard.js";
import { signs } from "./signs.js";
import { run, BOUND } from "./run.js";
import { film } from "./film.js";
import { stuff } from "./stuff.js";
import { sunlight } from "./sunlight.js";
import { meadow } from "./meadow.js";

// The section the landscape lives in, and its canvas; `open` sets both.
let section, canvas;
const $ = (id) => section.querySelector(`#nik-${id}`);
const calm = matchMedia("(prefers-reduced-motion: reduce)");
// Every device gets the same mountains; only one with very little memory gets
// smaller pictures. What stands on the ground and the hairs of the fur begin
// thinner on a phone, and `lighter` below takes away more where it is slow.
const small = navigator.deviceMemory < 4;
const HAND = matchMedia("(max-width: 700px), (pointer: coarse)").matches ? 0.6 : 1;
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const mix = (a, b, t) => a + (b - a) * t;
const ease = (t) => { t = clamp(t, 0, 1); return t * t * (3 - 2 * t); };
const turn = (from, to) => Math.atan2(Math.sin(to - from), Math.cos(to - from));

const SIZE = 0.3, FEET = 2.5 * SIZE, WALK = 3.2, GLIDE = 8.5, NEAR = 7.2, FAR = 150;

const near = (name) => new URL(name, import.meta.url);
async function read(name) {
  const answer = await fetch(near(name));
  if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
  return answer.json();
}

// The model travels packed: the server sends a .glb as it is, and packed it is
// a third smaller. Kept, because a restart with other checkers needs it again.
const PACKED = 237831;
let nikFile = null;
async function fetchModel() {
  if (nikFile) return nikFile.slice(0);
  const answer = await fetch(near("nik.glb.gz"));
  if (!answer.ok) throw new Error(`nik.glb.gz: ${answer.status}`);
  let received = 0;
  const count = new TransformStream({
    transform(part, out) {
      received += part.length;
      $("bar").value = Math.min(0.9, (0.9 * received) / PACKED);
      out.enqueue(part);
    },
  });
  nikFile = await new Response(answer.body.pipeThrough(count).pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
  return nikFile.slice(0);
}
// The mountains grow in a worker (grow.js) while the model is still on its way.
const raise = (data, cells) => new Promise((done, fail) => {
  const worker = new Worker(near("grow.js"), { type: "module" });
  worker.onmessage = ({ data: land }) => {
    worker.terminate();
    land.field.heightAt = heightsOf(land.field);
    done({ data, ...land });
  };
  worker.onerror = (event) => {
    worker.terminate();
    fail(new Error(`grow.js: ${event.message ?? "could not be loaded"}`));
  };
  worker.postMessage({ data, cells, toSun: { x: toSun.x, y: toSun.y, z: toSun.z } });
});
const breath = () => new Promise((r) => setTimeout(r));

// ---------------------------------------------------------------- light

const DAY = {
  hazeLow: 0xd3dae4, hazeHigh: 0x86b4e2, zenith: 0x1f5cab, cloud: 0xfffcf6, sunColour: 0xffdcae, skyLight: 0xa3c4ee, power: 3.4, open: 0.95, exposure: 0.92,
  meadow: 0x55772f, meadowDry: 0x9a9048, rock: 0x9c9187, rockDark: 0x4d4745, snow: 0xeef3fa, stars: 0,
  tint: 0xffffff, sky: 0xeaf2ff, earth: 0xb9a48c, hemi: 2.3, trail: 0xa88f6c, done: 0xe0703a, lamp: 0xff9a4d, unlit: 0x8d949c, fir: 0x35543c, flake: 0xffffff,
};
const NIGHT = {
  hazeLow: 0x3d6674, hazeHigh: 0x1f4659, zenith: 0x0a2136, cloud: 0x5f8593, sunColour: 0xa9cbe8, skyLight: 0x3a6684, power: 1.25, open: 0.8, exposure: 1.25,
  meadow: 0x4c6a56, meadowDry: 0x6b7058, rock: 0x7d8084, rockDark: 0x46505a, snow: 0xe6f0fa, stars: 1,
  tint: 0xa3bfd6, sky: 0x9fc0d8, earth: 0x4a5a60, hemi: 1.5, trail: 0x8a8272, done: 0xffa25e, lamp: 0xffb066, unlit: 0x55656f, fir: 0x2e5048, flake: 0xd8e8f2,
};
const toSun = new THREE.Vector3(-0.66, 0.40, 0.56).normalize();
const shared = { fire: { value: new THREE.Vector4(0, 0, 0, 0) }, landMap: { value: null }, hillMap: { value: null }, castMap: { value: null }, castAt: { value: new THREE.Matrix4() }, landWide: { value: 1 }, hazeFar: { value: clearTo(0) }, toSun: { value: toSun }, stars: { value: 0 }, tint: { value: new THREE.Color() }, time: { value: 0 }, nik: { value: new THREE.Vector3() }, reached: { value: new THREE.Vector3() }, since: { value: new THREE.Vector3(9, 9, 9) }, from: { value: new THREE.Vector3(0, 1e9, 1e9) }, wool0: { value: new THREE.Color() }, wool1: { value: new THREE.Color() }, wool2: { value: new THREE.Color() }, dyed: { value: 0 } };
// Up to three checkers are on their way at once, each with its own stretch of
// the order: `from` says where a stretch begins, `pick` finds the right one.
for (const [key, value] of Object.entries(DAY)) if (value > 1000 && !shared[key]) shared[key] = { value: new THREE.Color() };
const isDark = () => {
  const chosen = document.documentElement.dataset.theme;
  return chosen ? chosen === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
};

// ---------------------------------------------------------------- things

const LIT = `${HAZE} uniform vec3 skyLight,snow;`;

// The tree of expressions as trails: one per expression, from its parent.
function trails(map, field, sheets) {
  const WIDE = 0.46;
  const position = [], order = [], side = [], out = [], index = [];
  map.order.forEach((node, number) => {
    const line = [];
    for (let i = 1; i < node.ridge.length; i++) {
      const [ax, az] = node.ridge[i - 1], [bx, bz] = node.ridge[i], steps = Math.ceil(Math.hypot(bx - ax, bz - az) / 0.28);
      for (let k = i === 1 ? 0 : 1; k <= steps; k++) line.push([mix(ax, bx, k / steps), mix(az, bz, k / steps)]);
    }
    for (let round = 0; round < 6; round++) for (let i = 1; i < line.length - 1; i++) for (const c of [0, 1]) line[i][c] = (line[i - 1][c] + 2 * line[i][c] + line[i + 1][c]) / 4;
    line.forEach(([x, z], i) => {
      const [px, pz] = line[Math.max(0, i - 1)], [qx, qz] = line[Math.min(line.length - 1, i + 1)], l = Math.hypot(qx - px, qz - pz) || 1;
      const nx = -(qz - pz) / l, nz = (qx - px) / l, at = position.length / 3;
      for (const s of [-1, 0, 1]) {
        const u = x + nx * s * WIDE, v = z + nz * s * WIDE;
        position.push(u, field.heightAt(u, v) + 0.05, v);
        order.push(number + i / line.length);
        side.push(s);
        out.push(nx * s, nz * s);
      }
      if (i) index.push(at - 3, at - 2, at, at - 2, at + 1, at, at - 2, at - 1, at + 1, at - 1, at + 2, at + 1);
    });
  });
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(position), 3));
  geometry.setAttribute("order", new THREE.BufferAttribute(new Float32Array(order), 1));
  geometry.setAttribute("side", new THREE.BufferAttribute(new Float32Array(side), 1));
  geometry.setAttribute("out2", new THREE.BufferAttribute(new Float32Array(out), 2));
  geometry.setIndex(new THREE.BufferAttribute(new Uint32Array(index), 1));
  const material = new THREE.ShaderMaterial({
    uniforms: { ...shared, snowLine: { value: 10.5 }, rockMap: sheets.rock, turfMap: sheets.turf }, transparent: true, depthWrite: false, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -4, polygonOffsetUnits: -8,
    vertexShader: `attribute float order,side; attribute vec2 out2; ${PICK} varying vec3 vW; varying float vO,vS;
      // Seen from afar the checked way is drawn broader, or it would vanish.
      void main(){float far=smoothstep(35.,130.,length(position-cameraPosition))*(.35+step(order,pick(reached,order)));vW=position+vec3(out2.x,.9,out2.y)*far*.55;vO=order;vS=side;gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}`,
    fragmentShader: `varying vec3 vW; varying float vO,vS; uniform vec3 trail,done,rockDark,wool0,wool1,wool2; uniform float dyed,time,snowLine; uniform sampler2D rockMap,turfMap; ${PICK} ${NOISE} ${LIT}
      void main(){float head=pick(reached,vO), on=step(vO,head), eye=length(vW-cameraPosition), far=smoothstep(30.,110.,eye);
      vec4 pebble=texture2D(rockMap,vW.xz*.62), earth=texture2D(turfMap,vW.xz*.5);
      float ragged=(vnoise(vW.xz*2.3)-.5)*.55+(vnoise(vW.xz*8.)-.5)*.35+(earth.b-.5)*.3, s=abs(vS);
      float white=smoothstep(-.2,1.6,vW.y-snowLine+(vnoise(vW.xz*1.1)-.5)*2.); ragged*=1.-.65*white;
      // Trodden: bare earth in the middle, stones at the sides, grass eats into the edge.
      float bare=smoothstep(.98,.42,s+ragged), worn=smoothstep(.6,.0,s+ragged*.4);
      vec3 soil=trail*mix(vec3(.62,.55,.47),vec3(.95,.9,.84),worn)*(.55+.75*earth.b);
      soil=mix(soil,mix(rockDark,trail,.5+.5*pebble.a),smoothstep(.55,.70,pebble.b)*.7*(1.-.5*worn));
      soil=mix(soil,snow*vec3(.80,.85,.93)*(.90+.12*earth.b-.10*worn),white*.94);
      float rough=1.-.72*white; vec3 N=normalize(vec3(((.5-earth.r)*2.2+(.5-pebble.r)*1.6)*rough+vS*.28,1.,((.5-earth.g)*2.2+(.5-pebble.g)*1.6)*rough));
      vec3 c=soil*(sunColour*max(dot(N,toSun),0.)*groundSun(vW)+skyLight*.62*(1.-.25*worn));
      // With several checkers each leaves its way in the colour of its scarf.
      vec3 own=mix(done,vO>=from.z?wool2:vO>=from.y?wool1:wool0,dyed);
      // What is checked glows along the middle of the way, like embers.
      float wander=(vnoise(vW.xz*3.1)-.5)*.16, core=exp(-pow((vS+wander)/mix(.10,.55,far),2.)), halo=exp(-s*s*5.);
      float spark=smoothstep(.62,.95,vnoise(vW.xz*17.+time*.12))*(.6+.4*sin(time*2.+vW.x*7.+vW.z*5.)), run_=exp(-max(head-vO,0.)*1.6);
      vec3 glow=own*(core*(.85+1.3*spark*(1.-far)+1.2*run_)+halo*.16)*on;
      float a=bare*.88*(1.-far*.75);
      float lit_=on*clamp(core*.95+halo*.22,0.,1.);
      vec3 mixed=mix(c,own*(.55+.35*sunColour)*.62,lit_*mix(.55,.95,far))+glow*mix(.62,.5,far);
      gl_FragColor=vec4(withHaze(mixed,vW,cameraPosition),max(a,lit_));
      #include <colorspace_fragment>
      }`,
  });
  return new THREE.Mesh(geometry, material);
}

// Seen from far away every station is a light; close by, its building shows
// that it has been checked.
function lights(map, tops) {
  const light = new THREE.BufferGeometry();
  light.setAttribute("position", new THREE.BufferAttribute(new Float32Array(tops.flat()), 3));
  light.setAttribute("order", new THREE.BufferAttribute(new Float32Array(map.order.map((_, i) => i + 0.98)), 1));
  const glow = new THREE.Points(light, new THREE.ShaderMaterial({
    uniforms: { ...shared, size: sizes }, transparent: true, depthWrite: false,
    vertexShader: `attribute float order; ${PICK} uniform float size; varying float vOn,vFar; void main(){vOn=step(order,pick(reached,order));
      vec4 v=viewMatrix*vec4(position,1.);vFar=smoothstep(16.,42.,-v.z);gl_Position=projectionMatrix*v;gl_PointSize=max(size*mix(.34,1.25,vOn)/-v.z,mix(2.,7.,vOn));}`,
    fragmentShader: `varying float vOn,vFar; uniform vec3 lamp,unlit; void main(){float r=length(gl_PointCoord-.5)*2.;
      float core=smoothstep(.30,.20,r), halo=pow(max(0.,1.-r),2.)*.75;
      vec4 lit=vec4(mix(lamp,vec3(1.,.95,.82),core),max(core,halo)); vec4 off=vec4(unlit,smoothstep(1.,.8,r)*.9);
      gl_FragColor=mix(off,lit,vOn);gl_FragColor.a*=vFar;
      #include <colorspace_fragment>
      }`,
  }));
  glow.frustumCulled = false;
  glow.renderOrder = 1;
  return glow;
}
const sizes = { value: 800 };

function snowfall(count) {
  const box = 34, at = new Float32Array(count * 3), kind = new Float32Array(count);
  for (let i = 0; i < count; i++) {
    for (const c of [0, 1, 2]) at[i * 3 + c] = Math.random() * box;
    kind[i] = Math.random();
  }
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.BufferAttribute(at, 3));
  geometry.setAttribute("kind", new THREE.BufferAttribute(kind, 1));
  const flakes = new THREE.Points(geometry, new THREE.ShaderMaterial({
    uniforms: { ...shared, size: sizes }, transparent: true, depthWrite: false,
    vertexShader: `attribute float kind; uniform float time,size; varying float vA; const float B=${box}.;
      void main(){vec3 p=position+vec3(time*.5+sin(time*.7+kind*40.)*.5,-time*(.8+kind*.8),cos(time*.6+kind*70.)*.5);
      p=mod(p-cameraPosition,B)-B*.5; float d=length(p);
      vA=smoothstep(B*.5,B*.3,d)*smoothstep(.9,2.4,d)*.9; vec4 v=viewMatrix*vec4(p+cameraPosition,1.);
      gl_Position=projectionMatrix*v;gl_PointSize=clamp(size*(.045+kind*.05)/-v.z,1.5,16.);}`,
    fragmentShader: `varying float vA; uniform vec3 flake; void main(){float r=length(gl_PointCoord-.5)*2.;
      gl_FragColor=vec4(flake,vA*smoothstep(1.,.3,r));
      #include <colorspace_fragment>
      }`,
  }));
  flakes.frustumCulled = false;
  flakes.renderOrder = 5;
  return flakes;
}

// ---------------------------------------------------------------- Nik

const SHELLS = 28;
async function wake(model, scene) {
  const gltf = await new THREE.GLTFLoader().setMeshoptDecoder(THREE.MeshoptDecoder).parseAsync(model, "");
  const hairs = { value: hairTexture(THREE) }, pixel = { value: 0.002 }, fells = [];
  const body = new THREE.Group(), poses = {}, mixers = {}, rest = {}, bones = {}, eyes = [];
  body.scale.setScalar(SIZE);
  body.userData.casts = true;
  scene.add(body);
  for (const name of ["sit", "run", "glide"]) {
    const root = gltf.scene.getObjectByName(name), holder = new THREE.Group();
    root.position.set(0, 0, 0);
    holder.add(root);
    body.add(holder);
    holder.visible = false;
    poses[name] = holder;
    mixers[name] = new THREE.AnimationMixer(root);
    const parts = [];
    root.traverse((part) => {
      if (part.isMesh) parts.push(part);
      else if (part.isBone) {
        bones[part.name] = part;
        rest[part.name] = part.quaternion.clone();
      }
    });
    for (const part of parts) {
      part.frustumCulled = false;
      if (part.name.endsWith("_fell")) {
        const geometry = new THREE.InstancedBufferGeometry();
        geometry.index = part.geometry.index;
        for (const [key, value] of Object.entries(part.geometry.attributes)) geometry.setAttribute(key, value);
        geometry.setAttribute("shell", new THREE.InstancedBufferAttribute(new Float32Array(SHELLS), 1));
        fells.push(geometry);
        part.geometry = geometry;
        part.material = new THREE.ShaderMaterial({ transparent: true, depthWrite: true, vertexColors: true, uniforms: { ...shared, hairs, pixel }, vertexShader: FUR_VERTEX, fragmentShader: furFragment(LIT) });
        part.renderOrder = 2;
      } else if (part.name.includes("_auge")) {
        part.material = new THREE.ShaderMaterial({ uniforms: { gaze: { value: new THREE.Vector3(0, 0, 1) }, closed: { value: 0 }, lid: { value: new THREE.Color(0xa08a7e) }, tint: shared.tint }, vertexShader: EYE_VERTEX, fragmentShader: EYE_FRAGMENT });
        eyes.push({ eye: part, lid: root.getObjectByName(part.name.replace("_auge", "_lid")), pose: name });
      } else if (part.name.endsWith("_haut")) {
        part.material = new THREE.MeshPhysicalMaterial({ vertexColors: true, roughness: 0.5, clearcoat: 0.35, clearcoatRoughness: 0.35, side: THREE.DoubleSide });
      } else {
        const coloured = !!part.geometry.attributes.color;
        part.material = new THREE.MeshStandardMaterial({ vertexColors: coloured, color: coloured ? 0xffffff : 0x4a3b38, roughness: 0.6 });
      }
    }
  }
  const clips = {}, playing = {};
  for (const clip of gltf.animations) {
    const owner = clip.tracks[0].name.split("_")[0], action = mixers[owner].clipAction(clip);
    if (clip.name === "land") {
      action.setLoop(THREE.LoopOnce, 1);
      action.clampWhenFinished = true;
    }
    clips[clip.name] = { owner, action, duration: clip.duration };
  }
  const play = (name, fade = 0.3) => {
    const { owner, action } = clips[name], current = playing[owner];
    if (current === action) return;
    action.reset().setEffectiveWeight(1).play();
    if (current) {
      if (fade) current.crossFadeTo(action, fade, false);
      else current.stop();
    }
    playing[owner] = action;
  };
  play("idle", 0);
  play("glide", 0);
  const lean = new THREE.Quaternion(), axis = { x: new THREE.Vector3(1, 0, 0), y: new THREE.Vector3(0, 1, 0), z: new THREE.Vector3(0, 0, 1) };
  return {
    body, poses, eyes, clips, play, pixel, bones,
    // In how many layers the fur is drawn, spread over its whole depth.
    comb(layers) {
      for (const geometry of fells) {
        const { shell } = geometry.attributes;
        for (let i = 0; i < layers; i++) shell.array[i] = i / (layers - 1);
        shell.needsUpdate = true;
        geometry.instanceCount = layers;
      }
    },
    // Bones go back to rest first, so what is bent below never adds up.
    move(pose, dt) {
      for (const name in rest) if (name.startsWith(pose)) bones[name].quaternion.copy(rest[name]);
      mixers[pose].update(dt);
    },
    bend(name, way, angle) {
      if (bones[name]) bones[name].quaternion.multiply(lean.setFromAxisAngle(axis[way], angle));
    },
  };
}

// ---------------------------------------------------------------- the walk

// Raises the mountains in the section: one checker over one file, or with
// `team` three checkers over three files at once. Whoever opens the other of
// the two closes this one first.
export async function open(where, team = false) {
  section = where;
  canvas = section.querySelector("canvas");
  const closing = new AbortController(), { signal } = closing;
  const [{ data, map, field, shape, noise }, model, proof, crab, way] = await Promise.all([read(team ? "route-files.json" : "route.json").then((tree) => raise(tree, small ? 300 : 380)), fetchModel(), team ? null : read("rounds.json"), team ? null : read("crab.json"), team ? null : import("./journey.js")]);
  section.classList.toggle("team", team);
  $("both").hidden = team;
  $("cores").textContent = team ? "One checker" : "Three checkers";
  $("cores").addEventListener("click", async () => {
    close();
    await open(where, !team);
    $("cores").focus();
  }, { signal });
  const renderer = new THREE.WebGLRenderer({ canvas, antialias: false, powerPreference: "high-performance" });
  const scene = new THREE.Scene(), camera = new THREE.PerspectiveCamera(38, 1, 0.3, 600);
  await breath();
  const grain = new THREE.Data3DTexture(noise, GRAIN_SIZE, GRAIN_SIZE, GRAIN_SIZE);
  grain.wrapS = grain.wrapT = grain.wrapR = THREE.RepeatWrapping;
  grain.magFilter = THREE.LinearFilter;
  grain.minFilter = THREE.LinearMipmapLinearFilter;
  grain.generateMipmaps = grain.needsUpdate = true;
  const reel = film(THREE, renderer, shared), sheets = stuff(THREE, renderer, small ? 512 : 1024), spots = plant(field, small ? 1500 : 3600), woods = forest(THREE, renderer, shared, LIT, spots, small), shade = sunlight(THREE, renderer, shared, map, field, shape.light, spots);
  const ground = new THREE.Mesh(mesh(THREE, shape), new THREE.ShaderMaterial({ uniforms: { ...shared, snowLine: { value: 10.5 }, grain: { value: grain }, rockMap: sheets.rock, turfMap: sheets.turf, snowMap: sheets.snow }, vertexShader: GROUND_VERTEX, fragmentShader: GROUND_FRAGMENT }));
  ground.frustumCulled = false;
  const plants = meadow(THREE, shared, LIT, { value: grain }, sheets.rock);
  $("bar").value = 0.97;
  await breath();
  const sky = new THREE.Mesh(new THREE.SphereGeometry(1, 32, 20), new THREE.ShaderMaterial({ uniforms: shared, vertexShader: SKY_VERTEX, fragmentShader: SKY_FRAGMENT, side: THREE.BackSide, depthWrite: false }));
  sky.frustumCulled = false;
  // Last of all solid things, so that only the sky one sees is worked out.
  sky.renderOrder = 9;
  const flakes = snowfall(1300);
  gates(map, field);
  const { things, tops, make } = landmarks(THREE, map, field, shared, LIT), coat = { hairs: { value: hairTexture(THREE) }, pixel: { value: 0.002 } }, calls = bridges(THREE, map, field, shared, LIT), watch = guards(THREE, map, field, shared, LIT, coat, make, calls.kit), camp = team ? { all: new THREE.Group() } : together(THREE, map, field, shared, LIT, sheets, make, calls.kit);
  scene.add(sky, ground, woods.group, plants.group, trails(map, field, sheets), ...weights(THREE, map, field, shared, LIT), ...things, calls.bow, calls.crowd, watch.all, camp.all, lights(map, tops), flakes);
  scene.traverse(({ material }) => { if (material?.isMeshStandardMaterial) aired(material, shared); });
  const hemi = new THREE.HemisphereLight(0xffffff, 0xffffff, 2), sun = new THREE.DirectionalLight(0xffffff, 2);
  sun.position.copy(toSun);
  scene.add(hemi, sun);
  // One checker per file, or a single one for a program of one file. The order
  // of the checks is global; every file owns one unbroken stretch of it.
  const workers = [];
  for (const [i, file] of (data.files ?? [null]).entries()) {
    const order = file ? map.order.filter((node) => data.functions[node.fn].file === file.name) : map.order;
    const sign = typeBoard(THREE, shared), nik = await wake(model.slice(0), scene);
    scene.add(sign.board);
    if (file) {
      scarf(nik, SCARVES[i]);
      shared[`wool${i}`].value.set(SCARVES[i]);
      shared.dyed.value = 1;
    }
    workers.push({
      i, file, sign, nik, legs: plan({ feet: map.feet, order }, field), first: map.order.indexOf(order[0]), size: order.length, pace: 1, done: false,
      // Where he is: on which leg, how far along it, and how long he still rests.
      at: { leg: 0, gone: 0, rest: 0.8, station: -1 }, place: new THREE.Vector3(), ahead: new THREE.Vector3(),
      greeting: 0, heading: 0, pitch: 0, bound: 0, going: 0, down: 0, still: 1, stood: new THREE.Vector3(), pose: "", gazeWander: [0, 0], nextGaze: 2 + i, blinkAt: 3 + i * 0.7, blink: 0,
    });
    shared.from.value.setComponent(i, workers[i].first);
    await breath();
  }
  // Nik walks each walk over a program of one file: first those of the checker,
  // which the data names, then those of the prover, who has a way of his own.
  const byId = new Map(map.order.map((node) => [node.id, node]));
  const stages = team ? [] : [...checks(data.walks), ...PROOFS.map((stage) => ({ ...stage }))];
  for (const [i, stage] of stages.entries()) {
    const same = stage.like !== undefined && stages.find((one) => one.walk === stage.like);
    if (same) [stage.order, stage.asks, stage.legs] = [same.order, same.asks, same.legs];
    else if (stage.walk === undefined) [stage.order, stage.legs] = [map.order, i ? stages[0].legs : workers[0].legs];
    else {
      const walk = proof.walks[stage.walk];
      stage.order = walk.map(([id]) => byId.get(id));
      stage.asks = walk.map(([, asked, proved]) => [asked, proved]);
      stage.legs = plan({ feet: map.feet, order: stage.order }, field);
      await breath();
    }
  }
  const marks = team ? null : signs(THREE, map, field, shared, LIT, { functions: data.functions, trips: calls.trips, stages: [...stages], trees: spots.map(([x, , z]) => ({ x, z })) });
  if (marks) scene.add(marks.all);
  let turnNow = 0, lapse = false;
  const stage = () => stages[turnNow], proving = () => !team && stage().walk !== undefined, guarded = stages.at(-1);
  const wool = team ? [] : scarf(workers[0].nik, PROVER);
  // A guard post goes up in the last walk, when the prover comes to its loop.
  const posted = new Map();
  if (!team) for (const post of watch.posts) {
    const { fn, line } = post.ring.node;
    posted.set(post, guarded.order.findIndex((node) => node.fn === fn && node.line >= line));
  }
  const stands = team ? undefined : (post) => turnNow > stages.indexOf(guarded) || stage() === guarded && workers[0].at.station >= posted.get(post);
  // The one the camera stays with: at first the one with the most to do.
  let me = workers.reduce((a, b) => (b.size > a.size ? b : a));

  function dress() {
    const look = isDark() ? NIGHT : DAY;
    for (const key in look) if (shared[key]?.value?.isColor) shared[key].value.setHex(look[key]);
    // The sun is many times brighter than the sky; the film brings both onto a screen.
    shared.sunColour.value.multiplyScalar(look.power);
    shared.skyLight.value.multiplyScalar(look.open);
    reel.exposure.value = look.exposure;
    shared.stars.value = look.stars;
    hemi.color.setHex(look.sky);
    hemi.groundColor.setHex(look.earth);
    hemi.intensity = look.hemi * look.open;
    sun.color.setHex(look.sunColour);
    sun.intensity = look.power * Math.PI;
    wanted = true;
  }
  let wanted = true;

  let playing = !calm.matches, hush = 0;
  const pointOn = (leg, gone, out) => {
    const { along, pts } = leg;
    let lo = 0, hi = along.length - 1;
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (along[mid] <= gone) lo = mid;
      else hi = mid;
    }
    const t = clamp((gone - along[lo]) / (along[hi] - along[lo] || 1), 0, 1), a = pts[lo], b = pts[hi];
    return out.set(mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t));
  };
  const number = new Map(map.order.map((node, i) => [node, i]));

  let audio = null, music = null;
  // The prover walks through a land that the checker has lit already.
  const reach = (one, value) => shared.reached.value.setComponent(one.i, proving() || (!team && stage().lit) ? map.order.length : value);
  const nodeOf = (one) => (team ? map.order : stage().order)[Math.max(one.first, one.at.station)];
  // The panel tells about the one the camera is with.
  function panel() {
    if (story?.on) return story.panel($);
    const node = nodeOf(me), foot = map.feet[node.fn], i = Math.max(0, me.at.station - me.first);
    const known = node.type && node.type !== "not known yet";
    $("fn").textContent = `${foot.word} ${foot.name}, line ${node.line}`;
    $("count").textContent = `${i + 1} of ${me.size}`;
    $("code").textContent = $("code").title = node.code;
    $("type").replaceChildren(`${node.kind[0].toUpperCase()}${node.kind.slice(1)}${known ? " of type " : ", type not known yet"}`);
    if (known) $("type").append(Object.assign(document.createElement("b"), { textContent: node.type }));
    $("sum").textContent = $("sum").title = sum(node);
    if (proving()) {
      const [asked, proved] = stage().asks[i];
      $("type").textContent = asked ? `${asked} ${asked === 1 ? "question" : "questions"} to the solver, ${proved} proved` : stage() === guarded && [...posted.values()].includes(me.at.station) ? "This loop has an end: the guard post goes up" : "Nothing to prove here";
      $("sum").textContent = $("sum").title = asked > proved ? "What stays open is checked when the program runs" : "";
    }
    $("done").style.transform = `scaleX(${(i + 1) / me.size})`;
  }
  // Which of the walks this is.
  function heading() {
    if (team) return;
    $("stage").value = turnNow;
    $("about").textContent = stage().about;
    for (const [i, bit] of [...$("steps").children].entries()) bit.className = i < turnNow ? "past" : i === turnNow ? "here" : "";
    for (const ring of wool) ring.visible = proving();
  }
  function tell(one, node) {
    if (story?.on) return panel();
    const asks = proving() && stage().asks[Math.max(0, one.at.station)];
    one.sign.show(lapse ? "" : asks ? (asks[0] ? `${asks[1]} of ${asks[0]} proved` : "") : node.type && node.type !== "not known yet" ? node.type : "?", tops[number.get(node)]);
    if (!asks) shared.since.value.setComponent(one.i, 0);
    if (one === me) panel();
    roster();
  }

  function wear(one, name) {
    if (one.pose === name) return;
    one.pose = name;
    for (const key in one.nik.poses) one.nik.poses[key].visible = key === name;
    if (name === "glide") one.nik.play("glide", 0);
    else if (name === "sit") one.nik.play("idle", 0);
  }

  const pace = (leg, gone, from, to) => {
    if (leg.kind === "walk") {
      pointOn(leg, gone, from);
      pointOn(leg, Math.min(leg.length, gone + 0.5), to);
      return WALK * clamp(1 - (to.y - from.y) * 0.5, 0.62, 1.15);
    }
    return GLIDE * mix(0.55, 1, ease(gone / 5)) * mix(0.5, 1, ease((leg.length - gone) / 5));
  };
  // Each one's way takes as long, next to the others', as its file took the checker.
  if (team) {
    const a = new THREE.Vector3(), b = new THREE.Vector3();
    for (const one of workers) {
      one.nominal = 0;
      for (const leg of one.legs) {
        const steps = Math.max(1, Math.ceil(leg.length / 0.3));
        for (let k = 0; k < steps; k++) one.nominal += leg.length / steps / pace(leg, ((k + 0.5) * leg.length) / steps, a, b);
        if (leg.to) one.nominal += 0.55;
      }
      one.took = one.file.steps;
    }
    const round = Math.max(...workers.map((one) => one.took)), slowest = workers.find((one) => one.took === round);
    for (const one of workers) one.pace = one.nominal / ((slowest.nominal * one.took) / round);
  }

  function enter(next) {
    const told = story.on;
    turnNow = next;
    const [one] = workers;
    Object.assign(one, { legs: stage().legs, size: stage().order.length, done: false });
    Object.assign(one.at, { leg: 0, gone: 0, station: -1, rest: 2 });
    one.sign.show("");
    reach(one, 0);
    heading();
    story.enter(stage(), playing);
    // After a scene the camera comes back to Nik.
    if (told && !story.on) Object.assign(view, { distance: NEAR, wish: lapse ? FAR : NEAR, touched: -99 });
    if (told !== story.on) label();
    section.classList.toggle("lapse", lapse && !story.on);
    panel();
  }

  function newRound() {
    if (!team) return enter((turnNow + 1) % stages.length);
    for (const one of workers) {
      one.done = false;
      Object.assign(one.at, { leg: 0, gone: 0, station: one.first - 1, rest: team ? 3.5 : 2 });
      one.sign.show("");
    }
    roster();
  }

  function travel(one, dt) {
    const { at, legs } = one;
    if (one.done) return;
    if (at.rest > 0) {
      at.rest -= dt;
      if (at.rest <= 0 && at.leg === 0) reach(one, one.first);
      return;
    }
    const leg = legs[at.leg];
    at.gone += pace(leg, at.gone, one.place, one.ahead) * (leg.kind === "walk" ? mix(0.3, 1, one.down) : 1) * dt;
    reach(one, Math.max(one.first, at.station + 1) + (leg.kind === "walk" && leg.to ? 0.9 * Math.min(1, at.gone / leg.length) : 0));
    if (at.gone >= leg.length) {
      if (leg.to) {
        at.station = team ? number.get(leg.to) : at.station + 1;
        reach(one, at.station + 1);
        tell(one, leg.to);
        at.rest = 0.55;
        // With sound he stays until the check is worked out; the others wait with him.
        if (one === me && audio?.state === "running" && !lapse && (!proving() || stage().asks[at.station][0])) hush = Math.max(0, music.play(leg.to) + 0.35 - 0.55);
        // He waits for the guard post that his check brings up.
        if (team ? watch.posts.some((post) => post.order === at.station) : stage() === guarded && [...posted.values()].includes(at.station)) at.rest = Math.max(at.rest, 1.5);
      }
      at.leg = (at.leg + 1) % legs.length;
      at.gone = 0;
      if (at.leg === 0) {
        one.done = true;
        one.sign.show("");
        roster();
        if (one === me && team) {
          $("type").textContent = `${one.file.name} is checked`;
          $("sum").textContent = $("sum").title = "What was found is put together once all files are";
        }
        if (workers.every((each) => each.done)) return newRound();
      }
      if (legs[at.leg].kind === "glide") at.rest = Math.max(at.rest, 0.45);
    }
  }

  // ---- who else is on the way: a button for each checker, a name above each
  const chips = team ? workers.map((one) => {
    const chip = Object.assign(document.createElement("button"), { type: "button" }), state = document.createElement("span"), name = document.createElement("b");
    const tag = Object.assign(document.createElement("span"), { className: "tag", textContent: one.file.name });
    chip.style.setProperty("--scarf", tag.style.borderColor = `#${SCARVES[one.i].toString(16).padStart(6, "0")}`);
    name.textContent = one.file.name;
    chip.append(name, state);
    chip.addEventListener("click", () => stayWith(one));
    $("team").append(chip);
    $("tags").append(tag);
    return { chip, state, tag };
  }) : [];
  const tags = chips.map(({ tag }) => tag);
  if (!team) {
    tags.push(Object.assign(document.createElement("span"), { className: "tag", textContent: "Nik" }));
    $("tags").append(tags[0]);
  }
  $("team").hidden = !team;
  function roster() {
    for (const [i, { chip, state }] of chips.entries()) {
      const one = workers[i], n = Math.max(0, one.at.station - one.first + 1);
      state.textContent = one.done ? "Done" : `${n} of ${one.size}`;
      chip.setAttribute("aria-pressed", one === me);
    }
  }
  function stayWith(one) {
    if (chase) { stopFollowing(); names(); }
    me = one;
    panel();
    roster();
    if (view.wish > 40) view.wish = NEAR;
    label();
    view.touched = -99;
    frame(0, now, true);
  }
  const over = new THREE.Vector3();
  function nameThem() {
    const w = canvas.clientWidth, h = canvas.clientHeight;
    for (const [i, tag] of tags.entries()) {
      over.copy(workers[i].nik.body.position);
      const far = camera.position.distanceTo(over);
      over.y += 0.85 + far * 0.012;
      over.project(camera);
      const on = (!story?.on || !!chase || !!aside) && over.z < 1 && Math.abs(over.x) < 0.96 && Math.abs(over.y) < 0.96 && (far > 14 || workers[i] !== me);
      tag.style.visibility = on ? "visible" : "hidden";
      if (on) tag.style.transform = `translate(${(((over.x + 1) / 2) * w).toFixed(1)}px,${(((1 - over.y) / 2) * h).toFixed(1)}px) translate(-50%,-100%)`;
    }
  }

  // ---- the camera: around Nik, never inside a mountain
  const view = { yaw: 0.6, pitch: 0.24, lift: 0, distance: NEAR, wish: NEAR, touched: -99, side: 1 };
  const target = new THREE.Vector3(), eyeAt = new THREE.Vector3(), centre = new THREE.Vector3(0, 6, 0);
  function look(dt, now, jump) {
    const overview = ease((view.distance - 25) / (FAR - 60));
    if (aside) return beside(dt, now, jump);
    const being = chase && calls.where(chase.trip, chase.gone);
    if (story?.on && !being) {
      flakes.visible = story.look(dt, now, jump, camera, target) < 60;
      return;
    }
    if (being) chase.trip.fixed = chase.gone;
    if (jump || (playing && now - view.touched > 3.5 && view.wish < 30 && me.greeting <= 0)) {
      const angle = being ? 0.95 : me.legs[me.at.leg].kind === "glide" ? 1.95 : 1.15, to = being ? being.heading : me.heading;
      const l = turn(view.yaw, to + angle), r = turn(view.yaw, to - angle);
      // From its left a text reads the right way round.
      const by = being || Math.abs(l) < Math.abs(r) ? l : r;
      view.yaw += by * (jump ? 1 : 1 - Math.exp(-dt * 0.55));
      view.pitch += (0.24 - view.pitch) * (jump ? 1 : 1 - Math.exp(-dt * 0.4));
    }
    view.distance *= Math.pow(view.wish / view.distance, jump ? 1 : 1 - Math.exp(-dt * 2.2));
    if (being) {
      target.copy(being.p);
      target.y += 0.5;
      report(being.back);
    } else {
      target.copy(me.nik.body.position);
      target.y += 0.45;
    }
    const put = (p) => eyeAt.set(Math.sin(view.yaw) * Math.cos(p), Math.sin(p), Math.cos(view.yaw) * Math.cos(p));
    let need = 0;
    const base = Math.max(view.pitch, mix(-1, 0.55, overview));
    for (; need < 1.2 && base + need < 1.45; need += 0.05) {
      put(base + need);
      let free = true;
      for (let k = 0.18; k <= 1.05 && free; k += 0.08) {
        const d = Math.min(view.distance, 60) * k;
        if (target.y + eyeAt.y * d < field.heightAt(target.x + eyeAt.x * d, target.z + eyeAt.z * d) + 0.25 + 0.35 * k) free = false;
      }
      if (free) break;
    }
    view.lift += (need - view.lift) * (jump ? 1 : 1 - Math.exp(-dt * (need > view.lift ? 6 : 1.2)));
    put(Math.min(1.5, base + view.lift));
    target.lerp(centre, overview);
    camera.position.copy(target).addScaledVector(eyeAt, view.distance);
    const floor = field.heightAt(camera.position.x, camera.position.z) + 0.45;
    if (camera.position.y < floor) camera.position.y = floor;
    camera.lookAt(target);
    shared.hazeFar.value = clearTo(view.distance);
    flakes.visible = view.distance < 60;
  }

  const gazeTo = new THREE.Vector3(), q = new THREE.Quaternion(), up = new THREE.Vector3();
  function animate(one, dt, now, jump) {
    const { at, legs, nik, place, ahead } = one;
    one.greeting = Math.max(0, one.greeting - dt);
    const leg = legs[at.leg], flying = leg.kind === "glide" && (at.gone > 0 || (jump && at.rest <= 0));
    pointOn(leg, at.gone, place);
    pointOn(leg, Math.min(leg.length, at.gone + 0.6), ahead);
    if (ahead.distanceToSquared(place) < 0.01) {
      pointOn(leg, Math.max(0, at.gone - 0.6), ahead);
      ahead.subVectors(place, ahead);
    } else ahead.sub(place);
    const flat = Math.hypot(ahead.x, ahead.z) || 1;
    let wish = Math.atan2(ahead.x, ahead.z);
    const greets = one.greeting > 0;
    if (greets && !flying) wish = Math.atan2(camera.position.x - place.x, camera.position.z - place.z);
    const swing = turn(one.heading, wish);
    one.heading += swing * (jump ? 1 : 1 - Math.exp(-dt * (greets ? 7 : 5)));
    const left = leg.length - at.gone;
    const walking = !flying && playing && !greets && !one.done && !hush && at.rest <= 0 && !chase && !aside;
    nik.body.position.copy(place);
    nik.body.position.y += FEET;
    const { body } = nik;
    body.rotation.order = "YXZ";
    body.scale.setScalar(SIZE);
    if (flying) {
      wear(one, "glide");
      one.down = one.going = 0;
      one.still = 1;
      if (left < 5.5) nik.play("land", 0.15);
      nik.move("glide", dt);
      const flare = ease(1 - left / 4.5), off = ease(at.gone / 3);
      const steep = Math.atan2(-ahead.y, flat);
      one.pitch += (mix(0.15, clamp(steep, 0, 0.9) + 0.1, off) * (1 - flare) - 0.25 * flare - one.pitch) * (jump ? 1 : 1 - Math.exp(-dt * 5));
      body.position.y += 0.35 * off * (1 - flare) + Math.sin(now * 1.7) * 0.06 * off;
      body.rotation.set(one.pitch, one.heading, clamp(-swing * 1.6, -0.6, 0.6) + Math.sin(now * 0.9) * 0.05 + (greets ? Math.sin(one.greeting * 7) * 0.35 * Math.min(1, one.greeting) : 0));
      nik.poses.glide.rotation.x = GLIDE_TILT * (1 - flare);
      // Flat in the air he still looks where he is going.
      nik.bend("glide_neck", "x", -0.35 * (1 - flare));
      nik.bend("glide_head", "x", -0.6 * (1 - flare));
    } else {
      // On four paws while he is on his way; he sits up when he stays.
      one.still = walking ? 0 : one.still + dt;
      const four = walking || (one.still < 0.9 && !greets && !one.done);
      one.down = jump ? +walking : clamp(one.down + (four ? dt : -dt) / 0.3, 0, 1);
      one.going += ((walking ? 1 : 0) - one.going) * (jump ? 1 : 1 - Math.exp(-dt * 12));
      const slope = Math.atan2(ahead.y, flat), sits = one.down < 0.5;
      wear(one, sits ? "sit" : "run");
      if (sits) {
        nik.move("sit", dt);
        const bow = ease(one.down * 2);
        let leap = 0;
        if (greets) {
          const g = 2.8 - one.greeting;
          if (g > 0.35 && g < 0.85) leap = Math.sin(((g - 0.35) / 0.5) * Math.PI) * 0.45;
        }
        one.pitch = bow * 0.62;
        body.position.y += leap - bow * 0.12;
        nik.bend("sit_head", "x", -one.pitch * 0.6);
        body.rotation.set(one.pitch, one.heading, 0);
      } else {
        const up = 1 - ease((one.down - 0.5) * 2);
        // The way covered turns the bound, so the paws stand still on the ground.
        const far = one.stood.distanceTo(place), size = clamp(1 - slope * 0.45, 0.62, 1.1);
        if (far < 1) one.bound += far / SIZE / (BOUND * size);
        if (!walking && one.going < 0.05) one.bound = 0.3;
        one.pitch += (-slope - one.pitch) * (jump || one.pitch > 0.6 ? 1 : 1 - Math.exp(-dt * 10));
        const tilt = one.pitch - up * 0.55;
        body.position.set(place.x + Math.sin(one.pitch) * Math.sin(one.heading) * FEET, place.y + Math.cos(one.pitch) * FEET, place.z + Math.sin(one.pitch) * Math.cos(one.heading) * FEET);
        body.rotation.set(tilt, one.heading, clamp(-swing * 0.35, -0.25, 0.25) * one.going);
        // Where the ground bends under him, each paw finds its own height.
        const sin = Math.sin(one.pitch), cos = Math.cos(one.pitch), dx = Math.sin(one.heading) * SIZE, dz = Math.cos(one.heading) * SIZE;
        const here = field.heightAt(place.x, place.z), firm = Math.abs(place.y - here) < 0.2;
        run(nik, one.bound, one.going, size, now, (z) => firm ? clamp(((field.heightAt(place.x + dx * z * cos, place.z + dz * z * cos) - here) / SIZE + z * sin) * cos, -0.5, 0.5) * (1 - up) : 0);
      }
    }
    one.stood.copy(place);
    if (one === me) shared.nik.value.set(place.x, body.position.y - FEET, place.z);
    body.updateMatrixWorld(true);

    // ---- eyes
    if (now > one.nextGaze) {
      one.gazeWander = [(Math.random() - 0.5) * 0.7, (Math.random() - 0.4) * 0.35];
      one.nextGaze = now + 1.2 + Math.random() * 2.5;
    }
    if (now > one.blinkAt) {
      one.blink = 0.2;
      one.blinkAt = now + 2.5 + Math.random() * 3.5;
    }
    one.blink = Math.max(0, one.blink - dt);
    for (const { eye, lid, pose: owner } of nik.eyes) {
      if (owner !== one.pose) continue;
      eye.getWorldQuaternion(q).invert();
      if (greets) gazeTo.subVectors(camera.position, body.position).normalize().applyQuaternion(q);
      else gazeTo.set(one.gazeWander[0], one.gazeWander[1], 1).normalize();
      if (gazeTo.z < 0.86) {
        const wide = Math.hypot(gazeTo.x, gazeTo.y) || 1;
        gazeTo.set((gazeTo.x / wide) * 0.51, (gazeTo.y / wide) * 0.51, 0.86);
      }
      eye.material.uniforms.gaze.value.copy(gazeTo);
      const shut = lid ? 1 - Math.min(1, lid.scale.y) : 0;
      eye.material.uniforms.closed.value = Math.max(one.blink > 0 ? Math.sin((one.blink / 0.2) * Math.PI) : 0, shut);
    }
  }
  function frame(dt, now, jump = false) {
    shared.since.value.addScalar(dt);
    for (const one of workers) one.sign.age(dt);
    if (chase && playing) chase.gone += dt;
    if (aside && playing) aside.gone = (aside.gone + dt) % camp.round;
    if (chase && chase.gone > chase.end) { follow(chase.number + 1); jump = true; }
    if (story?.on) {
      if (story.step(playing && !chase && !aside && me.greeting <= 0 ? dt : 0, playing, !!(chase || aside))) { newRound(); jump = true; }
      else if (!chase && !aside) panel();
    } else if (playing && !chase && !aside) {
      if (hush > 0) hush = Math.max(0, hush - dt);
      else for (const one of workers) if (one.greeting <= 0) {
        // Small steps, so that no station is jumped over in the time lapse.
        const all = dt * one.pace * (lapse ? LAPSE : 1), n = Math.ceil(all / 0.05);
        for (let k = 0; k < n; k++) travel(one, all / n);
      }
    }
    for (const one of workers) animate(one, dt, now, jump);
    look(dt, now, jump);
    camera.updateMatrixWorld();
    for (const one of workers) one.sign.yield(dt, camera, one.nik.body.position, jump);
    const pixel = ((2 * Math.tan((camera.fov * Math.PI) / 360)) / (canvas.clientHeight * renderer.getPixelRatio())) / SIZE;
    for (const one of workers) one.nik.pixel.value = pixel;
    coat.pixel.value = pixel;
    calls.move(now, camera);
    watch.move(now, camera, shared.reached.value.x, jump || !playing, stands);
    marks?.move(turnNow - story.before.length, workers[0].at.station, now, jump || !playing);
    if (aside) camp.move(aside.gone, camera);
    else shared.fire.value.w = 0;
    woods.sort(camera);
    plants.move(camera, field.heightAt(camera.position.x, camera.position.z));
    shade.draw(scene, aside ? camp.middle : me.nik.body.position);
    reel.take(scene, camera, camera.position.distanceTo(me.nik.body.position));
    nameThem();
  }

  // ---- following a value through the calls instead of Nik
  const beings = { text: "A text", tree: team ? "A list of entries" : "A Json value", number: "A number" };
  let chase = null;
  function follow(number) {
    if (chase) chase.trip.fixed = undefined;
    const trip = calls.trips[number % calls.trips.length];
    chase = { trip, number: number % calls.trips.length, gone: calls.before(trip, 7), end: calls.round(trip), back: null };
    chase.from = chase.gone;
    trip.fixed = chase.gone;
  }
  function report(back) {
    const { trip } = chase, node = map.order.find((one) => one.id === trip.id), here = map.feet[node.fn].name, there = trip.end.name;
    $("done").style.transform = `scaleX(${(chase.gone - chase.from) / (chase.end - chase.from)})`;
    if (chase.back === back) return;
    chase.back = back;
    const strong = (text) => Object.assign(document.createElement("b"), { textContent: text });
    $("fn").textContent = `${here}, line ${node.line}`;
    $("count").textContent = `Call ${chase.number + 1} of ${calls.trips.length}`;
    $("code").textContent = $("code").title = node.code;
    if (back) $("type").replaceChildren(`${beings[trip.back]} comes back to `, strong(here));
    else $("type").replaceChildren(`${beings[trip.out]} goes over to `, strong(there));
    $("sum").textContent = $("sum").title = back ? "The result of the call" : here === there ? "The function calls itself" : "The argument of the call";
  }
  // ---- calls side by side, shown at the campfire in the valley
  const SIDE = 3.1; // from here both rainbows stand behind the fire
  let aside = null;
  function gather(on) {
    aside = on ? { gone: 0, said: "" } : null;
    camp.all.visible = !!on;
    calls.bow.visible = calls.crowd.visible = !on;
    view.lift = 0;
    if (on) Object.assign(view, { yaw: SIDE, pitch: 0.36 });
    else tell(me, nodeOf(me));
  }
  function beside(dt, now, jump) {
    view.distance *= Math.pow(view.wish / view.distance, jump ? 1 : 1 - Math.exp(-dt * 2.2));
    if (playing && now - view.touched > 3.5) view.yaw += (SIDE + 0.25 * Math.sin(aside.gone * 0.16) - view.yaw) * (1 - Math.exp(-dt * 0.5));
    // A narrow screen needs more room to show both rainbows.
    const far = view.distance * Math.max(1, 1.05 / camera.aspect), pitch = clamp(view.pitch, 0.08, 1.45);
    target.copy(camp.middle);
    camera.position.set(Math.sin(view.yaw) * Math.cos(pitch), Math.sin(pitch), Math.cos(view.yaw) * Math.cos(pitch)).multiplyScalar(far).add(target);
    camera.position.y = Math.max(camera.position.y, field.heightAt(camera.position.x, camera.position.z) + 0.6);
    camera.lookAt(target);
    shared.hazeFar.value = clearTo(far);
    flakes.visible = far < 60;
    const { line, what, more } = camp.said(aside.gone);
    $("done").style.transform = `scaleX(${aside.gone / camp.round})`;
    if (aside.said === what) return;
    aside.said = what;
    $("fn").textContent = "Sketch";
    $("count").textContent = "Not in the Json program";
    $("code").textContent = $("code").title = CODE[line];
    $("type").textContent = what;
    $("sum").textContent = $("sum").title = more;
  }
  function stopFollowing() {
    if (!chase) return;
    chase.trip.fixed = undefined;
    chase = null;
    tell(me, nodeOf(me));
  }

  function greet() {
    const { nik } = me, one = me;
    if (one.greeting > 0) return;
    one.greeting = 2.8;
    if (one.pose === "sit") {
      nik.play("look", 0.4);
      setTimeout(() => one.pose === "sit" && nik.play("idle", 0.5), 2900);
    }
    wanted = true;
    if (!running) spin(3);
  }

  // ---- size, and less to draw where drawing is slow
  let ratio = Math.min(devicePixelRatio || 1, 2);
  function grow(share) {
    plants.thin(share);
    for (const one of workers) one.nik.comb(Math.round(mix(14, SHELLS, share)));
  }
  grow(HAND);
  // What is missed least goes first. Each step says whether it changed anything.
  const steps = [
    () => ratio > 1.5 && (ratio = 1.5),
    () => (grow(0.3), true),
    () => reel.rich && !(reel.rich = false),
    () => ratio > 1.2 && (ratio = 1.2),
    () => (grow(0.12), true),
    () => ratio > 0.8 && (ratio = 0.8),
  ];
  function lighter() {
    while (steps.length) if (steps.shift()()) return fit();
  }
  function fit() {
    const w = canvas.clientWidth, h = canvas.clientHeight;
    if (!w || !h) return;
    renderer.setPixelRatio(ratio);
    renderer.setSize(w, h, false);
    reel.size(Math.round(w * ratio), Math.round(h * ratio));
    camera.aspect = w / h;
    camera.fov = w < h ? 46 : 38;
    camera.updateProjectionMatrix();
    sizes.value = (h * ratio) / (2 * Math.tan((camera.fov * Math.PI) / 360));
    wanted = true;
  }
  const sized = new ResizeObserver(fit);
  sized.observe(canvas);

  // ---- the clock
  let last = 0, now = 0, slow = 0, seen = 0, running = false, until = 0, away = true, asked = 0;
  // Under reduced motion nothing moves until someone asks for it.
  const still = () => calm.matches && !playing && now > until;
  function tick(ms) {
    const real = (ms - last) / 1000, dt = clamp(real, 0, 0.05);
    last = ms;
    const quiet = still();
    if (!quiet) {
      now += dt;
      shared.time.value = now;
    }
    const settling = Math.abs(view.wish / view.distance - 1) > 0.002;
    if (!quiet || wanted || settling || pointers.size) frame(quiet ? 0 : dt, now, quiet && !settling);
    if (quiet && settling) look(dt, now, false);
    wanted = false;
    if (real > 0 && real < 1 && !quiet) {
      slow = mix(slow, real, 0.05);
      if (++seen > 60 && slow > 0.03 && steps.length) {
        lighter();
        // Far too slow: two steps at once.
        if (slow > 0.07) lighter();
        seen = 0;
      }
    }
    asked = requestAnimationFrame(tick);
  }
  const spin = (seconds) => { until = now + seconds; };

  // ---- hands
  const pointers = new Map();
  let moved = 0, apart = 0;
  canvas.addEventListener("pointerdown", (e) => {
    canvas.setPointerCapture(e.pointerId);
    pointers.set(e.pointerId, [e.clientX, e.clientY]);
    if (pointers.size === 1) moved = 0;
    apart = 0;
  }, { signal });
  canvas.addEventListener("pointermove", (e) => {
    const p = pointers.get(e.pointerId);
    if (!p) {
      canvas.style.cursor = onNik(e) ? "pointer" : "";
      return;
    }
    const dx = e.clientX - p[0], dy = e.clientY - p[1];
    pointers.set(e.pointerId, [e.clientX, e.clientY]);
    moved += Math.abs(dx) + Math.abs(dy);
    view.touched = now;
    if (pointers.size === 1) {
      view.yaw -= dx * 0.007;
      // What the mountains lifted the camera by belongs to the hand now.
      view.pitch = clamp(Math.max(view.pitch, view.pitch + view.lift * 0.2) + dy * 0.005, -0.25, 1.4);
    } else {
      const [a, b] = [...pointers.values()], d = Math.hypot(a[0] - b[0], a[1] - b[1]);
      if (apart) zoom(apart / d);
      apart = d;
    }
    wanted = true;
  }, { signal });
  const lift = (e) => {
    if (!pointers.delete(e.pointerId)) return;
    if (e.type === "pointerup" && moved < 8 && onNik(e)) onNik(e) === me ? greet() : stayWith(onNik(e));
  };
  canvas.addEventListener("pointerup", lift, { signal });
  canvas.addEventListener("pointercancel", lift, { signal });
  function onNik(e) {
    const box = canvas.getBoundingClientRect();
    // The nearest under the finger, if any.
    let best = null, near = Infinity;
    for (const one of workers) {
      const { position } = one.nik.body, p = up.copy(position).project(camera);
      if (p.z > 1) continue;
      const x = ((p.x + 1) / 2) * box.width, y = ((1 - p.y) / 2) * box.height, far = camera.position.distanceTo(position);
      if (Math.hypot(e.clientX - box.left - x, e.clientY - box.top - y) < Math.max(26, (sizes.value / ratio / far) * 0.95) && far < near) [best, near] = [one, far];
    }
    return best;
  }
  function zoom(by) {
    view.wish = clamp(view.wish * by, 4, FAR);
    label();
    wanted = true;
  }
  const label = () => { $("far").textContent = view.wish > 40 ? "Close up" : "Whole range"; };
  // The wheel scrolls the page; with Ctrl or Cmd, and by pinching a trackpad,
  // it goes nearer.
  canvas.addEventListener("wheel", (e) => {
    if (!e.ctrlKey && !e.metaKey) return;
    e.preventDefault();
    zoom(Math.exp(clamp(e.deltaY, -80, 80) * 0.0022));
  }, { passive: false, signal });
  canvas.addEventListener("keydown", (e) => {
    const step = { ArrowLeft: [-0.12, 0], ArrowRight: [0.12, 0], ArrowUp: [0, 0.08], ArrowDown: [0, -0.08] }[e.key];
    if (step) {
      view.yaw += step[0];
      view.pitch = clamp(view.pitch + step[1], -0.25, 1.4);
      view.touched = now;
    } else if (e.key === "+" || e.key === "-") zoom(e.key === "+" ? 0.85 : 1.18);
    else if (e.key === "Enter") greet();
    else if (e.key === " ") toggle();
    else return;
    e.preventDefault();
    wanted = true;
  }, { signal });
  function toggle() {
    playing = !playing;
    $("go").textContent = playing ? "Pause" : "Walk on";
    wanted = true;
  }
  $("go").textContent = playing ? "Pause" : "Start walking";
  $("go").addEventListener("click", toggle, { signal });
  // Sound only when asked for; browsers also allow it only after a click.
  $("sound").addEventListener("click", async () => {
    if (!audio) {
      audio = new AudioContext();
      music = instrument(audio);
    }
    const on = $("sound").getAttribute("aria-pressed") !== "true";
    $("sound").setAttribute("aria-pressed", on);
    $("sound").textContent = on ? "Sound off" : "Sound on";
    await (on ? audio.resume() : audio.suspend());
    if (on && me.at.station >= me.first && audio.state === "running") music.play(nodeOf(me));
  }, { signal });
  document.addEventListener("visibilitychange", () => {
    if (audio && $("sound").getAttribute("aria-pressed") === "true") document.hidden ? audio.suspend() : audio.resume();
  }, { signal });
  const names = () => {
    $("data").textContent = chase ? "Back to Nik" : "Follow the data";
    $("both").textContent = aside ? "Back to Nik" : "Side by side";
  };
  $("both").addEventListener("click", () => {
    stopFollowing();
    gather(!aside);
    if (aside && !playing) toggle();
    names();
    view.wish = aside ? 14 : NEAR;
    view.touched = -99;
    label();
    frame(0, now, true);
  }, { signal });
  $("data").addEventListener("click", () => {
    if (aside) gather(false);
    if (chase) stopFollowing();
    else {
      follow(0);
      // Asking for the ride is asking for motion.
      if (!playing) toggle();
    }
    names();
    view.wish = chase ? 6.5 : NEAR;
    view.touched = -99;
    label();
    frame(0, now, true);
  }, { signal });
  $("far").addEventListener("click", () => {
    if (aside) { gather(false); names(); view.wish = NEAR; }
    view.wish = view.wish > 40 ? NEAR : FAR;
    view.touched = now;
    label();
    wanted = true;
  }, { signal });
  // What comes before the first walk and after the last one (journey.js).
  const story = team ? null : way.journey(THREE, { data: crab, map, field, scene, ground, shared, view, one: me, small, keep: [sky, ground, flakes, hemi, sun, me.nik.body], second: () => wake(model.slice(0), scene), limbs: { size: SIZE, feet: FEET, aspect: () => camera.aspect, canvas: () => canvas } });
  if (story) {
    stages.unshift(...story.before);
    stages.push(...story.after);
    story.wake = () => { wanted = true; };
  }
  const themed = new MutationObserver(dress);
  themed.observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", dress, { signal });

  dress();
  fit();
  // Puts everyone on a given leg of the way.
  const seek = (leg, part = 0) => {
    for (const one of workers) {
      const { at, legs } = one;
      at.leg = clamp(leg, 0, legs.length - 1);
      at.gone = legs[at.leg].length * part;
      at.rest = 0;
      at.station = one.first - 1;
      for (let i = 0; i < at.leg; i++) if (legs[i].to) at.station = team ? number.get(legs[i].to) : at.station + 1;
      reach(one, at.station + 1);
      tell(one, nodeOf(one));
    }
  };
  if (!team) {
    const groupOf = (one) => one.group ?? (one.walk === undefined ? "Nik the checker" : "Nik the prover");
    for (const group of new Set(stages.map(groupOf))) {
      const box = Object.assign(document.createElement("optgroup"), { label: group });
      for (const [i, one] of stages.entries()) if (groupOf(one) === group) box.append(new Option(one.name, i));
      $("stage").append(box);
    }
    $("steps").append(...stages.map(() => document.createElement("i")));
    $("stage").addEventListener("change", () => {
      if (aside) gather(false);
      stopFollowing();
      names();
      enter(Number($("stage").value));
      frame(0, now, true);
    }, { signal });
  }
  $("walks").hidden = $("fast").hidden = team;
  const hurry = (on) => {
    lapse = on;
    section.classList.toggle("lapse", on && !story?.on);
    $("fast").textContent = on ? "Normal pace" : "Time lapse";
    workers[0].sign.show("");
  };
  $("fast").addEventListener("click", () => {
    if (aside) gather(false);
    stopFollowing();
    names();
    hurry(!lapse);
    if (lapse && !playing) toggle();
    view.wish = lapse ? FAR : NEAR;
    view.touched = now;
    label();
    panel();
    wanted = true;
  }, { signal });
  $("whole").hidden = team;
  // From the source to the running program in a few minutes: the scenes at
  // their own pace, the walks between them in time lapse.
  $("whole").addEventListener("click", () => {
    if (aside) gather(false);
    stopFollowing();
    names();
    enter(0);
    hurry(true);
    seek(0);
    if (!playing) toggle();
    label();
    panel();
    wanted = true;
  }, { signal });
  if (!team) enter(0);
  seek(0);
  shared.since.value.setScalar(9);
  for (const one of workers) {
    one.sign.age(9);
    one.at.rest = 1.2;
  }
  // Nothing is drawn while the section is out of sight.
  const seenAt = new IntersectionObserver((entries) => {
    const gone = !entries.at(-1).isIntersecting;
    if (gone === away) return;
    away = gone;
    cancelAnimationFrame(asked);
    if (!away) asked = requestAnimationFrame((ms) => { last = ms; tick(ms); });
  });
  seenAt.observe(canvas);
  // The graphics card gets its programs ready without holding up the page.
  renderer.setRenderTarget(reel.target);
  await renderer.compileAsync(scene, camera);
  renderer.setRenderTarget(null);
  frame(0, now, true);

  function close() {
    cancelAnimationFrame(asked);
    for (const one of [seenAt, sized, themed]) one.disconnect();
    closing.abort();
    audio?.close();
    story?.close();
    $("sound").setAttribute("aria-pressed", false);
    $("sound").textContent = "Sound on";
    hurry(false);
    for (const id of ["tags", "team", "stage", "steps"]) $(id).replaceChildren();
    scene.traverse((one) => {
      one.geometry?.dispose();
      for (const skin of [one.material ?? []].flat()) skin.dispose();
    });
    for (const one of [reel, sheets, shade, woods]) one.dispose();
    renderer.dispose();
    renderer.forceContextLoss();
    // A canvas whose context is gone draws nothing more: take a fresh one.
    canvas.replaceWith(canvas.cloneNode());
  }
}
const GLIDE_TILT = 1.05;

// The checker's walks over a program of one file. What each was for is the
// compiler's own word (`for` of `nikaia check --walk`, `walks` in route.json).
const CHECKS = {
  ledger: ["Collecting promises", (i, n) => (i ? "The whole way again. " : "Nik puts up a board at every function. ") + (i + 1 < n ? "What it promises is still being worked out." : "Now it says whether the function can fail, can pause or only borrows.")],
  check: ["The real check", () => "From house to house: a green tick where types were compared and fit."],
};
const checks = (walks) => walks.map((word, at) => {
  const same = walks.filter((one) => one === word).length, i = walks.slice(0, at).filter((one) => one === word).length;
  const [name, about] = CHECKS[word] ?? [word, () => "Walks every expression once more."];
  return { for: word, name: same > 1 ? `${name}, round ${i + 1} of ${same}` : name, about: about(i, same) };
});
// The prover's walks, in the order in which the compiler makes them (measured
// on the Json example). `walk` names his way in rounds.json, `like` one that is
// the same way.
const PROOFS = [
  { for: "gather", name: "Looking around", walk: 0, about: "Now as the prover: the same mountains, statement by statement, with no question yet." },
  { for: "gather", name: "Looking around: first questions", walk: 1, about: "A white flag goes up for each question to the solver." },
  { for: "gather", name: "Looking around: facts from longest", walk: 2, about: "Twice through longest, for facts the others can use. More flags go up." },
  { for: "prove", name: "Proving", walk: 3, about: "What is proved turns golden. What is not falls over, and is checked when the program runs." },
  { for: "gather", name: "Looking around: through loops", walk: 4, like: 2, about: "Through longest again, now looking through its loops. Its questions are asked anew." },
  { for: "prove", name: "Proving: through loops", walk: 5, like: 3, about: "The last walk settles them. At each bounded loop a guard post goes up." },
];
const PROVER = 0xe0a81c, LAPSE = 70;

// Whoever works beside others wears a scarf in his own colour.
const SCARVES = [0xd8452f, 0x2f7fd0, 0xe0a81c];
function scarf(nik, colour) {
  const wool = new THREE.MeshStandardMaterial({ color: colour, roughness: 0.85, side: THREE.DoubleSide });
  const world = new THREE.Quaternion(), rings = [];
  for (const [bone, wide, up, front] of SCARF_AT) {
    const ring = new THREE.Mesh(hoop(wide, 0.2, 0.24), wool), hold = new THREE.Group();
    nik.body.updateMatrixWorld(true);
    nik.bones[bone].getWorldQuaternion(world);
    hold.quaternion.copy(world.invert());
    ring.position.set(0, up, front);
    ring.frustumCulled = false;
    hold.add(ring);
    nik.bones[bone].add(hold);
    rings.push(ring);
  }
  return rings;
}
const SCARF_AT = [["sit_head", 0.72, -0.05, 0], ["glide_neck", 0.7, 0, 0]];
function hoop(wide, thick, high) {
  const at = [], n = [], index = [], U = 40, V = 10;
  for (let i = 0; i <= U; i++) for (let j = 0; j <= V; j++) {
    const a = (i / U) * Math.PI * 2, b = (j / V) * Math.PI * 2, out = wide + Math.cos(b) * thick;
    at.push(Math.sin(a) * out, Math.sin(b) * high + 0.02 * Math.sin(a * 5), Math.cos(a) * out);
    n.push(Math.sin(a) * Math.cos(b), Math.sin(b), Math.cos(a) * Math.cos(b));
    if (i < U && j < V) {
      const k = i * (V + 1) + j;
      index.push(k, k + V + 1, k + 1, k + 1, k + V + 1, k + V + 2);
    }
  }
  const shape = new THREE.BufferGeometry();
  shape.setAttribute("position", new THREE.BufferAttribute(new Float32Array(at), 3));
  shape.setAttribute("normal", new THREE.BufferAttribute(new Float32Array(n), 3));
  shape.setIndex(index);
  return shape;
}
