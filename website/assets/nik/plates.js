// The room. Its light was traced beforehand, one picture for each source of
// light; here the pictures lie on the real shapes of the room and are added
// with strengths that change, so the fire really lights it.
import { NOISE, PLACE } from "./light.js";

// Where the pictures were taken from, and the metre they are measured in.
const FROM = [0.29, 1.434, 6.844], LEAN = 0.005825, METRE = 1.4, SCALE = { rest: 5, fire: 10, tree: 16 };

const LOOK = `
uniform sampler2D lut;
vec3 tone(vec3 c){vec3 x=clamp((log2(max(c,vec3(1e-6)))+10.)/16.,0.,1.)*31.;float b=floor(x.b),f=x.b-b;
  vec2 a=vec2((x.r+.5)/1024.,(x.g+.5)/32.);return mix(texture2D(lut,a+vec2(b/32.,0.)).rgb,texture2D(lut,a+vec2(min(b+1.,31.)/32.,0.)).rgb,f);}`;

export async function plates(THREE, shared, balls) {
  const url = (name) => new URL("./room/" + name, import.meta.url);
  const picture = async (name, mips = true) => {
    const blob = await (await fetch(url(name))).blob();
    const t = new THREE.CanvasTexture(await createImageBitmap(blob, { colorSpaceConversion: "none", premultiplyAlpha: "none", imageOrientation: "flipY" }));
    t.flipY = false; t.generateMipmaps = mips; t.minFilter = mips ? THREE.LinearMipmapLinearFilter : THREE.LinearFilter;
    t.anisotropy = mips ? 4 : 1;
    return t;
  };
  const depth = fetch(url("depth.bin.gz")).then((a) => new Response(a.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());
  const [list, bytes, lut, sheet] = await Promise.all([fetch(url("plates.json")).then((a) => a.json()), depth, picture("lut.png", false), picture("flame.webp", false)]);
  const group = new THREE.Group(), deep = new Uint16Array(bytes), heat = { value: 1 }, table = { value: lut };
  let start = 0;
  const made = list.map(async (p, order) => {
    const from = start; start += p.w * p.h;
    const files = await Promise.all([...p.groups, ...(p.alpha ? ["alpha"] : [])].map((g) => picture(`${p.name}_${g}.webp`)));
    const uniforms = { ...shared, heat, lut: table, balls: { value: balls }, rect: { value: new THREE.Vector4(...p.tan) } };
    p.groups.forEach((g, i) => (uniforms[g + "Map"] = { value: files[i] }));
    if (p.alpha) uniforms.alphaMap = { value: files.at(-1) };
    const g = new THREE.BufferGeometry(), at = new Float32Array(p.w * p.h * 3), index = [], [x0, x1, y0, y1] = p.tan;
    for (let j = 0, i = 0; j < p.h; j++) for (let k = 0; k < p.w; k++, i++) {
      // The outermost points lie on the picture's edge.
      const x = x0 + (x1 - x0) * k / (p.w - 1), y = y1 + (y0 - y1) * j / (p.h - 1), z = 65535 / deep[from + i] * METRE;
      at[i * 3] = FROM[0] + x * z; at[i * 3 + 1] = FROM[1] + (y - LEAN) * z; at[i * 3 + 2] = FROM[2] - (1 + y * LEAN) * z;
      if (j && k) index.push(i, i - p.w - 1, i - 1, i, i - p.w, i - p.w - 1);
    }
    g.setAttribute("position", new THREE.BufferAttribute(at, 3));
    g.setIndex(new THREE.BufferAttribute(new Uint32Array(index), 1));
    const lit = p.groups.length > 1;
    const m = new THREE.Mesh(g, new THREE.ShaderMaterial({
      uniforms, side: THREE.DoubleSide, depthWrite: p.name === "shell" || p.name === "front", blending: THREE.CustomBlending, blendSrc: 201, blendDst: 205, premultipliedAlpha: true,
      vertexShader: "varying vec3 vW; void main(){vW=position; gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);}",
      fragmentShader: `varying vec3 vW; uniform vec4 rect,balls[4]; uniform float time,heat; uniform sampler2D restMap${lit ? ",fireMap,treeMap" : ""}${p.alpha ? ",alphaMap" : ""}; ${NOISE} ${LOOK}
        vec3 lin(sampler2D s,vec2 u,float k){vec3 c=texture2D(s,u).rgb;return c*c*k;}
        vec3 soft(sampler2D s,vec2 u,float k,float l){vec3 c=texture2D(s,u,l).rgb;return c*c*k;}
        void main(){
          vec3 d=vW-vec3(${FROM}); float z=-d.z+d.y*-${LEAN}; vec2 q=vec2(d.x,d.y-d.z*-${LEAN})/z, b=(q-rect.xz)/(rect.yw-rect.xz);
          float a=1.; ${p.alpha ? "a=texture2D(alphaMap,b).r; if(a<.02) discard;" : ""}
          ${p.name === "shell" || p.name === "front" ? "vec2 edge=min(b,1.-b); a*=smoothstep(0.,.05,min(edge.x,edge.y)); if(a<.01) discard;" : ""}
          vec3 rest=lin(restMap,b,5.), c=rest;
          ${lit ? `
          // The three take light from the floor and the wall behind them.
          float occ=1.,warm=1.; vec3 to=vec3(${PLACE.fire})-vW; float far=length(to); to/=far; vec3 N=vW.y<.12?vec3(0.,1.,0.):vec3(0.,0.,1.);
          for(int i=0;i<4;i++){vec4 e=balls[i]; vec3 o=e.xyz-vW; float d2=dot(o,o),r2=e.w*e.w; if(d2>30.) continue; float l=sqrt(d2);
            if(vW.y<.5) occ*=1.-clamp(max(dot(N,o/l)+.12,0.)*r2/max(d2,r2*.6)*1.05,0.,.88);
            float s=dot(o,to); if(s>0.&&s<far){float p=sqrt(max(d2-s*s,0.)); warm*=mix(1.,smoothstep(-.30,.36,(p-e.w)/(.25+s*.5)),.85);}}
          float cell=hash(floor(b*vec2(80.,62.))), tw=.62+.62*smoothstep(-.6,1.,sin(time*(1.1+cell*1.7)+cell*40.));
          vec3 tr=lin(treeMap,b,16.); float hot=smoothstep(.6,2.5,max(tr.r,tr.g));
          c=rest*occ+lin(fireMap,b,10.)*vec3(1.,.90,.74)*heat*warm*mix(1.,occ,.4)+tr*mix(mix(1.,occ,.6),tw,hot);
          c+=(soft(treeMap,b,16.,4.)*.05+soft(treeMap,b,16.,5.5)*.06)*vec3(1.,.8,.55);
          vec2 h=(vW.xy-vec2(${PLACE.fire[0]},.45)); c+=vec3(1.,.36,.09)*.06*heat*exp(-dot(h,h)*.8)*step(vW.z,.2);` : ""}
          gl_FragColor=vec4(tone(c)*a,a);
        }`,
    }));
    m.renderOrder = -20 + order * 2 + (p.name === "wide" ? -10 : 0); m.frustumCulled = false;
    group.add(m);
  });
  await Promise.all(made);

  // Snow between the window and the wood.
  const many = 900, snow = new THREE.BufferGeometry(), spread = new Float32Array(many * 3).map(() => Math.random());
  snow.setAttribute("position", new THREE.BufferAttribute(spread, 3));
  const outside = list.findIndex((p) => p.name === "outside"), glow = { blending: THREE.CustomBlending, blendSrc: 201, blendDst: 205, premultipliedAlpha: true, depthWrite: false };
  const flakes = new THREE.Points(snow, new THREE.ShaderMaterial({
    uniforms: shared, ...glow,
    vertexShader: `uniform float time,tall; varying float vA; void main(){vec3 p=position; float s=.55+.6*fract(p.x*91.); p.y=fract(p.y-time*.075*s); p.x+=.035*sin(time*.5*s+p.z*40.)-.02;
      vec3 w=vec3(-3.4+8.*p.x,-.2+6.*p.y,-8.5+6.*p.z); vA=smoothstep(0.,.08,p.y)*smoothstep(1.,.92,p.y)*(.5+.4*p.z);
      gl_Position=projectionMatrix*viewMatrix*vec4(w,1.); gl_PointSize=(.03+.045*fract(p.z*57.))*tall*projectionMatrix[1][1]/gl_Position.w;}`,
    fragmentShader: "varying float vA; void main(){float r=length(gl_PointCoord-.5)*2.,a=smoothstep(1.,.2,r)*vA; gl_FragColor=vec4(vec3(.80,.86,.97)*a,a);}",
  }));
  flakes.frustumCulled = false; flakes.renderOrder = -20 + outside * 2 + 1;
  group.add(flakes);

  // The flames: glowing gas, worked out beforehand, one picture flowing into the next.
  const flames = new THREE.Mesh(new THREE.PlaneGeometry(1.27, 1.29), new THREE.ShaderMaterial({
    uniforms: { ...shared, heat, sheet: { value: sheet } }, ...glow, depthTest: false,
    vertexShader: "varying vec2 vU; uniform float heat; void main(){vU=uv; vec3 p=position; p.y=(p.y+.645)*(.72+.34*heat)-.645; gl_Position=projectionMatrix*modelViewMatrix*vec4(p,1.);}",
    fragmentShader: `varying vec2 vU; uniform float time,heat; uniform sampler2D sheet; ${NOISE}
      vec3 cell(float n,vec2 e){n=mod(n,40.);vec2 q=vec2(mod(n,8.),floor(n/8.));vec3 c=texture2D(sheet,vec2((q.x+e.x)/8.,1.-(q.y+1.-e.y)/5.)).rgb;return c*c*16.;}
      void main(){vec2 e=clamp(vU,.004,.996); float f=time*20.,k=floor(f); vec3 g=mix(cell(k,e),cell(k+1.,e),f-k); float hot=1.-exp(-dot(g,vec3(.5,.35,.15))*.36*(.7+.4*heat));
        vec3 c=vec3(pow(smoothstep(0.,.62,hot),.9),pow(smoothstep(.0,.98,hot),1.25)*.90,pow(smoothstep(.15,1.05,hot),1.7)*.66);
        for(int i=0;i<9;i++){float n=float(i),T=2.2+1.6*hash(vec2(n,1.)),p=fract(time/T+hash(vec2(n,2.))),id=floor(time/T+hash(vec2(n,2.)));vec2 o=vec2(.5+(hash(vec2(id,n))-.5)*.45+sin(p*9.+n)*.04*p,.25+p*.62); c+=vec3(1.,.5,.15)*smoothstep(.009,.002,length(vU-o))*(1.-p)*smoothstep(0.,.1,p);}
        gl_FragColor=vec4(c,smoothstep(.1,.8,hot)*.8);}`,
  }));
  flames.position.set(-2.165, 0.595, -1.64); flames.renderOrder = -20 + list.length * 2; flames.frustumCulled = false;
  group.add(flames);
  return { group, heat };
}
