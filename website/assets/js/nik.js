// Nik, the flying squirrel on the home page: a furry 3D model to turn in any
// direction. The section shows a still picture first; the model and three.js
// are fetched when the section comes near the screen, from this site itself
// (the privacy page promises that no file comes from elsewhere). Without
// script or WebGL 2 the still picture stays.

const stage = document.getElementById("nik");
const canvas = stage.querySelector("canvas");
const still = stage.querySelector(".nik-still");
const controls = stage.querySelector(".nik-controls");
const hint = stage.querySelector(".nik-hint");
const status = stage.querySelector(".nik-status");
const message = status.querySelector("span");
const bar = status.querySelector("progress");
const loadButton = status.querySelector("button");
const poseButtons = [...controls.querySelectorAll("[data-pose]")];

if (navigator.connection?.saveData) {
  // About 1.3 MB: a visitor who saves data decides.
  status.hidden = loadButton.hidden = false;
  loadButton.addEventListener("click", load, { once: true });
} else {
  const near = new IntersectionObserver((entries) => {
    if (!entries.some((e) => e.isIntersecting)) return;
    near.disconnect();
    load();
  }, { rootMargin: "400px" });
  near.observe(stage);
}

async function load() {
  loadButton.hidden = true;
  if (!document.createElement("canvas").getContext("webgl2")) {
    return tell("This is a still picture. The 3D model needs a browser with WebGL 2.");
  }
  tell("Loading the 3D model");
  bar.hidden = false;
  try {
    await start();
    status.hidden = true;
  } catch (error) {
    console.error(error);
    bar.hidden = true;
    tell("The 3D model could not be loaded. Please reload the page.");
  }
}

function tell(text) {
  status.hidden = false;
  message.textContent = text;
}

// Fetches the model and shows the progress.
async function fetchModel() {
  const answer = await fetch(stage.dataset.model);
  if (!answer.ok) throw new Error(`${stage.dataset.model}: ${answer.status}`);
  const total = Number(answer.headers.get("content-length")) || 1061684;
  const parts = [];
  let received = 0;
  const reader = answer.body.getReader();
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    parts.push(value);
    received += value.length;
    bar.value = Math.min(1, received / total);
  }
  return new Blob(parts).arrayBuffer();
}

// Fur is drawn as shells: the same surface many times, each a little further
// out, and each keeps only the points where a hair still reaches that far.
// `_fur` holds the combing direction and the hair length. The shells are
// skinned like the skin below them, so they follow every bone.
const FUR_VERTEX = `#include <skinning_pars_vertex>
attribute float shell; attribute vec4 _fur;
varying vec3 vP,vN,vC,vV; varying float vH,vL; uniform float time;
void main(){
  vH=shell; vP=position; vC=color.rgb; vL=_fur.w*.4*1.2;
  vec3 n=normalize(normal), k=_fur.xyz;
  float h=shell;
  vec3 transformed=position+n*vL*h*(1.-.38*h)+k*vL*h*h*.95;
  transformed.x+=sin(time*1.7+position.y*2.)*vL*h*h*.06;
  vec3 objectNormal=normalize(n+k*.35*h);
  #include <skinbase_vertex>
  #include <skinnormal_vertex>
  #include <skinning_vertex>
  vec4 m=modelViewMatrix*vec4(transformed,1.);
  vN=normalize(normalMatrix*objectNormal); vV=-m.xyz;
  gl_Position=projectionMatrix*m;
}`;

const FUR_FRAGMENT = `precision highp sampler3D; uniform sampler3D hairs; uniform float pixel;
varying vec3 vP,vN,vC,vV; varying float vH,vL;
void main(){
  // The level of detail follows the distance, not the viewing angle:
  // otherwise the outline goes bald.
  float n=float(textureSize(hairs,0).x), level=max(0.,log2(length(vV)*pixel*2.3*n));
  vec4 f=textureLod(hairs,vP*2.3,level), g=texture(hairs,vP*.21+.37);
  float len=.84+.16*f.g;
  float a=1.;
  if(vH>.01){
    float r=f.r*1.3-.04, d=r-vH/len*.8, b=.08+.05*level;
    a=smoothstep(-b,b,d)*smoothstep(.0,.02,vL);
    if(a<.25) discard;
  }
  vec3 N=normalize(vN), V=normalize(vV), L=normalize(vec3(-.45,.7,.75));
  float light=dot(N,L)*.5+.5; light*=light;
  float depth=mix(1.,mix(mix(.68,.9,smoothstep(.15,.6,vC.g)),1.08,smoothstep(0.,.7,vH)),smoothstep(0.,.06,vL));
  vec3 c=vC*(.93+.14*f.g)*(.95+.1*g.r);
  vec3 l=mix(vec3(.70,.60,.60),vec3(1.24,1.18,1.08),light);
  l+=vec3(.10,.08,.05)*max(-N.y,0.);
  float rim=pow(1.-max(dot(N,V),0.),3.);
  c=c*l*depth+c*rim*.45*(.4+.6*max(N.y+.4,0.));
  gl_FragColor=vec4(c,a);
  #include <colorspace_fragment>
}`;

const EYE_VERTEX = `varying vec3 vO,vN;
void main(){vO=normalize(normal);vN=normalize(normalMatrix*normal);gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`;

// Pupil, iris with fibres, two highlights and the lid, all painted on a ball.
const EYE_FRAGMENT = `uniform vec3 gaze,lid; uniform float closed; varying vec3 vO,vN;
float rnd(float x){return fract(sin(x*91.7)*4375.5);}
float noise(float x,float p){float i=floor(x),f=fract(x);return mix(rnd(mod(i,p)),rnd(mod(i+1.,p)),f*f*(3.-2.*f));}
void main(){
  vec3 o=normalize(vO),n=normalize(vN),z=normalize(gaze),x=normalize(cross(vec3(0,1,0),z)),y=cross(z,x);
  float w=acos(clamp(dot(o,z),-1.,1.)); float q=atan(dot(o,y),dot(o,x))/6.28318+.5;
  float fibre=.6*noise(q*70.,70.)+.4*noise(q*150.,150.);
  float t=clamp((w-.68)/.36,0.,1.);
  vec3 iris=mix(vec3(.13,.042,.006),vec3(.55,.215,.028),smoothstep(0.,.65,t));
  iris*=.55+.75*fibre; iris*=1.-.75*smoothstep(.7,1.,t);
  iris*=mix(.5,1.7,smoothstep(.5,-.8,dot(o,y)));
  vec3 c=mix(vec3(.006,.005,.008),iris,smoothstep(.66,.71,w));
  c=mix(c,vec3(.018,.010,.008),smoothstep(1.0,1.07,w));
  c+=vec3(.05,.06,.09)*pow(max(n.y,0.),2.)*(1.-smoothstep(.0,.9,length(n.xy-vec2(0.,.75))));
  float e=fwidth(n.x)+.012;
  c=mix(c,vec3(1.),smoothstep(e,-e,length((n.xy-vec2(-.30,.36))*vec2(1.,.9))-.215));
  c=mix(c,vec3(.95),smoothstep(e,-e,length(n.xy-vec2(.30,-.34))-.095));
  float g=mix(1.15,-1.1,closed)-o.x*o.x*.12*closed;
  float d=o.y-g;
  c=mix(c,lid*(.55+.55*max(n.y*.5+n.z*.6,0.)),smoothstep(-.01,.01,d));
  c=mix(c,vec3(.02,.012,.01),(1.-smoothstep(.0,.05,abs(d)))*step(.02,closed));
  gl_FragColor=vec4(c,1.);
  #include <colorspace_fragment>
}`;

async function start() {
  const [THREE, model] = await Promise.all([
    import("./vendor/three-0.187.0.min.js"),
    fetchModel(),
  ]);

  const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio || 1, 2));
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(26, 1, 1, 60);
  scene.add(new THREE.HemisphereLight(0xfff6e8, 0xa98a78, 2.4));
  const sun = new THREE.DirectionalLight(0xfff0d8, 1.9);
  sun.position.set(-3, 5, 6);
  scene.add(sun);

  const time = { value: 0 };
  const pixel = { value: 0.001 }; // the size of one pixel at distance 1
  const hairs = { value: hairTexture(THREE) };

  function furMaterial() {
    return new THREE.ShaderMaterial({
      transparent: true,
      depthWrite: true,
      vertexColors: true,
      uniforms: { time, hairs, pixel },
      vertexShader: FUR_VERTEX,
      fragmentShader: FUR_FRAGMENT,
    });
  }
  function eyeMaterial() {
    return new THREE.ShaderMaterial({
      uniforms: {
        gaze: { value: new THREE.Vector3(0, 0, 1) },
        closed: { value: 0 },
        lid: { value: new THREE.Color(0xa08a7e) },
      },
      vertexShader: EYE_VERTEX,
      fragmentShader: EYE_FRAGMENT,
    });
  }

  const gltf = await new THREE.GLTFLoader().setMeshoptDecoder(THREE.MeshoptDecoder).parseAsync(model, "");
  const small = matchMedia("(max-width: 700px), (pointer: coarse)").matches;
  const MAX_SHELLS = 40;
  let shells = small ? 22 : MAX_SHELLS;
  const furs = [], eyes = [], poses = {}, mixers = {};
  // The names in the model file are German: fell = fur, auge = eye, haut = skin.
  for (const name of ["sit", "glide"]) {
    const root = gltf.scene.getObjectByName(name);
    const holder = new THREE.Group();
    root.position.set(0, 0, 0);
    holder.add(root);
    holder.visible = false;
    scene.add(holder);
    poses[name] = holder;
    mixers[name] = new THREE.AnimationMixer(root);
    const parts = [];
    root.traverse((part) => { if (part.isMesh) parts.push(part); });
    for (const part of parts) {
      if (part.name.endsWith("_fell")) {
        // The skinned mesh keeps its bones; only its surface becomes shells.
        const geometry = new THREE.InstancedBufferGeometry();
        geometry.index = part.geometry.index;
        for (const [key, value] of Object.entries(part.geometry.attributes)) geometry.setAttribute(key, value);
        geometry.setAttribute("shell", new THREE.InstancedBufferAttribute(new Float32Array(MAX_SHELLS), 1));
        part.geometry = geometry;
        part.material = furMaterial();
        part.frustumCulled = false;
        part.renderOrder = 2;
        furs.push(geometry);
      } else if (part.name.includes("_auge")) {
        part.material = eyeMaterial();
        part.frustumCulled = false;
        eyes.push({ eye: part, lid: root.getObjectByName(part.name.replace("_auge", "_lid")), pose: name });
      } else if (part.name.endsWith("_haut")) {
        part.material = new THREE.MeshPhysicalMaterial({ vertexColors: true, roughness: 0.5, clearcoat: 0.35, clearcoatRoughness: 0.35, side: THREE.DoubleSide });
        part.frustumCulled = false;
      } else {
        const coloured = !!part.geometry.attributes.color;
        part.material = new THREE.MeshStandardMaterial({ vertexColors: coloured, color: coloured ? 0xffffff : 0x4a3b38, roughness: 0.6 });
        part.frustumCulled = false;
      }
    }
  }

  // The clips: each moves the bones of one pose, which its track names begin
  // with. All but the landing loop.
  const clips = {};
  for (const clip of gltf.animations) {
    const owner = clip.tracks[0].name.split("_")[0];
    const action = mixers[owner].clipAction(clip);
    if (clip.name === "land") {
      action.setLoop(THREE.LoopOnce, 1);
      action.clampWhenFinished = true;
    }
    clips[clip.name] = { owner, action, lids: clip.tracks.some((t) => t.name.includes("_lid")) };
  }
  const playing = {};
  let clipStarted = 0, nextAct = 8;
  function play(name, fade = 0.5) {
    const { owner, action } = clips[name];
    const current = playing[owner];
    action.reset().setEffectiveWeight(1).play();
    if (current && current !== action) {
      if (fade) current.crossFadeTo(action, fade, false);
      else current.stop();
    }
    playing[owner] = action;
    clipStarted = time.value;
    if (calm.matches) mixers[owner].update(0);
  }
  const playingName = (owner) => Object.keys(clips).find((k) => clips[k].action === playing[owner]);
  // `?nik-clips` in the address shows a button per clip, to look at each.
  const debug = new URLSearchParams(location.search).has("nik-clips");
  function setShells(n) {
    shells = n;
    for (const geometry of furs) {
      const attribute = geometry.attributes.shell;
      for (let i = 0; i < n; i++) attribute.array[i] = i / (n - 1);
      attribute.needsUpdate = true;
      geometry.instanceCount = n;
    }
  }
  setShells(shells);

  // The soft shadow on the ground under the sitting pose; its colour comes
  // from the stylesheet, so it follows the theme.
  const shadow = new THREE.Mesh(
    new THREE.PlaneGeometry(5.4, 4.2),
    new THREE.MeshBasicMaterial({ map: shadowTexture(THREE), transparent: true, depthWrite: false }),
  );
  shadow.rotation.x = -Math.PI / 2;
  shadow.position.set(0.35, -2.5, 0.05);
  shadow.renderOrder = -1;
  poses.sit.add(shadow);
  const colourShadow = () => {
    shadow.material.color.set(getComputedStyle(stage).getPropertyValue("--nik-shadow").trim());
    wake();
  };

  const calm = matchMedia("(prefers-reduced-motion: reduce)");
  let pose = "sit", arrival = 1, drag = null;
  // Free turning: each movement turns around the axes of the screen, with no
  // end stop in any direction.
  const turned = new THREE.Quaternion(), step = new THREE.Quaternion();
  const axis = new THREE.Vector3(), spin = new THREE.Vector2();
  function turn(x, y) {
    const angle = Math.hypot(x, y);
    if (angle < 1e-5) return;
    turned.premultiply(step.setFromAxisAngle(axis.set(y / angle, x / angle, 0), angle)).normalize();
  }

  function showPose(next) {
    pose = next;
    if (!playing[next] || playingName(next) === "land") play(next === "sit" ? "idle" : "glide", 0);
    arrival = calm.matches ? 1 : 0;
    spin.set(0, 0);
    turned.identity();
    for (const key in poses) poses[key].visible = key === next;
    for (const button of poseButtons) button.setAttribute("aria-pressed", String(button.dataset.pose === next));
    resize();
    wake();
  }
  // From gliding to sitting Nik lands first.
  let landing = false;
  function choose(next) {
    if (next === "sit" && pose === "glide" && !calm.matches && !landing) {
      landing = true;
      play("land", 0.3);
      wake();
    } else if (!landing) showPose(next);
  }
  mixers.glide.addEventListener("finished", () => {
    if (!landing) return;
    landing = false;
    showPose("sit");
  });
  for (const button of poseButtons) button.addEventListener("click", () => choose(button.dataset.pose));
  if (debug) {
    for (const name of Object.keys(clips)) {
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = name;
      button.addEventListener("click", () => {
        landing = name === "land";
        if (pose !== clips[name].owner) showPose(clips[name].owner);
        play(name, 0.3);
        wake();
      });
      controls.append(button);
    }
  }

  // On a touch screen the stylesheet leaves an up-and-down swipe to the page
  // (`touch-action: pan-y`), so the section does not trap the reader; a drag
  // that starts sideways turns Nik in every direction until the finger lifts.
  canvas.addEventListener("pointerdown", (e) => {
    if (drag || e.button !== 0) return;
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, at: e.timeStamp };
    canvas.setPointerCapture(e.pointerId);
    spin.set(0, 0);
  });
  canvas.addEventListener("pointermove", (e) => {
    if (e.pointerId !== drag?.id) return;
    const dx = (e.clientX - drag.x) * 0.009, dy = (e.clientY - drag.y) * 0.009;
    drag.x = e.clientX;
    drag.y = e.clientY;
    drag.at = e.timeStamp;
    turn(dx, dy);
    spin.set(spin.x + (dx - spin.x) * 0.5, spin.y + (dy - spin.y) * 0.5);
    wake();
  });
  for (const type of ["pointerup", "pointercancel"]) {
    canvas.addEventListener(type, (e) => {
      if (e.pointerId !== drag?.id) return;
      // Held still before letting go: Nik stays where it is.
      if (calm.matches || type === "pointercancel" || e.timeStamp - drag.at > 90) spin.set(0, 0);
      drag = null;
    });
  }
  canvas.addEventListener("keydown", (e) => {
    const by = { ArrowLeft: [-0.2, 0], ArrowRight: [0.2, 0], ArrowUp: [0, -0.2], ArrowDown: [0, 0.2] }[e.key];
    if (!by) return;
    e.preventDefault();
    spin.set(0, 0);
    turn(by[0], by[1]);
    wake();
  });

  // The eyes follow the pointer anywhere on the page.
  const pointer = new THREE.Vector2(), look = new THREE.Vector2();
  let pointerAt = -9;
  addEventListener("pointermove", (e) => {
    if (!visible) return;
    const r = canvas.getBoundingClientRect();
    pointer.set(((e.clientX - r.left) / r.width) * 2 - 1, 1 - ((e.clientY - r.top) / r.height) * 2);
    pointer.clampScalar(-1.5, 1.5);
    pointerAt = performance.now() / 1000;
    wake();
  });

  function resize() {
    const width = canvas.clientWidth, height = canvas.clientHeight;
    if (!width || !height) return;
    renderer.setSize(width, height, false);
    camera.aspect = width / height;
    const [wide, high] = pose === "sit" ? [5.1, 5.1] : [7, 6.5];
    const middle = -0.45;
    const tan = Math.tan((camera.fov * Math.PI) / 360);
    const room = Math.max(0.6, 1 - 150 / height); // the heading and the buttons need the rest
    const distance = Math.max(high / room / 2 / tan, wide / 2 / tan / camera.aspect) + 1;
    camera.position.set(pose === "sit" ? 0.3 : 0, middle + 0.5, distance);
    camera.lookAt(camera.position.x, middle, 0);
    camera.updateProjectionMatrix();
    pixel.value = (2 * tan) / (height * renderer.getPixelRatio());
  }

  // Frames are drawn only while the stage is on the screen, and with reduced
  // motion only when something changed.
  let visible = true, frame = 0, last = 0;
  function wake() {
    if (frame || !visible || document.hidden) return;
    last = 0;
    frame = requestAnimationFrame(draw);
  }

  // On a slow device: fewer fur shells first, then fewer pixels.
  let slowSum = 0, slowCount = 0;
  function measure(seconds) {
    slowSum += seconds;
    if (++slowCount < 40) return;
    if (slowSum / 40 > 0.03) {
      if (shells > 16) setShells(Math.max(16, shells - 6));
      else if (renderer.getPixelRatio() > 1) {
        renderer.setPixelRatio(Math.max(1, renderer.getPixelRatio() - 0.4));
        resize();
      }
    }
    slowSum = slowCount = 0;
  }

  let nextBlink = 2.5, blinkAt = -9;
  const gaze = new THREE.Vector3(), centre = new THREE.Vector3(), inverse = new THREE.Quaternion();
  function draw(ms) {
    frame = 0;
    const now = ms / 1000, quiet = calm.matches;
    const dt = last ? Math.min(0.05, now - last) : 0.016;
    if (last) measure(now - last);
    last = now;
    if (!quiet) {
      time.value += dt;
      const T = time.value;
      // Sitting, Nik now and then looks around or grooms, then rests again.
      if (pose === "sit" && !debug) {
        const act = playingName("sit");
        if (act === "idle" && T > nextAct) {
          play(Math.random() < 0.5 ? "look" : "groom", 0.6);
        } else if (act !== "idle" && T > clipStarted + clips[act].action.getClip().duration - 0.6) {
          play("idle", 0.6);
          nextAct = T + 6 + Math.random() * 6;
        }
      }
      mixers[pose].update(dt);
    }
    const T = time.value;
    if (!drag) {
      turn(spin.x, spin.y);
      spin.multiplyScalar(Math.pow(0.02, dt));
    }

    let px = pointer.x, py = pointer.y;
    if (now - pointerAt > 4) {
      px = quiet ? 0 : 0.5 * Math.sin(T * 0.7) * Math.sin(T * 0.31);
      py = quiet ? 0 : 0.2 * Math.sin(T * 0.53);
    }
    const follow = quiet ? 1 : 1 - Math.pow(0.004, dt);
    look.x += (px - look.x) * follow;
    look.y += (py - look.y) * follow;

    arrival = Math.min(1, arrival + dt * 1.8);
    const eased = 1 - Math.pow(1 - arrival, 3), body = poses[pose];
    body.rotation.set(0, quiet ? 0 : look.x * 0.16, 0);
    body.position.set(0, 0, 0);
    if (pose === "glide") {
      body.rotation.x = -0.22;
      body.rotation.z = quiet ? 0 : Math.sin(T * 0.9) * 0.06;
      body.position.y = (quiet ? 0 : Math.sin(T * 1.4) * 0.12) + (1 - eased) * 2.2;
      body.position.z = -(1 - eased) * 7;
    } else {
      const s = 1 + (quiet ? 0 : Math.sin(arrival * Math.PI) * 0.05 * (1 - arrival));
      body.scale.set(2 - s, s, 2 - s);
    }
    // Turned around the middle of the body, so Nik stays in the picture.
    body.quaternion.premultiply(turned);
    centre.set(pose === "sit" ? 0.3 : 0, -0.45, 0);
    body.position.add(centre).sub(centre.applyQuaternion(turned));
    shadow.material.opacity = THREE.MathUtils.smoothstep(axis.set(0, 1, 0).applyQuaternion(turned).y, 0.7, 0.97);

    // A clip with lids blinks itself; otherwise Nik blinks now and then.
    const own = clips[playingName(pose)]?.lids;
    if (!quiet && !own && T > nextBlink) {
      blinkAt = T;
      nextBlink = T + 2.5 + Math.random() * 3.5;
    }
    const blink = (T - blinkAt) / 0.2;
    const closed = blink > 0 && blink < 1 ? Math.sin(blink * Math.PI) : 0;
    scene.updateMatrixWorld();
    for (const { eye, lid, pose: own } of eyes) {
      if (own !== pose) continue;
      // The gaze as the eye sees it, limited so the pupil stays in the eye.
      gaze.set(look.x * 0.55, look.y * 0.45, 1).normalize().applyQuaternion(eye.getWorldQuaternion(inverse).invert());
      if (gaze.z < 0.86) {
        const r = Math.hypot(gaze.x, gaze.y) || 1, m = Math.sqrt(1 - 0.86 * 0.86);
        gaze.set((gaze.x / r) * m, (gaze.y / r) * m, 0.86);
      }
      eye.material.uniforms.gaze.value.copy(gaze);
      eye.material.uniforms.closed.value = Math.max(closed, lid ? 1 - Math.min(1, lid.scale.y) : 0);
    }
    renderer.render(scene, camera);
    if ((!quiet || drag) && visible && !document.hidden) frame = requestAnimationFrame(draw);
  }

  canvas.hidden = controls.hidden = hint.hidden = false;
  still.hidden = true;
  colourShadow();
  showPose("sit");
  new ResizeObserver(() => { resize(); wake(); }).observe(canvas);
  new IntersectionObserver((entries) => {
    visible = entries.at(-1).isIntersecting;
    wake();
  }).observe(canvas);
  new MutationObserver(colourShadow).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", colourShadow);
  document.addEventListener("visibilitychange", wake);
  calm.addEventListener("change", wake);
}

// The hairs: a cube of random points that repeats in every direction. Red is
// the closeness to a hair, green a random number of that hair.
function hairTexture(THREE) {
  const n = 80, cells = 20, size = n / cells, radius = 2.1;
  const data = new Uint8Array(n * n * n * 2);
  let seed = 7;
  const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const wrap = (i) => ((i % n) + n) % n;
  for (let i = 0; i < cells ** 3; i++) {
    const x = ((i % cells) + random()) * size;
    const y = ((Math.floor(i / cells) % cells) + random()) * size;
    const z = (Math.floor(i / cells / cells) + random()) * size;
    const own = Math.floor(random() * 255);
    for (let c = Math.ceil(z - radius); c <= z + radius; c++) {
      for (let b = Math.ceil(y - radius); b <= y + radius; b++) {
        for (let a = Math.ceil(x - radius); a <= x + radius; a++) {
          const near = Math.round(255 * (1 - Math.hypot(a - x, b - y, c - z) / radius));
          const k = (wrap(c) * n * n + wrap(b) * n + wrap(a)) * 2;
          if (near > data[k]) {
            data[k] = near;
            data[k + 1] = own;
          }
        }
      }
    }
  }
  const texture = new THREE.Data3DTexture(data, n, n, n);
  texture.format = THREE.RGFormat;
  texture.wrapS = texture.wrapT = texture.wrapR = THREE.RepeatWrapping;
  texture.minFilter = THREE.LinearMipmapLinearFilter;
  texture.magFilter = THREE.LinearFilter;
  texture.unpackAlignment = 1;
  texture.generateMipmaps = true;
  texture.needsUpdate = true;
  return texture;
}

function shadowTexture(THREE) {
  const picture = document.createElement("canvas");
  picture.width = picture.height = 128;
  const context = picture.getContext("2d");
  const fade = context.createRadialGradient(64, 64, 4, 64, 64, 64);
  fade.addColorStop(0, "rgba(255,255,255,.62)");
  fade.addColorStop(0.5, "rgba(255,255,255,.3)");
  fade.addColorStop(1, "rgba(255,255,255,0)");
  context.fillStyle = fade;
  context.fillRect(0, 0, 128, 128);
  return new THREE.CanvasTexture(picture);
}
