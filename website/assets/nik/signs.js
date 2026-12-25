// What each round leaves standing in the landscape (#5273).
//
//   ledger   a board at the foot of each function's mountain. The first of
//            these rounds puts it up, the last one fills it in: a warning
//            triangle when the function can fail, two bars when it can pause,
//            an arrow back when it only borrows what it is given. What does
//            not apply stays pale.
//   check    a green tick at each house whose types were compared and fit
//   gather   a white flag for each question asked there
//   prove    what is proved turns golden, what is not falls over
//
// All of it comes from the page's data: the boards from the functions of
// route.json, the ticks from its `calc`, the flags from the questions counted
// in rounds.json. Which of the questions at one place were proved is not in
// there, only how many, so golden and fallen flags stand mixed.
//
// Two draw calls: all the wood in one, all that is painted in the other. A sign
// carries the times at which it goes up and settles, and the graphics card
// moves it, so nothing is written while nothing changes.
const NEVER = 1e9, LONG_AGO = -99, FULL = Math.PI * 2;
const WOOD = 0x9a6a40, DARK_WOOD = 0x6f4a2c;
const AT_BOARD = 2.7, AT_LOOP = 0.75, AT_HOUSE = 1.35;

export function signs(THREE, map, field, shared, LIT, { functions, trips, stages, trees }) {
  const wood = [], paint = [], cells = atlas(THREE, map.feet);
  const height = (x, z) => field.heightAt(x, z);

  // ---- where a sign may stand
  const houses = map.order.map((node) => {
    const [ax, az] = node.ridge.at(-2), l = Math.hypot(node.x - ax, node.z - az) || 1;
    return [node.x - ((node.z - az) / l) * 1.55, node.z + ((node.x - ax) / l) * 1.55];
  });
  const landings = trips.map(({ there, over }) => there.line[over[1]].p), paths = map.points.flatMap((node) => node.ridge);
  const room = (x, z, list, wide) => list.reduce((sum, p) => sum + Math.max(0, wide - Math.hypot((p.x ?? p[0]) - x, (p.z ?? p[1]) - z)), 0);

  // ---- the pieces a sign is made of. `at` is the place on the sign, `size` its
  // extent; `cell` a picture of the atlas, `tint` a colour of the wood.
  function sign(x, z, yaw, { turns = 0, sink = 0 } = {}) {
    const foot = [x, height(x, z) - sink, z], own = [];
    const put = (list, at, size, look, flip = 1, wave = 0) => {
      own.push([list, list.length]);
      list.push({ foot, at, size, look, how: [yaw, flip, turns, wave], times: [NEVER, NEVER, 0] });
    };
    return {
      foot, yaw,
      plank: (at, size, tint = WOOD) => put(wood, at, size, new THREE.Color(tint).toArray()),
      card: (at, size, cell, flip, wave) => put(paint, at, size, cell, flip, wave),
      set(born, settles = NEVER, falls = 0) {
        for (const [list, i] of own) {
          list[i].times = [born, settles, falls];
          list.changed = true;
        }
      },
    };
  }

  // ---- the boards
  const boards = map.feet.map((foot, i) => {
    let best = [Infinity, 0, 0, 0];
    for (let k = 0; k < 48; k++) {
      const a = (k / 48) * FULL, x = foot.x + Math.sin(a) * AT_BOARD, z = foot.z + Math.cos(a) * AT_BOARD, y = height(x, z);
      const ends = [-1.1, 1.1].map((s) => height(x + Math.cos(a) * s, z - Math.sin(a) * s) - y);
      let cost = ends.reduce((sum, e) => sum + Math.abs(e), 0) * 1.5;
      cost += room(x, z, landings, 2.3) * 6 + room(x, z, houses, 2.6) * 5 + room(x, z, paths, 1.5) * 1.5;
      for (const pond of map.ponds) cost += Math.max(0, pond.r * 1.5 + 1.2 - Math.hypot(pond.x - x, pond.z - z)) * 5;
      // It is read from in front, so nothing may rise there.
      cost += room(x, z, trees, 1.6) * 2;
      for (const far of [1.5, 3, 4.5, 6]) cost += room(x + Math.sin(a) * far, z + Math.cos(a) * far, trees, 1.4);
      for (const far of [2, 4, 6]) cost += Math.max(0, height(x + Math.sin(a) * far, z + Math.cos(a) * far) - y - 0.5);
      if (cost < best[0]) best = [cost, a, x, z];
    }
    const [, a, x, z] = best, stand = sign(x, z, a), filled = sign(x, z, a), said = functions[i];
    for (const s of [-1, 1]) stand.plank([s * 1.05, 0.6, 0], [0.1, 2.6, 0.1], DARK_WOOD);
    stand.plank([0, 1.75, 0], [2.3, 0.42, 0.07]);
    for (const k of [-1, 0, 1]) stand.plank([k * 0.68, 1.14, 0], [0.62, 0.62, 0.06]);
    for (const side of [1, -1]) {
      stand.card([0, 1.75, side * 0.037], [2.2, 0.38, 1], cells.name(i), side);
      if (said.fails === undefined) continue;
      for (const [k, key] of ["fails", "pauses", "borrows"].entries()) filled.card([side * (k - 1) * 0.68, 1.14, side * 0.034], [0.54, 0.54, 1], cells[key][said[key] ? 0 : 1], side);
    }
    return { fn: foot.fn, stand, filled: said.fails !== undefined && filled };
  });

  // ---- the ticks. A house has the comparisons of its expression and of the
  // names and literals in it. One that does not fit is an attempt; the last of
  // an expression is the one the checker kept.
  const ticks = new Map();
  for (const [i, node] of map.order.entries()) {
    const last = [node, ...node.small].map((one) => one.calc?.filter((step) => step.is === "compare").at(-1)).filter(Boolean);
    if (!last.length || !last.every((step) => step.fits)) continue;
    const dx = node.x - houses[i][0], dz = node.z - houses[i][1], l = Math.hypot(dx, dz);
    const x = node.x + (dx / l) * 0.75, z = node.z + (dz / l) * 0.75, tick = sign(x, z, 0, { turns: 1 });
    tick.plank([0, 0.4, -0.03], [0.055, 1.4, 0.04], DARK_WOOD);
    tick.card([0, 1.25, 0], [0.6, 0.6, 1], cells.tick);
    ticks.set(node, tick);
  }

  // ---- the flags. They stand round the path of the innermost loop a question
  // is in, else round the house, as many as a round asks at most.
  const sites = new Map(), siteOf = new Map();
  for (const stage of stages) {
    if (!stage.asks) continue;
    const here = new Map();
    for (const [k, node] of stage.order.entries()) {
      const [asked] = stage.asks[k];
      if (!asked) continue;
      if (!siteOf.has(node)) {
        let around = node;
        while (around && !around.loop && !around.foot) around = around.parent;
        siteOf.set(node, map.rings.find((ring) => ring.loop === around) ?? node);
      }
      const site = siteOf.get(node);
      here.set(site, (here.get(site) ?? 0) + asked);
    }
    for (const [site, n] of here) sites.set(site, Math.max(n, sites.get(site) ?? 0));
  }
  for (const [site, n] of sites) {
    const loop = site.loop && site.r, r = loop ? site.r + AT_LOOP : AT_HOUSE, free = [];
    for (let k = 0; k < 96; k++) {
      const a = (k / 96) * FULL, x = site.x + Math.sin(a) * r, z = site.z + Math.cos(a) * r;
      // The guard's hut, his post and the barrier stand at the gate of a loop.
      const gate = loop ? Math.atan2(Math.sin(a - site.gate), Math.cos(a - site.gate)) : 9;
      free.push([a, x, z, room(x, z, houses, 1.15) * 3 + room(x, z, paths, 0.4) * 2 + room(x, z, landings, 1) + room(x, z, trees, 0.8) + (gate > -0.55 && gate < 0.8 ? 9 : 0)]);
    }
    // The clearest places, spread over what is clear.
    const clear = free.filter(([, , , cost]) => cost < 0.25), from = clear.length >= n ? clear : [...free].sort((a, b) => a[3] - b[3]).slice(0, Math.max(n, 24)).sort((a, b) => a[0] - b[0]);
    sites.set(site, Array.from({ length: n }, (_, k) => {
      const [a, x, z] = from[Math.floor(((k + 0.5) / n) * from.length)], flag = sign(x, z, a, { turns: 1 });
      flag.plank([0, 0.45, 0], [0.05, 1.5, 0.05], DARK_WOOD);
      for (const side of [1, -1]) flag.card([0.34, 0.94, side * 0.004], [0.62, 0.42, 1], cells.ask, side, 1);
      const rise = height(x + Math.cos(a) * 1.1, z - Math.sin(a) * 1.1) - height(x, z);
      flag.falls = Math.PI / 2 - Math.atan2(rise + 0.16, 1.1);
      return flag;
    }));
  }

  // ---- what stands when Nik is at `station` of round `turn`
  const collects = stages.flatMap((stage, i) => (stage.for === "ledger" ? [i] : []));
  function standing(turn, station) {
    const up = new Set(), full = new Set(), fit = new Set(), flags = new Map();
    for (const [i, stage] of stages.entries()) {
      if (i > turn) break;
      const met = new Set();
      for (let k = 0; k < (i < turn ? stage.order.length : station + 1); k++) {
        const node = stage.order[k];
        if (stage.for === "ledger") {
          up.add(node.fn);
          if (i === collects.at(-1)) full.add(node.fn);
        } else if (stage.for === "check") fit.add(node);
        else if (stage.asks?.[k][0]) {
          const site = siteOf.get(node), [asked, proved] = stage.asks[k];
          // A round asks anew: its flags take the place of the ones before.
          if (!met.has(site)) flags.set(site, []);
          met.add(site);
          for (let q = 0; q < asked; q++) flags.get(site).push(stage.for !== "prove" ? "open" : Math.floor(((q + 1) * proved) / asked) > Math.floor((q * proved) / asked) ? "golden" : "fallen");
        }
      }
    }
    return { up, full, fit, flags };
  }

  const now = new Map(), count = {};
  function show(one, kind, time, jump, delay) {
    const was = now.get(one);
    if (was === kind) return;
    now.set(one, kind);
    if (!kind) return one.set(NEVER);
    const born = jump ? LONG_AGO : was === "open" && kind !== "open" ? LONG_AGO : time + delay;
    if (kind === "golden" || kind === "fallen") one.set(born, jump ? LONG_AGO : time + delay + 0.6, kind === "fallen" ? one.falls : 0);
    else one.set(born);
  }
  let seen = "";
  function move(turn, station, time, jump) {
    if (seen === `${turn} ${station}`) return;
    seen = `${turn} ${station}`;
    const { up, full, fit, flags } = standing(turn, station);
    for (const board of boards) {
      show(board.stand, up.has(board.fn) && "board", time, jump, 0);
      if (board.filled) show(board.filled, full.has(board.fn) && "said", time, jump, 0.15);
    }
    for (const [node, tick] of ticks) show(tick, fit.has(node) && "tick", time, jump, 0);
    for (const [site, all] of sites) for (const [k, flag] of all.entries()) show(flag, flags.get(site)?.[k], time, jump, k * 0.05);
    for (const key of ["board", "said", "tick", "open", "golden", "fallen"]) count[key] = 0;
    for (const kind of now.values()) if (kind) count[kind]++;
    write();
  }

  // ---- the two meshes
  const uniforms = { ...shared, picture: { value: cells.picture }, golden: { value: cells.golden } };
  const all = new THREE.Group(), meshes = [[wood, cube(THREE), WOOD_FRAGMENT], [paint, new THREE.PlaneGeometry(1, 1), PAINT_FRAGMENT]].map(([list, shape, fragment]) => {
    const geometry = new THREE.InstancedBufferGeometry();
    geometry.setIndex(shape.index);
    for (const key of ["position", "normal", "uv"]) if (shape.attributes[key]) geometry.setAttribute(key, shape.attributes[key]);
    const give = (name, size, of) => geometry.setAttribute(name, new THREE.InstancedBufferAttribute(new Float32Array(list.flatMap(of)), size));
    give("foot", 3, (one) => one.foot);
    give("at", 3, (one) => one.at);
    give("size", 3, (one) => one.size);
    give("how", 4, (one) => one.how);
    give("look", list === wood ? 3 : 4, (one) => one.look);
    give("times", 3, (one) => one.times);
    geometry.instanceCount = list.length;
    const mesh = new THREE.Mesh(geometry, new THREE.ShaderMaterial({ uniforms, vertexShader: `${list === wood ? "attribute vec3 look; vec2 corner(){return vec2(0.);}" : "attribute vec4 look; vec2 corner(){return look.xy+uv*look.zw;}"}${VERTEX}`, fragmentShader: `${LIT}${fragment}` }));
    // Its places are only known to the graphics card.
    mesh.frustumCulled = false;
    all.add(mesh);
    return [list, geometry.attributes.times];
  });
  function write() {
    for (const [list, times] of meshes) {
      if (!list.changed) continue;
      list.changed = false;
      for (const [i, one] of list.entries()) times.array.set(one.times, i * 3);
      times.needsUpdate = true;
    }
  }
  return { all, move, count };
}

const VERTEX = `
attribute vec3 foot,at,size,times; attribute vec4 how; uniform float time;
varying vec3 vW,vN,vC; varying vec2 vUv; varying float vGold,vDown;
void main(){
  // It grows out of the ground, a little too far at first.
  float t=clamp((time-times.x)/.45,0.,1.), u=t-1., s=time<times.x?0.:1.+2.4*u*u*u+1.4*u*u;
  float done=clamp((time-times.y)/.55,0.,1.);
  vec3 p=position*size, n=normal; p.xz*=how.y; n.xz*=how.y; p+=at;
  p.z+=how.w*(1.-done*step(.01,times.z))*sin(time*2.6+foot.x*3.+p.x*7.)*.07*p.x;
  p*=s;
  float a=times.z*done*done, c=cos(a), d=sin(a);
  // A cloth that falls comes to lie flat, its loose end a little up.
  float b=1.85*done*step(.01,times.z), e=cos(b), f=sin(b);
  p.xz=vec2(p.x*e+p.z*f,p.z*e-p.x*f); n.xz=vec2(n.x*e+n.z*f,n.z*e-n.x*f);
  p.xy=vec2(p.x*c+p.y*d,p.y*c-p.x*d); n.xy=vec2(n.x*c+n.y*d,n.y*c-n.x*d);
  // Ticks and flags turn to the viewer, but not what has fallen.
  float yaw=how.z>.5&&times.z<.01?atan(cameraPosition.x-foot.x,cameraPosition.z-foot.z):how.x;
  c=cos(yaw); d=sin(yaw);
  p=vec3(p.x*c+p.z*d,p.y+.05*done*step(.01,times.z),p.z*c-p.x*d); vN=vec3(n.x*c+n.z*d,n.y,n.z*c-n.x*d);
  vW=foot+p; vGold=times.z<.01?step(times.y,time):0.; vDown=times.z<.01?0.:done;
  vC=look.xyz; vUv=corner();
  gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);
}`;
const SHADE = `
vec3 shade(vec3 c,vec3 n){ return c*((.6+.4*max(dot(n,toSun),0.))*(sunColour*.5+skyLight*.45)+.3); }`;
const VARYING = `varying vec3 vW,vN,vC; varying vec2 vUv; varying float vGold,vDown;${SHADE}`;
const WOOD_FRAGMENT = `${VARYING}
void main(){
  vec3 n=normalize(vN), c=mix(vC*(.92+.08*sin(vW.y*34.+vW.x*5.)),vec3(.8,.42,.03),vGold);
  gl_FragColor=vec4(withHaze(shade(c,n),vW,cameraPosition),1.);
  #include <colorspace_fragment>
}`;
const PAINT_FRAGMENT = `${VARYING} uniform sampler2D picture; uniform vec2 golden;
void main(){
  vec4 seen=texture2D(picture,vUv+golden*vGold);
  if(seen.a<.5) discard;
  vec3 n=normalize(vN), c=shade(mix(seen.rgb,seen.rgb*.72,vDown),n);
  c+=vGold*vec3(1.,.8,.35)*.35*pow(max(dot(reflect(-toSun,n),normalize(cameraPosition-vW)),0.),12.);
  gl_FragColor=vec4(withHaze(c,vW,cameraPosition),1.);
  #include <colorspace_fragment>
}`;

function cube(THREE) {
  const at = [], n = [], index = [];
  for (let axis = 0; axis < 3; axis++) for (const s of [-1, 1]) {
    const base = at.length / 3;
    for (const [u, v] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
      const p = [0, 0, 0], q = [0, 0, 0];
      [p[axis], p[(axis + 1) % 3], p[(axis + 2) % 3]] = [s / 2, (u * s) / 2, v / 2];
      q[axis] = s;
      at.push(...p);
      n.push(...q);
    }
    index.push(base, base + 1, base + 2, base, base + 2, base + 3);
  }
  const shape = new THREE.BufferGeometry();
  shape.setAttribute("position", new THREE.BufferAttribute(new Float32Array(at), 3));
  shape.setAttribute("normal", new THREE.BufferAttribute(new Float32Array(n), 3));
  shape.setIndex(index);
  return shape;
}

// Every picture on the signs, on one canvas. A cell is its corner and its size.
function atlas(THREE, feet) {
  const W = 1024, ROW = 88, H = Math.max(1024, ROW * feet.length), canvas = Object.assign(document.createElement("canvas"), { width: W, height: H }), g = canvas.getContext("2d");
  const cell = (x, y, w, h, draw) => {
    g.save();
    g.translate(x, y);
    draw(w, h);
    g.restore();
    return [x / W, 1 - (y + h) / H, w / W, h / H];
  };
  const names = feet.map((foot, i) => cell(0, i * ROW, 480, 83, (w, h) => {
    g.fillStyle = "#fff1d6";
    g.fillRect(0, 0, w, h);
    g.fillStyle = "#3a2414";
    g.textAlign = "center";
    g.textBaseline = "middle";
    g.font = "700 58px ui-monospace, Menlo, Consolas, monospace";
    g.fillText(foot.name, w / 2, h / 2 + 3, w - 24);
  }));
  const line = (points, width, colour) => {
    g.strokeStyle = colour;
    g.lineWidth = width;
    g.lineCap = g.lineJoin = "round";
    g.beginPath();
    for (const [x, y] of points) g.lineTo(x, y);
    g.stroke();
  };
  const draw = {
    fails() {
      g.fillStyle = "#d8372c";
      line([[80, 34], [130, 122], [30, 122], [80, 34]], 16, "#d8372c");
      g.fill();
      line([[80, 62], [80, 92]], 13, "#ffffff");
      line([[80, 113], [80, 113]], 14, "#ffffff");
    },
    pauses() {
      for (const x of [58, 102]) line([[x, 46], [x, 114]], 25, "#2f73bd");
    },
    borrows() {
      line([[42, 58], [98, 58], [116, 66], [122, 85], [114, 104], [96, 112], [56, 112]], 16, "#23894b");
      line([[66, 32], [40, 58], [66, 84]], 16, "#23894b");
    },
  };
  const cards = {};
  for (const [k, key] of ["fails", "pauses", "borrows"].entries()) cards[key] = [1, 0.13].map((strong, pale) => cell(500 + k * 170, pale * 170, 160, 160, (w, h) => {
    g.fillStyle = "#fffaf0";
    g.fillRect(0, 0, w, h);
    g.globalAlpha = strong;
    draw[key]();
  }));
  const tick = cell(500, 520, 160, 160, () => {
    g.fillStyle = "#23894b";
    g.beginPath();
    g.arc(80, 80, 76, 0, FULL);
    g.fill();
    line([[44, 84], [70, 110], [118, 54]], 19, "#ffffff");
  });
  const cloth = (fill, edge) => {
    g.fillStyle = fill;
    g.fillRect(0, 0, 240, 162);
    g.strokeStyle = edge;
    g.lineWidth = 8;
  };
  const ask = cell(500, 345, 240, 162, (w, h) => {
    cloth("#ffffff", "#8a93a6");
    g.setLineDash([18, 12]);
    g.strokeRect(9, 9, w - 18, h - 18);
    g.fillStyle = "#454f61";
    g.textAlign = "center";
    g.textBaseline = "middle";
    g.font = "800 122px system-ui, sans-serif";
    g.fillText("?", w / 2, h / 2 + 8);
  });
  const proved = cell(760, 345, 240, 162, (w, h) => {
    cloth("#eeb01c", "#b67c07");
    g.strokeRect(9, 9, w - 18, h - 18);
    line([[76, 84], [106, 114], [166, 48]], 20, "#ffffff");
  });
  const picture = new THREE.CanvasTexture(canvas);
  picture.colorSpace = "srgb";
  picture.anisotropy = 8;
  return { ...cards, tick, ask, picture, golden: new THREE.Vector2(proved[0] - ask[0], proved[1] - ask[1]), name: (i) => names[i] };
}
