import { flames, trodden } from "./fire.js";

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

export function together(THREE, map, field, shared, light, sheets, make, kit) {
  const { page, sign, text, number, measured, on, pose, rainbow, band } = kit;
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
  const path = way([[START[0] - 1, 11.5], START, [START[0] + 0.7, 5.5], seat(0, 2), FIRE, [FIRE[0] + 0.5, FIRE[1] - 4.6], AWAY]);
  const hearth = new THREE.Group(), fire = flames(THREE, shared), { WOOD, PLANK, GRANITE, CHARRED, IRON } = make.tones, M = () => new THREE.Matrix4();
  hearth.position.copy(ground(FIRE, 0).p);
  all.add(bow, trodden(THREE, field, shared, light, sheets, path, hearth.position));

  const any = (n) => { const k = Math.sin(n * 127.1 + 3) * 43758.5; return k - Math.floor(k); };
  hearth.add(make((s) => {
    // Field stones in a ring, none like the other, each a little sunk in.
    for (let i = 0; i < 11; i++) {
      const a = (i / 11) * 2 * Math.PI + any(i) * 0.16, size = 0.85 + 0.4 * any(i + 20), cut = Array.from({ length: 9 }, (_, k) => {
        const up = 1 - (2 * k + 1) / 9, round = k * 2.4 + any(i * 9 + k) * 1.4, flat = Math.sqrt(1 - up * up);
        return [flat * Math.sin(round), up, flat * Math.cos(round), 0.12 + 0.045 * any(i * 7 + k)];
      });
      s.stone(Math.sin(a) * 0.66, 0.03 + 0.03 * any(i + 5), Math.cos(a) * 0.66, 0.17 * size, 0.13 * size, 0.15 * size, cut, GRANITE, 18, 11);
    }
    // Logs lean together, burnt where the flames are.
    for (let i = 0; i < 6; i++) {
      const a = i * 1.047 + any(i + 40) * 0.4, thick = 0.052 + 0.022 * any(i + 50), long = 0.62 + 0.14 * any(i + 60), burnt = long * 0.55;
      s.turned(M().makeRotationY(a).multiply(M().makeTranslation(0, 0.05, 0.47)).multiply(M().makeRotationX(-0.93 - 0.12 * any(i + 70))), (t) => t.post(0, 0, 0, thick, thick * 0.95, long - burnt, WOOD, 12).post(0, long - burnt, 0, thick * 0.96, thick * 0.7, burnt, CHARRED, 12));
    }
    for (let i = 0; i < 3; i++) s.turned(M().makeRotationY(i * 1.3 + 0.4).multiply(M().makeTranslation(0, 0.045, -0.3)).multiply(M().makeRotationX(Math.PI / 2)), (t) => t.post(0, 0, 0, 0.045, 0.04, 0.58, CHARRED, 10));
  }));
  fire.mesh.position.y = 0.1;
  hearth.add(fire.mesh);
  all.add(hearth);
  // Everybody expected has a place with the name on it.
  values.forEach((one, i) => {
    const a = one.angle ? one.angle - Math.sign(one.angle) * 0.45 : 0.55, post = new THREE.Group(), lean = (any(i + 80) - 0.5) * 0.12;
    post.position.copy(ground(seat(a, one.angle ? 3.9 : 2.4), 0).p);
    const board = make((s) => {
      s.post(0, -0.4, -0.03, 0.062, 0.052, 1.68, WOOD, 12).post(0, 1.28, -0.03, 0.052, 0.008, 0.05, WOOD, 12);
      // Two planks, one a little longer than the other, on four nails.
      s.box(0.01, 1.085, 0.035, 1.12, 0.2, 0.05, PLANK).box(-0.015, 0.875, 0.035, 1.08, 0.2, 0.05, PLANK);
      for (const y of [1.085, 0.875]) for (const e of [-1, 1]) s.ball(e * 0.505, y, 0.06, [0.014, 0.014, 0.008], IRON);
      for (const e of [-1, 1]) s.box(e * 0.42, 0.98, 0.0, 0.05, 0.36, 0.03, WOOD);
    });
    const name = new THREE.Mesh(page, sign(one.word, "#2e1a0c", 2.5));
    name.scale.set(1, 0.4, 1);
    name.position.set(0, 0.98, 0.063);
    board.rotation.z = name.rotation.z = lean;
    name.position.x = -0.98 * Math.sin(lean);
    post.add(board, name);
    one.post = post;
    all.add(post);
  });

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
    fire.heat.value = heat;
    // The light flickers with the flames.
    const flicker = 1 + 0.12 * Math.sin(t * 11.3) * Math.sin(t * 7.1 + 1) + 0.06 * Math.sin(t * 23);
    shared.fire.value.set(hearth.position.x, hearth.position.y + 0.55, hearth.position.z, (1.5 + 3.5 * shared.stars.value) * heat * flicker);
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
