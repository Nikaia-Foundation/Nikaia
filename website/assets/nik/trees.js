// The firs. No picture of a tree is loaded: one branch with its needles is
// drawn here once, and every tree is built of a trunk and rings of such
// branches. Near the camera a tree has many of them, farther off a few.

import { noise2 } from "./terrain.js";

// One branch from above. Red is how light a needle is, green where there is
// one at all; the ground stays black, so that smaller copies blend rightly.
function branch(THREE, renderer) {
  const paper = document.createElement("canvas"), wide = (paper.width = 256), high = (paper.height = 512), pen = paper.getContext("2d");
  let seed = 5;
  const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  pen.fillStyle = "#000";
  pen.fillRect(0, 0, wide, high);
  pen.lineCap = "round";
  const line = (x, y, a, long, thick, tone) => {
    pen.strokeStyle = `rgb(${Math.round(tone * 255)},255,0)`;
    pen.lineWidth = thick;
    pen.beginPath();
    pen.moveTo(x, y);
    pen.lineTo(x + Math.sin(a) * long, y - Math.cos(a) * long);
    pen.stroke();
  };
  const twig = (x, y, a, long) => {
    const many = Math.round(long / 3.1);
    line(x, y, a, long, 3.5, 0.2);
    for (let i = 0; i <= many; i++) {
      const t = i / many, px = x + Math.sin(a) * long * t, py = y - Math.cos(a) * long * t, needle = (15 - 6 * t) * (0.8 + 0.4 * random());
      for (const side of [-1, 1]) line(px, py, a + side * (0.95 - 0.45 * t + 0.25 * random()), needle, 2.1, 0.32 + 0.38 * t + 0.3 * random());
    }
  };
  const rows = 15;
  for (let i = 0; i < rows; i++) for (const side of [-1, 1]) {
    const t = (i + 0.3 + 0.4 * random()) / rows, long = 112 * Math.min(1, 0.45 + t * 2.2) * Math.pow(1 - t, 0.62) * (0.8 + 0.3 * random());
    twig(wide / 2, high - 8 - t * (high - 60), side * (1.02 - 0.35 * t), long);
  }
  twig(wide / 2, high, 0, high - 26);
  const texture = new THREE.CanvasTexture(paper);
  texture.anisotropy = Math.min(4, renderer.capabilities.getMaxAnisotropy());
  return texture;
}

// A tree 1.8 high: `rings` of branches with `segments` bends each.
function fir(THREE, rings, segments, fold, first, last) {
  const position = [], normal = [], uv = [], rim = [], index = [];
  const point = (p, n, u, v, r) => {
    position.push(...p); normal.push(...n); uv.push(u, v); rim.push(r);
    return position.length / 3 - 1;
  };
  const cone = (y0, y1, r0, r1, sides, mark) => {
    const from = position.length / 3;
    for (let i = 0; i <= sides; i++) {
      const a = (i / sides) * 6.2832, x = Math.sin(a), z = Math.cos(a);
      point([x * r0, y0, z * r0], [x, 0.25, z], mark, y0, 0.2);
      point([x * r1, y1, z * r1], [x, 0.25, z], mark, y1, 0.2);
      if (i) index.push(from + i * 2 - 2, from + i * 2, from + i * 2 - 1, from + i * 2 - 1, from + i * 2, from + i * 2 + 1);
    }
  };
  cone(-0.25, 1.7, 0.062, 0.006, 7, -1);
  cone(0.3, 1.55, 0.17, 0.0, 6, -2);
  let seed = 3;
  const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (let ring = 0; ring < rings; ring++) {
    const k = ring / (rings - 1), y = 0.2 + 1.42 * Math.pow(k, 0.92), many = Math.round(first + (last - first) * k), turn = ring * 2.4;
    for (let i = 0; i < many; i++) {
      const a = turn + ((i + (random() - 0.5) * 0.5) / many) * 6.2832, o = [Math.sin(a), Math.cos(a)];
      const long = (0.56 * Math.pow(1 - k, 0.82) + 0.075) * (0.82 + 0.32 * random()), wide = long * (fold ? 0.66 : 1.02) + 0.05;
      const rise = -0.12 + 0.62 * k + 0.16 * (random() - 0.5), droop = 0.42 - 0.2 * k, from = position.length / 3, across = fold ? [-1, 0, 1] : [-1, 1], n = across.length;
      const up = y + (random() - 0.5) * 0.06;
      for (let s = 0; s <= segments; s++) {
        const t = s / segments, out = long * t, high = up + long * (rise * t - droop * t * t + 0.14 * t * t * t);
        for (const u of across) {
          const w = (u * wide) / 2;
          // Round light: every needle is lit as part of the whole tree.
          const lean = [o[0] + u * o[1] * 0.45, 0.75, o[1] - u * o[0] * 0.45], l = Math.hypot(...lean);
          point([o[0] * out + o[1] * w, high - Math.abs(u) * wide * (fold ? 0.17 : 0), o[1] * out - o[0] * w], lean.map((c) => c / l), (u + 1) / 2, t, t);
        }
      }
      for (let s = 0; s < segments; s++) for (let c = 0; c < n - 1; c++) {
        const p = from + s * n + c;
        index.push(p, p + 1, p + n, p + 1, p + n + 1, p + n);
      }
    }
  }
  // The young shoot at the top.
  for (const a of [0.3, 1.87]) {
    const x = Math.sin(a) * 0.07, z = Math.cos(a) * 0.07, from = position.length / 3;
    for (const [side, y, v] of [[-1, 1.5, 0.45], [1, 1.5, 0.45], [-1, 1.84, 1], [1, 1.84, 1]]) point([x * side, y, z * side], [0, 1, 0], (side + 1) / 2, v, 0.9);
    index.push(from, from + 1, from + 2, from + 1, from + 3, from + 2);
  }
  const geometry = new THREE.InstancedBufferGeometry();
  for (const [name, list, size] of [["position", position, 3], ["normal", normal, 3], ["uv", uv, 2], ["rim", rim, 1]]) geometry.setAttribute(name, new THREE.BufferAttribute(new Float32Array(list), size));
  geometry.setIndex(index);
  return geometry;
}

// Where trees stand: in groups, away from the paths, not on cliffs and not on
// the highest snow. [x, y, z, width, height, turn] each.
export function plant(field, count) {
  const spots = [];
  let seed = 11;
  const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (let tries = 0; tries < count * 40 && spots.length < count; tries++) {
    const a = random() * 6.2832, r = 11 + Math.sqrt(random()) * 95, x = Math.sin(a) * r, z = Math.cos(a) * r;
    const h = field.heightAt(x, z), near = field.near[Math.round((z + field.half) / field.step) * field.n + Math.round((x + field.half) / field.step)];
    const steep = Math.hypot(field.heightAt(x + 0.6, z) - h, field.heightAt(x, z + 0.6) - h) / 0.6;
    if (near < 1.9 || h > 12.5 + 3 * random() || steep > 1.15 || noise2(x * 0.09 + 40, z * 0.09) < 0.42 + 0.2 * random()) continue;
    const size = 0.7 + random() * random() * 1.7;
    spots.push([x, h - 0.1, z, size * (0.85 + 0.3 * random()), size * (0.95 + random() * 0.5), random() * 6.2832]);
  }
  return spots;
}

const NEAR = 26, BAND = 5;

export function forest(THREE, renderer, shared, lit, spots, small) {
  const needles = { value: branch(THREE, renderer) }, group = new THREE.Group();
  const material = (far) => {
    const one = new THREE.ShaderMaterial({
      uniforms: { ...shared, needles }, side: THREE.DoubleSide, defines: far ? { FAR: 1 } : {},
      vertexShader: `attribute float rim; attribute vec4 spot; attribute vec2 form; uniform float time;
        varying vec3 vW,vN; varying vec2 vUv; varying float vRim,vS,vOwn;
        void main(){float c=cos(form.y),s=sin(form.y); mat2 turn=mat2(c,-s,s,c);
        vec3 p=position*vec3(spot.w,form.x,spot.w); p.xz=turn*p.xz;
        vOwn=fract(form.y*7.31); vRim=rim; vS=spot.y; vUv=uv;
        // The wind comes in gusts: the top bends, the tips of the branches tremble.
        float gust=.5+.5*sin(time*.55+spot.x*.13+spot.z*.09),k=position.y/1.8;
        p.xz+=vec2(.8,.45)*k*k*form.x*(.028*gust+.022*gust*sin(time*1.7+form.y*9.));
        p.y+=rim*rim*.016*spot.w*sin(time*2.6+position.x*9.+position.z*7.+form.y*5.)*(.3+gust);
        vec3 n=normal; n.xz=turn*n.xz; vN=n; vW=spot.xyz+p;
        gl_Position=projectionMatrix*viewMatrix*vec4(vW,1.);}`,
      fragmentShader: `varying vec3 vW,vN; varying vec2 vUv; varying float vRim,vS,vOwn; uniform vec3 fir,rockDark,nik; uniform sampler2D needles; ${lit}
        void main(){
        vec3 eye=cameraPosition-vW; float far=length(eye),grain=fract(52.9829*fract(dot(floor(gl_FragCoord.xy),vec2(.06711,.00584))));
        // From one kind of tree to the other, and out of the way before Nik.
        float blend=smoothstep(${(NEAR - BAND / 2).toFixed(1)},${(NEAR + BAND / 2).toFixed(1)},length(cameraPosition-vec3(vW.x,vS,vW.z)));
        #ifdef FAR
          if(blend<=grain)discard;
        #else
          if(blend>grain)discard;
        #endif
        vec3 way=nik+vec3(0.,.5,0.)-cameraPosition; float to=length(way); way/=to; float along=dot(-eye,way);
        if(along<to-.5&&smoothstep(.7,2.,length(-eye-way*along))<grain+.02)discard;
        if(far<2.6&&smoothstep(1.2,2.6,far)<grain)discard;
        vec4 t=vec4(.45,1.,0.,1.); bool leaf=vUv.x>-.01;
        if(leaf){t=texture2D(needles,vUv);
          vec2 size=vec2(256.,512.)*fwidth(vUv); float level=max(0.,log2(max(size.x,size.y)));
          if(t.g*(1.+.22*level)<.42)discard;
          t.r/=max(t.g,.2);}
        vec3 N=normalize(vN); bool top=gl_FrontFacing;
        vec3 c=fir*mix(vec3(.80,.92,1.),vec3(1.35,1.12,.72),vOwn)*(.30+1.25*t.r)*mix(.35,1.15,smoothstep(0.,.9,vRim));
        c=mix(c,c*vec3(1.5,1.35,.8),smoothstep(.72,1.,vRim)*t.r*.6);
        if(vUv.x<-1.5)c=fir*.16; else if(!leaf)c=rockDark*vec3(.62,.46,.36)*(.7+.5*sin(vW.y*60.+sin(vW.x*90.)*2.));
        // Snow lies on top of the branches, thickest in the middle of the twigs.
        float cold=smoothstep(4.2,10.5,vS+2.*(vOwn-.5));
        float white=leaf&&top?smoothstep(1.02,.72,vRim*.35+t.r*.45+(1.-cold)*1.1-.18*sin(vW.x*7.+vOwn*9.)*sin(vW.z*8.)):0.;
        c=mix(c,snow*.92,white*.92);
        float sun=sunOn(vW), face=dot(N,toSun), shut=mix(.42,1.,vRim)*(top?1.:.6);
        float thru=pow(max(dot(-eye/far,toSun),0.),3.)*(1.-white);
        vec3 l=sunColour*sun*(max(face*.72+.28,0.)*shut*(.7+.3*t.r)+thru*.55*vRim)+skyLight*(.62+.38*N.y)*shut+sunColour*.035*(1.-stars);
        gl_FragColor=vec4(withHaze(c*l,vW,cameraPosition),1.);
        #include <colorspace_fragment>
        }`,
    });
    one.userData.cut = "varying vec2 vUv; uniform sampler2D needles; void main(){if(vUv.x>-.01&&texture2D(needles,vUv).g<.42)discard;gl_FragColor=vec4(1.);}";
    return one;
  };
  const kinds = [fir(THREE, small ? 11 : 14, 3, true, 7, 4), fir(THREE, 7, 2, false, 5, 4)].map((geometry, far) => {
    const spot = new THREE.InstancedBufferAttribute(new Float32Array(spots.length * 4), 4), form = new THREE.InstancedBufferAttribute(new Float32Array(spots.length * 2), 2);
    geometry.setAttribute("spot", spot);
    geometry.setAttribute("form", form);
    const mesh = new THREE.Mesh(geometry, material(far));
    mesh.frustumCulled = false;
    mesh.userData.casts = !far;
    group.add(mesh);
    return { geometry, spot, form };
  });
  const stood = new THREE.Vector3(1e9, 0, 0);
  return {
    group,
    // Which tree is near enough for all its branches changes as the camera goes.
    sort(camera) {
      if (stood.distanceToSquared(camera.position) < 1) return;
      const { x, y, z } = stood.copy(camera.position), put = [0, 0];
      for (const one of spots) {
        const far = Math.hypot(one[0] - x, one[1] - y, one[2] - z);
        for (const k of [0, 1]) {
          if (k ? far < NEAR - BAND / 2 - 2 : far > NEAR + BAND / 2 + 2) continue;
          kinds[k].spot.setXYZW(put[k], one[0], one[1], one[2], one[3]);
          kinds[k].form.setXY(put[k]++, one[4], one[5]);
        }
      }
      for (const k of [0, 1]) {
        kinds[k].geometry.instanceCount = put[k];
        kinds[k].spot.needsUpdate = kinds[k].form.needsUpdate = true;
      }
    },
    dispose() { needles.value.dispose(); },
  };
}
