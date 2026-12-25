// The campfire: flames, sparks and smoke on one surface that faces the
// camera, and the trodden ground around it. What the fire lights reads
// `fire` (place and strength), see HAZE.
import { NOISE } from "./terrain.js";

export function flames(THREE, shared) {
  const heat = { value: 0.5 }, geometry = new THREE.PlaneGeometry(1, 1);
  geometry.translate(0, 0.5, 0);
  const material = new THREE.ShaderMaterial({
    uniforms: { ...shared, heat }, transparent: true, depthWrite: false, premultipliedAlpha: true, blending: THREE.CustomBlending, blendSrc: 201, blendDst: 205,
    vertexShader: `varying vec2 vU; void main(){vU=vec2(position.x*2.2,position.y*2.6);
      vec3 c=(modelMatrix*vec4(0.,0.,0.,1.)).xyz, x=vec3(viewMatrix[0][0],viewMatrix[1][0],viewMatrix[2][0]);
      gl_Position=projectionMatrix*viewMatrix*vec4(c+x*vU.x+vec3(0.,vU.y,0.),1.);}`,
    fragmentShader: `varying vec2 vU; uniform float time,heat; uniform vec3 skyLight; ${NOISE}
      // One sheet of flame: it narrows upwards, and its tip is torn off.
      float sheet(vec2 p,float seed,float wide,float high){
        float t=time*1.9+seed*7.;
        p.x+=(fbm(vec2(p.x*1.6+seed,p.y*1.7-t))-.5)*(.12+.75*p.y);
        float y=p.y/high, w=wide*(.55+1.1*y-1.5*y*y)*(1.+.3*(vnoise(vec2(seed,t*.8))-.5));
        float torn=fbm(vec2(p.x*5.+seed*3.,p.y*3.2-t*1.7));
        return clamp((1.-abs(p.x)/max(w,.02))*1.25+(torn-.52)*(.9+2.2*y)-smoothstep(.45,1.15,y)*1.1,0.,1.)*smoothstep(-.02,.10,p.y);
      }
      void main(){
        float high=.55+1.05*heat;
        float a=sheet(vU,0.,.40,high), b=sheet(vU+vec2(.13,0.),1.7,.24,high*.74), c=sheet(vU-vec2(.15,0.),3.1,.23,high*.66);
        float f=1.-(1.-a)*(1.-b*.8)*(1.-c*.8);
        vec3 glow=mix(vec3(.85,.07,.006),vec3(1.7,.42,.035),smoothstep(.12,.5,f));
        glow=mix(glow,vec3(2.3,1.25,.32),smoothstep(.45,.95,f*(1.12-.35*vU.y/high)));
        glow=mix(vec3(.25,.22,.9),glow,smoothstep(.0,.13,vU.y+f*.08));
        float alpha=smoothstep(.04,.42,f)*.92; vec3 light=glow*alpha;
        // Halo in the air.
        light+=vec3(1.,.34,.07)*heat*.10*exp(-3.2*dot(vU-vec2(0.,.4),vU-vec2(0.,.4)));
        // Sparks rise, drift and go out.
        for(int i=0;i<14;i++){float n=float(i),k=fract(time*(.28+.2*hash(vec2(n,1.)))+hash(vec2(n,2.)));
          vec2 at=vec2((hash(vec2(n,3.))-.5)*.35+sin(k*6.+n)*.10+(hash(vec2(n,5.))-.5)*k*.9,.25+k*(1.2+.9*heat));
          float d=length((vU-at)*vec2(1.,.75)); light+=vec3(2.6,.95,.2)*smoothstep(.016,.004,d)*(1.-k)*step(hash(vec2(n,7.)),.35+heat*.6);}
        // Thin smoke above.
        vec2 q=vU; q.x+=(fbm(vec2(q.x*.8,q.y*1.1-time*.55))-.5)*1.1*q.y*.5;
        float s=smoothstep(.45,.0,abs(q.x))*smoothstep(high*.55,high*1.1,q.y)*smoothstep(2.55,1.5,q.y)*smoothstep(.42,.75,fbm(vec2(q.x*2.6,q.y*2.-time*.9)))*.30*(1.-alpha);
        gl_FragColor=vec4(light+skyLight*.8*s,alpha+s);
        #include <colorspace_fragment>
      }`,
  });
  const mesh = new THREE.Mesh(geometry, material);
  mesh.frustumCulled = false;
  mesh.renderOrder = 4;
  mesh.userData.shadowless = true;
  return { mesh, heat };
}

// The way to the fire: worn earth with stones in it, wide and black with ash
// where the fire burns.
export function trodden(THREE, field, shared, light, sheets, line, middle) {
  const at = [], side = [], index = [], n = line.length - 1;
  line.forEach(({ p }, i) => {
    const a = line[Math.max(0, i - 1)].p, b = line[Math.min(n, i + 1)].p, l = Math.hypot(b.x - a.x, b.z - a.z) || 1, d = Math.hypot(p.x - middle.x, p.z - middle.z);
    const w = 0.7 + 1.5 * Math.exp(-d * d / 2.6);
    for (let k = -2; k <= 2; k++) {
      const x = p.x - (k / 2 * w * (b.z - a.z)) / l, z = p.z + (k / 2 * w * (b.x - a.x)) / l;
      at.push(x, field.heightAt(x, z) + 0.045, z);
      side.push(k / 2, Math.min(1, i / 8, (n - i) / 8));
      if (i && k > -2) { const c = i * 5 + k + 2; index.push(c - 6, c - 5, c, c - 6, c, c - 1); }
    }
  });
  const geometry = new THREE.BufferGeometry();
  geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(at), 3));
  geometry.setAttribute("side", new THREE.BufferAttribute(new Float32Array(side), 2));
  geometry.setIndex(index);
  const mesh = new THREE.Mesh(geometry, new THREE.ShaderMaterial({
    uniforms: { ...shared, middle: { value: middle }, rockMap: sheets.rock, turfMap: sheets.turf }, transparent: true, depthWrite: false, side: THREE.DoubleSide, polygonOffset: true, polygonOffsetFactor: -4, polygonOffsetUnits: -8,
    vertexShader: `attribute vec2 side; varying vec2 vS; varying vec3 vW; void main(){vS=side;vec4 w=modelMatrix*vec4(position,1.);vW=w.xyz;gl_Position=projectionMatrix*viewMatrix*w;}`,
    fragmentShader: `varying vec2 vS; varying vec3 vW; uniform float time; uniform vec3 trail,rockDark,middle; uniform sampler2D rockMap,turfMap; ${NOISE} ${light}
      void main(){
        vec4 pebble=texture2D(rockMap,vW.xz*.62), earth=texture2D(turfMap,vW.xz*.5);
        float ragged=(vnoise(vW.xz*2.3)-.5)*.55+(vnoise(vW.xz*8.)-.5)*.35+(earth.b-.5)*.3, s=max(abs(vS.x),1.-vS.y);
        float bare=smoothstep(.98,.42,s+ragged), worn=smoothstep(.6,.0,s+ragged*.4), d=length(vW.xz-middle.xz)+ragged*.35;
        vec3 soil=trail*mix(vec3(.62,.55,.47),vec3(.95,.9,.84),worn)*(.55+.75*earth.b);
        soil=mix(soil,mix(rockDark,trail,.5+.5*pebble.a),smoothstep(.55,.70,pebble.b)*.7*(1.-.5*worn));
        // Soot under the fire, pale ash in its middle.
        float soot=smoothstep(1.15,.45,d), ash=smoothstep(.5,.15,d);
        soil=mix(soil,vec3(.022,.018,.016)*(.6+.8*earth.b),soot*.88); soil=mix(soil,vec3(.26,.24,.23)*(.5+.8*earth.r),ash*.55);
        vec3 N=normalize(vec3((.5-earth.r)*2.2+(.5-pebble.r)*1.6,1.,(.5-earth.g)*2.2+(.5-pebble.g)*1.6));
        vec3 c=soil*(sunColour*max(dot(N,toSun),0.)*groundSun(vW)*castOn(vW+N*.02)+skyLight*.62*(1.-.25*worn)+fireOn(vW,N));
        c+=vec3(1.6,.22,.02)*fire.w*smoothstep(.42,.1,d)*smoothstep(.45,.75,vnoise(vW.xz*21.+time*.12))*(.7+.3*sin(time*3.+vW.x*30.));
        gl_FragColor=vec4(withHaze(c,vW,cameraPosition),max(bare,soot)*.92);
        #include <colorspace_fragment>
      }`,
  }));
  return mesh;
}
