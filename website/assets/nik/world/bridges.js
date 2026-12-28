// Calls and data. A call is a rainbow from the place that calls to the foot of
// the mountain that is called; the values are small beings that walk the
// paths, go over with the arguments and come back with the result.
const RADIUS = 0.62, DEEP = 0.5, THIN = 0.09, BROAD = 1.5, PACE = 3.4;

export function bridges(THREE, map, field, shared, LIT) {
  const byId = new Map(map.order.map((node) => [node.id, node]));
  const V = (x, y, z) => new THREE.Vector3(x, y, z), UP = V(0, 1, 0), EYE = V(0.13, 0.48, 0.87);
  const own = map.feet.map((foot) => ({ foot, name: foot.name }));
  const foot = (word) => own.find((one) => one.name.includes(word)).foot;
  const calls = [];

  // ---- the ways
  const ground = (x, z) => ({ p: V(x, field.heightAt(x, z) + 0.06, z), up: UP });
  const between = (a, b, k) => a + (b - a) * k;
  function walk(node) {
    const chain = [];
    for (let at = node; at && at.ridge; at = at.parent && typeof at.parent === "object" ? at.parent : byId.get(at.parent)) chain.unshift(at);
    const line = [];
    for (const one of chain) one.ridge.forEach(([x, z], i) => {
      if (!i) { if (!line.length) line.push([x, z]); return; }
      const [ax, az] = line[line.length - 1], n = Math.max(1, Math.ceil(Math.hypot(x - ax, z - az) / 0.28));
      for (let k = 1; k <= n; k++) line.push([between(ax, x, k / n), between(az, z, k / n)]);
    });
    for (let round = 0; round < 6; round++) for (let i = 1; i < line.length - 1; i++) for (const c of [0, 1]) line[i][c] = (line[i - 1][c] + 2 * line[i][c] + line[i + 1][c]) / 4;
    return line.map(([x, z]) => ground(x, z));
  }

  const lists = () => ({ position: [], push: [], around: [], along: [], length: [], whose: [], index: [] }), strip = lists();
  /** A rainbow from the machine that calls to the gate of the called one. It rises
      towards the gate's row, turns while it comes down and arrives flat on the
      ground, in the direction of the track. `n` tells apart those that meet there. */
  function rainbow(from, gate, out, n, whose) {
    const { position, push, around, along, length, index } = out, M = 12, TOP = 0.6;
    const ay = field.heightAt(from.x, from.z), by = gate.y, south = from.z >= gate.z ? 1 : -1;
    let r = 1.8 + 0.4 * (n % 5);
    r = Math.min(r, Math.max(0.6, Math.hypot(from.x - gate.x, from.z - gate.z) * 0.4));
    // Straight to the circle that touches the way in, then round on it.
    const cx = gate.x, cz = gate.z + south * r, D = Math.hypot(from.x - cx, from.z - cz), psi = Math.atan2(from.z - cz, from.x - cx), open = Math.acos(Math.min(1, r / D));
    const touch = [psi - open, psi + open].map((f) => ({ f, x: cx + r * Math.cos(f), z: cz + r * Math.sin(f) })).reduce((a, b) => (south * (-(a.x - from.x) * Math.sin(a.f) + (a.z - from.z) * Math.cos(a.f)) > south * (-(b.x - from.x) * Math.sin(b.f) + (b.z - from.z) * Math.cos(b.f)) ? a : b));
    const round = (((south * (-south * Math.PI / 2 - touch.f)) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI), straight = Math.hypot(touch.x - from.x, touch.z - from.z), flat = straight + round * r;
    const bend = Math.min(40, Math.ceil(round / 0.12)), N = 72, put = Array.from({ length: N + 1 }, (_, i) => (i <= N - bend ? straight * i / (N - bend) : straight + round * r * (i - N + bend) / bend));
    // Up like any bow; down it runs out level.
    const rise = (u) => { if (u < 0.5) return 4 * u * (1 - u); const v = 2 * u - 1; return (1 - v) * (1 - v) * (1 + 2 * v + 2 * v * v); };
    let high = Math.max(3.2, straight * 0.34);
    const at = (s) => {
      const u = s / flat, y = between(ay, by, u) + high * rise(u);
      if (s <= straight) return V(between(from.x, touch.x, s / straight), y, between(from.z, touch.z, s / straight));
      const f = touch.f + south * (s - straight) / r; return V(cx + r * Math.cos(f), y, cz + r * Math.sin(f));
    };
    for (let tries = 0; tries < 30; tries++) {
      let clear = true;
      for (let i = 5; i < N; i++) { const p = at(put[i]), u = put[i] / flat; if (p.y < field.heightAt(p.x, p.z) + Math.min(1.6, i * 0.12, u > 0.5 ? 2.2 * rise(u) - 0.05 : 9)) clear = false; }
      if (clear) break;
      high *= 1.12;
    }
    // From where one looks most of the time, it shall look as broad all the way
    // down as up in the sky: where it is seen from its edge it grows broader.
    const dirs = put.map((s) => at(Math.min(flat, s + 0.02)).sub(at(Math.max(0, s - 0.02))).normalize()), sides = dirs.map((t) => V(t.z, 0, -t.x).normalize()), ups = dirs.map((t, i) => V().crossVectors(t, sides[i]).normalize());
    const down = put.map((s) => { const k = Math.min(1, Math.max(0, (s / flat - 0.62) / 0.38)); return k * k * (3 - 2 * k); });
    // Where it turns from its lower to its upper side, its arch makes up for the breadth.
    const looked = put.map((_, i) => { const e = V().crossVectors(dirs[i], EYE).normalize(), a = Math.abs(sides[i].dot(e)) * RADIUS, b = Math.max(0.2, Math.abs(ups[i].dot(e))), deep = between(DEEP, THIN, down[i]), broad = Math.min(BROAD, Math.max(1, 1.05 / (a + Math.hypot(a, b * deep)))), A = a * broad; return [broad, Math.max(deep, Math.min(0.8, Math.sqrt(Math.max(0, (1.05 - A) ** 2 - A * A)) / b))]; });
    const soft = (i, c) => { let sum = 0, n = 0; for (let j = -8; j <= 8; j++) { const w = 9 - Math.abs(j); sum += w * looked[Math.min(N, Math.max(0, i + j))][c]; n += w; } return sum / n; };
    const late = put.map((s) => Math.min(1, Math.max(0, s / flat - 0.4) * 5)), broad = put.map((_, i) => between(between(1, soft(i, 0), late[i]), BROAD, down[i] ** 6)), arch = put.map((_, i) => between(between(DEEP, soft(i, 1), late[i]), THIN, down[i] ** 6));
    const line = [], far = [0];
    for (let i = 1; i <= N; i++) far.push(far[i - 1] + at(put[i]).distanceTo(at(put[i - 1])));
    for (let i = 0; i <= N; i++) {
      const p = at(put[i]), up = ups[i], deep = arch[i];
      ring(out, p, sides[i], up, deep, broad[i], i && M, far[i] - far[N], 0.9 * i / N, whose);
      line.push({ p: p.clone().addScaledVector(up, TOP * deep - 0.036), up });
    }
    return line;
    }
  function ring({ position, push, around, along, length, whose, index }, p, side, up, deep, broad, joined, long, part, own) {
    const base = position.length / 3, M = 12;
    for (let k = 0; k <= M; k++) {
      const w = (k / M) * Math.PI, q = V().addScaledVector(side, Math.cos(w) * RADIUS * broad).addScaledVector(up, Math.sin(w) * deep);
      position.push(p.x, p.y, p.z); push.push(q.x, q.y, q.z); around.push(k / M * 2 - 1); along.push(part); length.push(long); whose.push(own);
      if (joined && k) { const c = base + k, d = c - M - 1; index.push(d - 1, d, c, d - 1, c, c - 1); }
    }
  }
  /** The last piece, flat through the gate and down onto the track; all rainbows of one function share it. */
  function carpet(gate, x1, lift, out, whose) {
    const n = 20, line = [];
    for (let i = 0; i <= n; i++) { const k = Math.max(0, i / n * 2 - 1), p = V(between(gate.x, x1, i / n), gate.y - lift * k * k * (3 - 2 * k), gate.z); ring(out, p, V(0, 0, -1), UP, THIN, BROAD, i, p.x - gate.x, 0.9 + 0.1 * Math.max(0, (i / n - 0.8) / 0.2), whose); line.push({ p: p.clone(), up: UP }); }
    return line;
  }
  const deepest = (end) => map.order.filter((node) => map.feet[node.fn] === end).reduce((a, b) => (b.depth > a.depth ? b : a));

  const trips = calls.map(([id, word, out, back], i) => {
    const node = byId.get(id), end = foot(word), home = walk(node), over = rainbow(node, end), inside = walk(deepest(end));
    const there = measured([...home, ...over, ...inside]), again = measured([...inside].reverse().concat([...over].reverse()));
    return { id, end, out, back, there, again, over: [home.length, home.length + over.length - 1], start: i * 7.3 + 11 };
  });
  function measured(line) {
    const far = [0];
    for (let i = 1; i < line.length; i++) far.push(far[i - 1] + line[i].p.distanceTo(line[i - 1].p));
    return { line, far, long: far[far.length - 1] };
  }
  function on(way, s) {
    s = Math.min(way.long - 0.001, Math.max(0, s));
    let a = 0, b = way.far.length - 1;
    while (b - a > 1) { const m = (a + b) >> 1; way.far[m] <= s ? (a = m) : (b = m); }
    const k = (s - way.far[a]) / Math.max(1e-6, way.far[b] - way.far[a]), p = way.line[a], q = way.line[b];
    return { p: p.p.clone().lerp(q.p, k), up: p.up.clone().lerp(q.up, k).normalize() };
  }

  const colours = band();
  function shaped({ position, push, around, along, length, whose, index }) {
  const geometry = new THREE.BufferGeometry();
  const put = (name, list, size) => geometry.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list), size));
  put("position", position, 3); put("push", push, 3); put("around", around, 1); put("along", along, 1); put("len", length, 1); put("whose", whose, 1);
  geometry.setIndex(new THREE.BufferAttribute(new Uint32Array(index), 1));
  return new THREE.Mesh(geometry, colours);
  }
  const bow = shaped(strip);
  function band() { return new THREE.ShaderMaterial({
    uniforms: shared, transparent: true, side: THREE.DoubleSide,
    vertexShader: `attribute vec3 push; attribute float around,along,len,whose; varying vec3 vW,vN; varying float vA,vT,vL,vB;
      void main(){float far=smoothstep(25.,130.,length(position-cameraPosition));vW=position+push*(1.+far*1.1);vN=normalize(push);vA=around;vT=along;vL=len;
      vB=whose;gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}`,
    fragmentShader: `varying vec3 vW,vN; varying float vA,vT,vL,vB; uniform vec3 turned; uniform float drift; uniform float time; uniform vec4 rider,gaze; ${LIT}
      vec3 hue(float b){
        vec3 c=vec3(.9,.055,.07);
        c=mix(c,vec3(1.,.27,.02),smoothstep(.08,.24,b)); c=mix(c,vec3(1.,.72,.06),smoothstep(.25,.41,b));
        c=mix(c,vec3(.13,.62,.14),smoothstep(.42,.58,b)); c=mix(c,vec3(.05,.33,.9),smoothstep(.59,.75,b));
        return mix(c,vec3(.33,.09,.68),smoothstep(.76,.92,b));}
      void main(){
      vec3 c=hue(abs(vA));
      vec3 N=normalize(vN),V=normalize(cameraPosition-vW);float side=abs(vA),rim=pow(1.-abs(dot(N,V)),2.);
      // Light in fine drops: it glows by itself, one sees through it, and the drops glitter.
      vec2 p=vec2(vL*9.,vA*14.);vec2 i=floor(p);float h=fract(sin(dot(i,vec2(127.1,311.7)))*43758.5),drop=smoothstep(.42,.0,length(fract(p)-.5))*step(.86,h)*pow(.5+.5*sin(time*(1.5+h*3.)+h*40.),6.);
      float flow=pow(.5+.5*sin(vL*.9-time*1.4+side*2.),10.);
      c=c*(.62+.5*dot(sunColour,vec3(.2))+.55*rim+.15*flow)+vec3(.9,.95,1.)*(.10*rim+drop*.9*smoothstep(40.,12.,length(vW-cameraPosition)));
      // Triangles in the colours point the way it goes; seen from afar a longer one stands for several.
      // While a result rides back they shrink, turn round and grow again.
      { float own=max(step(abs(vB-turned.x),.5),step(abs(vB-turned.y),.5))*turned.z,size=abs(1.-2.*own),way=own>.5?-1.:1.;
        float long_=1.1*exp2(clamp(ceil(log2(max(fwidth(vL),1e-4)*16.)),0.,3.)),f=fract((way*vL-drift)/long_),soft=fwidth(side)*1.2+.004;
        // One plain triangle: a straight base, two straight sides, a sharp tip.
        float tri=smoothstep(0.,soft,(1.-f/.72)*size*.92-side)*smoothstep(0.,fwidth(vL)*1.5/long_+.002,f);
        c=mix(c*.66,c*1.18+.24,tri); }
      float ends=smoothstep(0.,.10,vT)*smoothstep(1.,.90,vT);
      float a=mix(.60,.90,rim)+.12*flow+drop*.4;
      // What lies between the eye and the one who travels grows thin, so nobody is ever covered.
      vec3 to=rider.xyz-cameraPosition,go=vW-cameraPosition;float part=dot(go,to)/dot(to,to);
      a*=1.-.93*rider.w*smoothstep(.99,.9,part)*smoothstep(.34,.12,length(go-to*part)/(max(part,.05)*length(to)));
      // Nor does a rainbow lie across the piece of ground one is looking at: where it would, it is only a breath.
      // Its last piece before the gate lies over nothing and stays.
      vec2 on=cameraPosition.xz+go.xz*(cameraPosition.y-.6)/max(.05,cameraPosition.y-vW.y)-gaze.xy;
      float cover=(1.-smoothstep(.8,1.5,length(on)/gaze.z))*smoothstep(.15,.9,vW.y-.6)*smoothstep(-5.,-9.,vL),keep=rider.w*smoothstep(7.,3.,length(vW-rider.xyz));
      a*=1.-.94*cover*(1.-keep)*gaze.w;
      gl_FragColor=vec4(withHaze(c,vW,cameraPosition),min(a,.95)*smoothstep(1.,.90,side)*mix(.12,1.,ends)*mix(.1,1.,smoothstep(5.,18.,distance(vW,cameraPosition))));
      #include <colorspace_fragment>
      }`,
  }); }

  // ---- the beings
  const paint = (colour, rough = 0.62) => new THREE.MeshStandardMaterial({ color: new THREE.Color(colour), roughness: rough });
  const ball = new THREE.SphereGeometry(1, 32, 24);
  const brick = block(THREE);
  const white = paint("#ffffff", 0.2), black = paint("#15131a", 0.12), dark = paint("#3a2b2a");
  const solid = (shape, material, size, at, to) => {
    const mesh = new THREE.Mesh(shape, material);
    Array.isArray(size) ? mesh.scale.set(...size) : mesh.scale.setScalar(size);
    mesh.position.set(...at);
    to.add(mesh);
    return mesh;
  };
  function eyes(to, y, z, apart, size) {
    for (const s of [-1, 1]) {
      solid(ball, white, size, [s * apart, y, z], to);
      solid(ball, black, size * 0.66, [s * apart * 0.94, y + size * 0.06, z + size * 0.46], to);
      solid(ball, white, size * 0.2, [s * apart * 0.94 + size * 0.24, y + size * 0.38, z + size * 1.0], to);
    }
  }
  function sign(text, colour, ratio = 1) {
    const canvas = document.createElement("canvas");
    canvas.width = 256 * ratio; canvas.height = 256;
    const pen = canvas.getContext("2d");
    pen.fillStyle = colour; pen.textAlign = "center"; pen.textBaseline = "middle";
    pen.font = "800 210px ui-rounded, 'Arial Rounded MT Bold', system-ui, sans-serif";
    pen.fillText(text, canvas.width / 2, 140, canvas.width - 10);
    const map = new THREE.CanvasTexture(canvas);
    map.colorSpace = "srgb"; map.anisotropy = 4;
    return new THREE.MeshStandardMaterial({ map, transparent: true, roughness: 0.7, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 });
  }
  const page = new THREE.PlaneGeometry(1, 1);
  const smile = (to, y, z, size) => { for (let i = -3; i <= 3; i++) solid(ball, dark, size * 0.17, [i * size * 0.2, y + i * i * size * 0.045, z - i * i * 0.0025], to); };

  // A text is a caterpillar of letter blocks.
  function text(word) {
    const colours = ["#f2675c", "#f6b03c", "#58b368", "#4c9be8", "#a071d6"], parts = [];
    [...word].forEach((letter, i) => {
      const part = new THREE.Group(), body = new THREE.Group(), S = 0.27;
      part.add(body);
      solid(brick, paint(colours[i % 5]), S, [0, S + 0.1, 0], body);
      const ink = sign(letter, "#fffdf5");
      for (const s of [-1, 1]) {
        const face = solid(page, ink, S * 1.5, [s * (S + 0.004), S + 0.1, 0], body);
        face.rotation.y = s * Math.PI / 2;
        solid(ball, dark, [0.08, 0.07, 0.1], [s * 0.17, 0.06, 0], part);
      }
      const top = solid(page, ink, S * 1.5, [0, 2 * S + 0.104, 0], body);
      top.rotation.set(-Math.PI / 2, 0, Math.PI);
      if (!i) {
        eyes(body, 0.5, 0.25, 0.115, 0.115);
        smile(body, 0.25, 0.285, 0.13);
        for (const s of [-1, 1]) { solid(ball, dark, [0.018, 0.13, 0.018], [s * 0.13, 0.72, 0.08], body).rotation.z = -s * 0.3; solid(ball, paint("#ffd45a"), 0.055, [s * 0.17, 0.85, 0.08], body); }
      }
      parts.push({ part, body, lag: i * 0.57 });
    });
    return parts;
  }
  // A number is a round one with its value on the belly.
  function number(value) {
    const part = new THREE.Group(), body = new THREE.Group();
    part.add(body);
    solid(ball, paint("#35b6a6", 0.4), 0.42, [0, 0.52, 0], body);
    const patch = new THREE.SphereGeometry(0.425, 24, 16, Math.PI / 2 - 0.62, 1.24, 1.45, 0.86);
    solid(patch, sign(value, "#ffffff", 1.3), 1, [0, 0.52, 0], body);
    eyes(body, 0.72, 0.31, 0.15, 0.135);
    for (const s of [-1, 1]) { solid(ball, dark, [0.12, 0.07, 0.17], [s * 0.18, 0.07, 0.04], part); solid(ball, paint("#35b6a6", 0.4), [0.07, 0.15, 0.07], [s * 0.45, 0.5, 0.05], body).rotation.z = s * 0.7; }
    return [{ part, body, lag: 0 }];
  }
  // A Json value holds other values: an open parcel, the small ones look out.
  function tree() {
    const part = new THREE.Group(), body = new THREE.Group(), card = paint("#d39a5b", 0.8), inside = paint("#8d5d31", 0.9), tape = paint("#f3dfb4", 0.7);
    part.add(body);
    solid(brick, card, [0.46, 0.34, 0.4], [0, 0.46, 0], body);
    solid(brick, tape, [0.075, 0.345, 0.406], [0, 0.46, 0], body);
    solid(brick, inside, [0.4, 0.03, 0.34], [0, 0.79, 0], body);
    for (const s of [-1, 1]) {
      solid(brick, card, [0.2, 0.022, 0.38], [s * 0.6, 0.86, 0], body).rotation.z = s * 0.45;
      solid(ball, dark, [0.13, 0.08, 0.18], [s * 0.22, 0.08, 0.05], part);
    }
    eyes(body, 0.57, 0.39, 0.17, 0.145);
    smile(body, 0.3, 0.415, 0.2);
    solid(brick, paint("#4c9be8"), 0.17, [-0.2, 0.93, 0.02], body).rotation.y = 0.3;
    eyes(body.children[body.children.length - 1], 0.35, 0.95, 0.42, 0.36);
    solid(ball, paint("#35b6a6", 0.4), 0.18, [0.19, 0.95, 0.06], body);
    eyes(body.children[body.children.length - 1], 0.35, 0.85, 0.4, 0.38);
    return [{ part, body, lag: 0 }];
  }
  const make = { text: () => text("Hello"), number: () => number("42"), tree };
  const crowd = new THREE.Group();
  for (const trip of trips) for (const way of ["out", "back"]) {
    const kind = trip[way];
    trip[`${way}s`] = kind ? make[kind]() : [];
    for (const { part } of trip[`${way}s`]) { part.visible = false; crowd.add(part); }
  }
  const eye = V();
  function pose(parts, way, s, camera, time) {
    const lead = on(way, s), size = Math.min(4.2, Math.max(1, camera.position.distanceTo(lead.p) / 24));
    parts.forEach(({ part, body, lag }, i) => {
      const at = s - lag * size, here = on(way, at), next = on(way, at + 0.35), prior = on(way, at - 0.35);
      part.visible = at > 0 || !i;
      const ahead = next.p.sub(prior.p), step = at * 2.6 / Math.sqrt(size), hop = parts.length > 1 ? 0.07 * Math.max(0, Math.sin(step * 1.2 )) : 0.2 * Math.abs(Math.sin(step));
      if (ahead.lengthSq() < 1e-6) ahead.set(0, 0, 1);
      part.position.copy(here.p);
      // Whoever meets Nik on the path jumps over him.
      const gap = here.p.distanceTo(shared.nik.value) / (1.6 + size * 0.9);
      if (gap < 1) part.position.y += 1.75 * (1 - gap * gap) ** 0.6;
      part.up.copy(here.up);
      part.lookAt(eye.copy(here.p).add(ahead));
      part.scale.setScalar(size);
      body.position.y = hop;
      const squash = 1 - 0.12 * Math.max(0, 1 - hop * 14) * (parts.length > 1 ? 0 : 1);
      body.scale.set(2 - squash - 0.0, squash, 2 - squash);
    });
  }
  // Seconds into a trip, for whoever wants to come along.
  const REST = 1.5;
  const round = (trip) => (trip.there.long + (trip.back ? trip.again.long : 0)) / PACE + (trip.back ? 2 : 1) * REST;
  const before = (trip, steps) => Math.max(0, trip.there.far[trip.over[0]] - steps) / PACE;
  function where(trip, t) {
    const back = Boolean(trip.back) && t > trip.there.long / PACE + REST, way = back ? trip.again : trip.there;
    const s = Math.min(way.long, Math.max(0, (back ? t - trip.there.long / PACE - REST : t) * PACE));
    const a = on(way, Math.max(0, Math.min(s, way.long - 0.8) - 0.8)).p, b = on(way, Math.min(way.long, Math.max(s, 0.8) + 0.8)).p;
    return { p: on(way, s).p, heading: Math.atan2(b.x - a.x, b.z - a.z), back };
  }
  function move(time, camera) {
    for (const trip of trips) {
      const rest = 1.5, there = trip.there.long / PACE, again = trip.back ? trip.again.long / PACE : 0, round = there + again + 2 * rest;
      const t = trip.fixed ?? (time + trip.start) % round;
      const outward = t < there + rest;
      for (const { part } of trip.outs) part.visible = false;
      for (const { part } of trip.backs) part.visible = false;
      if (outward) pose(trip.outs, trip.there, t * PACE, camera, time);
      else if (trip.back) pose(trip.backs, trip.again, (t - there - rest) * PACE, camera, time);
    }
  }
  const kit = { rainbow, carpet, band: shaped, lists, solid, paint, ball, brick, page, eyes, sign, smile, text, number, tree, walk, measured, on, pose };
  return { bow, crowd, move, trips, PACE, where, before, round, kit };
}

// A cube with round edges, made from a ball.
function block(THREE) {
  const shape = new THREE.SphereGeometry(1, 48, 36), at = shape.attributes.position, normal = shape.attributes.normal, n = 7;
  for (let i = 0; i < at.count; i++) {
    const p = [at.getX(i), at.getY(i), at.getZ(i)], r = Math.pow(p.reduce((sum, v) => sum + Math.abs(v) ** n, 0), -1 / n), q = p.map((v) => v * r);
    const g = q.map((v) => Math.sign(v) * Math.abs(v) ** (n - 1)), l = Math.hypot(...g);
    at.setXYZ(i, ...q);
    normal.setXYZ(i, ...g.map((v) => v / l));
  }
  return shape;
}
