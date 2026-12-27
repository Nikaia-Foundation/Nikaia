// Things the figures hold: a cup of tea, a biscuit and a handkerchief, and the
// smoke and ash of what burns. Each
// has `.group` in world units and `.set(place, values, dt, t)`.
import { ball, clay, lathe, tube } from "./shapes.js";
const { sin, cos, PI, min, max, hypot } = Math, TAU = 2 * PI, clamp = (x) => max(0, min(1, x));

export function things(THREE, material, shared) {
  const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z);
  const mesh = (make, mat = material) => { const c = clay(THREE); make(c); const m = new THREE.Mesh(c.done(), mat); m.frustumCulled = false; return m; };

  // A big enamelled cup with tea in it; the steam bends with the way.
  const cup = () => {
    const group = new THREE.Group(), H = 0.125, R = 0.068;
    group.add(mesh((c) => {
      c.add(lathe([[0, -H / 2 + 0.006], [R * 0.72, -H / 2 + 0.006], [R * 0.76, -H / 2], [R * 0.86, -H / 2 + 0.008], [R, -H / 2 + 0.035], [R * 1.03, 0], [R, H / 2 - 0.006], [R * 0.97, H / 2], [R * 0.92, H / 2 - 0.006], [R * 0.91, 0], [R * 0.7, -H / 2 + 0.02]], 36), { color: 0x1f6f78, kind: 6 });
      c.add(lathe([[R * 1.012, H / 2 - 0.026], [R * 1.03, H / 2 - 0.022], [R * 1.03, H / 2 - 0.014], [R * 1.0, H / 2 - 0.01]], 36), { color: 0xf6ead2, kind: 6 });
      c.add(tube((u) => [cos(-1.25 + 2.5 * u) * 0.042 + R * 0.88, sin(-1.25 + 2.5 * u) * 0.042 - 0.004, 0], () => 0.0095, 18, 9), { color: 0x1f6f78, kind: 6, turn: [0, 0.75, 0] });
      for (let i = 0; i < 5; i++) { const a = i / 5 * TAU + 0.62; c.add(ball(0.011, 8), { at: [sin(a) * R * 1.02, -0.004, cos(a) * R * 1.02], size: [1, 1, 0.5], turn: [0, a, 0], color: 0xf6ead2, kind: 6 }); }
    }));
    const tea = mesh((c) => c.add(lathe([[0, 0], [R * 0.9, 0]], 30), { color: 0x9a4a10, kind: 9 })); tea.position.y = H / 2 - 0.022; group.add(tea);
    const g = new THREE.InstancedBufferGeometry().copy(new THREE.PlaneGeometry(2, 2)); g.instanceCount = 14;
    const bend = { value: V() }, steam = new THREE.Mesh(g, new THREE.ShaderMaterial({ transparent: true, depthWrite: false, uniforms: { time: shared.time, bend, base: { value: V() } },
      vertexShader: `uniform float time; uniform vec3 bend,base; varying vec2 vP; varying float vA;
        void main(){float i=float(gl_InstanceID),r=fract(sin(i*12.99)*437.5),l=fract(time*.21+i/14.);vP=position.xy;vA=smoothstep(0.,.2,l)*smoothstep(1.,.35,l);
        vec3 w=base+vec3((r-.5)*.06+sin(time*1.1+i*2.+l*5.)*.022*l,l*.27,(fract(r*7.)-.5)*.05)-bend*l*l;
        vec4 v=viewMatrix*vec4(w,1.);v.xy+=position.xy*(.022+.055*l);gl_Position=projectionMatrix*v;}`,
      fragmentShader: `varying vec2 vP; varying float vA; void main(){float a=smoothstep(1.,0.,length(vP));gl_FragColor=vec4(vec3(1.,.93,.84),a*a*vA*.15);}` }));
    steam.frustumCulled = false; steam.renderOrder = 5;
    const was = V(), all = new THREE.Group(); all.add(group, steam);
    let first = true;
    return { group: all, half: [R * 1.02, 0], set(place, c, dt) {
      if (first) was.copy(place), first = false;
      bend.value.multiplyScalar(Math.exp(-dt * 2.5)).addScaledVector(was.sub(place).multiplyScalar(-1), 1.0); was.copy(place);
      group.position.copy(place); group.rotation.set(-c.tip * PI / 180, 0, 0);
      tea.rotation.x = c.tip * PI / 180 * 0.25;
      steam.material.uniforms.base.value.copy(place).y += H / 2;
    } };
  };

  // A biscuit with chocolate in it; three bites, and crumbs fall.
  const biscuit = () => {
    const R = 0.072, bites = [[], [[0.9, 0.07, 0.04]], [[0.9, 0.07, 0.04], [1.8, 0.052, 0.046], [0.1, 0.05, 0.036]]];
    const rim = (a, eaten) => {
      let r = R * (1 + 0.02 * sin(a * 7) + 0.015 * sin(a * 11 + 1));
      for (const [b, away, size] of eaten) for (const [k, f] of [[0, 1], [-0.3, 0.62], [0.3, 0.62]]) {
        const x = cos(b + k) * away, y = sin(b + k) * away, s = size * f, along = x * cos(a) + y * sin(a), side2 = away * away - along * along;
        if (along > 0 && side2 < s * s) r = min(r, max(0.006, along - Math.sqrt(s * s - side2)));
      }
      return r;
    };
    const group = new THREE.Group(), states = bites.map((eaten) => mesh((c) => {
      const rows = 9, seg = 120, p = [], n = [], ix = [], up = (u) => { const a = (u - 0.5) * PI; return [min(1, 0.3 + 0.7 * cos(a) + (abs(u - 0.5) > 0.49 ? -1 : 0)), sin(a) * 0.0125]; }, abs = Math.abs;
      const T = [[0, -0.0115], [0.5, -0.0125], [0.86, -0.0115], [0.97, -0.007], [1, 0], [0.97, 0.007], [0.86, 0.0125], [0.5, 0.0155], [0.25, 0.016], [0, 0.0165]];
      T.forEach(([k, z], i) => { for (let s = 0; s <= seg; s++) {
        const a = s / seg * TAU, r = rim(a, eaten) * k, bump = i > 5 ? 0.0012 * (sin(a * 9 + r * 300) + sin(a * 5 - r * 420)) : 0;
        p.push(cos(a) * r, sin(a) * r, z + bump);
        const [k0, z0] = T[max(0, i - 1)], [k1, z1] = T[min(rows, i + 1)], dr = (k1 - k0) * R, dz = z1 - z0, l = hypot(dr, dz) || 1;
        n.push(cos(a) * dz / l, sin(a) * dz / l, -dr / l);
        if (i < rows && s < seg) { const q = i * (seg + 1) + s, o = q + seg + 1; ix.push(q, q + 1, o, o, q + 1, o + 1); }
      } });
      c.add({ p, n, i: ix }, { color: 0xd08a3e, kind: 8 });
      for (const [a, r, s] of [[0.4, 0.045, 1], [1.7, 0.03, 0.8], [2.6, 0.052, 1.1], [3.7, 0.034, 0.9], [4.6, 0.05, 1], [5.6, 0.036, 0.8], [2.1, 0.056, 0.7], [0.9, 0.012, 0.9]]) if (r + 0.008 < rim(a, eaten)) c.add(ball(0.0095 * s, 8), { at: [cos(a) * r, sin(a) * r, 0.0145], size: [1, 0.85, 0.7], color: 0x3b1a0d, kind: 9 });
    }));
    const whole = new THREE.Group(); whole.scale.setScalar(1.6); whole.add(...states);
    const crumbs = Array.from({ length: 12 }, (_, i) => { const m = mesh((c) => c.add(ball(0.0045 + 0.003 * (i % 3) / 2, 6), { size: [1, 0.7, 0.9], color: 0xc98238, kind: 8 })); m.visible = false; return { m, v: V(), life: 0 }; });
    group.add(whole, ...crumbs.map((c) => c.m));
    let last = 0;
    return { group, hold: -0.07, set(place, c, dt, t) {
      const bite = Math.round(c.bite);
      if (bite > last && dt) crumbs.forEach((k, i) => { if (i % 2 === bite % 2 || bite === 3) { k.m.position.copy(place); k.m.position.x += 0.04 * sin(i * 5.1); k.v.set(0.16 * sin(i * 2.4), 0.12 + 0.1 * sin(i * 3.3), 0.22 + 0.12 * cos(i * 1.7)); k.life = 2.5; k.m.visible = true; } });
      last = bite;
      for (const k of crumbs) if (k.life > 0) { k.life -= dt; k.v.y -= 3.2 * dt; k.m.position.addScaledVector(k.v, dt); if (k.m.position.y < 0.06) { k.m.position.y = 0.06; k.v.set(0, 0, 0); } if (k.life <= 0) k.m.visible = false; }
      states.forEach((s, i) => (s.visible = i === bite));
      whole.visible = c.seen > 0.5 && bite < 3;
      whole.position.copy(place); whole.rotation.set(-0.12, 0.1 * sin(t) + c.turn * PI / 180, 0.1);
    } };
  };

  // A handkerchief: a real cloth of points and threads, held where the hand is.
  const cloth = () => {
    const N = 15, SIZE = 0.31, step = SIZE / (N - 1), n = N * N, p = new Float32Array(n * 3), old = new Float32Array(n * 3), uv = new Float32Array(n * 2), ix = [], links = [];
    for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) {
      const k = j * N + i; uv[k * 2] = i / (N - 1); uv[k * 2 + 1] = j / (N - 1);
      if (i < N - 1 && j < N - 1) ix.push(k, k + N, k + 1, k + 1, k + N, k + N + 1);
      const tie = (a, b, soft) => { if (a < N && b < N && a >= 0) links.push([k, b * N + a, hypot(a - i, b - j) * step, soft]); };
      tie(i + 1, j, 1); tie(i, j + 1, 1); tie(i + 1, j + 1, 0.6); tie(i - 1, j + 1, 0.6); tie(i + 2, j, 0.12); tie(i, j + 2, 0.12);
    }
    const g = new THREE.BufferGeometry(), spot = new THREE.BufferAttribute(p, 3), burn = { value: 0 };
    g.setAttribute("position", spot); g.setAttribute("normal", new THREE.BufferAttribute(new Float32Array(n * 3), 3)); g.setAttribute("at", new THREE.BufferAttribute(uv, 2)); g.setIndex(ix);
    const mat = new THREE.ShaderMaterial({ side: THREE.DoubleSide, uniforms: { burn, glow: shared.glow, time: shared.time },
      vertexShader: "attribute vec2 at; varying vec2 vA; varying vec3 vN,vW; void main(){vA=at;vN=normal;vW=position;gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);}",
      fragmentShader: `uniform float burn,glow,time; varying vec2 vA; varying vec3 vN,vW;
        float h(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
        float v(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
        void main(){
          // It burns from below up to where the hand holds it.
          float f=vA.y, n=v(vA*9.)*.6+v(vA*23.)*.4, d=1.06-burn*1.12-f+(n-.5)*.2;
          if(burn>0.&&d<0.) discard;
          vec3 N=normalize(gl_FrontFacing?vN:-vN); vec3 c=vec3(.93,.90,.84);
          vec2 e=min(vA,1.-vA); float m=min(e.x,e.y);
          c=mix(c,vec3(.13,.35,.55),smoothstep(.012,.0,abs(m-.075)-.018)); c=mix(c,vec3(.13,.35,.55),.8*smoothstep(.006,.0,abs(m-.125)-.004));
          c*=.93+.07*sin(vA.x*420.)*sin(vA.y*420.); c*=1.-.25*step(m,.012);
          float s=max(dot(N,normalize(vec3(-.35,.8,.78))),0.), b=max(dot(N,normalize(vec3(-2.5,.8,-1.75)-vW)),0.);
          vec3 l=vec3(2.05,1.62,1.16)*(.42*s+.10)+vec3(.50,.36,.27)*(.75+.25*N.y)+vec3(1.3,.45,.11)*glow*b;
          if(burn>0.){ c*=mix(.03,1.,smoothstep(.07,.25,d)); c=mix(c,c*vec3(.75,.5,.3),smoothstep(.40,.14,d)); }
          vec3 o=c*l;
          if(burn>0.&&burn<.99) {
            // The edge glows, and sparks still creep through what is charred.
            float creep=v(vA*34.+vec2(time*.5,-time*.8));
            o+=(vec3(3.6,1.0,.14)*smoothstep(.03,.003,d)*(.45+.75*v(vec2(vA.x*14.,time*2.3)))+vec3(2.6,.5,.05)*smoothstep(.09,.02,d)*smoothstep(.66,.82,creep))*smoothstep(.0,.05,burn);
          }
          gl_FragColor=vec4(o,1.);
          #include <tonemapping_fragment>
          #include <colorspace_fragment>
        }` });
    const m = new THREE.Mesh(g, mat); m.frustumCulled = false; m.renderOrder = 1;
    const group = new THREE.Group(); group.add(m);
    const lay = (at) => { for (let k = 0; k < n; k++) { const a = uv[k * 2], b = uv[k * 2 + 1]; p[k * 3] = at.x + (a - 0.5) * (0.15 + 0.12 * b); p[k * 3 + 1] = at.y + 0.02 - b * SIZE * 0.95; p[k * 3 + 2] = at.z + 0.022 * sin((a - 0.5) * 21); } old.set(p); };
    let shown = false, rest = 0, loose = 0;
    const wind = V();
    return { group, hold: 0, wind,
      /** A place on the glowing edge, or none while nothing burns. */
      edge(share, out) {
        if (!shown || burn.value <= 0.01) return null;
        const j = Math.round(clamp(1.0 - burn.value * 1.08) * (N - 1)), k = (j * N + Math.floor(share * N * 0.999)) * 3;
        return out.set(p[k], p[k + 1], p[k + 2]);
      },
      set(at, c, dt, t, from) {
      const on = c.seen > 0.5 && c.burn < 0.995; m.visible = on; burn.value = c.burn;
      if (!on) { shown = false; return; }
      if (!shown) { lay(at); shown = true; loose = from ? 0 : N; }
      // It is drawn out by a corner: what is not out yet stays in the pocket.
      if (loose < N) loose = max(loose, Math.floor(at.distanceTo(from) / SIZE * 1.05 * (N - 1)) + 1);
      rest = min(rest + dt, 0.05);
      const H = 1 / 120;
      for (; rest >= H; rest -= H) {
        for (let k = 0; k < n; k++) for (let a = 0; a < 3; a++) {
          const q = k * 3 + a, x = p[q], push = a === 1 ? -5.2 : 0, gust = wind.getComponent(a) * (0.7 + 0.5 * sin(t * 31 + k * 0.7));
          p[q] = x + (x - old[q]) * 0.972 + (push + gust) * H * H; old[q] = x;
        }
        for (let turn = 0; turn < 7; turn++) {
          for (const [a, b, len, soft] of links) {
            const i = a * 3, j = b * 3, x = p[j] - p[i], y = p[j + 1] - p[i + 1], z = p[j + 2] - p[i + 2], l = hypot(x, y, z) || 1e-6, f = (l - len) / l * 0.5 * soft;
            p[i] += x * f; p[i + 1] += y * f; p[i + 2] += z * f; p[j] -= x * f; p[j + 1] -= y * f; p[j + 2] -= z * f;
          }
          // The hand gathers the upper edge into folds.
          for (let i = 0; i < N; i++) { const u = i / (N - 1) - 0.5, q = i * 3; p[q] = at.x + u * (0.05 + 0.1 * min(1, loose / N)); p[q + 1] = at.y + 0.02 - u * u * 0.16; p[q + 2] = at.z + 0.022 + 0.022 * sin(u * 21); }
          // What is out lies on the fur, not in it.
          if (loose < N) for (let k = N; k < loose * N; k++) { const f = Math.floor(k / N) / loose, z = at.z + (from.z - at.z) * f ** 4; if (p[k * 3 + 2] < z) p[k * 3 + 2] = z; }
          for (let k = max(1, loose) * N; k < n; k++) { const q = k * 3, u = uv[k * 2] - 0.5; p[q] = old[q] = from.x + u * 0.05; p[q + 1] = old[q + 1] = from.y + 0.01 * sin(k * 2.1); p[q + 2] = old[q + 2] = from.z + 0.01 * sin(k * 1.3); }
        }
      }
      spot.needsUpdate = true; g.computeVertexNormals();
    } };
  };

  // Smoke and small flames: round clouds that rise, widen and thin out.
  const smoke = (many = 130) => {
    const g = new THREE.InstancedBufferGeometry().copy(new THREE.PlaneGeometry(2, 2)), at = new Float32Array(many * 4), look = new Float32Array(many * 4), all = Array.from({ length: many }, () => ({ p: V(), v: V(), age: 1, life: 0 }));
    g.instanceCount = many; const a = new THREE.InstancedBufferAttribute(at, 4), b = new THREE.InstancedBufferAttribute(look, 4); g.setAttribute("place", a); g.setAttribute("look", b);
    const m = new THREE.Mesh(g, new THREE.ShaderMaterial({ transparent: true, depthWrite: false, premultipliedAlpha: true, blending: 5, blendSrc: 201, blendDst: 205,
      vertexShader: "attribute vec4 place,look; varying vec2 vP; varying vec4 vL; void main(){vP=position.xy;vL=look;vec4 v=viewMatrix*vec4(place.xyz,1.);v.xy+=position.xy*vec2(1.,1.+look.y*.7)*place.w;gl_Position=projectionMatrix*v;}",
      fragmentShader: `varying vec2 vP; varying vec4 vL;
        float h(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
        float v(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
        void main(){
          float c=cos(vL.z),s=sin(vL.z); vec2 q=mat2(c,-s,s,c)*vP+vL.w*17.;
          float n=v(q*1.7)*.6+v(q*4.1)*.4, r=length(vP*vec2(1.+vL.y*(.35+.5*max(0.,vP.y)),1.))+(n-.5)*.75, a=smoothstep(1.,.15,r)*vL.x*step(length(vP),1.);
          vec3 grey=mix(vec3(.50,.42,.36),vec3(.74,.66,.58),n), hot=mix(vec3(1.,.26,.03),vec3(1.,.83,.4),smoothstep(.55,.05,r));
          gl_FragColor=vec4(mix(grey,hot,vL.y)*a,a*(1.-.75*vL.y));
        }` }));
    m.frustumCulled = false; m.renderOrder = 6;
    let next = 0, seed = 0;
    return { group: m,
      /** One cloud at `p` with the speed `v`; `hot` makes it a small flame. */
      add(p, v, size, life, dark = 0.3, hot = 0) { const k = all[next = (next + 1) % many]; k.p.copy(p); k.v.copy(v); seed = (seed + 0.618) % 1; Object.assign(k, { size, life, dark, hot, seed, age: 0 }); },
      step(dt) {
        all.forEach((k, i) => {
          k.age += dt; const u = k.life ? min(1, k.age / k.life) : 1, q = i * 4;
          if (u < 1) { k.v.multiplyScalar(Math.exp(-dt * 1.4)); k.v.y += (k.hot ? 0.5 : 0.16) * dt; k.v.x += 0.22 * dt * sin(k.age * 3.1 + k.seed * 40); k.p.addScaledVector(k.v, dt); }
          at[q] = k.p.x; at[q + 1] = k.p.y; at[q + 2] = k.p.z; at[q + 3] = u < 1 ? k.size * (k.hot ? 1 - 0.6 * u : 0.5 + 2.6 * u) : 0;
          look[q] = u < 1 ? k.dark * min(1, u * 7) * (1 - u) * (k.hot ? 1 : 1 - 0.5 * u) : 0; look[q + 1] = k.hot ?? 0; look[q + 2] = (k.seed ?? 0) * TAU + k.age * 0.5; look[q + 3] = k.seed ?? 0;
        });
        a.needsUpdate = b.needsUpdate = true;
      } };
  };

  // Ash: thin flakes that first rise with the heat, then sway down to the rug.
  const ash = (many = 110) => {
    const make = clay(THREE); make.add(ball(1, 6), { size: [1, 0.12, 0.7], color: 0xffffff }); const flake = make.done();
    const g = new THREE.InstancedBufferGeometry(); g.setIndex(flake.index); g.setAttribute("position", flake.attributes.position); g.setAttribute("normal", flake.attributes.normal); g.instanceCount = many;
    const at = new Float32Array(many * 4), look = new Float32Array(many * 4), a = new THREE.InstancedBufferAttribute(at, 4), b = new THREE.InstancedBufferAttribute(look, 4); g.setAttribute("place", a); g.setAttribute("look", b);
    const all = Array.from({ length: many }, () => ({ p: V(), v: V(), age: 0, life: 0, seed: 0, turn: 0 }));
    const m = new THREE.Mesh(g, new THREE.ShaderMaterial({
      vertexShader: "attribute vec4 place,look; varying vec3 vN; varying float vH,vS; void main(){float a=look.x,b=look.y,c=cos(a),s=sin(a),d=cos(b),e=sin(b);mat3 r=mat3(c,0.,-s,0.,1.,0.,s,0.,c)*mat3(1.,0.,0.,0.,d,e,0.,-e,d);vec3 q=position*(1.+.35*sin(position.x*5.+look.w*30.));vN=r*normal;vH=look.z;vS=look.w;gl_Position=projectionMatrix*viewMatrix*vec4(r*q*place.w+place.xyz,1.);}",
      fragmentShader: `varying vec3 vN; varying float vH,vS; void main(){vec3 N=normalize(vN);vec3 c=mix(vec3(.05,.045,.04),vec3(.34,.31,.29),vS);gl_FragColor=vec4(c*(.5+.9*max(0.,dot(N,normalize(vec3(-.35,.8,.78)))))+vec3(4.,.9,.1)*vH,1.);
        #include <tonemapping_fragment>
        #include <colorspace_fragment>
      }` }));
    m.frustumCulled = false; m.renderOrder = 1;
    let next = 0, seed = 0;
    return { group: m,
      add(p, up) { const k = all[next = (next + 1) % many]; seed = (seed + 0.618) % 1; k.p.copy(p); k.v.set((seed - 0.5) * 0.3, up * (0.5 + seed), 0.06 + 0.16 * ((seed * 7) % 1)); Object.assign(k, { seed, age: 0, life: 9 + 3 * seed, turn: seed * 6 }); },
      step(dt) {
        all.forEach((k, i) => {
          k.age += dt; const q = i * 4, on = k.age < k.life, down = k.p.y <= 0.056;
          if (on && !down) { k.v.y += (-0.17 - k.v.y) * dt * 1.1; k.p.addScaledVector(k.v, dt); k.p.x += 0.10 * dt * sin(k.age * 2.7 + k.seed * 30); k.p.z += 0.06 * dt * cos(k.age * 2.1 + k.seed * 20); k.turn += dt * (1.5 + 2 * k.seed); if (k.p.y < 0.056) k.p.y = 0.055; }
          at[q] = k.p.x; at[q + 1] = k.p.y; at[q + 2] = k.p.z; at[q + 3] = on ? (0.007 + 0.009 * ((k.seed * 5) % 1)) * min(1, (k.life - k.age) / 1.5) : 0;
          look[q] = k.turn; look[q + 1] = down ? 0 : 0.9 * sin(k.age * 3.3 + k.seed * 9); look[q + 2] = on ? max(0, 1 - k.age / (0.6 + 1.4 * k.seed)) ** 2 : 0; look[q + 3] = k.seed;
        });
        a.needsUpdate = b.needsUpdate = true;
      } };
  };
  return { cup, biscuit, cloth, smoke, ash };
}
