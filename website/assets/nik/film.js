// The camera's film. The mountains are drawn in light as it is measured, far
// brighter in the sun than a screen can show; here that becomes a picture:
// corners darken, bright things glow, light falls in rays past the ridges, what
// is far behind Nik goes soft, and the whole is developed for the screen.

const FULL = "varying vec2 vUv; void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,1.,1.);}";

// How far away a pixel is, from the depth that was drawn.
const DEPTH = `uniform highp sampler2D depth; uniform vec2 range,lens;
float away(vec2 uv){float d=texture2D(depth,uv).r;return range.x*range.y/(range.y-d*(range.y-range.x));}`;
// Always from the middle of a pixel of the depth: between two of them it jumps.
const POINT = `vec3 at(vec2 uv){uv=(floor(uv/texel+.25)+.5)*texel;float z=away(uv);return vec3((uv*2.-1.)*lens*z,-z);}`;

const SHADE = `varying vec2 vUv; uniform vec2 texel; ${DEPTH}${POINT}
void main(){
  vec3 p=at(vUv); if(-p.z>90.){gl_FragColor=vec4(1.);return;}
  vec3 r=at(vUv+vec2(texel.x,0.))-p,l=p-at(vUv-vec2(texel.x,0.)),u=at(vUv+vec2(0.,texel.y))-p,d=p-at(vUv-vec2(0.,texel.y));
  vec3 n=normalize(cross(abs(r.z)<abs(l.z)?r:l,abs(u.z)<abs(d.z)?u:d));
  float turn=6.2832*(mod(floor(gl_FragCoord.x),4.)*4.+mod(floor(gl_FragCoord.y)*7.+floor(gl_FragCoord.x)*2.,4.))/16.,reach=mix(.55,2.2,smoothstep(8.,60.,-p.z)),shut=0.;
  vec2 wide=reach/(lens*-p.z)*.5;
  for(int i=0;i<10;i++){float k=(float(i)+.5)/10.,a=turn+float(i)*2.39996;
    vec3 v=at(vUv+vec2(cos(a),sin(a))*wide*k)-p;float q=dot(v,v);
    shut+=max(dot(v,n)-.03-.006*-p.z,0.)/(q+.02)*smoothstep(reach*reach*1.6,0.,q)*reach;}
  gl_FragColor=vec4(vec3(clamp(1.-shut*.17,0.,1.)),1.);}`;

// Halves a picture without letting single bright dots flicker.
const DOWN = `varying vec2 vUv; uniform sampler2D from; uniform vec2 texel; uniform float first;
vec3 get(vec2 o){vec3 c=min(texture2D(from,vUv+o*texel).rgb,vec3(24.));return first>.5?c/(1.+dot(c,vec3(.25,.6,.15))):c;}
void main(){vec3 c=get(vec2(0.))*.25+(get(vec2(-1.,-1.))+get(vec2(1.,-1.))+get(vec2(-1.,1.))+get(vec2(1.,1.)))*.125
  +(get(vec2(-2.,0.))+get(vec2(2.,0.))+get(vec2(0.,-2.))+get(vec2(0.,2.)))*.0625;
  if(first>.5)c/=max(1.-dot(c,vec3(.25,.6,.15)),.04);
  gl_FragColor=vec4(c,1.);}`;
const UP = `varying vec2 vUv; uniform sampler2D from; uniform vec2 texel;
void main(){vec3 c=vec3(0.);for(int x=-1;x<2;x++)for(int y=-1;y<2;y++)c+=texture2D(from,vUv+vec2(x,y)*texel).rgb*(x==0?2.:1.)*(y==0?2.:1.);
  gl_FragColor=vec4(c/16.,.62);}`;

const RAYS = `varying vec2 vUv; uniform sampler2D from; uniform highp sampler2D depth; uniform vec2 sun;
void main(){vec2 go=(sun-vUv)/28.,uv=vUv+go*fract(52.9829*fract(dot(floor(gl_FragCoord.xy),vec2(.06711,.00584))));vec3 c=vec3(0.);float w=1.;
  for(int i=0;i<28;i++){uv+=go;if(uv.x>0.&&uv.x<1.&&uv.y>0.&&uv.y<1.)c+=min(texture2D(from,uv).rgb,vec3(6.))*step(.99999,texture2D(depth,uv).r)*w;w*=.95;}
  gl_FragColor=vec4(c/28.,1.);}`;

// What lies out of focus, at half the size; how soft it is stands in alpha.
const SOFT = `varying vec2 vUv; uniform sampler2D from; uniform vec2 texel; uniform float focus,open; ${DEPTH}
float ring(vec2 uv){float z=away(uv);return clamp(open*(z-focus)/(z*focus),-3.,11.);}
void main(){float own=ring(vUv),wide=max(abs(own),1.),all=1.;vec3 c=min(texture2D(from,vUv).rgb,vec3(12.));
  for(int i=1;i<24;i++){float k=sqrt(float(i)/24.)*max(wide,2.),a=float(i)*2.39996;vec2 uv=vUv+vec2(cos(a),sin(a))*k*texel;
    float r=ring(uv),w=smoothstep(k-1.5,k+.5,r>own?min(abs(r),wide*1.2):abs(r));c+=min(texture2D(from,uv).rgb,vec3(12.))*w;all+=w;}
  gl_FragColor=vec4(c/all,smoothstep(.6,2.2,abs(own)));}`;

const PRINT = `varying vec2 vUv; uniform sampler2D from,soft,glow,rays,shut; uniform vec2 texel; uniform float rich,ray,exposure,night,time; uniform vec3 sunTint;
vec3 film(vec3 c){c=mat3(.59719,.07600,.02840,.35458,.90834,.13383,.04823,.01566,.83777)*c;
  c=(c*(c+.0245786)-.000090537)/(c*(.983729*c+.4329510)+.238081);
  return clamp(mat3(1.60475,-.10208,-.00327,-.53108,1.10813,-.07276,-.07367,-.00605,1.07602)*c,0.,1.);}
void main(){
  vec3 c=texture2D(from,vUv).rgb;
  if(rich>.5){vec4 s=texture2D(soft,vUv);c=mix(c,s.rgb,s.a);
    vec2 t=texel*2.;float a=texture2D(shut,vUv+t*vec2(-1.,-1.)).r+texture2D(shut,vUv+t*vec2(1.,-1.)).r+texture2D(shut,vUv+t*vec2(1.,1.)).r+texture2D(shut,vUv+t*vec2(-1.,1.)).r;
    a*=.25;c*=mix(vec3(a),vec3(1.),vec3(a)*vec3(.10,.05,.0)+vec3(.05,.0,.0));}
  c=mix(c,texture2D(glow,vUv).rgb,.075+.05*night);
  c+=texture2D(rays,vUv).rgb*sunTint*ray;
  vec2 v=vUv-.5;c*=1.-dot(v,v)*.62;
  c=film(c*exposure);
  // Shadows a little cooler, lights a little warmer.
  float y=dot(c,vec3(.2126,.7152,.0722));
  c=mix(vec3(y),c,1.1);c+=mix(vec3(-.006,.0,.012),vec3(.014,.004,-.016),smoothstep(.05,.75,y))*(1.-night);
  c=max(c,0.);c=mix(c*12.92,1.055*pow(c,vec3(1./2.4))-.055,step(.0031308,c));
  gl_FragColor=vec4(c+(fract(sin(dot(gl_FragCoord.xy+fract(time)*61.,vec2(12.9898,78.233)))*43758.547)-.5)*.018,1.);}`;

export function film(THREE, renderer, shared) {
  const { gl, able } = { gl: renderer.getContext(), able: renderer.extensions.has("EXT_color_buffer_float") || renderer.extensions.has("EXT_color_buffer_half_float") };
  const sheet = (options = {}) => new THREE.WebGLRenderTarget(4, 4, { type: able ? THREE.HalfFloatType : THREE.UnsignedByteType, depthBuffer: false, ...options });
  const main = sheet({ depthBuffer: true, samples: Math.min(4, gl.getParameter(gl.MAX_SAMPLES)), depthTexture: new THREE.DepthTexture(4, 4, THREE.UnsignedIntType) });
  const levels = Array.from({ length: 6 }, () => sheet()), soft = sheet(), rays = sheet(), shut = sheet({ type: THREE.UnsignedByteType });
  const range = { value: new THREE.Vector2() }, lens = { value: new THREE.Vector2() }, depth = { value: main.depthTexture };
  const own = (fragmentShader, uniforms, more) => new THREE.ShaderMaterial({ vertexShader: FULL, fragmentShader, uniforms, depthTest: false, depthWrite: false, ...more });
  const texel = () => ({ value: new THREE.Vector2() }), from = (one) => ({ value: one?.texture ?? null });
  const shade = own(SHADE, { depth, range, lens, texel: texel() });
  const down = own(DOWN, { from: from(), texel: texel(), first: { value: 0 } });
  const up = own(UP, { from: from(), texel: texel() }, { transparent: true });
  const beam = own(RAYS, { from: from(levels[1]), depth, sun: { value: new THREE.Vector2() } });
  const blur = own(SOFT, { from: from(levels[0]), depth, range, lens, texel: texel(), focus: { value: 7 }, open: { value: 0 } });
  const print = own(PRINT, {
    from: from(main), soft: from(soft), glow: from(levels[0]), rays: from(rays), shut: from(shut), texel: texel(), rich: { value: 1 }, ray: { value: 0 },
    exposure: { value: 1 }, night: shared.stars, time: shared.time, sunTint: shared.sunColour,
  });
  const plate = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), print), stage = new THREE.Scene(), eye = new THREE.PerspectiveCamera();
  plate.frustumCulled = false;
  stage.add(plate);
  const pass = (material, target) => {
    plate.material = material;
    renderer.setRenderTarget(target);
    renderer.render(stage, eye);
  };
  const spot = new THREE.Vector3(), ahead = new THREE.Vector3();
  let high = 4;
  // Copies of the first half-size picture, one for the soft parts and one for
  // the glow, because the glow is gathered back into it.
  const half = sheet();
  blur.uniforms.from.value = half.texture;
  return {
    target: main, exposure: print.uniforms.exposure, rich: true,
    size(w, h) {
      high = h;
      main.setSize(w, h);
      print.uniforms.texel.value.set(1 / w, 1 / h);
      const at = (k) => [Math.max(2, Math.round(w / k)), Math.max(2, Math.round(h / k))];
      for (const one of [half, soft, shut]) one.setSize(...at(2));
      shade.uniforms.texel.value.set(1 / w, 1 / h);
      blur.uniforms.texel.value.set(2 / w, 2 / h);
      rays.setSize(...at(4));
      levels.forEach((one, i) => one.setSize(...at(2 ** (i + 1))));
    },
    take(scene, camera, focus) {
      renderer.setRenderTarget(main);
      renderer.render(scene, camera);
      range.value.set(camera.near, camera.far);
      const t = Math.tan((camera.fov * Math.PI) / 360);
      lens.value.set(t * camera.aspect, t);
      const { rich } = this;
      print.uniforms.rich.value = rich ? 1 : 0;
      const shrink = (one, to, first) => {
        down.uniforms.from.value = one.texture;
        down.uniforms.texel.value.set(1 / one.width, 1 / one.height);
        down.uniforms.first.value = first;
        pass(down, to);
      };
      shrink(main, rich ? half : levels[0], 1);
      if (rich) {
        pass(shade, shut);
        blur.uniforms.focus.value = focus;
        blur.uniforms.open.value = high * 0.013;
        pass(blur, soft);
        shrink(half, levels[1], 0);
      } else shrink(levels[0], levels[1], 0);
      for (let i = 2; i < levels.length; i++) shrink(levels[i - 1], levels[i], 0);
      // Rays, while the sun stands before the camera.
      camera.getWorldDirection(ahead);
      const facing = ahead.dot(shared.toSun.value);
      print.uniforms.ray.value = 0.15 * Math.max(0, Math.min(1, facing * 2.2 - 0.5)) * (1 - 0.7 * shared.stars.value);
      if (print.uniforms.ray.value > 0) {
        spot.copy(camera.position).addScaledVector(shared.toSun.value, 100).project(camera);
        beam.uniforms.sun.value.set(spot.x * 0.5 + 0.5, spot.y * 0.5 + 0.5);
        pass(beam, rays);
      }
      renderer.autoClear = false;
      for (let i = levels.length - 1; i > 0; i--) {
        up.uniforms.from.value = levels[i].texture;
        up.uniforms.texel.value.set(1 / levels[i].width, 1 / levels[i].height);
        if (i === 1 && rich) { renderer.autoClear = true; shrink(half, levels[0], 0); renderer.autoClear = false; }
        pass(up, levels[i - 1]);
      }
      renderer.autoClear = true;
      pass(print, null);
    },
    dispose() {
      for (const one of [main, half, soft, rays, shut, ...levels]) one.dispose();
      main.depthTexture.dispose();
      for (const one of [shade, down, up, beam, blur, print]) one.dispose();
      plate.geometry.dispose();
    },
  };
}
