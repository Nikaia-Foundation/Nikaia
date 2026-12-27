// The three figures as players of actions: where their mouth, lap and hands
// are, and how a channel moves them. They know no world: whoever uses them
// places the group and hands over the channels.
import { FUR_VERTEX } from "./nik-parts.js";
import { clay, ball, tube } from "./shapes.js";

const { sin, cos, min, max, hypot, sqrt, abs, PI } = Math;
const clamp = (x, a = 0, b = 1) => max(a, min(b, x));
const DOWN = [0, -1, 0];
export const CHANNELS = { nod: 0, shut: 0, joy: 0, lean: 0, mouth: 0, wide: 0, away: 0, chew: 0, wings: 0, laugh: 0, fire: 0, fume: 0 };
// How long one "ha" of theirs takes, in seconds. Their laughs are made to it.
export const HA = { nik: 0.226, crab: 0.236, dragon: 0.262 };

export function players(THREE) {
  const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), Q = () => new THREE.Quaternion(), M = () => new THREE.Matrix4();
  const d = V(), o = V(), elbow = V(), wrist = V(), one = V(1, 1, 1), p1 = V(), p2 = V(), q1 = Q(), q2 = Q(), m1 = M(), m2 = M();

  /** Two bones from `a` towards `to`: sets elbow and wrist. */
  const bend = (a, to, lu, ll, pole) => {
    d.copy(to).sub(a);
    const want = d.length(), far = clamp(want, abs(lu - ll) + 0.01, (lu + ll) * 0.997), along = (lu * lu + far * far - ll * ll) / (2 * far);
    d.multiplyScalar(1 / (want || 1));
    o.copy(pole).addScaledVector(d, -pole.dot(d)).normalize();
    elbow.copy(a).addScaledVector(d, along).addScaledVector(o, sqrt(max(0, lu * lu - along * along)));
    wrist.copy(a).addScaledVector(d, far);
  };
  const laughing = (c) => c.laugh * (0.62 + 0.3 * c.shake);
  const open = (m) => { const s = clamp((m - 0.12) / 0.28); return clamp(m) * s * s * (3 - 2 * s); };
  const face = (c, t) => ({ mouth: open(max(c.mouth, laughing(c), c.chew * (0.2 + 0.2 * sin(t * 13)))), happy: clamp(c.joy), shut: clamp(max(c.shut, (c.joy - 1.32) * 4.5)) * (1 - c.wide) });
  /** Which way a point lies, seen from a spot of the figure. */
  const towards = (group, from, point, out) => { p1.copy(point); group.worldToLocal(p1).sub(from); out.yaw = clamp(Math.atan2(p1.x, max(0.25, p1.z)), -1.1, 1.1); out.pitch = clamp(Math.atan2(p1.y, hypot(p1.x, p1.z)), -0.7, 0.6); };

  // A figure from cast.js. Its hands are set on the finished bones.
  const clayFigure = (of, head, spots, arm, extra) => {
    const { rig, group } = of, no = (name) => rig.names.indexOf(name), rest = (name) => V().fromArray(rig.bones[name]);
    const sides = [["left", "l", 1], ["right", "r", -1]].map(([side, s, k]) => {
      const [u, l, e] = arm.bones.map((b) => b + s), R = [rest(u), rest(l), rest(e)];
      return { side, k, u: no(u), l: no(l), e: no(e), child: arm.child ? no(arm.child + s) : -1, R, up: R[1].clone().sub(R[0]), low: R[2].clone().sub(R[1]), pole: V(...arm.pole).multiply(V(k, 1, 1)), grip: V(...arm.grip).multiply(V(k, 1, 1)), cradle: V(...(arm.cradle ?? arm.grip)).multiply(V(k, 1, 1)) };
    });
    const act = rig.act = { ...CHANNELS, shake: 0, yaw: 0, pitch: 0, happy: 0, openl: 0, openr: 0 }, at = V(), dir = V(), own = M(), way = {};
    return {
      group, spots, head: V(...head), dirs: arm.dirs, reach: arm.reach, turns: { left: new THREE.Quaternion(), right: new THREE.Quaternion() },
      act(c, look, hands, t) {
        Object.assign(act, c, face(c, t));
        act.lean = 0;
        towards(group, this.head, look, way);
        act.yaw += way.yaw; act.pitch = way.pitch;
        act.yaw = way.yaw; act.lean = c.lean ? abs(c.lean) * Math.sign(way.yaw || 1) : 0;
        act.openl = hands.left.open ?? 0; act.openr = hands.right.open ?? 0;
        of.pose("act", 1, t);
        for (const s of sides) {
          const hand = hands[s.side];
          group.worldToLocal(at.copy(hand.p));
          at.addScaledVector(p2.set(0, 1, 0), 0.006 * sin(t * 2.1 + s.k));
          const list = rig.list, old = own.copy(list[s.e]).invert();
          p1.copy(s.R[0]).applyMatrix4(list[no("body")]);
          const a = dir.copy(p1);
          if (hand.d) { q2.setFromUnitVectors(p2.set(0, 1, 0), o.copy(hand.d).multiply(V(s.k, 1, 1)).normalize()); at.sub(p2.copy(s.grip).lerp(s.cradle, clamp(hand.rim / 0.09)).applyQuaternion(q2)); } else q2.identity();
          bend(a, at, s.up.length() * arm.stretch, s.low.length() * arm.stretch, s.pole);
          const put = (i, from, to, spot, restAt) => { q1.setFromUnitVectors(p1.copy(from).normalize(), p2.copy(to).normalize()); list[i].compose(spot, q1, one).multiply(m1.makeTranslation(-restAt.x, -restAt.y, -restAt.z)); };
          put(s.u, s.up, d.copy(elbow).sub(a), a, s.R[0]);
          put(s.l, s.low, d.copy(wrist).sub(elbow), elbow, s.R[1]);
          if (!hand.d) q2.copy(q1);
          this.turns[s.side].copy(group.quaternion).multiply(q2);
          list[s.e].compose(wrist, q2, one).multiply(m1.makeTranslation(-s.R[2].x, -s.R[2].y, -s.R[2].z));
          if (s.child >= 0) list[s.child].premultiply(old).premultiply(list[s.e]);
        }
        extra?.(c, t);
      },
    };
  };

  const crab = (of) => clayFigure(of, [0, 0.84, 0.1], {
    face: [0, 0.8, 0.2], mouth: [-0.05, 0.42, 0.5], nose: [0, 0.5, 0.42], lap: [0, 0.4, 0.55], "rest.left": [0.6, 0.8, 0.37], "rest.right": [-0.6, 0.8, 0.37], "hold.left": [0.42, 0.72, 0.56], "hold.right": [-0.42, 0.72, 0.56], "bite.left": [0.1, 0.365, 0.52], "bite.right": [-0.1, 0.365, 0.52], "near.left": [0.055, 0.37, 0.53], "near.right": [-0.055, 0.37, 0.53], shoulder: [0.4, 0.4, 0.2],
  }, { bones: ["arm", "fore", "claw"], child: "nip", pole: [1, -0.7, -0.2], grip: [-0.04, 0.36, 0.02], cradle: [-0.09, 0.44, 0.035], stretch: 1.06, reach: 0.62, dirs: { rest: [0, 1, 0], hold: [-0.3, 0.9, 0.3], mouth: [-0.74, 0.58, 0.36], bite: [-0.74, 0.58, 0.2], near: [-0.74, 0.58, 0.2], meet: [0.94, 0.34, -0.1] } });

  const dragon = (of) => clayFigure(of, [0, 1, 0.2], {
    face: [0, 0.95, 0.3], mouth: [0, 0.72, 0.52], nose: [0.06, 0.84, 0.6], rub: [-0.03, 0.79, 0.62], "nostril.left": [0.075, 0.87, 0.6], "nostril.right": [-0.075, 0.87, 0.6], aside: [0.5, 0.7, 2], sneezed: [0.3, 0.68, 0.6], show: [0.42, 0.72, 0.56], lap: [0, 0.4, 0.5], "rest.left": [0.2, 0.33, 0.36], "rest.right": [-0.2, 0.33, 0.36], "hold.left": [0.24, 0.52, 0.48], "hold.right": [-0.24, 0.52, 0.48], shoulder: [0.25, 0.53, 0.12],
  }, { bones: ["arm", "fore", "hand"], pole: [0.8, -0.9, -0.3], grip: [0, 0, 0], stretch: 1.25, reach: 0.44 });

  // Nik: the model moves by its own clips, the channels come on top. His arms
  // hide in the fur of the cloak as long as he sits, so they are built here.
  const nik = (body, bones, parts, eyes) => {
    const Bone = bones.sit_head.constructor, fell = parts.find((p) => p.name.endsWith("_fell")), Skeleton = fell.skeleton.constructor;
    const UP = 0.56, LOW = 0.52, FUR = [0.56, 0.44, 0.36], PALE = [0.86, 0.76, 0.65], SKIN = 0xe9aa9c;
    const skin = new THREE.MeshPhysicalMaterial({ color: SKIN, roughness: 0.55, clearcoat: 0.25, clearcoatRoughness: 0.5 });
    // The skin he glides on hangs from each arm to his side, brown outside and
    // pale inside. It is laid anew for every picture.
    const cape = (k) => {
      const U = 14, W = 9, n = (U + 1) * (W + 1), rest = [], c = [], fur = [], ix = [], g = new THREE.InstancedBufferGeometry(), at = new Float32Array(n * 6), out = new Float32Array(n * 6);
      for (const side of [1, -1]) for (let i = 0; i <= U; i++) for (let j = 0; j <= W; j++) {
        const u = i / U, w = j / W, edge = min(1, 5 * (1 - u)), tone = side > 0 ? FUR : PALE;
        rest.push(u * 1.1, -w, side * 0.4 + k); c.push(...tone); fur.push(0.1 * k * side, -0.8, 0.1, (side > 0 ? 0.3 : 0.2) * (0.45 + 0.55 * edge));
        if (i < U && j < W) { const a = (side > 0 ? 0 : n) + i * (W + 1) + j, b = a + W + 1; ix.push(...(side * k > 0 ? [a, a + 1, b, b, a + 1, b + 1] : [a, b, a + 1, a + 1, b, b + 1])); }
      }
      const put = (name, list, size) => { const a = new THREE.BufferAttribute(list.length === n * 6 && list.buffer ? list : new Float32Array(list), size); g.setAttribute(name, a); return a; };
      const spots = put("position", at, 3), ways = put("normal", out, 3); put("rest", rest, 3); put("color", c, 3); put("_fur", fur, 4); g.setIndex(ix);
      g.setAttribute("shell", fell.geometry.attributes.shell); g.instanceCount = fell.geometry.instanceCount;
      const mat = fell.material.clone(); mat.uniforms = fell.material.uniforms;
      mat.vertexShader = FUR_VERTEX.replace("attribute float shell;", "attribute float shell; attribute vec3 rest;").replace("vP=position;", "vP=rest;");
      const mesh = new THREE.Mesh(g, mat); mesh.frustumCulled = false; mesh.renderOrder = 2; body.add(mesh);
      const top = V(), low = V(), root = V(), hip = V(), P = Array.from({ length: n }, () => V()), e1 = V(), e2 = V();
      return (shoulder, elbow, wrist, spine, wide, t) => {
        root.set(0.86 * k, -1.3, 0.2).applyMatrix4(spine); hip.set(0.98 * k, -2.08, 0.74).applyMatrix4(spine);
        for (let i = 0; i <= U; i++) for (let j = 0; j <= W; j++) {
          const w = j / W, bow = sin(PI * w), u = i / U * (1 - 0.2 * bow), a = 0.12 + 0.8 * u, m = a * (UP + LOW);
          if (m < UP) top.copy(shoulder).lerp(elbow, m / UP); else top.copy(elbow).lerp(wrist, (m - UP) / LOW);
          low.copy(root).lerp(hip, u);
          const long = top.distanceTo(low), loose = max(0, 0.9 - long);
          const q = P[i * (W + 1) + j].copy(top).lerp(low, w);
          q.x += k * bow * (0.05 + 0.10 * wide + 0.12 * loose); q.y -= bow * 0.07;
          q.z += 0.02 * bow * sin(u * 9 + t * 1.3);
        }
        for (let i = 0; i <= U; i++) for (let j = 0; j <= W; j++) {
          const id = i * (W + 1) + j, p = P[id];
          e1.copy(P[min(U, i + 1) * (W + 1) + j]).sub(P[max(0, i - 1) * (W + 1) + j]); e2.copy(P[i * (W + 1) + min(W, j + 1)]).sub(P[i * (W + 1) + max(0, j - 1)]);
          e1.cross(e2).normalize().multiplyScalar(-k);
          for (const [from, s] of [[id, 1], [id + n, -1]]) for (let x = 0; x < 3; x++) { const v = e1.getComponent(x) * s; out[from * 3 + x] = v; at[from * 3 + x] = p.getComponent(x) + v * 0.012; }
        }
        spots.needsUpdate = ways.needsUpdate = true;
      };
    };
    const arms = [["left", 1], ["right", -1]].map(([side, k]) => {
      const rows = 26, round = 16, p = [], n = [], c = [], fur = [], si = [], sw = [], ix = [], long = UP + LOW;
      for (let a = 0; a <= rows; a++) {
        const u = a / rows, y = -long * u + 0.05, r = u > 0.97 ? 0.1 : 0.235 - 0.12 * Math.pow(u, 0.75), b = clamp((long * u - UP) / 0.26 + 0.5), share = b * b * (3 - 2 * b);
        for (let s = 0; s <= round; s++) {
          const w = s / round * 2 * PI, x = cos(w), z = sin(w), pale = clamp(0.5 + 0.9 * (-x * k * 0.55 + z * 0.1) - 0.25 + 0.55 * clamp(u * 3 - 2.1));
          p.push(x * r, y, z * r); n.push(x, 0.12, z);
          for (let i = 0; i < 3; i++) c.push(FUR[i] + (PALE[i] - FUR[i]) * pale);
          fur.push(x * 0.12, -0.85, z * 0.12, 0.34 * (1 - 0.62 * u));
          si.push(0, 1, 0, 0); sw.push(1 - share, share, 0, 0);
          if (a < rows && s < round) { const i = a * (round + 1) + s, j = i + round + 1; ix.push(i, i + 1, j, j, i + 1, j + 1); }
        }
      }
      const g = new THREE.InstancedBufferGeometry(), put = (name, list, size) => g.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list), size));
      put("position", p, 3); put("normal", n, 3); put("color", c, 3); put("_fur", fur, 4); put("skinWeight", sw, 4);
      g.setAttribute("skinIndex", new THREE.BufferAttribute(new Uint16Array(si), 4));
      g.setIndex(ix);
      g.setAttribute("shell", fell.geometry.attributes.shell); g.instanceCount = fell.geometry.instanceCount;
      const upper = new Bone(), lower = new Bone(), mesh = new THREE.SkinnedMesh(g, fell.material), hand = new THREE.Group();
      lower.position.set(0, -UP, 0); body.add(upper, lower, mesh, hand);
      mesh.frustumCulled = false; mesh.renderOrder = 2;
      const from = [new THREE.Matrix4(), new THREE.Matrix4().makeTranslation(0, UP, 0)];
      mesh.bind(new Skeleton([upper, lower], from), new THREE.Matrix4());
      // A small paw: palm, four fingers and a thumb.
      const paw = clay(THREE), fingers = clay(THREE), thumb = clay(THREE), finger = (x, z, len, tilt, on = fingers) => on.add(tube((u) => [x * (1 + 0.3 * u), -0.05 - len * u, z + tilt * u * u], (u) => 0.036 * (1 - 0.35 * u * u * u), 8, 8), {}).add(ball(0.025, 8), { at: [x * 1.3, -0.05 - len, z + tilt] });
      paw.add(ball(0.1, 12), { size: [0.95, 0.85, 0.72] });
      for (const [x, len] of [[-0.066, 0.1], [-0.022, 0.125], [0.022, 0.125], [0.066, 0.1]]) finger(x, 0.02, len, -0.035);
      finger(-0.075 * k, -0.035, 0.07, -0.02, thumb);
      const [, tips, thumbs] = [paw, fingers, thumb].map((c) => { const m = new THREE.Mesh(c.done(), skin); m.frustumCulled = false; hand.add(m); return m; });
      return { side, k, upper, lower, hand, tips, thumbs, open: 0, pinch: 0, flat: 0, cape: cape(k), pocket: V(0.8 * k, -1.6, 0.66), shoulder: V(0.5 * k, -1.02, 0.42), pole: V(0.75 * k, -0.75, -0.1), raised: V(1 * k, 0.1, 0.35) };
    });
    // The mouth under the nose opens when he laughs.
    const lips = new THREE.Group(), oval = (w, h, z, color) => { const c = clay(THREE); c.add(ball(1, 16), { size: [w, h, 0.05] }); const m = new THREE.Mesh(c.done(), new THREE.MeshStandardMaterial({ color, roughness: 0.6 })); m.position.z = z; return m; };
    const tongue = oval(0.085, 0.055, 0.025, 0xf08a86); tongue.position.y = -0.055;
    lips.add(oval(0.13, 0.115, 0, 0x4a1a18), tongue);
    bones.sit_head.add(lips);
    const base = ["sit_spine", "sit_neck", "sit_head", "sit_paws"].map((n) => [bones[n], bones[n].quaternion.clone(), bones[n].scale.clone()]);
    body.updateMatrixWorld(true);
    const spineRest = M().copy(body.matrixWorld).invert().multiply(bones.sit_spine.matrixWorld).invert(), headRest = M().copy(body.matrixWorld).invert().multiply(bones.sit_head.matrixWorld).invert();
    const inverse = M(), spine = M(), way = {}, a = V(), o2 = V(), at = V(), down = V(...DOWN), e = new Float32Array(3), axis = [V(1, 0, 0), V(0, 1, 0), V(0, 0, 1)];
    const spin = (bone, x, y, z) => {
      bone.parent.updateWorldMatrix(true, false);
      m1.copy(inverse).multiply(bone.parent.matrixWorld).decompose(p1, q1, p2);
      q2.identity(); [y, x, z].forEach((r, i) => q2.multiply(Q().setFromAxisAngle(axis[[1, 0, 2][i]], r)));
      bone.quaternion.premultiply(q1).premultiply(q2).premultiply(q1.invert());
    };
    const mouthAt = V(0, -0.3, 1.27);
    lips.position.copy(mouthAt).applyMatrix4(headRest);
    return {
      group: body, head: V(0, 0.1, 0.4), reach: 0.36, lips, arms,
      turns: { left: new THREE.Quaternion(), right: new THREE.Quaternion() },
      spots: { face: [0, 0.1, 1], mouth: [0, -0.62, 1.52], nose: [0, 0, 1.4], lap: [0, -1.42, 1.08], "rest.left": [0.16, -1.45, 0.98], "rest.right": [-0.16, -1.45, 0.98], "hold.left": [0.5, -1.0, 1.2], "hold.right": [-0.5, -1.0, 1.2], "rim.left": [0.7, -1.32, 1.34], "rim.right": [-0.7, -1.32, 1.34], "glance.left": [1.15, -1.0, 2.6], "glance.right": [-1.15, -1.0, 2.6], "pocket.left": [0.8, -1.6, 0.66], "pocket.right": [-0.8, -1.6, 0.66], "deep.left": [0.72, -1.6, 0.2], "deep.right": [-0.72, -1.6, 0.2], shoulder: [0.5, -1.02, 0.42] },
      /** To be called before the clips move him. */
      before() { for (const [bone, q, s] of base) { bone.quaternion.copy(q); bone.scale.copy(s); } },
      act(c, look, hands, t) {
        for (const b of base) { b[1].copy(b[0].quaternion); b[2].copy(b[0].scale); }
        const f = face(c, t), j = c.laugh * c.shake;
        body.updateWorldMatrix(true, false);
        inverse.copy(body.matrixWorld).invert();
        towards(body, this.head, look, way);
        const lean = c.lean ? abs(c.lean) * Math.sign(way.yaw || 1) : 0;
        spin(bones.sit_spine, c.nod * 0.003 - 0.1 * c.away - 0.05 * c.laugh + 0.014 * j, way.yaw * 0.1, -0.22 * lean);
        spin(bones.sit_head, c.nod * 0.0175 - way.pitch * 0.45 + 0.04 * j - 0.05 * c.laugh, way.yaw * 0.5, -way.yaw * 0.05 + 0.1 * lean);
        bones.sit_paws.scale.setScalar(0.02);
        body.updateMatrixWorld(true);
        lips.scale.set(0.7 + 0.3 * f.mouth, max(0.001, f.mouth), 1); lips.visible = f.mouth > 0.03;
        for (const { eye } of eyes) {
          eye.worldToLocal(p1.copy(look)).normalize(); p1.z = max(p1.z, 0.72); p1.normalize();
          const u = eye.material.uniforms; u.gaze.value.copy(p1); { const s = clamp((c.joy - 0.7) / 0.7); u.joy.value = clamp(c.joy) * 0.14 + 0.86 * s * s * (3 - 2 * s); }
          u.closed.value = clamp(max(c.shut, c.joy > 0.9 ? 0 : 1 - abs(((t + 1.3) % 4.7) - 0.09) / 0.09) * (1 - c.wide));
        }
        spine.copy(inverse).multiply(bones.sit_spine.matrixWorld).multiply(spineRest);
        for (const s of arms) {
          a.copy(s.shoulder).applyMatrix4(spine);
          body.worldToLocal(at.copy(hands[s.side].p));
          // What he holds is between the finger tips, not at the wrist.
          s.pinch += ((hands[s.side].pinch ?? 0) - s.pinch) * 0.12;
          at.addScaledVector(d.set(0, -1, 0).applyQuaternion(s.lower.quaternion), -0.1 * s.pinch * (1 - s.flat));
          // The arm lifts the skin while the paw looks for something under it.
          const seek = clamp(1.5 - at.distanceTo(s.pocket) / 0.5), wide = seek * seek * (3 - 2 * seek);
          // Something flat is held by its rim: the wrist bends so that the
          // fingers lie on it and the thumb behind it.
          s.flat += (clamp(hands[s.side].rim / 0.09) - s.flat) * 0.15;
          d.set(0.8 * s.k, -0.58, 0.08).lerp(o2.set(0.25 * s.k, -0.95, 0.12), wide).normalize();
          at.addScaledVector(d, -(hands[s.side].rim / body.scale.x + 0.1) * s.flat); q2.setFromUnitVectors(down, d);
          bend(a, at, UP, LOW, o2.copy(s.pole).lerp(s.raised, wide));
          s.upper.position.copy(a); s.upper.quaternion.setFromUnitVectors(down, d.copy(elbow).sub(a).normalize());
          s.lower.position.copy(elbow); s.lower.quaternion.setFromUnitVectors(down, d.copy(wrist).sub(elbow).normalize());
          s.hand.position.copy(wrist); s.hand.quaternion.copy(s.lower.quaternion).slerp(q2, s.flat);
          s.open += ((s.flat > 0.5 ? 0.4 : hands[s.side].open ?? 0) * 3 - s.open) * 0.15;
          this.turns[s.side].copy(body.quaternion).multiply(s.hand.quaternion);
          s.tips.rotation.x = 0.55 - 0.75 * s.open; s.thumbs.rotation.x = -0.45 + 0.4 * s.open + 0.35 * s.flat;
          s.cape(a, elbow, wrist, spine, wide, t);
        }
        body.updateMatrixWorld(true);
      },
    };
  };
  return { nik, crab, dragon };
}
