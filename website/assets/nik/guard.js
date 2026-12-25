// A loop with a known end. Beside its round way stands a small guard with a
// hand counter: every value of the list goes round once, he clicks, and after
// the last one he lets the barrier down. The values are those of the example's
// own document: {"name": "a\nb", "tags": [1, 2.5, true, null], "empty": {}}.
import { marmots } from "./marmot.js";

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

export function guards(THREE, map, field, shared, light, fur, make, kit) {
  const { page, text, number } = kit;
  const V = (x, y, z) => new THREE.Vector3(x, y, z), all = new THREE.Group(), M = () => new THREE.Matrix4();
  const { DARK, STONE, ROOF, RED, GOLD, WHITE, IRON, WOOD, PLANK, CREAM, LIGHT } = make.tones, GLOW = 1;
  const any = (n) => { const s = Math.sin(n * 127.1) * 43758.5; return s - Math.floor(s); };

  // The guard hut: boards laid over each other between corner posts, on a
  // foot of field stones that reaches down into the slope.
  const COAT = [0.05, 0.15, 0.36];
  const hut = () => make((s) => {
    s.box(0, -0.62, -0.02, 1.2, 1.24, 1.06, STONE).box(0, 0.03, 0.02, 1.3, 0.07, 1.16, STONE).box(0, -0.06, 0.62, 0.8, 0.14, 0.26, STONE);
    for (let i = 0; i < 7; i++) s.box(-0.45 + i * 0.15, 0.085, 0.04, 0.142, 0.05, 1.0, PLANK);
    const rows = 11, high = 0.125, tone = (i) => (i % 4 === 3 ? CREAM : COAT);
    for (let i = 0; i < rows; i++) {
      const y = 0.17 + i * high, n = any(i) * 0.012;
      for (const e of [-1, 1]) s.turned(M().makeTranslation(e * 0.475, y, -0.02).multiply(M().makeRotationZ(e * 0.13)), (t) => t.box(0, 0, 0, 0.03, high + 0.028, 0.84 + n, tone(i)));
      s.turned(M().makeTranslation(0, y, -0.435).multiply(M().makeRotationX(0.13)), (t) => t.box(0, 0, 0, 0.94 + n, high + 0.028, 0.03, tone(i)));
    }
    for (const x of [-0.485, 0.485]) for (const z of [-0.445, 0.4]) s.box(x, 0.8, z, 0.085, 1.44, 0.085, WOOD);
    // Lintel, braces, sill and a bench inside.
    s.box(0, 1.46, 0.4, 1.12, 0.12, 0.1, WOOD).box(0, 1.46, -0.445, 1.06, 0.1, 0.1, WOOD);
    for (const e of [-1, 1]) {
      s.box(e * 0.485, 1.47, -0.02, 0.09, 0.09, 1.02, WOOD);
      s.turned(M().makeTranslation(e * 0.375, 1.31, 0.4).multiply(M().makeRotationZ(e * -0.8)), (t) => t.box(0, 0, 0, 0.055, 0.33, 0.06, WOOD));
    }
    s.box(0, 0.46, -0.27, 0.86, 0.045, 0.26, PLANK).box(0, 1.02, -0.38, 0.5, 0.03, 0.1, PLANK);
    // The gable faces the way; its triangle is boarded upright.
    s.turned(M().makeRotationY(Math.PI / 2), (t) => t.roof(0, 1.5, 0, 1.24, 0.56, 1.34, ROOF, 0.06));
    for (const z of [0.4, -0.44]) for (let i = -4; i <= 4; i++) { const h = 0.5 * (1 - Math.abs(i) / 5.2); s.box(i * 0.106, 1.5 + h / 2, z, 0.1, h, 0.035, i % 2 ? COAT : CREAM); }
    for (const e of [-1, 1]) for (const z of [0.63, -0.63]) s.turned(M().makeTranslation(e * 0.335, 1.785, z).multiply(M().makeRotationZ(e * -0.695)), (t) => t.box(0, 0, 0, 0.9, 0.085, 0.035, WOOD));
    // Snow lies on the roof as one soft cover, thinner and uneven at the edges.
    s.sheet((u, v) => {
      const a = (u - 0.5) * 2, b = (v - 0.5) * 2, edge = Math.min(1, (1 - Math.abs(a)) * 5, (1 - Math.abs(b)) * 7), k = Math.sqrt(1 - (1 - edge) ** 2);
      const x = a * (0.66 + 0.035 * Math.sin(b * 7)), z = b * (0.6 + 0.02 * Math.sin(a * 9 + 1));
      return [x, 1.55 + 0.56 * (1 - Math.sqrt(a * a + 0.012) * 0.985) + k * (0.095 + 0.02 * Math.sin(b * 5 + a * 3)), z];
    }, 30, 22, WHITE);
    // A lantern hangs under the gable, a brass ball sits at its tip.
    s.box(0, 1.41, 0.58, 0.016, 0.1, 0.016, IRON).box(0, 1.52, 0.52, 0.03, 0.03, 0.26, IRON).box(0, 1.26, 0.58, 0.1, 0.14, 0.1, LIGHT, GLOW).post(0, 1.33, 0.58, 0.085, 0.02, 0.06, IRON, 4).box(0, 1.18, 0.58, 0.13, 0.02, 0.13, IRON);
    s.post(0, 2.02, 0.56, 0.022, 0.012, 0.22, IRON, 10).ball(0, 2.27, 0.56, 0.05, GOLD);
  });

  // The barrier: a post with an iron collar, a tapered pole with a stone to balance it.
  const pillar = () => make((s) => {
    s.post(0, -0.5, 0, 0.075, 0.066, 1.2, WOOD, 14).post(0, 0.68, 0, 0.082, 0.05, 0.05, IRON, 14).post(0, 0.36, 0, 0.076, 0.076, 0.05, IRON, 14);
    for (const z of [-0.085, 0.085]) s.box(0, 0.6, z, 0.1, 0.24, 0.022, IRON);
    s.stone(0.13, 0.0, 0.1, 0.13, 0.1, 0.12, [[1, 0.3, 0.2, 0.12], [-1, 0.2, 0, 0.12], [0.2, 1, 0.2, 0.08], [0, 0.3, 1, 0.1], [0.3, 0.2, -1, 0.1], [0, -1, 0, 0.14]], make.tones.GRANITE, 14, 9);
  });
  const bar = () => make((s) => {
    s.turned(M().makeRotationZ(-Math.PI / 2), (t) => {
      const wide = (y) => 0.052 - 0.014 * (y / 1.45);
      for (let i = 0; i < 7; i++) { const y = -0.11 + i * 0.225; t.post(0, y, 0, wide(y), wide(y + 0.225), 0.225, i % 2 ? CREAM : RED, 16); }
      t.post(0, 1.465, 0, 0.045, 0.045, 0.03, IRON, 16).post(0, -0.03, 0, 0.06, 0.06, 0.06, IRON, 16).post(0, -0.42, 0, 0.045, 0.052, 0.32, WOOD, 14).post(0, -0.2, 0, 0.056, 0.056, 0.025, IRON, 14);
      t.box(0, -0.33, 0, 0.17, 0.2, 0.2, DARK).box(0, -0.33, 0, 0.185, 0.03, 0.215, IRON);
    });
    s.turned(M().makeRotationX(Math.PI / 2), (t) => t.post(0, -0.115, 0, 0.022, 0.022, 0.23, IRON, 10));
  });

  const marmot = marmots(THREE, shared, light, fur, make);
  function guard() {
    const one = marmot();
    // The face of his counter: the number rolls on when he presses.
    const canvas = Object.assign(document.createElement("canvas"), { width: 256, height: 256 }), pen = canvas.getContext("2d");
    const face = new THREE.CanvasTexture(canvas);
    face.colorSpace = "srgb"; face.anisotropy = 4;
    const plate = new THREE.Mesh(page, new THREE.MeshStandardMaterial({ map: face, transparent: true, roughness: 0.5 }));
    plate.scale.set(one.page, one.page, 1);
    plate.position.z = one.front;
    one.dial.add(plate);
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
    return { ...one, write };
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
    pole.position.set(0, 0.62, 0);
    pole.add(bar());
    post.add(pillar(), pole);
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
      man.live(time, far);
      // He shows his counter to whoever looks.
      man.whole.rotation.y = Math.atan2(camera.position.x - man.whole.position.x, camera.position.z - man.whole.position.z) - 0.1;
      const down = soft((t - post.last) / 0.7) * soft((post.round - t) / 0.5);
      post.pole.rotation.z = 1.35 * (1 - down) + 0.05 * Math.sin(Math.max(0, t - post.last - 0.6) * 22) * Math.exp(-Math.max(0, t - post.last - 0.6) * 6) * down;
    }
  }
  return { all, move, posts };
}
