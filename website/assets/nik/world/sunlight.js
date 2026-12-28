// The sun over the mountains: the ground as a picture any material can read
// (how high it is, how open to the sky, how far above the next pond, how far
// from the next way), the shadows the mountains cast, drawn once, and the
// shadows of what stands and moves near Nik, drawn anew for every picture.

const FULL = "varying vec2 vUv; void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0.,1.);}";

// From every point a look towards the sun: how narrowly it passes the ridges
// says how soft the edge of the shadow is.
const BAKE = `varying vec2 vUv; uniform sampler2D landMap; uniform vec3 toSun; uniform float landWide;
void main(){float h=texture2D(landMap,vUv).r+.12,far=1.2,lit=1.,flat_=length(toSun.xz);vec2 go=toSun.xz/flat_;float rise=toSun.y/flat_;
  for(int i=0;i<90;i++){float gap=h+rise*far-texture2D(landMap,vUv+go*far/landWide).r;lit=min(lit,.5+gap*13./(far+2.));if(lit<0.||far>70.)break;far+=clamp(gap*.45,.22,2.2);}
  lit=clamp(lit,0.,1.);gl_FragColor=vec4(vec3(lit*lit*(3.-2.*lit)),1.);}`;

// Asked for by every material that stands in the light.
export const SUNLIGHT = `
uniform sampler2D landMap,hillMap; uniform highp sampler2DShadow castMap; uniform mat4 castAt; uniform float landWide;
vec4 landAt(vec2 p){return texture2D(landMap,p/landWide+.5);}
// The hill's own shadow at the foot of a thing, and the shadows around Nik.
float hillAt(vec2 p){return texture2D(hillMap,p/landWide+.5).r;}
float castOn(vec3 w){vec3 p=(castAt*vec4(w,1.)).xyz;vec2 e=abs(p.xy-.5)*2.;float edge=max(e.x,e.y);if(edge>1.||p.z>1.)return 1.;
  float a=6.2832*fract(52.9829*fract(dot(gl_FragCoord.xy,vec2(.06711,.00584)))),s=0.;vec2 r=vec2(cos(a),sin(a))*.00085;
  s+=texture(castMap,vec3(p.xy+r,p.z));s+=texture(castMap,vec3(p.xy+vec2(-r.y,r.x)*.8,p.z));s+=texture(castMap,vec3(p.xy-r*.6,p.z));s+=texture(castMap,vec3(p.xy+vec2(r.y,-r.x)*.35,p.z));
  return mix(s*.25,1.,smoothstep(.8,1.,edge));}
// What lies on the ground also gets the shadows of the trees farther off.
float groundSun(vec3 w){vec2 h=texture2D(hillMap,w.xz/landWide+.5).rg,e=abs((castAt*vec4(w,1.)).xy-.5)*2.;return mix(h.r*castOn(w),h.g,smoothstep(.8,1.,max(e.x,e.y)));}
float sunOn(vec3 w){return hillAt(w.xz)*castOn(w);}`;

// One soft pointed shadow per tree, as long as the slope behind it allows.
function shadows(THREE, shared, field, spots) {
  const position = [], uv = [], index = [], sun = shared.toSun.value, flat = Math.hypot(sun.x, sun.z), go = [-sun.x / flat, -sun.z / flat], fall = sun.y / flat;
  const wide = field.half * 2 + field.step, put = (x, z, u, v) => { position.push((x / wide) * 2, (z / wide) * 2, 0); uv.push(u, v); };
  for (const [x, y, z, w, h] of spots) {
    const tip = y + h * 1.8;
    let far = 0.3;
    while (far < 14 && tip - far * fall > field.heightAt(x + go[0] * far, z + go[1] * far)) far += 0.3;
    const from = position.length / 3, r = w * 0.62;
    for (const [u, v] of [[-1, 0], [1, 0], [-1, 1], [1, 1]]) {
      const along = v * (far + r) - r * 0.8;
      put(x + go[0] * along - go[1] * u * r, z + go[1] * along + go[0] * u * r, u, v);
    }
    index.push(from, from + 1, from + 2, from + 1, from + 3, from + 2);
  }
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(position), 3));
  geometry.setAttribute("uv", new THREE.BufferAttribute(new Float32Array(uv), 2));
  geometry.setIndex(index);
  const mesh = new THREE.Mesh(geometry, new THREE.ShaderMaterial({
    side: THREE.DoubleSide, depthTest: false, depthWrite: false, blending: THREE.CustomBlending, blendSrc: THREE.ZeroFactor, blendDst: THREE.SrcColorFactor,
    vertexShader: "varying vec2 vAt; void main(){vAt=uv;gl_Position=vec4(position.xy,0.,1.);}",
    fragmentShader: `varying vec2 vAt; void main(){float edge=.92*(1.-vAt.y)*smoothstep(0.,.18,vAt.y);
      gl_FragColor=vec4(1.,1.-.85*smoothstep(edge+.06,edge-.16,abs(vAt.x)),1.,1.);}`,
  }));
  mesh.frustumCulled = false;
  return mesh;
}

export function sunlight(THREE, renderer, shared, map, field, light, spots) {
  const { half, n, step, height, near } = field; let data = new Float32Array(n * n * 4), m = n;
  for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) {
    const at = j * n + i, x = i * step - half, z = j * step - half;
    let wet = 9;
    for (const pond of map.ponds) {
      const off = Math.hypot(x - pond.x, z - pond.z) - pond.r * 1.6;
      if (off < 9) wet = Math.min(wet, Math.max(-3, height[at] - pond.level) + Math.max(0, off) * 2);
    }
    data.set([height[at], light[at * 2 + 1], wet, Math.min(near[at], 9)], at * 4);
  }
  // Under a tree less of the sky is seen.
  for (const [x, , z, wide] of spots) {
    const i = (x + half) / step, j = (z + half) / step, reach = (wide * 0.75) / step + 0.6;
    for (let v = Math.ceil(j - reach); v <= j + reach; v++) for (let u = Math.ceil(i - reach); u <= i + reach; u++) {
      const off = Math.hypot(u - i, v - j) / reach;
      if (off < 1 && u >= 0 && v >= 0 && u < n && v < n) data[(v * n + u) * 4 + 1] *= 0.55 + 0.45 * off;
    }
  }
  // Where the land has terraces the picture is twice as fine, with the exact heights.
  if (field.top) {
    m = n * 2 - 1; const fine = new Float32Array(m * m * 4);
    for (let j = 0; j < m; j++) for (let i = 0; i < m; i++) {
      const a = ((j >> 1) * n + (i >> 1)) * 4, r = (i & 1) * 4, d = (j & 1) * n * 4, o = (j * m + i) * 4;
      for (let k = 0; k < 4; k++) fine[o + k] = (data[a + k] + data[a + r + k] + data[a + d + k] + data[a + r + d + k]) / 4;
      if (field.exact(i * step / 2 - half, j * step / 2 - half)) fine[o] = field.heightAt(i * step / 2 - half, j * step / 2 - half);
    }
    data = fine;
  }
  // Half floats, because every phone can blend between them.
  const land = new THREE.DataTexture(Uint16Array.from(data, THREE.DataUtils.toHalfFloat), m, m, THREE.RGBAFormat, THREE.HalfFloatType);
  land.minFilter = land.magFilter = THREE.LinearFilter;
  land.needsUpdate = true;
  // Texel centres lie on the corners of the ground, so the picture is one step wider.
  shared.landWide.value = half * 2 + step * (n - 1) / (m - 1);
  shared.landMap.value = land;
  const wide = 2048, hills = new THREE.WebGLRenderTarget(wide, wide, { depthBuffer: false, minFilter: THREE.LinearMipmapLinearFilter, generateMipmaps: true, anisotropy: 4 });
  const plate = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), new THREE.ShaderMaterial({ vertexShader: FULL, fragmentShader: BAKE, uniforms: { landMap: shared.landMap, toSun: shared.toSun, landWide: shared.landWide }, depthTest: false, depthWrite: false }));
  plate.frustumCulled = false;
  const stage = new THREE.Scene(), eye = new THREE.PerspectiveCamera();
  stage.add(plate);
  renderer.setRenderTarget(hills);
  renderer.render(stage, eye);
  const woods = shadows(THREE, shared, field, spots);
  stage.remove(plate);
  stage.add(woods);
  renderer.autoClear = false;
  renderer.render(stage, eye);
  renderer.autoClear = true;
  renderer.setRenderTarget(null);
  woods.geometry.dispose();
  woods.material.dispose();
  plate.geometry.dispose();
  plate.material.dispose();
  shared.hillMap.value = hills.texture;

  const depthTexture = new THREE.DepthTexture(2048, 2048, THREE.UnsignedIntType);
  depthTexture.compareFunction = THREE.LessEqualCompare;
  depthTexture.minFilter = depthTexture.magFilter = THREE.LinearFilter;
  const casts = new THREE.WebGLRenderTarget(2048, 2048, { depthTexture });
  shared.castMap.value = depthTexture;
  const reach = 24, lamp = new THREE.OrthographicCamera(-reach, reach, reach, -reach, 1, 140), aim = new THREE.Vector3(), side = new THREE.Vector3(), up = new THREE.Vector3();
  const bias = new THREE.Matrix4().set(0.5, 0, 0, 0.5, 0, 0.5, 0, 0.5, 0, 0, 0.5, 0.4992, 0, 0, 0, 1);
  const twins = new Map();
  // The same material without its colour. `cut` is GLSL that leaves holes out.
  const twin = (material) => {
    if (!twins.has(material)) {
      twins.set(material, new THREE.ShaderMaterial({
        uniforms: material.uniforms, defines: material.defines, vertexShader: material.vertexShader, side: THREE.DoubleSide, vertexColors: material.vertexColors,
        fragmentShader: material.userData.cut ?? "void main(){gl_FragColor=vec4(1.);}",
      }));
    }
    return twins.get(material);
  };
  return {
    // Whatever carries `userData.casts` throws a shadow.
    draw(scene, centre) {
      const toSun = shared.toSun.value;
      lamp.position.copy(toSun);
      lamp.lookAt(0, 0, 0);
      // In whole steps of the picture, or the edges would crawl.
      side.setFromMatrixColumn(lamp.matrix, 0);
      up.setFromMatrixColumn(lamp.matrix, 1);
      const cell = (reach * 2) / 2048, a = centre.dot(side), b = centre.dot(up);
      aim.copy(centre).addScaledVector(side, Math.round(a / cell) * cell - a).addScaledVector(up, Math.round(b / cell) * cell - b);
      lamp.position.copy(aim).addScaledVector(toSun, 70);
      lamp.updateMatrixWorld();
      shared.castAt.value.copy(bias).multiply(lamp.projectionMatrix).multiply(lamp.matrixWorldInverse);
      const hidden = [], worn = [], shorn = [];
      const visit = (one, on) => {
        const throws = on || one.userData.casts;
        if (one.isMesh || one.isPoints || one.isLine) {
          if (throws && one.isMesh && one.material.isShaderMaterial && !one.userData.shadowless) {
            worn.push([one, one.material]);
            one.material = twin(one.material);
            // Fur throws the shadow of the body under it: one layer is enough.
            if (one.geometry.attributes.shell && one.geometry.instanceCount > 1) { shorn.push([one.geometry, one.geometry.instanceCount]); one.geometry.instanceCount = 1; }
          } else {
            hidden.push([one, one.layers.mask]);
            one.layers.mask = 0;
          }
        }
        for (const child of one.children) visit(child, throws);
      };
      visit(scene, false);
      renderer.setRenderTarget(casts);
      renderer.render(scene, lamp);
      renderer.setRenderTarget(null);
      for (const [one, count] of shorn.reverse()) one.instanceCount = count;
      for (const [one, material] of worn) one.material = material;
      for (const [one, mask] of hidden) one.layers.mask = mask;
    },
    dispose() {
      for (const one of [land, hills, depthTexture, casts, ...twins.values()]) one.dispose();
    },
  };
}
