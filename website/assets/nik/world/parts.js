// Light, trails, snow and Nik's body, taken from land.js.
import * as THREE from "../../js/vendor/three-0.187.0.min.js";
import { FUR_VERTEX, furFragment, EYE_VERTEX, EYE_FRAGMENT, hairTexture } from "../nik-parts.js";
import { HAZE, NOISE, clearTo } from "./terrain.js";
import { PICK } from "./landmarks.js";
const mix = (a, b, t) => a + (b - a) * t, SIZE = 0.3;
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
const shared = { gaze: { value: new THREE.Vector4(0, 0, 0, 0) }, rider: { value: new THREE.Vector4(0, 0, 0, 0) }, fire: { value: new THREE.Vector4(0, 0, 0, 0) }, landMap: { value: null }, hillMap: { value: null }, castMap: { value: null }, castAt: { value: new THREE.Matrix4() }, landWide: { value: 1 }, hazeFar: { value: clearTo(0) }, toSun: { value: toSun }, stars: { value: 0 }, tint: { value: new THREE.Color() }, time: { value: 0 }, nik: { value: new THREE.Vector3() }, reached: { value: new THREE.Vector3() }, since: { value: new THREE.Vector3(9, 9, 9) }, from: { value: new THREE.Vector3(0, 1e9, 1e9) }, wool0: { value: new THREE.Color() }, wool1: { value: new THREE.Color() }, wool2: { value: new THREE.Color() }, dyed: { value: 0 } };
// Up to three checkers are on their way at once, each with its own stretch of
// the order: `from` says where a stretch begins, `pick` finds the right one.
for (const [key, value] of Object.entries(DAY)) if (value > 1000 && !shared[key]) shared[key] = { value: new THREE.Color() };
// It is always day here for now (owner, 2026-12-24); the colours of the night stay.
const isDark = () => false;

const LIT = `${HAZE} uniform vec3 skyLight,snow;`;

// The footpaths of the checker, one mesh for all.
function trails(map, field, sheets) {
  const WIDE = 0.2;
  const position = [], along = [], side = [], out = [], index = [];
  map.order.forEach((node) => {
    const line = [];
    for (let i = 1; i < node.ridge.length; i++) {
      const [ax, az] = node.ridge[i - 1], [bx, bz] = node.ridge[i], steps = Math.ceil(Math.hypot(bx - ax, bz - az) / 0.28);
      for (let k = i === 1 ? 0 : 1; k <= steps; k++) line.push([mix(ax, bx, k / steps), mix(az, bz, k / steps)]);
    }
    for (let round = 0; round < 6; round++) for (let i = 1; i < line.length - 1; i++) for (const c of [0, 1]) line[i][c] = (line[i - 1][c] + 2 * line[i][c] + line[i + 1][c]) / 4;
    let far = 0;
    line.forEach(([x, z], i) => {
      if (i) far += Math.hypot(x - line[i - 1][0], z - line[i - 1][1]);
      const [px, pz] = line[Math.max(0, i - 1)], [qx, qz] = line[Math.min(line.length - 1, i + 1)], l = Math.hypot(qx - px, qz - pz) || 1;
      const nx = -(qz - pz) / l, nz = (qx - px) / l, at = position.length / 3;
      for (const s of [-1, 0, 1]) {
        const u = x + nx * s * WIDE, v = z + nz * s * WIDE;
        position.push(u, field.heightAt(u, v) + 0.02, v); along.push(far);
        side.push(s);
        out.push(nx * s, nz * s);
      }
      if (i) index.push(at - 3, at - 2, at, at - 2, at + 1, at, at - 2, at - 1, at + 1, at - 1, at + 2, at + 1);
    });
  });
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(position), 3));
  geometry.setAttribute("along", new THREE.BufferAttribute(new Float32Array(along), 1));
  geometry.setAttribute("side", new THREE.BufferAttribute(new Float32Array(side), 1));
  geometry.setAttribute("out2", new THREE.BufferAttribute(new Float32Array(out), 2));
  geometry.setIndex(new THREE.BufferAttribute(new Uint32Array(index), 1));
  const material = new THREE.ShaderMaterial({
    uniforms: { ...shared, turfMap: sheets.turf }, transparent: true, depthWrite: false, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -4,
    vertexShader: `attribute float side,along; varying float vL; attribute vec2 out2; varying vec3 vW; varying float vS;
      // Seen from afar it is drawn a little broader, or it would vanish.
      void main(){float far=smoothstep(35.,130.,length(position-cameraPosition));vW=position+vec3(out2.x,.9,out2.y)*far*.16;vS=side;vL=along;gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}`,
    fragmentShader: `varying vec3 vW; varying float vS,vL; uniform vec3 trail; uniform sampler2D turfMap; ${NOISE} ${LIT}
      float pad(vec2 q,vec2 r,float s){float d=length(q/r);return smoothstep(1.+s,1.-s,d);}
      void main(){float eye=length(vW-cameraPosition),far=smoothstep(30.,110.,eye);
      vec4 earth=texture2D(turfMap,vW.xz*.5);
      // Trodden by small feet only: the grass grows in from both sides, no edge is straight.
      float ragged=(vnoise(vW.xz*2.3)-.5)*.5+(vnoise(vW.xz*9.)-.5)*.45+(vnoise(vW.xz*31.)-.5)*.35, s=abs(vS);
      float bare=smoothstep(1.,.25,s+ragged*(.35+.65*s))*smoothstep(1.,.8,s);
      vec3 soil=trail*(.72+.5*earth.b);
      // Paws, left and right in turn: a pad and four toes, which point to where the checker walks.
      float n=floor(vL/.19),lr=mod(n,2.)<.5?-1.:1.,up=vL-(n+.42)*.19,paw=0.,e=clamp(fwidth(vL)*9.,.10,.7);
      { vec2 q=vec2(vS*.2-lr*.066,up); paw=pad(q+vec2(0.,.018),vec2(.042,.034),e);
        for(int i=0;i<4;i++){float k=float(i)-1.5;paw=max(paw,pad(q-vec2(k*.026,.046-abs(k)*.011),vec2(.0125,.0185),e));} }
      paw*=smoothstep(30.,12.,eye); soil=mix(soil,trail*vec3(.17,.13,.10),paw);
      vec3 N=normalize(vec3((.5-earth.r)*1.6,1.,(.5-earth.g)*1.6));
      vec3 c=soil*(sunColour*max(dot(N,toSun),0.)*groundSun(vW)+skyLight*.6);
      gl_FragColor=vec4(withHaze(c,vW,cameraPosition),max(bare*mix(.62,.45,far),paw*.85));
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
async function wake(model, scene, size = SIZE) {
  const gltf = await new THREE.GLTFLoader().setMeshoptDecoder(THREE.MeshoptDecoder).parseAsync(model, "");
  const hairs = { value: hairTexture(THREE) }, pixel = { value: 0.002 }, fells = [];
  const body = new THREE.Group(), poses = {}, mixers = {}, rest = {}, bones = {}, eyes = [];
  body.scale.setScalar(size);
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

export { DAY, NIGHT, toSun, shared, isDark, LIT, trails, lights, sizes, snowfall, wake };
