// What the networks do to the ground. There is no floor: the meadow goes on
// between the tracks. Gravel lies under the rails, trodden earth where a machine
// or a list stands, and the grass gets short on the way there and where Nik walks.
// The floor of a loop and of a branch is a tone of the grass; a low fence
// runs round a function (plant.js).
//
// All of it is one picture seen from above, read by the ground and by the grass:
//   r  how near the rails are     1 on the gravel, 0 from REACH on
//   g  how near trodden earth is  1 on it; less than EARTH only cuts the grass
//   b  the floor of a loop        .5 is its edge, more is inside
//   a  the floor of a branch      the same
export const REACH = 1.2, SHORT = 0.3, LOW = 0.76;
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));

/** The outline of a function on the land. */
export const outline = (net) => { const [x0, z0] = net.at(-4.4, Math.min(...net.plots.map((p) => p.z0 - 0.5), ...net.tracks.flatMap((t) => (t.lost ? [] : t.pts.map((p) => p[1] - 0.8))))), [x1, z1] = net.at(net.w + 2.6, net.h + 0.3); return { x0, z0, x1, z1 }; };

export function laying(THREE, nets, lanes, wide, small, SCALE) {
  const N = Math.min(small ? 1024 : 2048, Math.ceil(wide / 0.06)), cells = new Uint8Array(N * N * 4), step = wide / N;
  const cell = (v) => clamp(Math.floor((v / wide + 0.5) * N), 0, N - 1), mid = (i) => (i + 0.5) * step - wide / 2;
  const each = (x0, z0, x1, z1, room, f) => { for (let j = cell(z0 - room), J = cell(z1 + room); j <= J; j++) for (let i = cell(x0 - room), I = cell(x1 + room); i <= I; i++) f(mid(i), mid(j), (j * N + i) * 4); };
  const most = (k, v) => { v = Math.round(clamp(v, 0, 1) * 255); if (v > cells[k]) cells[k] = v; };
  // How far outside of a box a place is; inside it is less than nothing.
  const out = (b, x, z) => { const dx = Math.max(b.x0 - x, x - b.x1), dz = Math.max(b.z0 - z, z - b.z1); return dx > 0 && dz > 0 ? Math.hypot(dx, dz) : Math.max(dx, dz); };
  const box = (net, x0, z0, x1, z1) => { const [a, b] = net.at(x0, z0), [c, d] = net.at(x1, z1); return { x0: Math.min(a, c), x1: Math.max(a, c), z0: Math.min(b, d), z1: Math.max(b, d) }; };
  const stamp = (b, top = 1, reach = REACH) => each(b.x0, b.z0, b.x1, b.z1, reach, (x, z, k) => most(k + 1, top * (1 - Math.max(0, out(b, x, z)) / reach)));
  const line = ([ax, az], [bx, bz], half, to, top = 1, reach = REACH) => {
    const ux = bx - ax, uz = bz - az, l2 = ux * ux + uz * uz || 1;
    each(Math.min(ax, bx), Math.min(az, bz), Math.max(ax, bx), Math.max(az, bz), half + reach, (x, z, k) => { const t = clamp(((x - ax) * ux + (z - az) * uz) / l2, 0, 1); most(k + to, top * (1 - Math.max(0, Math.hypot(x - ax - ux * t, z - az - uz * t) - half) / reach)); });
  };
  for (const net of nets) {
    stamp(outline(net), SHORT, 1.6);
    const floors = net.plots.filter((p) => p.kind !== "station").map((p) => ({ kind: p.kind, b: box(net, p.x0, p.z0, p.x1, p.z1) }));
    const holds = (a, b) => a !== b && a.b.x0 <= b.b.x0 && a.b.x1 >= b.b.x1 && a.b.z0 <= b.b.z0 && a.b.z1 >= b.b.z1;
    for (const f of floors) f.deep = floors.filter((g) => holds(g, f)).length;
    for (const { kind, b } of floors.sort((a, b) => a.deep - b.deep)) {
      const own = kind === "loop" ? 2 : 3, other = 5 - own;
      each(b.x0, b.z0, b.x1, b.z1, REACH / 2, (x, z, k) => {
        const in_ = -out(b, x, z) / REACH;
        // One floor in another of its kind: only its edge shows.
        if (cells[k + own] > 250) cells[k + own] = Math.round(255 * clamp(0.5 + Math.abs(in_), 0, 1));
        else most(k + own, 0.5 + in_);
        cells[k + other] = Math.min(cells[k + other], Math.round(255 * clamp(0.5 - in_, 0, 1)));
      });
    }
    for (const s of net.slots) { const b = box(net, s.x - s.w / 2 + 0.1, s.z - 1.2, s.x + s.w / 2 - 0.1, s.z - 0.3); stamp(b); stamp(box(net, s.x - s.w / 2, s.z - 1.5, s.x + s.w / 2, s.z + 1.1), LOW, 0.8); }
    for (const y of net.yards) y.lists.forEach((_, i) => { const x0 = y.x - 0.7 * (y.dir ?? 1), x1 = x0 + (y.dir ?? 1) * (Math.max(y.w, 3.4) + 0.7), z = y.z + i * y.step; stamp(box(net, x0, z - 0.34, x1, z + 0.34)); stamp(box(net, x0, z - 0.6, x1, z + 0.85), LOW, 0.8); });
  }
  for (const net of nets) for (const t of net.tracks) if (!t.lost) for (let i = 1; i < t.pts.length; i++) line(net.at(...t.pts[i - 1]), net.at(...t.pts[i]), 0.2, 0);
  for (const { ridge } of lanes) for (let i = 1; i < ridge.length; i++) line(ridge[i - 1], ridge[i], 0.08, 1, 0.66, 0.4);
  const laid = new THREE.DataTexture(cells, N, N, THREE.RGBAFormat, THREE.UnsignedByteType);
  laid.magFilter = laid.minFilter = THREE.LinearFilter; laid.wrapS = laid.wrapT = THREE.ClampToEdgeWrapping; laid.needsUpdate = true;
  return laid;
}

// How gravel looks at a place, as colour and as the lean of its stones.
export const GRAVEL = `uniform sampler2D gravelMap;
vec4 stones_(vec2 p){return mix(texture2D(gravelMap,p*.95),texture2D(gravelMap,mat2(.8,.6,-.6,.8)*p*.67+.3),.35);}
vec3 gravel_(vec4 s){return mix(vec3(.17,.155,.14),vec3(.60,.56,.50),s.a)*(.25+1.0*s.b);}`;

/** The gravel heaped up under the sleepers: its foot runs out into the gravel on the ground. */
export const ballast = (THREE, shared, sheets, LIT) => new THREE.ShaderMaterial({
  uniforms: { ...shared, gravelMap: sheets.gravel }, side: THREE.DoubleSide,
  vertexShader: `varying vec3 vW,vN; void main(){vW=position;vN=normal;vec4 v=viewMatrix*vec4(position,1.);gl_Position=projectionMatrix*vec4(v.xyz*.9994,1.);}`,
  fragmentShader: `varying vec3 vW,vN; ${LIT} ${GRAVEL}
    void main(){vec4 s=stones_(vW.xz); vec3 N=normalize(normalize(vN)-vec3(s.r-.5,0.,s.g-.5)*2.4);
    vec3 l=sunColour*groundSun(vW)*max(dot(N,toSun),0.)+(skyLight*.95+vec3(.22,.17,.12)*(1.-stars))*(.66+.44*N.y)*(.5+.6*s.b);
    gl_FragColor=vec4(withHaze(gravel_(s)*l,vW,cameraPosition),1.);
    #include <colorspace_fragment>
    }`,
});
