// The figures of the story around Nik: his tablet, the crab (Rust), her plan,
// the dragon (LLVM), the egg and the young being that hatches: the finished
// program. All of it is drawn here from shapes, no model or picture is loaded.
//
// Units are the landscape's. There Nik sits 1.22 high and about 1.05 wide, his
// eyes are 0.33 across. Beside him: crab 0.95 high and 1.6 wide, dragon 1.45,
// egg 1.04, what hatches 0.62 (0.8 with its ears), tablet 0.76 x 0.56,
// plan 1.3 wide and up to 1.25 high.
//
// Every figure has `.group`, standing on y = 0 and looking to +z, and
// `.pose(name, t, time)`: t is how far the pose has come (0..1), time is in
// seconds. A change of pose is blended over a third of a second. Who walks says
// in `.pace` how many units a second its feet cover: the crab goes sideways to
// +x, the young one ahead to +z; whoever places the group moves it.
const TAU = Math.PI * 2, BLEND = 0.32;
const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
const mix = (a, b, t) => a + (b - a) * t;
const ease = (t) => { t = clamp(t); return t * t * (3 - 2 * t); };
const span = (t, a, b) => ease((t - a) / (b - a));
const sin = Math.sin, cos = Math.cos, wave = (time, every, lag = 0) => sin((time / every + lag) * TAU);
const both = (each) => [-1, 1].flatMap(each);

// ---------------------------------------------------------------- shapes

// A lump of clay: `ball` and `rod` say what it is made of. They melt into each
// other within `k`, and every spot follows the bones of the lumps next to it.
const ball = (bone, colour, at, r, k = 0.08, turn = 0) => ({ bone, colour, at, r, k, turn });
const rod = (bone, colour, at, to, r, s = r, k = 0.05) => ({ bone, colour, at, to, r: [r, s, 0], k });

function distance(one, x, y, z) {
  x -= one.at[0]; y -= one.at[1]; z -= one.at[2];
  const [a, b, c] = one.r;
  if (one.to) {
    const u = one.to[0] - one.at[0], v = one.to[1] - one.at[1], w = one.to[2] - one.at[2];
    const t = clamp((x * u + y * v + z * w) / (u * u + v * v + w * w));
    return Math.hypot(x - u * t, y - v * t, z - w * t) - mix(a, b, t);
  }
  if (one.turn) {
    const c = cos(one.turn), s = sin(one.turn);
    [x, y] = [x * c + y * s, y * c - x * s];
  }
  const n = Math.hypot(x / a, y / b, z / c), m = Math.hypot(x / a / a, y / b / b, z / c / c);
  return m < 1e-6 ? -Math.min(a, b, c) : (n * (n - 1)) / m;
}
function field(lumps) {
  return (x, y, z) => {
    let d = 9;
    for (const one of lumps) {
      const e = distance(one, x, y, z), h = Math.max(one.k - Math.abs(d - e), 0);
      d = Math.min(d, e) - (h * h) / one.k / 4;
    }
    return d;
  };
}
function slope(f, x, y, z, e = 0.004) {
  const a = f(x + e, y, z) - f(x - e, y, z), b = f(x, y + e, z) - f(x, y - e, z), c = f(x, y, z + e) - f(x, y, z - e), l = Math.hypot(a, b, c) || 1;
  return [a / l, b / l, c / l];
}
function onto(f, [x, y, z], out = 0) {
  for (let i = 0; i < 4; i++) {
    const d = f(x, y, z) - out, [a, b, c] = slope(f, x, y, z);
    x -= a * d; y -= b * d; z -= c * d;
  }
  return [x, y, z];
}

// Collects the parts of a figure into one geometry.
function sculptor(THREE, names) {
  const position = [], normal = [], colour = [], skin = [], ball3 = [], aux = [], index = [];
  const hue = new Map(), rgb = (hex) => {
    if (!hue.has(hex)) { const c = new THREE.Color(hex); hue.set(hex, [c.r, c.g, c.b]); }
    return hue.get(hex);
  };
  const put = (p, n, c, bone, other = bone, share = 0, eye = [0, 0, 0], extra = 0) => {
    position.push(...p); normal.push(...n); colour.push(...c); skin.push(bone, other, share); ball3.push(...eye); aux.push(extra);
    return position.length / 3 - 1;
  };
  const self = {
    // Paints are soft spots of colour: [colour, at, radii, strength].
    clay(lumps, cell, paints = [], extra = () => 0) {
      const f = field(lumps), low = [9, 9, 9], high = [-9, -9, -9];
      for (const one of lumps) for (const p of [one.at, one.to ?? one.at]) for (const i of [0, 1, 2]) {
        const r = (one.to || one.turn ? Math.max(...one.r) : one.r[i]) + cell * 2 + 0.02;
        low[i] = Math.min(low[i], p[i] - r);
        high[i] = Math.max(high[i], p[i] + r);
      }
      const n = low.map((a, i) => Math.ceil((high[i] - a) / cell / 4) * 4 + 1), [nx, ny, nz] = n;
      const v = new Float32Array(nx * ny * nz).fill(9), id = new Int32Array(nx * ny * nz).fill(-1), step = [1, nx, nx * ny];
      const at = (i, j, k) => i + nx * (j + ny * k);
      // Whole blocks far from the surface are passed over.
      for (let k = 0; k < nz - 1; k += 4) for (let j = 0; j < ny - 1; j += 4) for (let i = 0; i < nx - 1; i += 4) {
        const d = f(low[0] + (i + 2) * cell, low[1] + (j + 2) * cell, low[2] + (k + 2) * cell);
        const far = Math.abs(d) > cell * 7;
        for (let c = 0; c < 5; c++) for (let b = 0; b < 5; b++) for (let a = 0; a < 5; a++) {
          const q = at(i + a, j + b, k + c);
          if (v[q] === 9) v[q] = far ? Math.sign(d) * 8 : f(low[0] + (i + a) * cell, low[1] + (j + b) * cell, low[2] + (k + c) * cell);
        }
      }
      for (let k = 0; k < nz - 1; k++) for (let j = 0; j < ny - 1; j++) for (let i = 0; i < nx - 1; i++) {
        const q = at(i, j, k);
        let count = 0, x = 0, y = 0, z = 0, inside = 0;
        for (let c = 0; c < 8; c++) inside += v[q + (c & 1) + ((c >> 1) & 1) * nx + (c >> 2) * nx * ny] < 0;
        if (!inside || inside === 8) continue;
        for (let c = 0; c < 8; c++) for (const w of [0, 1, 2]) {
          if ((c >> w) & 1) continue;
          const o = [c & 1, (c >> 1) & 1, c >> 2], a = v[q + o[0] + o[1] * nx + o[2] * nx * ny], b = v[q + o[0] + o[1] * nx + o[2] * nx * ny + step[w]];
          if (a < 0 === b < 0) continue;
          o[w] += a / (a - b);
          x += o[0]; y += o[1]; z += o[2]; count++;
        }
        const p = onto(f, [low[0] + (i + x / count) * cell, low[1] + (j + y / count) * cell, low[2] + (k + z / count) * cell]);
        const g = slope(f, ...p, cell * 0.4), c = [0, 0, 0], share = new Map();
        let sum = 0, near = 9;
        const each = lumps.map((one) => { const e = distance(one, ...p); near = Math.min(near, e); return e; });
        lumps.forEach((one, l) => {
          const s = Math.exp((near - each[l]) / 0.022), h = rgb(one.colour);
          sum += s;
          for (const w of [0, 1, 2]) c[w] += h[w] * s;
          share.set(one.bone, (share.get(one.bone) ?? 0) + s);
        });
        for (const w of [0, 1, 2]) c[w] /= sum;
        for (const [hex, to, r, force] of paints) {
          const s = force * ease(1.5 * (1 - Math.hypot(...p.map((e, w) => (e - to[w]) / r[w])))), h = rgb(hex);
          for (const w of [0, 1, 2]) c[w] = mix(c[w], h[w], s);
        }
        // Folds are darker: less room around the spot.
        let room = 0;
        for (const far of [0.04, 0.09, 0.16]) room += clamp(f(p[0] + g[0] * far, p[1] + g[1] * far, p[2] + g[2] * far) / far) / 3;
        for (const w of [0, 1, 2]) c[w] *= mix([0.62, 0.5, 0.52][w], 1, room);
        const [first, second = [first[0], 0]] = [...share].sort((a, b) => b[1] - a[1]);
        id[q] = put(p, g, c, names.indexOf(first[0]), names.indexOf(second[0]), second[1] / (first[1] + second[1]), undefined, extra(p));
      }
      for (let k = 1; k < nz - 1; k++) for (let j = 1; j < ny - 1; j++) for (let i = 1; i < nx - 1; i++) {
        const q = at(i, j, k);
        for (const w of [0, 1, 2]) {
          if (v[q] < 0 === v[q + step[w]] < 0) continue;
          const a = step[(w + 1) % 3], b = step[(w + 2) % 3], s = [id[q - a - b], id[q - b], id[q], id[q - a]];
          if (v[q] >= 0) s.reverse();
          index.push(s[0], s[1], s[2], s[0], s[2], s[3]);
        }
      }
      return f;
    },
    // A sheet of points: at(u, v) gives the spot. `loop` closes it along u.
    sheet(bone, hex, nu, nv, at, extra = () => 0, flip = false) {
      const base = position.length / 3, c = rgb(hex), e = 1e-3;
      for (let j = 0; j <= nv; j++) for (let i = 0; i <= nu; i++) {
        const u = i / nu, v = j / nv, p = at(u, v), [ua, ub, va, vb] = [at(u - e, v), at(u + e, v), at(u, Math.max(0, v - e)), at(u, Math.min(1, v + e))];
        const a = ub.map((x, w) => x - ua[w]), b = vb.map((x, w) => x - va[w]);
        const s = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], l = (Math.hypot(...s) || 1) * (flip ? -1 : 1);
        put(p, s.map((x) => x / l), c, names.indexOf(bone), undefined, 0, undefined, extra(u, v));
        if (i && j) {
          const q = base + j * (nu + 1) + i, o = [q - nu - 2, q - nu - 1, q, q - 1];
          if (flip) o.reverse();
          index.push(o[0], o[1], o[2], o[0], o[2], o[3]);
        }
      }
    },
    // A cord through the points, thinner to both ends.
    cord(bone, hex, points, r, blunt = 0.35) {
      const n = points.length - 1, on = (t) => {
        const x = clamp(t) * n, i = Math.min(n - 1, Math.floor(x)), f = x - i, [a, b, c, d] = [points[Math.max(0, i - 1)], points[i], points[i + 1], points[Math.min(n, i + 2)]];
        return b.map((q, w) => q + 0.5 * f * (c[w] - a[w] + f * (2 * a[w] - 5 * q + 4 * c[w] - d[w] + f * (3 * (q - c[w]) + d[w] - a[w]))));
      };
      self.sheet(bone, hex, 10, n * 7, (u, v) => {
        const p = on(v), q = on(Math.min(1, v + 0.01)), o = on(Math.max(0, v - 0.01)), d = q.map((x, w) => x - o[w]), l = Math.hypot(...d) || 1;
        const [x, y, z] = d.map((e) => e / l), flat = Math.hypot(x, z) || 1e-4, s = flat > 0.02 ? [z / flat, 0, -x / flat] : [1, 0, 0], t = [y * s[2] - z * s[1], z * s[0] - x * s[2], x * s[1] - y * s[0]];
        const thick = r * mix(blunt, 1, Math.sqrt(sin(Math.PI * clamp(v)))) * (v <= 0 || v >= 1 ? 0.02 : 1), a = -u * TAU;
        return p.map((e, w) => e + thick * (cos(a) * s[w] + sin(a) * t[w]));
      });
    },
    // An eye is a ball with its own directions; what is on it is painted.
    eye(bone, lid, at, r) {
      const base = position.length / 3, c = rgb(lid), n = 28;
      for (let j = 0; j <= n / 2; j++) for (let i = 0; i <= n; i++) {
        const a = (i / n) * TAU, b = (j / n) * TAU, d = [sin(b) * sin(a), cos(b), sin(b) * cos(a)];
        put(d.map((x, w) => at[w] + x * r), d, c, names.indexOf(bone), undefined, 0, d);
        if (i && j) { const q = base + j * (n + 1) + i; index.push(q - n - 2, q - 1, q, q - n - 2, q, q - n - 1); }
      }
    },
    done(kind = THREE.BufferGeometry) {
      const g = new kind(), set = (name, list, size) => g.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list), size));
      set("position", position, 3); set("normal", normal, 3); set("color", colour, 3); set("skin", skin, 3); set("ball", ball3, 3); set("aux", aux, 1);
      g.setIndex(new THREE.BufferAttribute(new Uint32Array(index), 1));
      return g;
    },
  };
  return self;
}

// ---------------------------------------------------------------- bones

// `bones`: name -> [x, y, z, parent]. They stand still in the shape as built;
// every pose starts from there. Nothing here makes a new object per picture.
function rig(THREE, bones, extra = {}) {
  const names = Object.keys(bones), n = names.length, no = {}, W = 10, keys = Object.keys(extra);
  names.forEach((name, i) => { no[name] = i; });
  const rest = names.map((name) => new THREE.Vector3(...bones[name])), up = names.map((name) => (bones[name][3] ? no[bones[name][3]] : -1));
  const now = new Float32Array(n * W + keys.length), old = new Float32Array(now.length), shown = new Float32Array(now.length);
  const list = names.map(() => new THREE.Matrix4()), uniforms = { bones: { value: list }, gaze: { value: new THREE.Vector3(0, 0, 1) }, shut: { value: 0 }, happy: { value: 0 } };
  for (const key of keys) uniforms[key] = { value: extra[key] };
  const m = new THREE.Matrix4(), q = new THREE.Quaternion(), p = new THREE.Vector3(), s = new THREE.Vector3(), a = new THREE.Vector3(), d = new THREE.Vector3(), o = new THREE.Vector3(), knee = new THREE.Vector3(), one = new THREE.Vector3(), two = new THREE.Vector3();
  let name = null, since = -9;
  const put = (i, v) => { now[i] = v.x; now[i + 1] = v.y; now[i + 2] = v.z; };
  const aim = (i, from, to) => { q.setFromUnitVectors(from, to); now[i + 3] = q.x; now[i + 4] = q.y; now[i + 5] = q.z; now[i + 6] = q.w; };
  const bone = (i, from) => {
    const k = i * W, r = rest[i];
    m.compose(p.set(from[k], from[k + 1], from[k + 2]).add(r), q.set(from[k + 3], from[k + 4], from[k + 5], from[k + 6]).normalize(), s.set(from[k + 7], from[k + 8], from[k + 9]));
    return m.multiply(shift[i]);
  };
  const shift = rest.map((r) => new THREE.Matrix4().makeTranslation(-r.x, -r.y, -r.z));
  const self = {
    names, uniforms,
    move(which, x, y, z) { const k = no[which] * W; now[k] += x; now[k + 1] += y; now[k + 2] += z; },
    turn(which, x, y = 0, z = 0) {
      const k = no[which] * W + 3, a = cos(x / 2), b = cos(y / 2), c = cos(z / 2), d = sin(x / 2), e = sin(y / 2), f = sin(z / 2);
      now[k] = d * b * c + a * e * f; now[k + 1] = a * e * c - d * b * f; now[k + 2] = a * b * f + d * e * c; now[k + 3] = a * b * c - d * e * f;
    },
    size(which, x, y = x, z = x) { const k = no[which] * W + 7; now[k] = x; now[k + 1] = y; now[k + 2] = z; },
    set(key, value) { now[n * W + keys.indexOf(key)] = value; },
    look(x, y, shut = 0, happy = 0) { uniforms.gaze.value.set(x, y, 1).normalize(); self.shut = shut; self.happy = happy; },
    /** Bends upper and lower so that the end comes to x, y, z; the joint points to px, py, pz. */
    reach(on, upper, lower, end, x, y, z, px, py, pz) {
      const u = no[upper], l = no[lower], A = rest[u], K = rest[l], E = rest[no[end]], lu = A.distanceTo(K), ll = K.distanceTo(E);
      a.copy(A);
      for (let i = no[on]; i >= 0; i = up[i]) a.applyMatrix4(bone(i, now));
      d.set(x, y, z).sub(a);
      const far = clamp(d.length(), Math.abs(lu - ll) + 0.01, (lu + ll) * 0.998), along = (lu * lu + far * far - ll * ll) / (2 * far);
      d.normalize();
      o.set(px, py, pz).addScaledVector(d, -(px * d.x + py * d.y + pz * d.z)).normalize();
      knee.copy(a).addScaledVector(d, along).addScaledVector(o, Math.sqrt(Math.max(0, lu * lu - along * along)));
      aim(u * W, one.copy(K).sub(A).normalize(), two.copy(knee).sub(a).normalize());
      put(u * W, one.copy(a).sub(A));
      two.copy(a).addScaledVector(d, far).sub(knee).normalize();
      aim(l * W, one.copy(E).sub(K).normalize(), two);
      put(l * W, one.copy(knee).sub(K));
      put(no[end] * W, one.copy(a).addScaledVector(d, far).sub(E));
    },
    /** `draw(name, t, time)` sets the pose; it is blended in and shown. */
    poser(draw) {
      return (next, t = 0, time = 0) => {
        if (next !== name) { old.set(shown); since = name === null ? -9 : time; name = next; }
        now.fill(0);
        for (let i = 0; i < n; i++) now[i * W + 6] = now[i * W + 7] = now[i * W + 8] = now[i * W + 9] = 1;
        for (let i = 0; i < keys.length; i++) now[n * W + i] = extra[keys[i]];
        self.look(0, 0);
        draw(next, clamp(t), time);
        const k = time < since ? 1 : ease((time - since) / BLEND);
        for (let i = 0; i < now.length; i++) shown[i] = mix(old[i], now[i], k);
        for (let i = 0; i < n; i++) {
          list[i].copy(bone(i, shown));
          if (up[i] >= 0) list[i].premultiply(list[up[i]]);
        }
        for (let i = 0; i < keys.length; i++) uniforms[keys[i]].value = shown[n * W + i];
        uniforms.shut.value = self.shut;
        uniforms.happy.value = self.happy;
      };
    },
  };
  return self;
}

// ---------------------------------------------------------------- looks

// The scene's own lights fall on the figures, so they follow its theme. The
// eyes are Nik's: a wide pupil, a coloured ring and two highlights.
const HASH = `float hash(vec3 p){p=fract(p*.3183+.1);p*=17.;return fract(p.x*p.y*p.z*(p.x+p.y+p.z));}
  // Round dots of different size, one in some of the cells.
  float dots(vec3 p,float many){vec3 c=floor(p);float s=0.;for(int i=0;i<27;i++){vec3 q=c+vec3(i%3-1,(i/3)%3-1,i/9-1);
    float h=hash(q);vec3 o=q+.25+.5*vec3(hash(q+7.),hash(q+13.),hash(q+29.));if(h<many)s=max(s,smoothstep(.06,-.06,length(p-o)-.12-.3*h/many));}return s;}`;
function cloth(THREE, pose, { iris = 0x8a5a18, paint = "", late = "", vertex = "", rough = 0.5, ...more } = {}) {
  const material = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: rough, side: THREE.DoubleSide, ...more });
  material.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, pose.uniforms, { iris: { value: new THREE.Color(iris) } });
    shader.vertexShader = shader.vertexShader
      .replace("#include <common>", `#include <common>
        attribute vec3 skin,ball; attribute float aux; uniform mat4 bones[${pose.names.length}]; varying vec3 vRest,vBall; varying float vAux; ${more.transparent ? "varying float vH;" : ""}`)
      .replace("#include <beginnormal_vertex>", `mat4 M=bones[int(skin.x+.5)]*(1.-skin.z)+bones[int(skin.y+.5)]*skin.z;
        vRest=position;vBall=ball;vAux=aux; vec3 objectNormal=normalize(mat3(M)*normal);`)
      .replace("#include <begin_vertex>", `vec3 transformed=(M*vec4(position,1.)).xyz; ${vertex}`);
    const uniforms = Object.keys(pose.uniforms).filter((key) => !["bones", "gaze"].includes(key)).map((key) => `uniform float ${key};`).join("");
    shader.fragmentShader = shader.fragmentShader
      .replace("#include <common>", `#include <common>
        varying vec3 vRest,vBall; varying float vAux; ${more.transparent ? "varying float vH;" : ""} uniform vec3 gaze,iris; ${uniforms} ${HASH}
        vec3 eye(vec3 o,vec3 n,vec3 lid){
          vec3 x=normalize(cross(vec3(0,1,0),gaze)),y=cross(gaze,x); float w=acos(clamp(dot(o,gaze),-1.,1.)),q=atan(dot(o,y),dot(o,x));
          float fibre=.75+.25*sin(q*37.+3.*sin(q*11.)), t=clamp((w-.66)/.4,0.,1.);
          vec3 ring=iris*mix(.35,1.35,t)*fibre*mix(.5,1.6,smoothstep(.5,-.8,dot(o,y)));
          vec3 c=mix(vec3(.008,.006,.01),ring,smoothstep(.64,.72,w));
          c=mix(c,vec3(.02,.012,.012),smoothstep(1.02,1.1,w));
          float e=fwidth(n.x)+.015;
          c=mix(c,vec3(1.),smoothstep(e,-e,length((n.xy-vec2(-.28,.36))*vec2(1.,.9))-.21));
          c=mix(c,vec3(.95),smoothstep(e,-e,length(n.xy-vec2(.3,-.32))-.095));
          float edge=mix(1.25,mix(-.32,.12,happy)+mix(.5,-.6,happy)*o.x*o.x,shut),d=o.y-edge;
          // Shut eyes are the lid all over and one bow, down asleep, up glad.
          c=mix(c,lid,max(smoothstep(-.02,.02,d),smoothstep(.85,.97,shut)));
          return mix(c,vec3(.03,.015,.015),(1.-smoothstep(.04,.09,abs(d)))*step(.03,shut)*smoothstep(.1,.35,o.z));}`)
      .replace("#include <color_fragment>", `#include <color_fragment>\n${paint}`)
      .replace("#include <opaque_fragment>", `float edge=pow(1.-clamp(dot(normal,normalize(vViewPosition)),0.,1.),2.5);
        outgoingLight+=reflectedLight.indirectDiffuse*edge*1.1; ${late}
        if(dot(vBall,vBall)>.3) outgoingLight=eye(normalize(vBall),normalize(vNormal),outgoingLight);
        #include <opaque_fragment>`);
  };
  material.customProgramCacheKey = () => `cast ${pose.names.length} ${paint}${late}${vertex}`;
  return material;
}
function stand(THREE, meshes) {
  const group = new THREE.Group();
  for (const mesh of meshes) {
    mesh.geometry.computeBoundingSphere();
    mesh.geometry.boundingSphere.radius *= 1.8;
    group.add(mesh);
  }
  return group;
}
// Now and then the eyes close for a moment.
const blink = (time, every = 3.7) => { const t = (time % every) / 0.16; return t < 1 ? sin(t * Math.PI) : 0; };

// ---------------------------------------------------------------- the crab

function crab(THREE) {
  const SHELL = 0xe9602f, LIGHT = 0xffb98a, TIP = 0xb93d22, LEGS = [[-1, 0], [-1, 1], [-1, 2], [1, 0], [1, 1], [1, 2]];
  const bones = { body: [0, 0.34, 0], eyes: [0, 0.6, 0.12, "body"], smile: [0, 0.4, 0.34, "body"], mouth: [0, 0.38, 0.36, "body"] };
  for (const [s, side] of [[-1, "r"], [1, "l"]]) Object.assign(bones, { [`arm_${side}`]: [s * 0.36, 0.38, 0.14], [`fore_${side}`]: [s * 0.6, 0.3, 0.26], [`claw_${side}`]: [s * 0.62, 0.44, 0.36], [`nip_${side}`]: [s * 0.58, 0.56, 0.38, `claw_${side}`] });
  LEGS.forEach(([s, i]) => Object.assign(bones, { [`hip${s}${i}`]: [s * 0.33, 0.25, 0.14 - i * 0.16], [`knee${s}${i}`]: [s * 0.55, 0.32, 0.2 - i * 0.22], [`toe${s}${i}`]: [s * 0.68, 0.02, 0.25 - i * 0.28] }));
  const pose = rig(THREE, bones), a = sculptor(THREE, pose.names);
  const body = [
    ball("body", SHELL, [0, 0.4, 0], [0.45, 0.29, 0.36]), ball("body", LIGHT, [0, 0.27, 0.05], [0.36, 0.15, 0.31], 0.1),
    ...both((s) => [ball("eyes", SHELL, [s * 0.175, 0.7, 0.13], [0.165, 0.175, 0.13], 0.1)]),
  ];
  const face = a.clay(body, 0.03, [...both((s) => [[0xff8f86, [s * 0.29, 0.42, 0.28], [0.11, 0.08, 0.14], 0.85]]), [0xff8a4e, [0, 0.62, -0.05], [0.42, 0.16, 0.3], 0.5]]);
  for (const s of [-1, 1]) {
    const side = s < 0 ? "r" : "l";
    a.eye("eyes", 0xf07c48, [s * 0.172, 0.72, 0.17], 0.148);
    a.clay([
      rod(`arm_${side}`, SHELL, [s * 0.34, 0.38, 0.13], [s * 0.6, 0.3, 0.26], 0.06, 0.065), rod(`fore_${side}`, SHELL, [s * 0.6, 0.3, 0.26], [s * 0.62, 0.44, 0.36], 0.065, 0.075),
      ball(`claw_${side}`, SHELL, [s * 0.65, 0.56, 0.38], [0.17, 0.17, 0.125], 0.05), rod(`claw_${side}`, 0xffa070, [s * 0.74, 0.66, 0.38], [s * 0.66, 0.86, 0.39], 0.085, 0.025, 0.08),
    ], 0.026);
    a.clay([rod(`nip_${side}`, SHELL, [s * 0.56, 0.6, 0.39], [s * 0.5, 0.7, 0.4], 0.07, 0.06), rod(`nip_${side}`, 0xffa070, [s * 0.5, 0.7, 0.4], [s * 0.55, 0.8, 0.4], 0.058, 0.02)], 0.022);
  }
  LEGS.forEach(([s, i]) => {
    const [h, k, t] = ["hip", "knee", "toe"].map((part) => `${part}${s}${i}`);
    a.clay([rod(h, SHELL, bones[h].slice(0, 3), bones[k].slice(0, 3), 0.055, 0.058), rod(k, SHELL, bones[k].slice(0, 3), bones[t].slice(0, 3), 0.055, 0.022), ball(k, TIP, bones[t].slice(0, 3), [0.024, 0.03, 0.024], 0.03)], 0.022);
  });
  a.cord("smile", 0x5c1c14, [-0.085, -0.045, 0, 0.045, 0.085].map((x) => onto(face, [x, 0.4 + x * x * 5, 0.4], 0.004)), 0.0115);
  a.sheet("mouth", 0x5c1c14, 20, 6, (u, v) => { const r = v * 0.062, p = [sin(u * TAU) * r, 0.385 - cos(u * TAU) * r * 1.05, 0.4]; return onto(face, p, 0.007 - v * v * 0.007); });
  const mesh = new THREE.Mesh(a.done(), cloth(THREE, pose, { rough: 0.42, iris: 0x9a5a16, paint: "if(dot(vBall,vBall)<.3){float up=smoothstep(.44,.6,vRest.y)*smoothstep(.2,-.05,vRest.z)*step(abs(vRest.x),.46);diffuseColor.rgb=mix(diffuseColor.rgb,vec3(1.,.55,.27),.55*up*dots(vRest*9.,.42));}" }));
  // The claws: where they are, how they are turned, how far they are open.
  const claw = (side, x, y, z, rx, ry, rz, open) => {
    const s = side === "l" ? 1 : -1;
    pose.reach("body", `arm_${side}`, `fore_${side}`, `claw_${side}`, s * x, y, z, s, -0.7, -0.2);
    pose.turn(`claw_${side}`, rx, s * ry, s * rz);
    pose.turn(`nip_${side}`, 0, 0, s * open);
  };
  const PACE = 0.95, STEP = 0.42;
  const legs = (time, go) => LEGS.forEach(([s, i], number) => {
    const T = bones[`toe${s}${i}`], f = (((time / STEP + ((number + (s > 0)) % 2) * 0.5 + i * 0.06) % 1) + 1) % 1, half = (PACE * STEP * 0.58) / 2;
    const on = f < 0.58, u = on ? f / 0.58 : (f - 0.58) / 0.42;
    pose.reach("body", `hip${s}${i}`, `knee${s}${i}`, `toe${s}${i}`, T[0] + go * (on ? mix(half, -half, u) : mix(-half, half, ease(u))), T[1] + go * (on ? 0 : sin(u * Math.PI) * 0.11), T[2], s * 0.5, 1, 0);
  });
  const draw = (name, t, time) => {
    const breath = wave(time, 2.6), lid = blink(time, 4.1);
    pose.size("mouth", 0.001);
    if (name === "scuttle") {
      const beat = wave(time, STEP / 2);
      pose.move("body", 0, 0.035 + beat * 0.014, 0);
      pose.turn("body", 0, 0, -0.07 + wave(time, STEP) * 0.05);
      pose.turn("eyes", 0, 0, wave(time, STEP, 0.2) * 0.07);
      legs(time, 1);
      claw("l", 0.62, 0.52 + wave(time, STEP) * 0.05, 0.3, -0.1, 0.1, -0.25, 0.1 + 0.12 * beat);
      claw("r", 0.62, 0.52 - wave(time, STEP) * 0.05, 0.3, -0.1, 0.1, -0.25, 0.1 - 0.12 * beat);
      return pose.look(0.4, 0.02, lid);
    }
    pose.move("body", 0, breath * 0.008, 0);
    pose.size("body", 1 + breath * 0.006, 1 - breath * 0.008, 1);
    if (name === "take") {
      const k = span(t, 0, 0.6), grip = span(t, 0.65, 0.9);
      pose.move("body", 0, 0.03 * k, 0.05 * k);
      pose.turn("body", -0.08 * k);
      legs(time, 0);
      for (const side of ["l", "r"]) claw(side, mix(0.62, 0.36, k), mix(0.44, 0.42, k), mix(0.36, 0.56, k), 0.95 * k, -0.2 * k, 0.1 * k, k * 0.5 * (1 - grip));
      pose.size("mouth", span(t, 0.1, 0.5) * 0.9);
      pose.size("smile", 1 - span(t, 0.1, 0.4) * 0.99);
      return pose.look(0, 0.12 * k, lid);
    }
    if (name === "read") {
      const line = (time * 0.45) % 1;
      pose.turn("body", 0.1, wave(time, 5) * 0.03, wave(time, 3.4) * 0.03);
      legs(time, 0);
      for (const side of ["l", "r"]) claw(side, 0.37, 0.4, 0.52, 0.75, -0.15, 0.1, 0.05);
      return pose.look(mix(-0.28, 0.28, line < 0.85 ? line / 0.85 : (1 - line) / 0.15), -0.42, lid);
    }
    if (name === "draw") {
      const x = wave(time, 1.7) * 0.13, y = wave(time, 1.1, 0.2) * 0.07;
      pose.turn("body", 0.06, 0.1 + x * 0.4, -0.03);
      legs(time, 0);
      claw("l", 0.34 + x, 0.46 + y, 0.54, 0.9, -0.3, 0.2, 0.02);
      claw("r", 0.58, 0.36, 0.36, 0.2, -0.2, 0.05, 0.12);
      pose.size("smile", 0.7, 1, 1);
      return pose.look(0.34 + x, -0.22 + y, lid);
    }
    if (name === "unroll") {
      const k = ease(t);
      pose.move("body", 0, 0.05 * sin(k * Math.PI), 0);
      pose.turn("body", -0.1 * k);
      legs(time, 0);
      for (const side of ["l", "r"]) claw(side, mix(0.2, 0.66, k), mix(0.44, 0.6, k), mix(0.52, 0.34, k), 0.4 * (1 - k), 0, mix(0.3, -0.35, k), 0.1 + 0.25 * k * (0.5 + 0.5 * wave(time, 0.6)));
      pose.size("mouth", k);
      pose.size("smile", 1 - k * 0.99);
      return pose.look(0, 0.1, t > 0.85 ? 1 : lid, 1);
    }
    legs(time, 0);
    pose.turn("eyes", 0, 0, wave(time, 5.2) * 0.04);
    claw("l", 0.62, 0.44 + breath * 0.015, 0.36, 0, 0, wave(time, 3.1) * 0.06, 0.1 + 0.16 * Math.max(0, wave(time, 1.3)) * (time % 5 < 1.3));
    claw("r", 0.62, 0.44 - breath * 0.015, 0.36, 0, 0, wave(time, 3.1, 0.4) * 0.06, 0.05);
    pose.look(wave(time, 7) * 0.22, 0.06, lid);
  };
  return { group: stand(THREE, [mesh]), pose: pose.poser(draw), pace: PACE };
}

// ---------------------------------------------------------------- the dragon

function dragon(THREE) {
  const SKIN = 0x35a99c, BELLY = 0xd6f0c4, HORN = 0xfff0cf, CREST = 0xffc45c, INK = 0x123f42;
  const bones = {
    body: [0, 0.06, 0], head: [0, 0.68, 0.02, "body"], smile: [0, 0.81, 0.42, "head"], mouth: [0, 0.79, 0.42, "head"],
    wing_r: [-0.17, 0.6, -0.2, "body"], wing_l: [0.17, 0.6, -0.2, "body"], arm_r: [-0.26, 0.52, 0.12, "body"], arm_l: [0.26, 0.52, 0.12, "body"],
    foot_r: [-0.24, 0.05, 0.2], foot_l: [0.24, 0.05, 0.2], tail0: [0.1, 0.16, -0.26], tail1: [0.42, 0.11, -0.42, "tail0"], tail2: [0.7, 0.13, -0.2, "tail1"],
  };
  const pose = rig(THREE, bones), a = sculptor(THREE, pose.names);
  const crest = (bone, y, z, r, x = 0) => ball(bone, CREST, [x, y, z], [r * 0.5, r, r], 0.02);
  const head = [
    ball("head", SKIN, [0, 0.98, 0.04], [0.37, 0.31, 0.31]), ball("head", SKIN, [0, 0.86, 0.13], [0.33, 0.19, 0.24], 0.1), ball("head", 0x6cc7b0, [0, 0.85, 0.32], [0.2, 0.115, 0.13], 0.08),
    ...both((s) => [rod("head", HORN, [s * 0.17, 1.22, -0.02], [s * 0.25, 1.4, -0.07], 0.058, 0.022, 0.03), ball("head", SKIN, [s * 0.4, 1.02, -0.05], [0.12, 0.055, 0.05], 0.06, s * 0.5), ball("head", 0x6cc7b0, [s * 0.07, 0.945, 0.41], [0.04, 0.03, 0.03], 0.03)]),
    crest("head", 1.29, 0.06, 0.07), crest("head", 1.25, -0.1, 0.085), crest("head", 1.1, -0.24, 0.085),
  ];
  const body = [
    ball("body", SKIN, [0, 0.36, 0], [0.34, 0.34, 0.3]), ball("body", SKIN, [0, 0.62, 0.02], [0.21, 0.2, 0.19], 0.14), ball("body", BELLY, [0, 0.35, 0.09], [0.25, 0.28, 0.235], 0.05),
    ...both((s) => { const side = s < 0 ? "r" : "l"; return [
      rod(`arm_${side}`, SKIN, [s * 0.24, 0.53, 0.12], [s * 0.27, 0.4, 0.28], 0.07, 0.062, 0.06), ball(`arm_${side}`, SKIN, [s * 0.25, 0.385, 0.31], [0.066, 0.056, 0.06], 0.03),
      ball(`foot_${side}`, SKIN, [s * 0.25, 0.14, 0.12], [0.15, 0.135, 0.17], 0.06), ball(`foot_${side}`, 0x6cc7b0, [s * 0.26, 0.07, 0.29], [0.105, 0.07, 0.11], 0.05),
      ...[-0.055, 0, 0.055].map((x) => ball(`foot_${side}`, HORN, [s * 0.26 + x, 0.045, 0.395 - Math.abs(x) * 0.3], [0.022, 0.026, 0.035], 0.012)),
    ]; }),
    rod("tail0", SKIN, [0.02, 0.2, -0.2], [0.42, 0.12, -0.42], 0.17, 0.105, 0.1), rod("tail1", SKIN, [0.42, 0.12, -0.42], [0.7, 0.1, -0.2], 0.105, 0.065), rod("tail2", SKIN, [0.7, 0.1, -0.2], [0.74, 0.2, 0.02], 0.065, 0.04),
    ball("tail2", CREST, [0.74, 0.27, 0.05], [0.075, 0.1, 0.045], 0.03),
    crest("body", 0.62, -0.2, 0.075), crest("body", 0.45, -0.31, 0.085), crest("tail0", 0.31, -0.33, 0.075, 0.14),
  ];
  const face = a.clay(head, 0.03, both((s) => [[0xff9d94, [s * 0.27, 0.86, 0.26], [0.1, 0.07, 0.14], 0.8]]));
  a.clay(body, 0.03);
  for (const s of [-1, 1]) {
    const side = s < 0 ? "r" : "l", bone = `wing_${side}`, [x, y, z] = bones[bone];
    a.eye("head", 0x4dbba9, [s * 0.178, 1.0, 0.232], 0.146);
    a.sheet("head", INK, 10, 3, (u, v) => onto(face, [s * 0.07 + sin(u * TAU) * 0.012 * v, 0.955 + cos(u * TAU) * 0.017 * v, 0.46], 0.004 - v * 0.003));
    // A wing: a skin between three fingers, hollowed between them.
    const wing = (u, v) => { const g = mix(-0.35, 1.45, u), r = v * 0.43 * (1 - 0.2 * Math.abs(sin(u * 3 * Math.PI))) * (0.72 + 0.4 * u); return [x + s * cos(g) * r, y + sin(g) * r, z - 0.05 - 0.22 * r - 0.035 * Math.abs(sin(u * 3 * Math.PI)) * v]; };
    a.sheet(bone, 0xffd98a, 36, 8, wing, undefined, s < 0);
    a.clay([0, 1 / 3, 2 / 3, 1].map((u) => rod(bone, SKIN, [x, y, z - 0.04], wing(u, 0.97), 0.036, 0.014, 0.03)), 0.022);
  }
  a.cord("smile", INK, [-0.1, -0.05, 0, 0.05, 0.1].map((x) => onto(face, [x, 0.8 + x * x * 5, 0.5], 0.004)), 0.0115);
  a.sheet("mouth", 0x5a1f2b, 20, 6, (u, v) => onto(face, [sin(u * TAU) * v * 0.07, 0.81 - cos(u * TAU) * v * 0.062, 0.5], 0.007 - v * v * 0.007));
  const mesh = new THREE.Mesh(a.done(), cloth(THREE, pose, { iris: 0xc88a1e, rough: 0.45, paint: "if(dot(vBall,vBall)<.3){float back=smoothstep(.02,-.12,vRest.z)*step(diffuseColor.r,.2);diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.03,.27,.3),.45*back*dots(vRest*8.,.5));}" }));
  // The fire: soft round puffs, all of them worked out in the shader.
  const puff = new THREE.InstancedBufferGeometry(), COUNT = 34;
  puff.setAttribute("position", new THREE.BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0]), 3));
  puff.setIndex(new THREE.BufferAttribute(new Uint16Array([0, 1, 2, 0, 2, 3]), 1));
  puff.instanceCount = COUNT;
  const heat = { time: { value: 0 }, force: { value: 0 }, from: { value: new THREE.Vector3(0, 0.8, 0.5) } };
  const fire = new THREE.Mesh(puff, new THREE.ShaderMaterial({
    uniforms: heat, transparent: true, depthWrite: false,
    vertexShader: `uniform float time,force; uniform vec3 from; varying vec2 vP; varying float vL,vA;
      void main(){float i=float(gl_InstanceID),l=fract(time*.95+i/${COUNT}.),r=fract(sin(i*12.99)*437.5),q=fract(sin(i*78.2)*437.5);
      vP=position.xy;vL=l+.18*(r-.5);vA=force*smoothstep(0.,.07,l)*smoothstep(1.,.6,l);
      float wide=.02+.24*l; vec3 p=from+vec3((r-.5)*wide*1.5,(q-.5)*wide*1.5+.13*l*l-.05*l,l*(.35+.75*force));
      vec4 v=modelViewMatrix*vec4(p,1.);v.xy+=position.xy*(.045+.17*sqrt(l))*(.75+.5*q)*force*length(modelMatrix[0].xyz);gl_Position=projectionMatrix*v;}`,
    fragmentShader: `varying vec2 vP; varying float vL,vA;
      void main(){float r=length(vP),a=smoothstep(1.,.25,r)*vA; if(a<.01)discard;
      vec3 c=mix(vec3(1.,.93,.55),vec3(1.,.5,.1),smoothstep(.05,.5,vL+.3*r));c=mix(c,vec3(.93,.2,.08),smoothstep(.45,.95,vL+.25*r));
      gl_FragColor=vec4(c,a*.85);
      #include <colorspace_fragment>
      }`,
  }));
  fire.frustumCulled = false;
  fire.renderOrder = 4;
  const group = stand(THREE, [mesh]);
  group.add(fire);
  const draw = (name, t, time) => {
    const breath = wave(time, name === "sleep" ? 4.4 : 3), lid = blink(time, 4.7);
    heat.time.value = time;
    heat.force.value = 0;
    pose.size("mouth", 0.001);
    pose.size("body", 1 + breath * 0.012, 1 + breath * 0.012, 1 + breath * 0.014);
    pose.turn("tail1", 0, wave(time, 3.6) * 0.12);
    pose.turn("tail2", 0, wave(time, 3.6, -0.2) * 0.2, 0);
    const wings = (x, z) => { pose.turn("wing_l", 0, x, z); pose.turn("wing_r", 0, -x, -z); };
    const arms = (x, z = 0) => { pose.turn("arm_l", x, 0, z); pose.turn("arm_r", x, 0, -z); };
    if (name === "sleep") {
      pose.size("body", 1.08 + breath * 0.014, 0.74 + breath * 0.022, 1.06);
      pose.move("head", 0, -0.36, 0.2);
      pose.size("head", 0.94, 1.27 - breath * 0.03, 0.95);
      pose.turn("head", 0.12, 0, 0.12);
      wings(0.5, -0.75 + breath * 0.03);
      arms(-0.3, 0.2);
      return pose.look(0, 0, 1);
    }
    if (name === "look") {
      const k = ease(t * 3);
      pose.turn("head", 0.3 * k, wave(time, 3.8) * 0.2 * k, wave(time, 5.3) * 0.12);
      wings(0.15, -0.2 + breath * 0.05);
      arms(-0.35 * k);
      return pose.look(wave(time, 3.8) * 0.2, -0.32 * k, lid);
    }
    if (name === "breathe") {
      const inn = span(t, 0, 0.26) * (1 - span(t, 0.28, 0.38)), out = span(t, 0.29, 0.4) * (1 - span(t, 0.88, 1));
      pose.size("body", 1 + inn * 0.09, 1 + inn * 0.05, 1 + inn * 0.12);
      pose.turn("head", -0.3 * inn + 0.1 * out, 0, wave(time, 0.17) * 0.008 * out);
      pose.move("head", 0, 0.02 * inn, -0.05 * inn + 0.07 * out);
      pose.size("mouth", 0.15 * inn + out * 0.95 + 0.001);
      pose.size("smile", 1 - Math.max(inn, out) * 0.99);
      wings(0.1 - 0.4 * inn, 0.35 * inn + 0.25 * out + wave(time, 0.24) * 0.07 * out);
      arms(0.3 * inn - 0.4 * out);
      heat.force.value = out;
      return pose.look(0, -0.05, out * 0.22);
    }
    if (name === "proud") {
      const k = ease(t * 2.5);
      pose.size("body", 1 + 0.06 * k, 1 + 0.04 * k + breath * 0.01, 1 + 0.07 * k);
      pose.turn("head", -0.14 * k, 0, wave(time, 2.4) * 0.06 * k);
      pose.turn("tail1", 0, wave(time, 0.9) * 0.22 * k);
      pose.turn("tail2", 0, wave(time, 0.9, -0.2) * 0.35 * k);
      wings(-0.15 * k, 0.4 * k + wave(time, 1.1) * 0.1 * k);
      arms(0.55 * k, -0.35 * k);
      return pose.look(0, 0.1, k, 1);
    }
    wings(0, breath * 0.04);
    pose.look(0, 0, lid);
  };
  return { group, pose: pose.poser(draw) };
}

// ---------------------------------------------------------------- the egg

function egg(THREE) {
  const TEETH = 12, H = 0.52, R = 0.39, OPEN = 1.32;
  const pose = rig(THREE, { all: [0, 0, 0], cup: [0, 0.3, 0, "all"], top0: [0, 0.8, 0.1, "all"], top1: [0.1, 0.8, -0.1, "all"], top2: [-0.1, 0.8, -0.1, "all"] }, { glow: 0, crack: 0 });
  const a = sculptor(THREE, pose.names), jag = (i) => 0.55 + 0.45 * Math.abs(sin(i * 5.3 + 1));
  const seam = (f) => { const x = (((f * TEETH) % TEETH) + TEETH) % TEETH, i = Math.floor(x), u = x - i; return OPEN + 0.13 * (u < 0.5 ? mix(-jag(i), jag(i + 0.5), u * 2) : mix(jag(i + 0.5), -jag((i + 1) % TEETH), u * 2 - 1)); };
  const spot = (lat, round, r) => { const c = cos(lat), s = sin(lat) * (1 - 0.13 * c) * R * r; return [sin(round * TAU) * s, H + H * c * r, cos(round * TAU) * s]; };
  // One piece: outer side, inner side and the edge between them.
  const piece = (bone, nu, from, to, lat, shut, away) => {
    for (const r of [1, 0.93]) a.sheet(bone, r === 1 ? 0xfbeedb : 0xffd9a0, nu, 16, (u, v) => spot(lat(from + (to - from) * u, v), from + (to - from) * u + away(u, v), r), (u, v) => r === 1 ? shut(u, v) : 1, true);
    a.sheet(bone, 0xfff6e6, nu, 1, (u, v) => { const f = from + (to - from) * u; return spot(lat(f, 1), f + away(u, 1), 1 - 0.07 * v); }, () => 1);
  };
  piece("cup", TEETH * 6, 0, 1, (f, v) => mix(Math.PI, seam(f), 1 - (1 - v) ** 1.6), (u, v) => 0.6 * (1 - v) ** 1.6 * 1.8, () => 0);
  for (const i of [0, 1, 2]) {
    const bend = (v) => 0.035 * sin(v * 19) * v * (1 - v) * 4;
    piece(`top${i}`, (TEETH / 3) * 6, (i - 0.5) / 3, (i + 0.5) / 3, (f, v) => mix(0.0001, seam(f), 1 - (1 - v) ** 1.6), (u, v) => Math.min(0.6 * (1 - v) ** 1.6 * 1.3, Math.min(u, 1 - u) * v * 0.8), (u, v) => bend(v));
  }
  const mesh = new THREE.Mesh(a.done(), cloth(THREE, pose, {
    rough: 0.6,
    paint: "if(vAux<.99){float s=dots(vRest*7.5,.34),q=dots(vRest*15.+5.,.2);diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.13,.5,.46),.8*s);diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.86,.33,.12),.7*q*(1.-s));}",
    // The crack runs round from the front to both sides.
    late: `float w=abs(atan(vRest.x,vRest.z))/3.1416, on=smoothstep(.02,-.02,w-crack*1.1)*step(.001,crack), line=smoothstep(.022,.008,vAux)*on;
      outgoingLight=mix(outgoingLight,mix(vec3(.16,.07,.03),vec3(1.,.72,.25),clamp(glow*1.3,0.,1.)),line);
      outgoingLight+=vec3(1.,.55,.16)*glow*(vAux>.99?.55:.1+.42*pow(clamp(dot(normalize(vNormal),normalize(vViewPosition)),0.,1.),2.)+.5*smoothstep(.12,0.,vAux)*on);`,
  }));
  const draw = (name, t, time) => {
    const pulse = 0.5 + 0.5 * wave(time, 1.5);
    if (name === "glow") pose.set("glow", ease(t * 2) * (0.45 + 0.4 * pulse));
    if (name === "wobble") {
      const k = mix(0.25, 1, t), burst = Math.max(0, wave(time, 1.7)) ** 0.5;
      pose.turn("all", wave(time, 0.55) * 0.03 * k, 0, wave(time, 0.36) * 0.15 * k * burst);
      pose.move("all", 0, Math.abs(wave(time, 0.36)) * 0.03 * k * burst, 0);
      pose.set("glow", 0.3 + 0.2 * pulse);
    }
    if (name === "crack") {
      const k = span(t, 0.65, 1), shake = sin(time * 34) * (1 - t) * 0.02;
      pose.turn("all", 0, 0, shake);
      pose.set("crack", ease(t * 1.5));
      pose.set("glow", 0.4 + 0.35 * t);
      pose.move("top0", 0, 0.035 * k, 0.03 * k); pose.move("top1", 0.03 * k, 0.03 * k, -0.015 * k); pose.move("top2", -0.03 * k, 0.045 * k, -0.015 * k);
      pose.turn("top0", 0.07 * k); pose.turn("top2", 0, 0, 0.06 * k);
    }
    if (name === "open") {
      // Three pieces fly off, fall and lie there like bowls.
      const k = clamp(t * 1.25), fall = k * k, up = sin(Math.min(1, k) * Math.PI) * 0.34, rock = wave(time, 1.1) * 0.05 * (1 - span(t, 0.8, 1));
      pose.set("crack", 1);
      pose.set("glow", 0.75 * (1 - span(t, 0.2, 0.9)));
      pose.move("top0", -0.42 * k, up - 0.66 * fall, 0.5 * k); pose.turn("top0", 1.75 * k + rock, 0.3 * k, 0.5 * k);
      pose.move("top1", 0.58 * k, up * 1.2 - 0.66 * fall, 0.12 * k); pose.turn("top1", -1.2 * k, 0.8 * k, -1.5 * k + rock);
      pose.move("top2", -0.55 * k, up * 0.8 - 0.66 * fall, -0.3 * k); pose.turn("top2", -1.5 * k + rock, -0.4 * k, 1.2 * k);
    }
  };
  return { group: stand(THREE, [mesh]), pose: pose.poser(draw) };
}

// ---------------------------------------------------------------- what hatches

function chick(THREE) {
  const FUR = 0xffd477, PALE = 0xfff3d0, FOOT = 0xf08a3c, INK = 0x4a2a1c, BRACE = 0xe0602c;
  const bones = { body: [0, 0.05, 0], face: [0, 0.32, 0.2, "body"], smile: [0, 0.28, 0.28, "body"], mouth: [0, 0.28, 0.28, "body"], ear_r: [-0.13, 0.54, 0, "body"], ear_l: [0.13, 0.54, 0, "body"], paw_r: [-0.24, 0.29, 0.08, "body"], paw_l: [0.24, 0.29, 0.08, "body"], foot_r: [-0.1, 0.08, 0.02], foot_l: [0.1, 0.08, 0.02] };
  const pose = rig(THREE, bones), a = sculptor(THREE, pose.names), coat = sculptor(THREE, pose.names);
  const near = (p, x, y, r) => clamp((Math.hypot(Math.abs(p[0]) - x, p[1] - y) - r) / 0.07);
  const f = coat.clay([
    ball("body", FUR, [0, 0.31, 0], [0.26, 0.255, 0.235]), ball("body", FUR, [0, 0.21, 0.01], [0.235, 0.16, 0.22], 0.1), ball("body", FUR, [0, 0.19, -0.23], [0.08, 0.075, 0.07], 0.06),
    ...both((s) => [ball(s < 0 ? "paw_r" : "paw_l", FUR, [s * 0.275, 0.27, 0.09], [0.05, 0.085, 0.055], 0.04, s * 0.45)]),
  ], 0.026, [[PALE, [0, 0.2, 0.2], [0.2, 0.17, 0.16], 0.9], ...both((s) => [[0xff9f8a, [s * 0.185, 0.285, 0.16], [0.07, 0.05, 0.1], 0.75]])],
  (p) => p[2] < 0.05 ? 1 : mix(0.12, 1, Math.min(near(p, 0.1, 0.36, 0.08), near(p, 0, 0.28, 0.03))));
  for (const s of [-1, 1]) {
    const side = s < 0 ? "r" : "l";
    a.eye("face", 0xffd98c, [s * 0.103, 0.365, 0.145], 0.098);
    // The ears are a pair of curly braces.
    a.cord(`ear_${side}`, BRACE, [[-0.055, 0.29], [0, 0.275], [0.015, 0.215], [0.02, 0.165], [0.065, 0.14], [0.02, 0.115], [0.015, 0.06], [0.01, 0], [0, -0.05]].map(([x, y]) => [s * (0.125 + x * 1), 0.54 + y, 0.01]), 0.026, 0.62);
    a.clay([ball(`foot_${side}`, FOOT, [s * 0.1, 0.035, 0.07], [0.062, 0.036, 0.085], 0.02), ...[-0.035, 0, 0.035].map((x) => ball(`foot_${side}`, FOOT, [s * 0.1 + x, 0.03, 0.145 - Math.abs(x) * 0.4], [0.02, 0.026, 0.028], 0.015)), rod(`foot_${side}`, FOOT, [s * 0.1, 0.04, 0.03], [s * 0.1, 0.12, 0.01], 0.028)], 0.016);
  }
  a.cord("smile", INK, [-0.034, -0.02, 0, 0.02, 0.034].map((x) => onto(f, [x, 0.275 + x * x * 12, 0.3], 0.008)), 0.007);
  a.sheet("mouth", 0x7a2a26, 18, 5, (u, v) => onto(f, [sin(u * TAU) * v * 0.034, 0.272 - cos(u * TAU) * v * 0.034, 0.3], 0.01 - v * v * 0.004));
  const plain = new THREE.Mesh(a.done(), cloth(THREE, pose, { iris: 0x9a5a16, rough: 0.5 }));
  const LAYERS = 18, geometry = coat.done(THREE.InstancedBufferGeometry);
  geometry.instanceCount = LAYERS;
  const fur = new THREE.Mesh(geometry, cloth(THREE, pose, {
    rough: 0.9, transparent: true,
    vertex: `vH=float(gl_InstanceID)/${LAYERS - 1}.;float len=.062*aux;transformed+=objectNormal*len*vH+vec3(0.,-.45,0.)*len*vH*vH;`,
    paint: `if(vH>0.){vec3 d=normalize(vRest-vec3(0.,.29,0.)),b=abs(d);vec2 g=b.x>b.y&&b.x>b.z?d.yz/b.x+3.:b.y>b.z?d.xz/b.y+7.:d.xy/b.z+11.;
      g*=26.;g+=.35*sin(g.yx*1.7);vec2 c=floor(g),o=vec2(hash(c.xyy),hash(c.yxx+3.));float tall=.55+.45*hash(c.xyx+9.),r=length(fract(g)-.5-.3*(o-.5));
      float a=smoothstep(.06,-.06,r-.62*sqrt(max(0.,1.-vH/tall)));if(a<.05)discard;diffuseColor.a=a;diffuseColor.rgb*=mix(.93,1.08,o.x);}
      diffuseColor.rgb*=mix(vec3(.78,.62,.5),vec3(1.06),vH);`,
  }));
  fur.renderOrder = 2;
  const PACE = 1.5, STEP = 0.34;
  const draw = (name, t, time) => {
    const breath = wave(time, 1.9), lid = blink(time, 3.3);
    pose.size("mouth", 0.001);
    const paws = (z, x = 0) => { pose.turn("paw_l", x, 0, z); pose.turn("paw_r", x, 0, -z); };
    const ears = (z, x = 0) => { pose.turn("ear_l", x, 0, z); pose.turn("ear_r", x, 0, -z); };
    const squash = (k) => pose.size("body", 1 + k * 0.6, 1 - k, 1 + k * 0.6);
    const glad = (k) => { pose.size("mouth", Math.max(0.001, k)); pose.size("smile", 1 - k * 0.99); };
    if (name === "hatch") {
      // Out of the open egg: first the ears, a look round, then all of it.
      const peek = span(t, 0.05, 0.3), out = span(t, 0.6, 0.78), hop = sin(clamp((t - 0.6) / 0.3) * Math.PI);
      const y = mix(-0.3, -0.06, peek) + 0.06 * out + hop * 0.24;
      pose.move("body", 0, y, 0);
      pose.move("foot_l", 0, Math.max(0, y), 0); pose.move("foot_r", 0, Math.max(0, y), 0);
      const small = mix(0.8, 1, out), land = sin(clamp((t - 0.88) / 0.12) * Math.PI) * 0.12;
      pose.size("body", small * (1 + land * 0.6), small * (1 - land + hop * 0.08), small);
      pose.turn("body", 0, sin(span(t, 0.3, 0.6) * TAU) * 0.35, 0);
      ears(-0.5 * (1 - peek) + 0.12 * wave(time, 0.5) * hop);
      paws(1.5 * hop + 0.3 * out);
      glad(out);
      return pose.look(sin(span(t, 0.3, 0.6) * TAU) * 0.4, 0.15, Math.max(lid, 1 - span(t, 0.12, 0.28), t > 0.68 && t < 0.92 ? 1 : 0), t > 0.6 ? 1 : 0);
    }
    if (name === "shake") {
      const k = sin(clamp(t) * Math.PI) ** 0.5, s = sin(time * 30);
      pose.turn("body", 0, s * 0.3 * k, sin(time * 30 + 1) * 0.1 * k);
      ears(0.1 * k, 0); pose.turn("ear_l", 0, 0, s * 0.4 * k); pose.turn("ear_r", 0, 0, s * 0.4 * k);
      paws(0.7 * k);
      squash(0.05 * k);
      return pose.look(0, 0, k > 0.3 ? 1 : 0, 0.8);
    }
    if (name === "run") {
      const f = time / STEP, bob = Math.abs(sin(f * Math.PI));
      pose.move("body", 0, 0.015 + bob * 0.06, 0);
      pose.turn("body", 0.16, wave(time, STEP * 2) * 0.1, wave(time, STEP * 2) * 0.09);
      squash(0.05 * (1 - bob * 2));
      for (const [side, lag] of [["l", 0], ["r", 0.5]]) {
        const u = (((f / 2 + lag) % 1) + 1) % 1, on = u < 0.5, half = (PACE * STEP) / 2, v = on ? u * 2 : u * 2 - 1;
        pose.move(`foot_${side}`, 0, on ? 0 : sin(v * Math.PI) * 0.11, (on ? mix(half, -half, v) : mix(-half, half, ease(v))) * 0.62 - 0.03);
        pose.turn(`foot_${side}`, on ? 0.5 * span(v, 0.6, 1) : mix(0.7, -0.3, ease(v)));
      }
      ears(0.1 + bob * 0.14, -0.35 + bob * 0.1);
      paws(0.9 + wave(time, STEP) * 0.35, 0.3);
      glad(0.95);
      return pose.look(0, 0.05, lid);
    }
    squash(breath * 0.018);
    pose.turn("body", 0, wave(time, 6.3) * 0.12, wave(time, 3.1) * 0.03);
    ears(breath * 0.05 + 0.25 * Math.max(0, wave(time, 0.3)) * (time % 4.3 < 0.3));
    paws(0.08 + breath * 0.05);
    pose.look(wave(time, 6.3) * 0.25, 0.08, lid);
  };
  return { group: stand(THREE, [plain, fur]), pose: pose.poser(draw), pace: PACE * 0.62 };
}

// ---------------------------------------------------------------- tablet and plan

const MONO = "ui-monospace, 'JetBrains Mono', Menlo, Consolas, 'DejaVu Sans Mono', monospace";
const INKS = {
  nikaia: { paper: "#132430", bar: "#1d3543", name: "main.nika", plain: "#e6eef0", word: "#ffb066", text: "#a5dc9a", number: "#8fd3e8", note: "#7f97a3", mark: "#ffa25e" },
  rust: { paper: "#2a1a17", bar: "#3d2620", name: "main.rs", plain: "#f7e9e0", word: "#ff8f6b", text: "#f2cf7c", number: "#a9d8c4", note: "#a98a7e", mark: "#ff7a48" },
};
const WORDS = new Set("fn let mut pub struct enum trait impl for in while if else match return use mod self Self as const type where loop break continue and or not dyn ref move async await spawn grammar rule true false test with throws".split(" "));
const TOKENS = /(\/\/.*)|("(?:\\.|[^"\\])*"?)|(\b\d[\w.]*)|([A-Za-z_]\w*)|(\s+|[^\s\w"]+)/g;
function canvasOf(THREE, wide, high) {
  const canvas = document.createElement("canvas");
  canvas.width = wide;
  canvas.height = high;
  const texture = new THREE.CanvasTexture(canvas);
  texture.colorSpace = "srgb";
  texture.anisotropy = 8;
  return { texture, ink: canvas.getContext("2d") };
}

// A plate with round corners and a soft edge, lying in the x-y plane.
function plate(a, bone, hex, wide, high, deep, round, y) {
  const n = 64, corner = (u, inset) => {
    const g = u * TAU, x = cos(g), z = sin(g), s = (v) => Math.sign(v) * Math.abs(v) ** 0.32, w = wide / 2 - inset, h = high / 2 - inset;
    return [s(x) * w, s(z) * h];
  };
  a.sheet(bone, hex, n, 14, (u, v) => { const g = v * Math.PI, [x, z] = corner(u, round * (1 - sin(g) ** 0.6)); const flat = v < 0.02 || v > 0.98 ? 0 : 1; return [x * flat, y + z * flat, -cos(g) * deep / 2]; });
}

function tablet(THREE) {
  const W = 0.76, H = 0.56, PX = 768, PY = 544, HEAD = 58, Y = H / 2 + 0.03;
  const pose = rig(THREE, { slab: [0, Y, 0] }), a = sculptor(THREE, pose.names);
  plate(a, "slab", 0xe8793f, W, H, 0.055, 0.03, Y);
  const slab = new THREE.Mesh(a.done(), cloth(THREE, pose, { rough: 0.45 })), { texture, ink } = canvasOf(THREE, PX, PY);
  const screen = new THREE.Mesh(new THREE.PlaneGeometry(W - 0.07, H - 0.07), new THREE.MeshBasicMaterial({ map: texture, transparent: true }));
  const holder = new THREE.Group();
  holder.matrixAutoUpdate = false;
  screen.position.set(0, Y, 0.0295);
  holder.add(screen);
  let shown = null, count = -1, tint = "";
  /** The text as far as it is written; it moves up when it gets too long. */
  function show(lines = [], done = 1, hue = "nikaia") {
    let all = 0;
    for (const line of lines) all += line.length + 1;
    const now = Math.round(all * clamp(done));
    if (lines === shown && now === count && hue === tint) return;
    [shown, count, tint] = [lines, now, hue];
    const c = INKS[hue] ?? INKS.nikaia, size = 27, high = 36, rows = Math.floor((PY - HEAD - 24) / high);
    ink.clearRect(0, 0, PX, PY);
    ink.beginPath(); ink.roundRect(0, 0, PX, PY, 40); ink.fillStyle = c.paper; ink.fill();
    ink.save(); ink.clip();
    ink.fillStyle = c.bar; ink.fillRect(0, 0, PX, HEAD);
    ink.fillStyle = c.mark; ink.beginPath(); ink.arc(40, HEAD / 2, 10, 0, TAU); ink.fill();
    ink.fillStyle = c.note; ink.font = `600 24px ${MONO}`; ink.textBaseline = "middle"; ink.fillText(c.name, 64, HEAD / 2 + 1);
    ink.font = `500 ${size}px ${MONO}`;
    let last = 0, left = now;
    while (last < lines.length - 1 && left > lines[last].length) left -= lines[last++].length + 1;
    const top = Math.max(0, last - rows + 1), wide = ink.measureText("0").width;
    for (let i = top; i <= last && i < lines.length; i++) {
      const y = HEAD + 30 + (i - top) * high, text = i === last ? lines[i].slice(0, left) : lines[i];
      ink.fillStyle = c.note; ink.globalAlpha = 0.6; ink.textAlign = "right"; ink.fillText(String(i + 1), 56, y);
      ink.globalAlpha = 1; ink.textAlign = "left";
      let x = 78;
      for (const [part, note, string, number, word] of text.matchAll(TOKENS)) {
        ink.fillStyle = note ? c.note : string ? c.text : number ? c.number : word && WORDS.has(word) ? c.word : c.plain;
        ink.fillText(part, x, y);
        x += part.length * wide;
      }
      if (i === last && done < 1) { ink.fillStyle = c.mark; ink.fillRect(x + 3, y - size / 2 - 2, 13, size + 3); }
    }
    ink.restore();
    texture.needsUpdate = true;
  }
  show();
  const draw = (name, t, time) => {
    const bob = wave(time, 3.2) * 0.008;
    if (name === "reading") { pose.move("slab", 0, 0.02 + bob, 0); pose.turn("slab", -0.42, wave(time, 5.1) * 0.03, wave(time, 4.3) * 0.02); }
    // Handed over it is lifted and turned half round: who takes it can read it.
    else if (name === "handed") { const k = ease(t); pose.move("slab", 0, sin(k * Math.PI) * 0.16 + bob, 0); pose.turn("slab", mix(-0.2, 0.2, k), Math.PI * k, sin(k * Math.PI) * 0.1); }
    else { pose.move("slab", 0, bob, 0); pose.turn("slab", -0.16, 0, 0); }
  };
  const group = stand(THREE, [slab]), inner = pose.poser(draw);
  group.add(holder);
  return { group, show, pose(name, t, time) { inner(name, t, time); holder.matrix.copy(pose.uniforms.bones.value[0]); holder.matrixWorldNeedsUpdate = true; } };
}

// The plan hangs from a rod and unrolls downwards. Where the blocks lie is
// taken as given, in any unit, y downwards, and fitted to the paper.
function plan(THREE) {
  const W = 1.16, L = 1.02, TOP = 1.2, PX = 768, PY = 680;
  const pose = rig(THREE, { rod: [0, TOP, 0], roll: [0, TOP, 0.03] }, { open: 0.1 }), a = sculptor(THREE, pose.names), { texture, ink } = canvasOf(THREE, PX, PY);
  const knob = (bone, y, z, r) => { a.clay([rod(bone, 0xb9793f, [-W / 2 - 0.05, y, z], [W / 2 + 0.05, y, z], r, r, 0.01), ...both((s) => [ball(bone, 0xe8793f, [s * (W / 2 + 0.07), y, z], [r * 1.9, r * 1.9, r * 1.9], 0.02)])], 0.02); };
  knob("rod", TOP, 0, 0.024);
  knob("roll", TOP, 0.03, 0.022);
  const wood = new THREE.Mesh(a.done(), cloth(THREE, pose, { rough: 0.55 }));
  const sheet = new THREE.PlaneGeometry(W, L, 1, 90), look = new THREE.MeshStandardMaterial({ map: texture, side: THREE.DoubleSide, roughness: 0.85 });
  look.onBeforeCompile = (shader) => {
    shader.uniforms.open = pose.uniforms.open;
    // Below `open` the paper runs round the roll, wound ever tighter.
    shader.vertexShader = shader.vertexShader.replace("#include <common>", "#include <common>\nuniform float open;")
      .replace("#include <beginnormal_vertex>", `float s=(1.-uv.y)*${L.toFixed(2)},o=open*${L.toFixed(2)},in_=max(0.,s-o),r0=.03+.045*sqrt(1.-open),r=max(.024,r0-in_*.022),g=in_/r0;
        vec3 objectNormal=vec3(0.,-sin(g),cos(g));`)
      .replace("#include <begin_vertex>", `vec3 transformed=s<o?vec3(position.x,${TOP.toFixed(2)}-s,.018+.02*sin(s*5.)*(1.-s)):vec3(position.x,${TOP.toFixed(2)}-o-r*sin(g),.018+r0-r*cos(g));`);
  };
  look.customProgramCacheKey = () => "cast plan";
  const paper = new THREE.Mesh(sheet, look);
  let shown = null, count = -1;
  /** `done` 0..1: how much of it is drawn already, block by block. */
  function show(what = { blocks: [], links: [] }, done = 1) {
    const { blocks, links } = what, now = Math.round(clamp(done) * blocks.length * 4) / 4;
    if (what === shown && now === count) return;
    [shown, count] = [what, now];
    ink.fillStyle = "#fbf1da"; ink.fillRect(0, 0, PX, PY);
    ink.strokeStyle = "#ead9b6"; ink.lineWidth = 2; ink.beginPath();
    for (let x = 32; x < PX; x += 44) { ink.moveTo(x, 0); ink.lineTo(x, PY); }
    for (let y = 32; y < PY; y += 44) { ink.moveTo(0, y); ink.lineTo(PX, y); }
    ink.stroke();
    if (blocks.length) {
      let [l, r, t, b] = [1e9, -1e9, 1e9, -1e9];
      for (const { x, y, w } of blocks) { l = Math.min(l, x - w / 2); r = Math.max(r, x + w / 2); t = Math.min(t, y); b = Math.max(b, y); }
      const levels = new Set(blocks.map(({ y }) => y)).size, tall = Math.min(64, (PY - 120) / levels / 1.7), sx = (PX - 110) / (r - l || 1), sy = (PY - 120 - tall) / (b - t || 1);
      const at = ({ x, y, w }) => [55 + (x - l) * sx, 60 + tall / 2 + (y - t) * sy, Math.min(200, Math.max(26, w * sx * 0.86))];
      ink.lineCap = ink.lineJoin = "round";
      ink.lineWidth = 5;
      for (const [from, to] of links) {
        if (!blocks[from] || !blocks[to] || Math.max(from, to) >= now) continue;
        const [ax, ay] = at(blocks[from]), [bx, by] = at(blocks[to]), back = by <= ay, y0 = ay + tall / 2, y1 = by - tall / 2 - 5;
        ink.strokeStyle = ink.fillStyle = back ? "#2f8f86" : "#a5482a";
        ink.beginPath(); ink.moveTo(ax, y0);
        if (back) { const side = Math.max(ax, bx) + 110; ink.bezierCurveTo(side, y0 + 40, side, y1 - 40, bx, y1); } else ink.bezierCurveTo(ax, mix(y0, y1, 0.55), bx, mix(y0, y1, 0.45), bx, y1);
        ink.stroke();
        ink.beginPath(); ink.moveTo(bx, y1 + 6); ink.lineTo(bx - 9, y1 - 11); ink.lineTo(bx + 9, y1 - 11); ink.fill();
      }
      blocks.forEach((block, i) => {
        if (i >= now) return;
        const [x, y, w] = at(block), part = clamp(now - i);
        ink.globalAlpha = part;
        ink.beginPath(); ink.roundRect(x - w / 2, y - tall / 2, w, tall, Math.min(16, tall / 3)); ink.fillStyle = "#ffd9b8"; ink.fill(); ink.strokeStyle = "#c2542c"; ink.stroke();
        ink.fillStyle = "#d98a62";
        for (let row = 0; row < 2; row++) ink.fillRect(x - w * 0.32, y - tall * 0.2 + row * tall * 0.27, w * (row ? 0.4 : 0.62), Math.max(3, tall * 0.1));
        ink.globalAlpha = 1;
      });
    }
    texture.needsUpdate = true;
  }
  show();
  const draw = (name, t, time) => {
    const k = mix(0.06, 0.985, ease(t));
    pose.set("open", k);
    pose.move("roll", 0, -k * L, 0.018 + sin(time * 2) * 0.001);
  };
  const group = stand(THREE, [wood]);
  paper.frustumCulled = false;
  group.add(paper);
  return { group, show, pose: pose.poser(draw) };
}

export function cast(THREE) {
  return { tablet: tablet(THREE), crab: crab(THREE), dragon: dragon(THREE), egg: egg(THREE), chick: chick(THREE), plan: plan(THREE) };
}
