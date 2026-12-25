// A loop with a known end. Beside its round way stands a small guard with a
// hand counter: every value of the list goes round once, he clicks, and after
// the last one he lets the barrier down. The values are those of the example's
// own document: {"name": "a\nb", "tags": [1, 2.5, true, null], "empty": {}}.
const TURNS = {
  5109: ["2.5", "true", "null"], 5144: ["tags", "empty"],
  5308: ["1", "2.5", "true", "null"], 5363: ["name", "tags", "empty"], 5413: ["a", "\\", "n", "b"],
  5510: ["1", "2.5", "true", "null"], 5532: ["name", "tags", "empty"],
};
const VALUES = new Set([5109, 5308, 5510]);
const OUT = 1.3, SIZE = 0.62, PACE = 3, END = 4, FULL = Math.PI * 2;
const soft = (k) => { k = Math.min(1, Math.max(0, k)); return k * k * (3 - 2 * k); };

// Where the guard stands: gentle ground, and no building in the way.
export function gates(map, field) {
  // Where the buildings stand, see landmarks.js.
  const houses = map.order.map((node) => {
    const [ax, az] = node.ridge.at(-2), l = Math.hypot(node.x - ax, node.z - az) || 1;
    return [node.x - ((node.z - az) / l) * 1.55, node.z + ((node.x - ax) / l) * 1.55];
  });
  for (const ring of map.rings) {
    let best = Infinity;
    for (let k = 0; k < 48; k++) {
      const g = (k / 48) * FULL, at = (a, r) => [ring.x + Math.sin(a) * r, ring.z + Math.cos(a) * r];
      let cost = 0;
      for (let j = -4; j <= 4; j++) {
        const a = g + j * 0.27, level = field.heightAt(...at(a, ring.r));
        for (const far of [OUT, OUT + 0.7]) cost += Math.abs(field.heightAt(...at(a, ring.r + far)) - level) * (j ? 1 : 3);
        for (const node of map.order) {
          const [x, z] = at(a, ring.r + OUT), d = Math.hypot(node.x - x, node.z - z);
          if (d < 1.5) cost += (1.5 - d) * 2;
        }
      }
      const w = 2.9 / ring.r;
      for (const spot of [at(g + 0.34 * w, ring.r + 1.45), at(g - 0.1 * w, ring.r + 1), at(g + 0.08 * w, ring.r + 0.6)]) for (const [x, z] of houses) cost += Math.max(0, 2.6 - Math.hypot(x - spot[0], z - spot[1])) * 9;
      if (cost < best) { best = cost; ring.gate = g; }
    }
  }
}

export function guards(THREE, map, field, kit) {
  const { solid, paint, ball, brick, page, eyes, text, number } = kit;
  const V = (x, y, z) => new THREE.Vector3(x, y, z), all = new THREE.Group();
  const cone = new THREE.ConeGeometry(1, 1, 4), hat = new THREE.SphereGeometry(1, 24, 12, 0, FULL, 0, Math.PI / 2);
  const timber = paint("#8a5a34", 0.85), blue = paint("#2f5fa8", 0.7), roof = paint("#a5342a", 0.8), cap = paint("#f4f7fb", 0.9);
  const cream = paint("#fff3dc", 0.8), red = paint("#d8372c", 0.6), fur = paint("#b98455", 0.9), belly = paint("#f0d9b5", 0.9), dark = paint("#3a2b2a");
  const brass = paint("#f1bb3c", 0.35), steel = paint("#c9d2da", 0.28);

  function hut() {
    const g = new THREE.Group();
    solid(brick, timber, [0.64, 0.07, 0.55], [0, 0.04, 0], g);
    for (const x of [-0.46, 0.46]) for (const z of [-0.36, 0.36]) solid(brick, timber, [0.07, 0.75, 0.07], [x, -0.7, z], g);
    solid(brick, blue, [0.56, 0.72, 0.06], [0, 0.8, -0.42], g);
    for (const s of [-1, 1]) {
      solid(brick, blue, [0.06, 0.72, 0.42], [s * 0.5, 0.8, 0], g);
      for (const y of [0.35, 0.8, 1.25]) solid(brick, cream, [0.064, 0.1, 0.425], [s * 0.5, y, 0], g);
    }
    for (const y of [0.35, 0.8, 1.25]) solid(brick, cream, [0.565, 0.1, 0.065], [0, y, -0.42], g);
    solid(brick, blue, [0.56, 0.14, 0.05], [0, 1.4, 0.38], g);
    solid(cone, roof, [0.95, 0.6, 0.9], [0, 1.8, 0], g).rotation.y = Math.PI / 4;
    solid(cone, cap, [0.6, 0.38, 0.57], [0, 1.94, 0], g).rotation.y = Math.PI / 4;
    solid(ball, brass, 0.07, [0, 2.15, 0], g);
    return g;
  }

  // A marmot, the animal that stands watch in the mountains.
  function guard() {
    const whole = new THREE.Group(), body = new THREE.Group();
    whole.add(body);
    solid(ball, blue, [0.34, 0.4, 0.31], [0, 0.42, 0], body);
    solid(ball, belly, [0.2, 0.25, 0.1], [0, 0.4, 0.245], body);
    for (const y of [0.3, 0.45]) solid(ball, brass, 0.03, [0, y, 0.345], body);
    solid(ball, fur, [0.32, 0.29, 0.29], [0, 0.93, 0], body);
    solid(ball, belly, [0.17, 0.115, 0.12], [0, 0.85, 0.235], body);
    solid(ball, dark, [0.05, 0.036, 0.035], [0, 0.905, 0.345], body);
    solid(brick, cream, [0.045, 0.05, 0.015], [0, 0.765, 0.335], body);
    eyes(body, 0.99, 0.235, 0.125, 0.095);
    for (const s of [-1, 1]) {
      solid(ball, fur, [0.09, 0.1, 0.05], [s * 0.27, 1.13, -0.02], body);
      solid(ball, dark, [0.12, 0.07, 0.17], [s * 0.15, 0.06, 0.05], whole);
    }
    solid(hat, blue, [0.27, 0.2, 0.27], [0, 1.13, -0.01], body);
    solid(ball, dark, [0.285, 0.035, 0.285], [0, 1.135, 0], body);
    solid(ball, dark, [0.2, 0.025, 0.13], [0, 1.125, 0.24], body);
    solid(ball, brass, [0.05, 0.05, 0.02], [0, 1.21, 0.24], body);
    solid(ball, blue, [0.075, 0.2, 0.08], [-0.34, 0.46, 0.05], body).rotation.z = -0.35;
    solid(ball, fur, 0.075, [-0.4, 0.28, 0.08], body);
    // The other paw holds up the counter.
    const arm = new THREE.Group();
    arm.position.set(0.3, 0.58, 0.08);
    body.add(arm);
    solid(ball, blue, [0.075, 0.2, 0.08], [0.1, 0.1, 0.06], arm).rotation.z = -0.8;
    solid(ball, fur, 0.085, [0.23, 0.2, 0.12], arm);
    const dial = new THREE.Group();
    dial.position.set(0.36, 0.5, 0.2);
    arm.add(dial);
    solid(ball, steel, [0.36, 0.36, 0.12], [0, 0, 0], dial);
    const knob = solid(brick, brass, [0.055, 0.08, 0.055], [0.06, 0.41, 0], dial);
    const canvas = Object.assign(document.createElement("canvas"), { width: 256, height: 256 }), pen = canvas.getContext("2d");
    const face = new THREE.CanvasTexture(canvas);
    face.colorSpace = "srgb"; face.anisotropy = 4;
    solid(page, new THREE.MeshStandardMaterial({ map: face, transparent: true, roughness: 0.5 }), [0.62, 0.62, 1], [0, 0, 0.125], dial);
    // The number rolls on like the wheels of a real one.
    const write = (from, to, k, of) => {
      pen.clearRect(0, 0, 256, 256);
      pen.fillStyle = "#26303a"; pen.beginPath(); pen.arc(128, 128, 124, 0, 7); pen.fill();
      pen.save();
      pen.fillStyle = "#fffdf6"; pen.beginPath(); pen.roundRect(58, 28, 140, 138, 16); pen.fill(); pen.clip();
      pen.fillStyle = "#1b2127"; pen.textAlign = "center"; pen.textBaseline = "middle";
      pen.font = "800 142px ui-rounded, 'Arial Rounded MT Bold', system-ui, sans-serif";
      pen.fillText(from, 128, 106 - 150 * k); pen.fillText(to, 128, 256 - 150 * k);
      pen.restore();
      pen.fillStyle = "#ffd98a"; pen.textAlign = "center"; pen.font = "700 50px system-ui, sans-serif";
      pen.fillText(`of ${of}`, 128, 218);
      face.needsUpdate = true;
    };
    return { whole, body, arm, knob, write };
  }

  const posts = map.rings.filter((ring) => TURNS[ring.loop.id]).map((ring, n) => {
    const words = TURNS[ring.loop.id], g = ring.gate, r = ring.r, w = 2.9 / r, group = new THREE.Group(), near = new THREE.Group();
    const at = (a, far) => { const x = ring.x + Math.sin(a) * far, z = ring.z + Math.cos(a) * far; return V(x, field.heightAt(x, z), z); };
    const box = hut();
    box.position.copy(at(g + 0.34 * w, r + 1.45));
    box.position.y = Math.max(box.position.y, at(g + 0.34 * w, r + 0.9).y, at(g + 0.2 * w, r + 1.4).y, at(g + 0.48 * w, r + 1.4).y) + 0.03;
    box.rotation.y = g + 0.34 * w + Math.PI;
    const man = guard();
    man.whole.position.copy(at(g - 0.1 * w, r + 1.0));
    // The barrier: a post on this side, a pole over the way, a fork beyond it.
    const foot = at(g + 0.08 * w, r + 0.6), post = new THREE.Group(), pole = new THREE.Group();
    post.position.copy(foot);
    post.rotation.y = g + 0.08 * w + Math.PI / 2;
    solid(brick, dark, [0.08, 0.5, 0.08], [0, 0.25, 0], post);
    pole.position.set(0, 0.62, 0);
    for (let i = 0; i < 6; i++) solid(brick, i % 2 ? cream : red, [0.13, 0.05, 0.05], [0.02 + i * 0.25, 0, 0], pole);
    solid(brick, dark, [0.13, 0.11, 0.09], [-0.24, 0, 0], pole);
    post.add(pole);
    group.add(box, man.whole, post, near);
    all.add(group);

    // Each value: its place in the queue, once round, its place behind the hut.
    const rim = r + OUT, runners = words.map((word) => {
      const parts = VALUES.has(ring.loop.id) ? number(word) : text(word);
      const long = ((parts.length - 1) * 0.57 + 1.05) * SIZE / rim;
      for (const { part } of parts) near.add(part);
      return { parts, long };
    });
    const tail = runners.map((one) => ((one.parts.length - 1) * 0.57 * SIZE) / rim);
    let wait = 0.42 * w, done = 0.62 * w;
    for (const one of runners) { one.from = g - wait; wait += one.long; }
    runners.slice().reverse().forEach((one) => { done += one.long; one.to = g + FULL + done; });
    let start = 0;
    for (const one of runners) {
      one.start = start;
      one.time = ((g - one.from) * rim + FULL * r + (one.to - g - FULL) * rim) / PACE;
      one.click = start + ((g - one.from) * rim) / PACE;
      start += one.time + 0.35;
    }
    const far = (u) => { const off = u < g + 1 ? g - 0.05 - u : u - g - FULL - 0.05; return r + OUT * soft(off / 0.3); };
    man.write("0", "0", 0, words.length);
    return { ring, order: map.order.indexOf(ring.node), born: null, box, foot: post, group, at, near, man, pole, runners, tail, far, g, shown: "0", round: start + END, last: start - 0.35, of: words.length, offset: n * 5.3, middle: at(g, r) };
  });

  const ahead = V(0, 0, 0);
  function run(post, one, t, scale) {
    const { g, at, far } = post, rim = post.ring.r + OUT;
    // Distance gone → angle, piece by piece: queue, circle, behind.
    const angle = (s) => {
      const a = (g - one.from) * rim, b = a + FULL * post.ring.r;
      return s < a ? one.from + s / rim : s < b ? g + (s - a) / post.ring.r : g + FULL + (s - b) / rim;
    };
    const gone = Math.min(one.time, Math.max(0, t - one.start)), s = gone * PACE, moving = gone > 0 && gone < one.time;
    one.parts.forEach(({ part, body, lag }) => {
      const u = angle(s - lag * SIZE), p = at(u, far(u)), q = at(u + 0.05, far(u + 0.05));
      part.position.copy(p);
      part.position.y += 0.05;
      part.lookAt(ahead.set(q.x, part.position.y + (q.y - p.y), q.z));
      part.scale.setScalar(SIZE * Math.max(0.001, scale));
      body.position.y = moving ? (one.parts.length > 1 ? 0.07 * Math.max(0, Math.sin((s - lag) * 4)) : 0.2 * Math.abs(Math.sin(s * 2.6))) : 0;
    });
  }

  // A post does not stand there from the start. The way round is only a way until Nik has
  // checked the loop: what he finds there is the bound, and the post grows from it.
  // `still` says there is no walk to watch (a jump, or reduced motion): then it just stands.
  const pop = (x) => { const k = Math.min(1, Math.max(0, x)) - 1; return Math.max(0.001, 1 + 2.7 * k * k * k + 1.7 * k * k); };
  function move(time, camera, reached = Infinity, still = false, stands = (post) => reached >= post.order + 0.98) {
    for (const post of posts) {
      if (!stands(post)) { post.born = null; post.group.visible = false; continue; }
      if (post.born === null) post.born = still ? -Infinity : time;
      post.group.visible = true;
      const age = time - post.born, { man } = post;
      post.box.scale.setScalar(pop(age / 0.6));
      post.foot.scale.setScalar(pop((age - 0.35) / 0.5));
      man.whole.scale.setScalar(pop((age - 0.7) / 0.5));
      const far = camera.position.distanceTo(post.middle);
      const t = (age === Infinity ? time + post.offset : Math.max(0, age - 1.3)) % post.round;
      post.t = t;
      post.near.visible = far < 60;
      if (far > 110) continue;
      let count = 0, click = 9;
      for (const one of post.runners) if (t >= one.click) { count++; click = t - one.click; }
      // Everybody is home: all go back into the queue, and it starts again.
      const over = post.round - t, scale = over < 0.4 ? over / 0.4 : t < 0.35 ? t / 0.35 : 1;
      if (post.near.visible) for (const one of post.runners) run(post, one, t, scale);
      const roll = soft(click / 0.3), text = `${count}:${roll.toFixed(2)}`;
      if (post.shown !== text) { post.shown = text; man.write(String(Math.max(0, count - 1)), String(count), count ? roll : 1, post.of); }
      const press = click < 0.4 ? Math.sin((click / 0.4) * Math.PI) : 0;
      man.knob.position.y = 0.41 - 0.07 * press;
      man.arm.rotation.z = 0.12 * press;
      man.body.scale.set(1 + 0.05 * press, 1 - 0.06 * press + 0.012 * Math.sin(time * 2.2), 1 + 0.05 * press);
      // He shows his counter to whoever looks.
      man.whole.rotation.y = Math.atan2(camera.position.x - man.whole.position.x, camera.position.z - man.whole.position.z) - 0.1;
      const down = soft((t - post.last) / 0.7) * soft((post.round - t) / 0.5);
      post.pole.rotation.z = 1.35 * (1 - down) + 0.05 * Math.sin(Math.max(0, t - post.last - 0.6) * 22) * Math.exp(-Math.max(0, t - post.last - 0.6) * 6) * down;
    }
  }
  return { all, move, posts };
}
