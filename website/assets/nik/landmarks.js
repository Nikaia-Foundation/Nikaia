// What is checked, as something standing beside the trail: every kind of
// expression has its own small building. Until the checker has been there it
// lies grey under snow; then the snow falls off, its colours come out, and it
// starts to work: smoke, turning sails, a balance that comes to rest.

const WOOD = [0.42, 0.24, 0.13], PLANK = [0.62, 0.38, 0.2], DARK = [0.2, 0.12, 0.09], STONE = [0.42, 0.4, 0.4], PALE = [0.72, 0.68, 0.62];
const ROOF = [0.62, 0.16, 0.1], RED = [0.76, 0.13, 0.09], GOLD = [0.86, 0.52, 0.12], BLUE = [0.1, 0.32, 0.55], GREEN = [0.16, 0.42, 0.24], WHITE = [0.86, 0.87, 0.88], IRON = [0.2, 0.22, 0.26];
const LIGHT = [1, 0.62, 0.22];

// How a part moves once it is awake.
const STILL = 0, GLOW = 1, SAIL = 2, BEAM = 3, CLOTH = 4, SMOKE = 5, PAN = 6;

// Collects flat-shaded triangles.
class Shape {
  at = []; normal = []; tone = []; part = []; pivot = [];
  tri(a, b, c, tone, part, pivot) {
    const u = b.map((v, i) => v - a[i]), v = c.map((w, i) => w - a[i]);
    const n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]], l = Math.hypot(...n) || 1;
    for (const p of [a, b, c]) {
      this.at.push(...p);
      this.normal.push(n[0] / l, n[1] / l, n[2] / l);
      this.tone.push(...tone);
      this.part.push(part);
      this.pivot.push(...pivot);
    }
  }
  // Two rings of the same number of corners, joined and closed.
  loft(low, high, tone, part = STILL, pivot = [0, 0, 0]) {
    const n = low.length;
    for (let i = 0; i < n; i++) {
      const j = (i + 1) % n;
      this.tri(low[i], high[i], high[j], tone, part, pivot);
      this.tri(low[i], high[j], low[j], tone, part, pivot);
    }
    for (let i = 1; i < n - 1; i++) {
      this.tri(high[0], high[i + 1], high[i], tone, part, pivot);
      this.tri(low[0], low[i], low[i + 1], tone, part, pivot);
    }
    return this;
  }
  // A box around (x, y, z), turned by `lean` about the axis towards the trail.
  box(x, y, z, w, h, d, tone, part, pivot, lean = 0) {
    const c = Math.cos(lean), s = Math.sin(lean);
    const ring = (v) => [[-w, -d], [w, -d], [w, d], [-w, d]].map(([a, b]) => [x + (a * c - v * s) / 2, y + (a * s + v * c) / 2, z + b / 2]);
    return this.loft(ring(-h), ring(h), tone, part, pivot);
  }
  // A round post or cone.
  post(x, y, z, r, top, h, tone, sides = 7, part, pivot) {
    const ring = (q, v) => Array.from({ length: sides }, (_, i) => [x + q * Math.sin((-i / sides) * 2 * Math.PI), v, z + q * Math.cos((-i / sides) * 2 * Math.PI)]);
    return this.loft(ring(r, y), ring(Math.max(top, 0.001), y + h), tone, part, pivot);
  }
  ball(x, y, z, r, tone, part, pivot) {
    const ring = (q, v) => Array.from({ length: 8 }, (_, i) => [x + q * r * Math.sin((-i / 8) * 2 * Math.PI), y + v * r, z + q * r * Math.cos((-i / 8) * 2 * Math.PI)]);
    const levels = [[0.02, -1], [0.7, -0.7], [1, 0], [0.7, 0.7], [0.02, 1]];
    for (let i = 0; i < 4; i++) this.loft(ring(...levels[i]), ring(...levels[i + 1]), tone, part, pivot);
    return this;
  }
  // A gable roof with its ridge along x.
  roof(x, y, z, w, h, d, tone, thick = 0.09) {
    for (const side of [1, -1]) {
      const a = (v) => [[x - w / 2, y + h + v, z], [x - w / 2, y + v, z + (side * d) / 2], [x + w / 2, y + v, z + (side * d) / 2], [x + w / 2, y + h + v, z]];
      const low = a(0), high = a(thick);
      if (side > 0) this.loft(low, high, tone);
      else this.loft(low.reverse(), high.reverse(), tone);
    }
    return this;
  }
  // Cloth hanging from two corners, seen from both sides.
  cloth(points, tone, pivot) {
    for (let i = 1; i < points.length - 1; i++) {
      this.tri(points[0], points[i], points[i + 1], tone, CLOTH, pivot);
      this.tri(points[0], points[i + 1], points[i], tone, CLOTH, pivot);
    }
    return this;
  }
}

const footing = (r = 0.62) => new Shape().post(0, -0.9, 0, r * 1.1, r, 0.98, STONE, 8);
// An arm of a signpost, pointed at its end.
function arm(shape, y, side, long, tone, z = 0.08) {
  const s = side, ring = (d) => { const r = [[-0.16 * s, y - 0.12, z + d], [long * s, y - 0.12, z + d], [(long + 0.16) * s, y, z + d], [long * s, y + 0.12, z + d], [-0.16 * s, y + 0.12, z + d]]; return s > 0 ? r.reverse() : r; };
  return shape.loft(ring(0), ring(0.07), tone);
}

const BUILDINGS = {
  // A call goes into another function: a hut where somebody is at work.
  hut() {
    const s = footing(0.86);
    s.box(0, 0.5, 0, 1.2, 0.86, 0.9, PLANK).roof(0, 0.86, 0, 1.5, 0.56, 1.3, ROOF);
    for (const x of [-0.6, 0.6]) s.loft([[x - 0.02, 0.92, 0.45], [x - 0.02, 0.92, -0.45], [x + 0.02, 0.92, -0.45], [x + 0.02, 0.92, 0.45]], [[x - 0.02, 1.36, 0.01], [x - 0.02, 1.36, -0.01], [x + 0.02, 1.36, -0.01], [x + 0.02, 1.36, 0.01]], PLANK);
    for (const x of [-0.6, 0.6]) for (const z of [-0.45, 0.45]) s.box(x, 0.5, z, 0.1, 0.9, 0.1, WOOD);
    s.box(-0.24, 0.38, 0.46, 0.32, 0.6, 0.05, DARK).box(0.26, 0.54, 0.46, 0.4, 0.36, 0.05, WOOD).box(0.26, 0.54, 0.485, 0.32, 0.28, 0.04, LIGHT, GLOW);
    s.box(0.26, 0.54, 0.51, 0.03, 0.28, 0.03, WOOD).box(0.26, 0.54, 0.51, 0.32, 0.03, 0.03, WOOD);
    s.box(0.61, 0.54, 0, 0.04, 0.28, 0.32, LIGHT, GLOW).box(-0.61, 0.54, 0, 0.04, 0.28, 0.32, LIGHT, GLOW);
    s.box(0.38, 1.36, -0.2, 0.2, 0.56, 0.2, STONE);
    for (let i = 0; i < 4; i++) s.ball(0.38, 1.7, -0.2, 0.16, WHITE, SMOKE, [0.38, 1.7, i / 4]);
    return s;
  },
  // A method works for the value it belongs to: a mill.
  mill() {
    const s = footing(0.66);
    s.post(0, 0.05, 0, 0.52, 0.36, 1.25, WHITE, 8).post(0, 1.3, 0, 0.46, 0.02, 0.44, BLUE, 8);
    s.box(0, 0.34, 0.47, 0.26, 0.5, 0.08, DARK).box(0, 0.88, 0.41, 0.18, 0.2, 0.06, LIGHT, GLOW);
    const hub = [0, 1.3, 0.56];
    s.box(0, 1.3, 0.46, 0.12, 0.12, 0.3, WOOD, SAIL, hub);
    for (let i = 0; i < 4; i++) {
      const a = (i * Math.PI) / 2 + 0.4, c = Math.cos(a), n = Math.sin(a), out = (u, v) => [u * c - v * n, 1.3 + u * n + v * c];
      s.box(...out(0.44, 0), 0.6, 0.84, 0.05, 0.05, WOOD, SAIL, hub, a).box(...out(0.52, 0.12), 0.58, 0.6, 0.2, 0.025, PALE, SAIL, hub, a);
    }
    return s;
  },
  // An if: the way parts in two.
  fork() {
    const s = footing(0.34);
    s.post(0, 0, 0, 0.08, 0.07, 1.72, WOOD).ball(0, 1.74, 0, 0.1, RED);
    arm(s, 1.42, 1, 0.66, GREEN);
    arm(s, 1.08, -1, 0.66, RED);
    return s.box(0.3, 1.42, 0.16, 0.34, 0.045, 0.02, LIGHT, GLOW).box(-0.3, 1.08, 0.16, 0.34, 0.045, 0.02, LIGHT, GLOW);
  },
  // A match: one way for every case.
  crossroads() {
    const s = footing(0.4);
    s.post(0, 0, 0, 0.1, 0.08, 2.2, WOOD).box(0, 2.3, 0, 0.24, 0.24, 0.24, LIGHT, GLOW).post(0, 2.42, 0, 0.24, 0.02, 0.18, IRON, 4);
    [BLUE, GOLD, GREEN, RED, PLANK].forEach((tone, i) => arm(s, 1.98 - i * 0.29, i % 2 ? -1 : 1, 0.72 - 0.06 * i, tone, i % 2 ? 0.05 : 0.09));
    return s;
  },
  // One case of a match: a flag on the way that fits.
  flag() {
    const s = footing(0.3);
    s.post(0, 0, 0, 0.045, 0.035, 1.95, PALE).ball(0, 1.98, 0, 0.075, LIGHT, GLOW);
    for (let i = 0; i < 4; i++) {
      const a = 0.04 + i * 0.22, b = a + 0.22, h = (x) => 0.31 * (1 - (x - 0.04) / 1.05);
      s.cloth([[a, 1.55 - h(a), 0], [b, 1.55 - h(b), 0], [b, 1.55 + h(b), 0], [a, 1.55 + h(a), 0]], i % 2 ? WHITE : GOLD, [0, 0, 0]);
    }
    return s;
  },
  // An operator weighs two sides: a balance.
  balance() {
    const s = footing(0.44), top = [0, 1.5, 0];
    s.post(0, 0.05, 0, 0.26, 0.2, 0.12, IRON, 8).post(0, 0.1, 0, 0.07, 0.05, 1.42, GOLD).ball(0, 1.56, 0, 0.09, LIGHT, GLOW);
    s.box(0, 1.5, 0, 1.5, 0.07, 0.07, GOLD, BEAM, top);
    for (const x of [-0.72, 0.72]) {
      for (const d of [-0.2, 0.2]) s.box(x + d / 2, 1.2, 0, 0.018, 0.62, 0.018, IRON, PAN, [x, 0, 0], d > 0 ? 0.33 : -0.33);
      s.post(x, 0.82, 0, 0.12, 0.29, 0.1, GOLD, 9, PAN, [x, 0, 0]);
    }
    return s.ball(-0.72, 0.99, 0, 0.14, BLUE, PAN, [-0.72, 0, 0]).box(0.72, 1, 0, 0.21, 0.21, 0.21, RED, PAN, [0.72, 0, 0]);
  },
  // An f-string joins texts and values: a line of small flags.
  bunting() {
    const s = new Shape(), sag = (x) => 1.66 - 0.34 * (1 - (x / 1.0) ** 2);
    for (const x of [-1, 1]) s.post(x, -0.7, 0, 0.16, 0.13, 0.76, STONE).post(x, 0, 0, 0.05, 0.04, 1.75, WOOD).ball(x, 1.78, 0, 0.075, LIGHT, GLOW);
    const tones = [BLUE, WHITE, RED, GREEN, GOLD, BLUE, WHITE];
    for (let i = 0; i < 7; i++) {
      const a = -1 + (i * 2) / 7, b = a + 2 / 7, m = (a + b) / 2;
      s.box(m, (sag(a) + sag(b)) / 2, 0, 0.3, 0.02, 0.02, DARK, STILL, undefined, Math.atan2(sag(b) - sag(a), b - a));
      s.cloth([[a + 0.03, sag(a) - 0.34, 0], [b - 0.03, sag(b) - 0.34, 0], [b - 0.03, sag(b), 0], [a + 0.03, sag(a), 0]], tones[i], [0, sag(m), 1]);
    }
    return s;
  },
  // A field takes something out of a value: an open chest.
  chest() {
    const s = footing(0.6);
    s.box(0, 0.32, 0, 1, 0.5, 0.62, PLANK).box(0, 0.57, 0, 0.88, 0.06, 0.5, LIGHT, GLOW).box(0, 0.86, -0.38, 1, 0.56, 0.14, PLANK);
    for (const x of [-0.38, 0.38]) s.box(x, 0.32, 0, 0.1, 0.54, 0.66, IRON).box(x, 0.86, -0.38, 0.1, 0.6, 0.18, IRON);
    s.box(0, 0.44, 0.33, 0.16, 0.18, 0.06, GOLD).ball(-0.2, 0.62, 0.02, 0.13, GOLD).ball(0.1, 0.64, 0.06, 0.15, BLUE).ball(0.29, 0.61, -0.06, 0.1, RED);
    return s;
  },
  // A return goes home with the result: a gate with a bell.
  gate() {
    const s = new Shape();
    for (const x of [-0.72, 0.72]) s.post(x, -0.8, 0, 0.24, 0.2, 0.9, STONE).box(x, 0.95, 0, 0.16, 1.75, 0.16, RED);
    s.box(0, 1.84, 0, 2.1, 0.15, 0.24, RED).box(0, 1.5, 0, 1.6, 0.1, 0.12, RED).box(0, 1.94, 0, 2.24, 0.06, 0.32, IRON);
    return s.post(0, 1.12, 0, 0.19, 0.08, 0.28, LIGHT, 9, GLOW).box(0, 1.43, 0, 0.03, 0.12, 0.03, IRON);
  },
  // catch and a fallback are there for the case that something fails: the
  // mountain rescue, a tent with a cross.
  rescue() {
    const s = new Shape();
    s.loft([[-0.75, -0.5, -0.6], [0.75, -0.5, -0.6], [0.75, -0.5, 0.6], [-0.75, -0.5, 0.6]], [[-0.75, 0.05, -0.6], [0.75, 0.05, -0.6], [0.75, 0.05, 0.6], [-0.75, 0.05, 0.6]], STONE);
    s.loft([[-0.7, 0.05, -0.55], [0.7, 0.05, -0.55], [0.7, 0.05, 0.55], [-0.7, 0.05, 0.55]], [[-0.02, 1.2, -0.55], [0.02, 1.2, -0.55], [0.02, 1.2, 0.55], [-0.02, 1.2, 0.55]], RED);
    s.loft([[-0.26, 0.05, 0.54], [0.26, 0.05, 0.54], [0.26, 0.05, 0.57], [-0.26, 0.05, 0.57]], [[-0.01, 0.78, 0.54], [0.01, 0.78, 0.54], [0.01, 0.78, 0.57], [-0.01, 0.78, 0.57]], LIGHT, GLOW);
    s.post(0.86, -0.4, 0.2, 0.05, 0.04, 2.1, PALE).box(0.86, 1.72, 0.2, 0.52, 0.52, 0.06, WHITE).box(0.86, 1.72, 0.22, 0.36, 0.12, 0.07, RED).box(0.86, 1.72, 0.22, 0.12, 0.36, 0.07, RED);
    return s;
  },
  // A new value, or one turned into another type: somebody built a snowman.
  snowman() {
    const s = new Shape();
    s.ball(0, 0.36, 0, 0.5, WHITE).ball(0, 0.98, 0, 0.36, WHITE).ball(0, 1.46, 0, 0.26, WHITE);
    s.post(0, 1.63, 0, 0.3, 0.28, 0.05, IRON, 9).post(0, 1.66, 0, 0.19, 0.18, 0.28, IRON, 9).post(0, 1.2, 0, 0.27, 0.25, 0.1, RED, 9);
    for (const x of [-0.09, 0.09]) s.ball(x, 1.52, 0.23, 0.035, DARK);
    for (const y of [0.9, 1.06]) s.ball(0, y, 0.35, 0.04, DARK);
    s.loft([[-0.04, 1.4, 0.22], [0.04, 1.4, 0.22], [0.04, 1.48, 0.22], [-0.04, 1.48, 0.22]].reverse(), [[-0.005, 1.43, 0.5], [0.005, 1.43, 0.5], [0.005, 1.44, 0.5], [-0.005, 1.44, 0.5]].reverse(), LIGHT, GLOW);
    return s.box(-0.52, 1.12, 0, 0.5, 0.04, 0.04, WOOD, STILL, undefined, -0.5).box(0.52, 1.12, 0, 0.5, 0.04, 0.04, WOOD, STILL, undefined, 0.5);
  },
  // A name or a literal is simply there: a milestone.
  milestone() {
    const s = footing(0.42), front = (d) => [[-0.3, 0, d], [0.3, 0, d], [0.3, 0.8, d], [0.17, 1.04, d], [-0.17, 1.04, d], [-0.3, 0.8, d]];
    s.loft(front(-0.14), front(0.14), PALE);
    return s.box(0, 0.68, 0.15, 0.3, 0.06, 0.03, LIGHT, GLOW).box(0, 0.5, 0.15, 0.3, 0.06, 0.03, LIGHT, GLOW);
  },
};

const OF = {
  call: "hut", "method call": "mill", if: "fork", match: "crossroads", "match arm": "flag", operator: "balance", "f-string": "bunting", field: "chest",
  return: "gate", catch: "rescue", fallback: "rescue", cast: "snowman", "new value": "snowman",
};
const TOP = { hut: 2.1, mill: 2.5, fork: 2.1, crossroads: 2.85, flag: 2.35, balance: 1.95, bunting: 2.15, chest: 1.45, gate: 2.3, rescue: 2.3, snowman: 2.25, milestone: 1.4 };

// `lit` is the page's shader text for haze and light. Returns the things to
// draw and, for every station, where its sign hangs.
// How far each checker has come, how long ago it got there, and which one
// a place in the order belongs to.
export const PICK = `uniform vec3 reached,since,from; float pick(vec3 v,float o){return o>=from.z?v.z:o>=from.y?v.y:v.x;}`;

export function landmarks(THREE, map, field, shared, lit) {
  const groups = new Map(), tops = [], up = new THREE.Vector3(0, 1, 0);
  map.order.forEach((node, number) => {
    const [ax, az] = node.ridge.at(-2), l = Math.hypot(node.x - ax, node.z - az) || 1;
    const ox = -(node.z - az) / l, oz = (node.x - ax) / l, name = OF[node.kind] ?? "milestone";
    const x = node.x + ox * 1.55, z = node.z + oz * 1.55, y = field.heightAt(x, z);
    const matrix = new THREE.Matrix4().compose(new THREE.Vector3(x, y, z), new THREE.Quaternion().setFromAxisAngle(up, Math.atan2(-ox, -oz) + 0.35), new THREE.Vector3(1, 1, 1));
    if (!groups.has(name)) groups.set(name, []);
    groups.get(name).push({ matrix, number });
    tops.push([x, y + TOP[name], z]);
  });
  const material = new THREE.ShaderMaterial({
    uniforms: shared,
    vertexShader: `attribute vec3 tone,pivot; attribute float part,order; uniform float time; ${PICK}
      varying vec3 vW,vN,vTone; varying float vOn,vGlow,vSmoke,vY;
      mat2 rot(float a){float c=cos(a),s=sin(a);return mat2(c,s,-s,c);}
      void main(){
        float done=pick(reached,order), new_=pick(since,order), latest=step(order+.98,done)*step(done,order+1.95);
        float on=step(order+.98,done)*mix(1.,smoothstep(0.,.7,new_),latest);
        float age=mix(9.,new_,latest), t=time+order*1.7; vec3 p=position,n=normal; vSmoke=0.;
        float swing=.3*(1.-on)+on*.26*exp(-age*.9)*cos(age*4.5)+on*.03*sin(t*1.3);
        if(part==${SAIL}.){mat2 r=rot(on*t*1.1+order);p.xy=pivot.xy+r*(p.xy-pivot.xy);n.xy=r*n.xy;}
        if(part==${BEAM}.){mat2 r=rot(swing);p.xy=pivot.xy+r*(p.xy-pivot.xy);n.xy=r*n.xy;}
        if(part==${PAN}.){vec2 e=rot(swing)*vec2(pivot.x,0.);p.xy+=e-vec2(pivot.x,0.);}
        if(part==${CLOTH}.){float hang=pivot.z>.5?(pivot.y-p.y):p.x;float w=on*hang*sin(t*3.2-p.x*5.+p.y*2.)*.24;p.z+=w;n=normalize(n+vec3(w*2.,0.,0.));p.y-=(1.-on)*(pivot.z>.5?0.:p.x*.75);}
        if(part==${SMOKE}.){float k=fract(time*.22+pivot.z+order*.37);vec3 c=vec3(pivot.xy,-.2);p=c+(p-c)*on*(.45+1.5*k)*(1.-k*k*k)+vec3(k*.55,k*1.5,k*.2);vSmoke=1.;}
        p*=1.+.16*on*exp(-age*3.5)*sin(age*13.)*step(0.,p.y);
        vec4 w=instanceMatrix*vec4(p,1.);
        vW=w.xyz;vN=normalize(mat3(instanceMatrix)*n);vTone=tone;vOn=on;vGlow=part==${GLOW}.?1.:0.;vY=p.y;
        gl_Position=projectionMatrix*viewMatrix*w;}`,
    fragmentShader: `varying vec3 vW,vN,vTone; varying float vOn,vGlow,vSmoke,vY; uniform vec3 rock,lamp,nik; ${lit}
      // A building between the camera and Nik thins out, so that he is always seen.
      void clearView(){vec3 way=nik+vec3(0.,.6,0.)-cameraPosition;float far=length(way);way/=far;
        float along=dot(vW-cameraPosition,way);if(along>far-.35)return;
        float off=length(vW-cameraPosition-way*along);
        float grain=fract(52.9829*fract(dot(floor(gl_FragCoord.xy),vec2(.06711,.00584))));
        if(smoothstep(.75,1.5,off)<grain+.02)discard;}
      void main(){clearView();vec3 N=normalize(vN);
      float speckle=.05*sin(vW.x*23.)*sin(vW.z*19.);
      float cover=mix(smoothstep(-.1,.55,N.y+speckle),smoothstep(.62,.9,N.y+speckle)*.75,vOn);
      vec3 asleep=mix(rock*.8,vec3(dot(vTone,vec3(.3,.6,.1))),.4);
      vec3 c=mix(mix(asleep,vTone,vOn),snow,cover*(1.-vSmoke));
      c*=sunColour*max(dot(N,toSun),0.)+skyLight*(.62+.3*N.y);
      vec3 hot=mix(lamp,vec3(1.,.86,.52),.35)*1.12;
      c=mix(c,hot,vGlow*vOn);
      if(vSmoke>.5)c=mix(c,skyLight+.12,.35);
      gl_FragColor=vec4(withHaze(c,vW,cameraPosition),1.);
      #include <colorspace_fragment>
      }`,
  });
  const things = [];
  for (const [name, places] of groups) {
    const shape = BUILDINGS[name](), geometry = new THREE.BufferGeometry();
    const give = (key, list, size) => geometry.setAttribute(key, new THREE.BufferAttribute(new Float32Array(list), size));
    give("position", shape.at, 3);
    give("normal", shape.normal, 3);
    give("tone", shape.tone, 3);
    give("part", shape.part, 1);
    give("pivot", shape.pivot, 3);
    geometry.setAttribute("order", new THREE.InstancedBufferAttribute(new Float32Array(places.map((p) => p.number)), 1));
    const all = new THREE.InstancedMesh(geometry, material, places.length);
    places.forEach((p, i) => all.setMatrixAt(i, p.matrix));
    all.frustumCulled = false;
    things.push(all);
  }
  return { things, tops };
}

// The type that was found, on a board above the station Nik has reached.
export function typeBoard(THREE, shared) {
  const canvas = document.createElement("canvas"), pen = canvas.getContext("2d");
  canvas.width = 1024;
  canvas.height = 160;
  const texture = new THREE.CanvasTexture(canvas);
  texture.anisotropy = 4;
  const board = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), new THREE.ShaderMaterial({
    uniforms: { ...shared, since: { value: 9 }, words: { value: texture }, place: { value: new THREE.Vector3() }, wide: { value: 0.5 }, clear: { value: 1 } }, transparent: true,
    vertexShader: `uniform vec3 place; uniform float since,wide; varying vec2 vUv; varying float vD;
      void main(){float k=smoothstep(.15,.6,since);k*=1.+.25*sin(k*3.14159);
      vec4 v=viewMatrix*vec4(place+vec3(0.,.12*k,0.),1.);vD=-v.z;v.xy+=position.xy*vec2(6.4*wide,1.)*.52*k;
      vUv=vec2(.5+position.x*wide,uv.y);gl_Position=projectionMatrix*v;
      vec4 nearer=projectionMatrix*vec4(v.xy,min(v.z+1.6,-.2),1.);gl_Position.z=nearer.z/nearer.w*gl_Position.w;}`,
    fragmentShader: `uniform sampler2D words; uniform float clear; varying vec2 vUv; varying float vD;
      void main(){vec4 c=texture2D(words,vUv);c.rgb/=max(c.a,.001);gl_FragColor=vec4(c.rgb,c.a*clear*(1.-smoothstep(28.,45.,vD)));}`,
  }));
  board.frustumCulled = false;
  board.renderOrder = 2;
  board.visible = false;
  const sign = new THREE.Vector3(), nik = new THREE.Vector3();
  return {
    board,
    age(dt) { board.material.uniforms.since.value += dt; },
    // Never in front of the squirrel: it clears away while it would cover him.
    yield(dt, camera, him, jump) {
      if (!board.visible) return;
      const { place, wide, clear } = board.material.uniforms;
      sign.copy(place.value).applyMatrix4(camera.matrixWorldInverse);
      nik.copy(him).applyMatrix4(camera.matrixWorldInverse);
      const side = Math.abs(sign.x / sign.z - nik.x / nik.z) * -nik.z, high = Math.abs(sign.y / sign.z - nik.y / nik.z) * -nik.z;
      const covers = sign.z - 0.2 > nik.z - 1.6 && side < (1.7 * wide.value * nik.z) / sign.z + 0.6 && high < (0.26 * nik.z) / sign.z + 0.75;
      clear.value += ((covers ? 0 : 1) - clear.value) * (jump ? 1 : 1 - Math.exp(-dt * 12));
    },
    show(text, place) {
      board.material.uniforms.since.value = 0;
      board.visible = Boolean(text);
      if (!text) return;
      pen.clearRect(0, 0, 1024, 160);
      let size = 92;
      const font = () => (pen.font = `600 ${size}px ui-monospace, "SF Mono", Menlo, Consolas, monospace`);
      font();
      while (pen.measureText(text).width > 900 && size > 30) { size -= 4; font(); }
      const w = Math.max(200, pen.measureText(text).width + 90);
      pen.fillStyle = "#3a2114";
      pen.beginPath(); pen.roundRect(512 - w / 2, 6, w, 148, 26); pen.fill();
      pen.fillStyle = "#8a5430";
      pen.beginPath(); pen.roundRect(512 - w / 2 + 9, 15, w - 18, 130, 19); pen.fill();
      pen.fillStyle = "#fff3dc";
      pen.textAlign = "center";
      pen.textBaseline = "middle";
      pen.fillText(text, 512, 84);
      board.material.uniforms.wide.value = w / 1024;
      board.material.uniforms.place.value.set(...place);
      texture.needsUpdate = true;
    },
  };
}
