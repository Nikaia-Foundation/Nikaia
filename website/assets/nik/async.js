// Calls that run side by side, as a sketch in the valley: the program of the
// example has none. Two calls set off with `async`, the function goes on, and
// at the campfire, where all three values are needed, it waits for them.
export const CODE = [
  "let user = async db::load_user(id)",
  "let rights = async db::load_rights(id)",
  "let prefs = cache::load_prefs(id)",
  "render(user, rights, prefs)",
];
const START = [-1.2, 8.2], FIRE = [0.2, 0.4], AWAY = [1.6, -10], PACE = 3.4, SEAT = 1.75;

export function together(THREE, map, field, shared, kit) {
  const { solid, paint, ball, brick, page, sign, text, number, measured, on, pose, rainbow, band } = kit;
  const V = (x, y, z) => new THREE.Vector3(x, y, z), UP = V(0, 1, 0), all = new THREE.Group();
  const ground = ([x, z], up = 0.06) => ({ p: V(x, field.heightAt(x, z) + up, z), up: UP });
  // A smooth way over the ground through a few places.
  function way(places) {
    const line = [], P = (i) => places[Math.max(0, Math.min(places.length - 1, i))];
    for (let i = 0; i < places.length - 1; i++) {
      const [a, b, c, d] = [P(i - 1), P(i), P(i + 1), P(i + 2)], n = Math.ceil(Math.hypot(c[0] - b[0], c[1] - b[1]) / 0.25);
      for (let k = i ? 1 : 0; k <= n; k++) {
        const t = k / n;
        line.push(ground([0, 1].map((j) => 0.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3))));
      }
    }
    return line;
  }
  const seat = (angle, r) => [FIRE[0] + Math.sin(angle) * r, FIRE[1] + Math.cos(angle) * r];
  const foot = (name) => map.feet.find((one) => one.name.includes(name));

  // ---- the two rainbows
  const strip = kit.lists();
  const gone = [
    { word: "user", x: START[0] - 1.5, foot: foot("Json_"), leave: 1.4, rest: 3.4, turn: 1.75, angle: -1.75 },
    { word: "rights", x: START[0] + 1.5, foot: foot("unescape"), leave: 2.3, rest: 0.6, turn: -1.4, angle: 1.55 },
  ].map((one) => {
    const from = { x: one.x, z: START[1] }, over = rainbow(from, { x: one.foot.x, z: one.foot.z }, strip, one.turn);
    const side = Math.sign(one.angle), home = way([[one.x, START[1]], [one.x + side * 0.4, START[1] - 2], seat(one.angle * 0.72, 5), seat(one.angle, 3.4), seat(one.angle, SEAT)]);
    return { ...one, out: measured(over), back: measured([...[...over].reverse(), ...home]) };
  });
  const stay = { word: "prefs", leave: 3.2, rest: 0, angle: 0, back: measured(way([START, [START[0] + 0.7, 5.5], seat(0, 3.4), seat(0, SEAT)])) };
  const values = [...gone, stay];
  for (const [i, one] of values.entries()) {
    one.sent = one.out ? one.leave + one.out.long / PACE : one.leave;
    one.home = one.sent + one.rest + one.back.long / PACE;
    one.parts = text(one.word);
    one.ball = one.out && number("id");
    // Around the fire and on, one after the other.
    const s = one.angle < 0 ? -1 : 1;
    one.on = measured(way([seat(one.angle, SEAT), seat(one.angle + s * 0.5, 2), seat(s * 2.5, 2.7), [FIRE[0] + 0.5, FIRE[1] - 4.6], AWAY]));
    one.wait = [1.1, 2.7, 0][i];
    for (const { part } of [...one.parts, ...(one.ball || [])]) all.add(part);
  }
  const ready = Math.max(...values.map((one) => one.home)), flare = 2.4;
  const round = ready + flare + Math.max(...values.map((one) => one.wait + (one.on.long + 3) / PACE)) + 0.6;

  // ---- the path, the fire and the places around it
  const bow = band(strip);
  const place = [], face = [], path = way([[START[0] - 1, 11.5], START, [START[0] + 0.7, 5.5], seat(0, 2), FIRE, [FIRE[0] + 0.5, FIRE[1] - 4.6], AWAY]);
  path.forEach(({ p }, i) => {
    const a = path[Math.max(0, i - 1)].p, b = path[Math.min(path.length - 1, i + 1)].p, l = Math.hypot(b.x - a.x, b.z - a.z) || 1;
    const w = 0.42 * Math.min(1, i / 6, (path.length - 1 - i) / 6) + 0.06 * Math.sin(i * 1.3);
    for (const s of [-1, 1]) { const x = p.x - (s * w * (b.z - a.z)) / l, z = p.z + (s * w * (b.x - a.x)) / l; place.push(x, field.heightAt(x, z) + 0.05, z); }
    if (i) { const k = i * 2; face.push(k - 2, k - 1, k, k - 1, k + 1, k); }
  });
  const trail = new THREE.BufferGeometry();
  trail.setAttribute("position", new THREE.BufferAttribute(new Float32Array(place), 3));
  trail.setIndex(face);
  trail.computeVertexNormals();
  const soil = paint("#a5814f", 1);
  soil.side = THREE.DoubleSide;
  all.add(bow, new THREE.Mesh(trail, soil));

  const hearth = new THREE.Group(), stone = paint("#8f959c", 0.95), wood = paint("#7a4b2a", 0.9), plank = paint("#c99a62", 0.85);
  hearth.position.copy(ground(FIRE, 0).p);
  for (let i = 0; i < 9; i++) solid(ball, stone, [0.17, 0.13, 0.15], [Math.sin(i * 0.698) * 0.62, 0.08, Math.cos(i * 0.698) * 0.62], hearth);
  for (let i = 0; i < 3; i++) { const log = solid(brick, wood, [0.42, 0.075, 0.075], [0, 0.17, 0], hearth); log.rotation.set(0, i * 1.05, 0.22); }
  const cone = new THREE.ConeGeometry(1, 1, 9);
  cone.translate(0, 0.5, 0);
  const flames = [["#ff5a1c", 0.3, 0.95], ["#ffa62b", 0.21, 0.72], ["#fff0a0", 0.11, 0.42]].map(([colour, wide, high]) => {
    const flame = new THREE.Mesh(cone, new THREE.MeshBasicMaterial({ color: new THREE.Color(colour), transparent: true, opacity: 0.6, depthWrite: false }));
    flame.position.y = 0.16;
    flame.renderOrder = 3 - wide * 5;
    hearth.add(flame);
    return { flame, wide, high };
  });
  all.add(hearth);
  // Everybody expected has a place with the name on it.
  for (const one of values) {
    const a = one.angle ? one.angle - Math.sign(one.angle) * 0.45 : 0.55, post = new THREE.Group();
    post.position.copy(ground(seat(a, one.angle ? 3.9 : 2.4), 0).p);
    solid(brick, wood, [0.05, 0.5, 0.05], [0, 0.42, 0], post);
    solid(brick, plank, [0.55, 0.22, 0.045], [0, 0.98, 0], post);
    const ratio = 2.5, ink = sign(one.word, "#4a2d18", ratio);
    for (const s of [1, -1]) {
      const name = solid(page, ink, [0.4 * ratio, 0.4, 1], [0, 0.98, s * 0.05], post);
      if (s < 0) name.rotation.y = Math.PI;
    }
    one.post = post;
    all.add(post);
  }

  const hide = (parts) => { for (const { part } of parts || []) part.visible = false; };
  const grow = (parts, k) => { for (const { part } of parts) part.scale.multiplyScalar(Math.max(0.001, Math.min(1, k))); };
  function move(t, camera) {
    let here = 0;
    for (const one of values) {
      hide(one.parts); hide(one.ball);
      const leave = ready + flare + one.wait;
      if (one.ball && t < one.sent + 0.5) {
        pose(one.ball, one.out, (t - one.leave) * PACE, camera, t);
        one.ball[0].part.visible = true;
        grow(one.ball, Math.min(t / 0.5, (one.sent + 0.5 - t) / 0.4));
      } else if (t > one.sent + one.rest && t < leave) pose(one.parts, one.back, Math.min((t - one.sent - one.rest) * PACE, one.back.long), camera, t);
      else if (t >= leave) {
        // The tail still lies on the way that led here.
        const s = (t - leave) * PACE, line = one.last ??= measured([...one.back.line, ...one.on.line.slice(1)]);
        pose(one.parts, line, one.back.long + s, camera, t);
        grow(one.parts, (line.long - one.back.long - s) / 1.5);
        if (one.back.long + s > line.long) hide(one.parts);
      }
      if (t >= one.home) here++;
      one.post.rotation.y = Math.atan2(camera.position.x - one.post.position.x, camera.position.z - one.post.position.z);
    }
    const cheer = Math.exp(-(((t - ready - 0.8) / 0.8) ** 2)), heat = 0.45 + here * 0.2 + cheer * 0.45;
    flames.forEach(({ flame, wide, high }, i) => {
      const k = 1 + 0.13 * Math.sin(t * (9 + i * 3.1) + i) + 0.08 * Math.sin(t * 17 + i * 2);
      flame.scale.set(wide * (0.7 + heat * 0.45), high * heat * k, wide * (0.7 + heat * 0.45));
      flame.rotation.z = 0.1 * Math.sin(t * 5 + i);
    });
  }
  // What the panel says at a moment.
  function said(t) {
    const [user, rights, prefs] = values, away = [user, rights].filter((one) => t < one.home).map((one) => one.word);
    if (t < rights.leave - 0.1) return { line: 0, what: "The call sets off, and nobody waits for it", more: "user will come back over the rainbow" };
    if (t < prefs.leave) return { line: 1, what: "The second call sets off at the same time", more: "Two calls are on their way" };
    if (t < prefs.home) return { line: 2, what: "The function goes on meanwhile", more: "Two calls are on their way" };
    if (away.length) return { line: 3, what: "All three are needed here, so it waits", more: `Still away: ${away.join(" and ")}` };
    return { line: 3, what: "Everybody is here, on they go together", more: "It took as long as the slower call, not both added up" };
  }
  all.visible = false;
  return { all, move, said, round, ready, middle: ground([FIRE[0], FIRE[1] + 1.4], 0.7).p };
}
