// The whole page is one place. A single fixed canvas draws it behind the text, in page coordinates,
// so scrolling moves through it: late sun on the dunes, down through the dig and the cut rock,
// out to a river delta at dusk, then the sea at first light and the shore.
// One renderer draws the scene and the stone. Wind runs one way, left to right, everywhere.
import {
  WebGLRenderer, Scene, OrthographicCamera, Mesh, BufferGeometry, Float32BufferAttribute, ShaderMaterial,
  WebGLRenderTarget, CanvasTexture, DataTexture, RGBAFormat, RepeatWrapping, LinearFilter,
  LinearMipmapLinearFilter, Vector2, Vector3, Vector4,
} from 'three';
import { deltaTree, drawDelta, SEA } from './delta.js';

const reduce = matchMedia('(prefers-reduced-motion: reduce)');

// Text contrast is guaranteed in the shader: behind light text the backdrop is held at or below
// LMAX, behind dark text at or above LMIN (relative luminance). The values leave a margin over
// what 4.5:1 needs for the dimmest text colour in each kind of zone (see style.css).
const LMAX = 0.072, LMIN = 0.43;

// every element whose text sits on the scene
const TEXT = 'h1,h2,h3,p,dt,dd,figcaption,.steps li,.limits li,.registers pre,.bar,.legend,.top .mark,.top nav a,.tag,.dial,#scripts';

function noise(size = 256) {
  let s = 99;
  const r = () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296);
  const grid = (n) => {
    const g = Float32Array.from({ length: n * n }, r);
    return (x, y) => {
      const x0 = Math.floor(x), y0 = Math.floor(y), fx = x - x0, fy = y - y0;
      const sx = fx * fx * (3 - 2 * fx), sy = fy * fy * (3 - 2 * fy);
      const at = (a, b) => g[(b % n) * n + (a % n)];
      const a = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * sx;
      const b = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * sx;
      return a + (b - a) * sy;
    };
  };
  const a = grid(8), b = grid(16), c = grid(32), d4 = grid(64);
  const d = new Uint8Array(size * size * 4);
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      const u = x / size, v = y / size, i = (y * size + x) * 4;
      d[i] = 255 * (a(u * 8, v * 8) * 0.5 + b(u * 16, v * 16) * 0.3 + c(u * 32, v * 32) * 0.2);
      d[i + 1] = 255 * (c(u * 32 + 7, v * 32 + 3) * 0.6 + d4(u * 64, v * 64) * 0.4);
      d[i + 2] = 255 * r();
      d[i + 3] = 255;
    }
  const t = new DataTexture(d, size, size, RGBAFormat);
  t.wrapS = t.wrapT = RepeatWrapping;
  t.minFilter = LinearMipmapLinearFilter;
  t.magFilter = LinearFilter;
  t.generateMipmaps = true;
  t.needsUpdate = true;
  return t;
}

const COMMON = /* glsl */ `
uniform sampler2D uNoise; uniform sampler2D uMask; uniform vec3 uMaskS;
uniform vec2 uView; uniform float uFS; uniform float uScroll; uniform float uTime; uniform float uWind;
uniform vec4 uHero; uniform vec4 uZ; uniform vec4 uZ2;
vec3 S2L(vec3 c){ return pow(c, vec3(2.2)); }
float nz(vec2 p){ return texture2D(uNoise, p).r; }
float nz2(vec2 p){ return texture2D(uNoise, p).g; }
float fbm(vec2 p){
  float s = 0.0, a = 0.5;
  for (int i = 0; i < 3; i++){ s += a*texture2D(uNoise, p).r; p = mat2(1.6,1.2,-1.2,1.6)*p + 0.37; a *= 0.5; }
  return s/0.875;
}
float h12(vec2 p){ p = fract(p*vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x*p.y); }
// smooth value noise computed in the shader, for long gentle curves (texture noise steps at this scale)
float vn(vec2 p){
  vec2 i = floor(p), f = fract(p); f = f*f*(3.0 - 2.0*f);
  return mix(mix(h12(i), h12(i + vec2(1.0, 0.0)), f.x), mix(h12(i + vec2(0.0, 1.0)), h12(i + vec2(1.0, 1.0)), f.x), f.y);
}
float vf(vec2 p){ return 0.6*vn(p) + 0.3*vn(p*2.03 + 7.1) + 0.1*vn(p*4.1 + 3.3); }
vec2 pagePos(){ vec2 sc = gl_FragCoord.xy/uFS; return vec2(sc.x, uScroll + uView.y - sc.y); }
vec3 maskAt(vec2 p){ return texture2D(uMask, p/uMaskS.x/uMaskS.yz).rgb; }
// boundaries between the places, each a little uneven
float digLine(float x){ return uZ.x - 6.0 + 30.0*(vf(vec2(x/170.0, 0.13)) - 0.5); }
float rockLine(float x){ return uZ.y - 24.0 + 70.0*(vf(vec2(x/150.0, 0.71)) - 0.5); }
float lipLine(float x){
  float teeth = abs(fract(x/57.0 + 1.5*vn(vec2(x/90.0, 0.4))) - 0.5);
  return uZ.z + 26.0 + 80.0*(vf(vec2(x/140.0, 0.29)) - 0.5) + 22.0*teeth;
}
float coastLine(float x){ return uZ.w + 36.0*(vf(vec2(x/90.0, 0.55)) - 0.5); }
float shoreLine(float x){ return uZ2.y - 46.0 + 12.0*sin(x/190.0 + uTime*0.45) + 20.0*(vf(vec2(x/80.0, 0.8)) - 0.5); }
`;

const backFrag = /* glsl */ `
${COMMON}
uniform vec4 uFig; uniform vec4 uDeltaBox; uniform sampler2D uDelta; uniform vec2 uLum;

// a dune's profile: a long gentle rise on the windward (left) side, a steep fall on the lee
float prof(float u){
  float f = fract(u);
  return f < 0.72 ? pow(max(sin(f/0.72*1.5708), 0.0), 1.5) : pow(max(cos((f - 0.72)/0.28*1.5708), 0.0), 0.85);
}

vec3 hero(vec2 p){
  float hz = uHero.x, sy = uScroll;
  float t = clamp(p.y/max(hz, 1.0), 0.0, 1.2);
  vec3 sky = mix(S2L(vec3(0.9, 0.69, 0.53)), S2L(vec3(0.94, 0.76, 0.55)), smoothstep(0.0, 0.55, t));
  sky = mix(sky, S2L(vec3(0.98, 0.87, 0.67)), smoothstep(0.5, 1.0, t));
  // high streaks of cloud, drawn out by the wind
  float cl = fbm(vec2((p.x - uWind*0.08)/1600.0, p.y/260.0));
  sky = mix(sky, sky*vec3(1.08, 1.02, 0.94), smoothstep(0.5, 0.78, cl)*0.55*(1.0 - smoothstep(0.6, 1.0, t)));
  sky *= 1.0 - 0.08*smoothstep(0.55, 0.3, cl)*(1.0 - t);
  // a low sun, lagging a little behind the scroll so it feels far away
  vec2 sp = vec2(uHero.y, uHero.z + sy*0.3);
  float d = length((p - sp)*vec2(1.0, 1.25));
  sky += S2L(vec3(1.0, 0.86, 0.6))*(0.5*exp(-d/220.0) + 0.22*exp(-d/650.0));
  sky = mix(sky, S2L(vec3(1.0, 0.96, 0.86)), smoothstep(30.0, 26.0, d));
  vec3 col = sky;
  float W = max(0.55, uView.x/1440.0);
  for (int i = 0; i < 5; i++){
    float fi = float(i);
    float k = 0.6 + 0.1*fi;
    float base = hz - (4.0 - fi)*36.0 - (i == 0 ? 30.0 : 0.0) + sy*(1.0 - k);
    float lam = (980.0 - fi*120.0)*W;
    float amp = (i == 4 ? 46.0 : 70.0 - fi*4.0)*W;
    float warp = 0.5*vf(vec2(p.x/420.0, fi*3.7));
    float a2 = (i == 4) ? mix(0.15, 1.0, smoothstep(80.0, 420.0, abs(p.x - uHero.w))) : 1.0;
    float c0 = base - amp*a2*(0.7*prof(p.x/lam + warp + fi*0.31) + 0.3*prof(p.x/(lam*0.41) + fi*0.73));
    float c1 = base - amp*a2*(0.7*prof((p.x + 3.0)/lam + warp + fi*0.31) + 0.3*prof((p.x + 3.0)/(lam*0.41) + fi*0.73));
    float slope = (c1 - c0)/3.0;
    float haze = (4.0 - fi)*0.16;
    float aa = 1.2/uFS;
    float cov = smoothstep(c0 - aa, c0 + aa, p.y);
    if (cov > 0.0){
      float dd = max(p.y - c0, 0.0);
      // near the crest the light depends on which way the slope faces; further down the face evens out
      // each face is brightest at its crest and deepens towards its foot; just under a lee crest, a little shadow
      float fm = fract(p.x/lam + warp + fi*0.31);
      float lee = smoothstep(0.72, 0.76, fm)*(1.0 - smoothstep(0.93, 1.0, fm))*exp(-dd/16.0)*(i == 4 ? 0.0 : 1.0);
      float lit = mix(0.48, 0.92, exp(-dd/(50.0 + 22.0*fi))) + 0.14*(vn(vec2(p.x/340.0, fi*5.0 + dd/160.0)) - 0.5);
      lit = mix(lit, 0.1, lee*0.7);
      vec3 litC = S2L(vec3(0.96, 0.78, 0.54)), midC = S2L(vec3(0.88, 0.66, 0.42)), shC = S2L(vec3(0.7, 0.44, 0.27));
      vec3 dc = mix(shC, litC, smoothstep(0.15, 0.85, lit));
      dc = mix(dc, midC, 0.3*smoothstep(0.0, 200.0, dd));
      // a bright edge where the sun grazes the crest
      dc += S2L(vec3(1.0, 0.85, 0.6))*0.35*exp(-dd/3.0)*clamp(0.55 - slope*2.2, 0.0, 1.0);
      if (i == 4){
        // the near ground: ripples crowd together towards the horizon, and drift with the wind
        float g = max(p.y - hz + 30.0, 1.0);
        float ph = 9.0*log(1.0 + g/14.0) + 1.2*vf(vec2((p.x - uWind*0.04)/110.0, g/40.0)) + p.x/(900.0 + g*3.0);
        float rf = fract(ph);
        float rip = rf < 0.75 ? rf/0.75 : 1.0 - (rf - 0.75)/0.25;
        dc *= 1.0 + 0.1*(rip - 0.5)*smoothstep(0.0, 40.0, g);
        dc *= 0.95 + 0.1*nz(p/90.0);
        dc = mix(dc, S2L(vec3(0.85, 0.66, 0.42)), 0.3*smoothstep(hz + 60.0, uZ.x, p.y));
      }
      col = mix(col, mix(dc, S2L(vec3(0.95, 0.8, 0.6)), haze), cov);
    }
    if (cov < 1.0 && i >= 2) {
      // sand streaming off the crest, downwind
      float dist = max(c0 - p.y, 0.0);
      float st = vf(vec2((p.x - uWind*1.4 - dist*2.5)/40.0, p.y/5.0));
      float a = smoothstep(0.5, 0.8, st)*exp(-dist/(10.0 + fi*3.0))*0.6*(1.0 - cov);
      col = mix(col, mix(S2L(vec3(0.96, 0.8, 0.56)), S2L(vec3(0.95, 0.8, 0.6)), haze), a);
    }
  }
  return col;
}

vec3 strata(vec2 p, float s){
  // many thin layers of uneven thickness, close in tone, with grain, small stones and a few cracks
  float d = p.y - s;
  float w = d + 46.0*(vf(vec2(p.x/190.0, d/150.0)) - 0.5) + 14.0*sin(p.x/520.0 + d/400.0);
  float u = w/9.0 + 2.2*vn(vec2(w/40.0, 1.3));      // uneven thickness
  float bi = floor(u), fb = fract(u);
  float tone = 0.86 + 0.24*h12(vec2(bi, 3.1));
  vec3 col = mix(S2L(vec3(0.56, 0.43, 0.31)), S2L(vec3(0.4, 0.3, 0.22)), smoothstep(0.0, 260.0, d))*tone;
  col *= mix(vec3(1.0), vec3(1.04, 0.98, 0.94), h12(vec2(bi, 8.0)));
  col *= 1.0 - 0.1*smoothstep(0.12, 0.0, fb);                   // faint partings between layers
  col *= 0.9 + 0.2*nz(vec2(p.x/90.0, w/2.5));                    // lamination
  col *= 0.92 + 0.16*h12(floor(p*0.7));                          // grain
  // small stones
  vec2 cell = floor(p/11.0), f = fract(p/11.0) - 0.5;
  float hp = h12(cell + 0.37*bi);
  if (hp < 0.09){
    vec2 o = vec2(h12(cell + 1.7), h12(cell + 4.1)) - 0.5;
    float r = length((f - o*0.5)*vec2(1.0, 1.4))*11.0, rad = 0.8 + 2.2*hp/0.09;
    float st = smoothstep(rad, rad - 0.8, r);
    col = mix(col, col*(hp < 0.045 ? 0.7 : 1.22), st);
  }
  // a few cracks, running roughly downwards
  float cr = abs(vn(vec2(p.x/34.0 + 3.0*vn(vec2(p.y/60.0, 2.0)), p.y/400.0)) - 0.5);
  col *= 1.0 - 0.35*smoothstep(0.012, 0.0, cr)*step(0.72, vn(vec2(p.x/300.0, p.y/300.0 + 9.0)));
  // loose sand at the lip of the cut
  col = mix(col, S2L(vec3(0.85, 0.66, 0.44)), smoothstep(22.0, 0.0, d)*0.85);
  col *= mix(0.55, 1.0, exp(-d/260.0));
  return col;
}

vec3 basalt(vec2 p, float top, float lip){
  // large, closely fitted blocks of worn dark stone, with hairline joints and tool marks
  float rh = uView.x < 700.0 ? 150.0 : 210.0;
  float yy = p.y - uZ.y + 40.0;
  float row = floor(yy/rh);
  float bw = (uView.x < 700.0 ? 260.0 : 420.0) + 220.0*h12(vec2(row, 9.0));
  float xx = p.x + 700.0*h12(vec2(row, 2.0));
  float ci = floor(xx/bw);
  float fx = fract(xx/bw)*bw, fy = fract(yy/rh)*rh;
  vec2 id = vec2(ci, row);
  float tone = 0.86 + 0.26*h12(id);
  vec3 col = S2L(vec3(0.16, 0.17, 0.19))*tone;
  col *= 0.86 + 0.28*vf(p/260.0 + id*3.1);
  // tool marks: fine parallel strokes at an angle of their own on each block
  float ang = (h12(id + 5.0) - 0.5)*1.2;
  vec2 dir = vec2(cos(ang), sin(ang));
  float tm = sin(dot(p, dir)/1.6 + 6.0*nz(p/180.0 + id));
  col *= 1.0 + 0.05*tm*(0.6 + 0.4*nz(p/60.0));
  // worn faces: lighter where the surface has been rubbed
  col *= 1.0 + 0.12*smoothstep(0.6, 0.9, vf(p/120.0 + id*7.0));
  // hairline joints: a dark line, with the low sun catching the lower and right-hand lip
  float ex = min(fx, bw - fx), ey = min(fy, rh - fy);
  float j = min(ex, ey);
  float rough = smoothstep(60.0, 0.0, p.y - top) + smoothstep(80.0, 0.0, lip - p.y);
  float jl = smoothstep(1.4, 0.4, j)*(1.0 - clamp(rough, 0.0, 1.0));
  col *= 1.0 - 0.6*jl;
  float catchL = smoothstep(3.0, 1.0, fx)*step(fx, 3.0) + smoothstep(3.0, 1.0, fy)*step(fy, 3.0);
  col *= 1.0 + 0.25*catchL*(1.0 - clamp(rough, 0.0, 1.0));
  // the principles: shallow panels carved into the wall, lit from the left like the dunes
  float mb = maskAt(p).b;
  if (mb > 0.05){
    vec2 o = vec2(3.0, 0.0);
    vec2 g = vec2(maskAt(p + o).b - maskAt(p - o).b, maskAt(p + o.yx).b - maskAt(p - o.yx).b);
    float inside = smoothstep(0.35, 0.65, mb);
    col = mix(col, col*0.9, inside);                       // a sunk, smoother face
    // recessed: the wall's edge shades the left and top inner walls, the right and bottom ones catch the light
    float lightDot = dot(normalize(g + 1e-5), normalize(vec2(-1.0, -0.35)));
    float edge = clamp(length(g)*2.2, 0.0, 1.0);
    col *= 1.0 - 0.35*edge*max(lightDot, 0.0) + 0.45*edge*max(-lightDot, 0.0);
  }
  col *= mix(0.55, 1.0, smoothstep(0.0, 16.0, p.y - top));
  return col;
}

vec3 land(vec2 p, float lip){
  // the same desert as the opening, in evening light, seen from high above
  float hg = vf(p/560.0);
  float hx = vf((p + vec2(8.0, 0.0))/560.0) - hg;
  vec3 col = mix(S2L(vec3(0.85, 0.63, 0.42)), S2L(vec3(0.93, 0.74, 0.52)), hg);
  col *= 1.0 + clamp(hx*55.0, -0.28, 0.22);                // slopes facing the low sun are lit
  float ph = p.x/12.0 + 5.0*vf(p/260.0) + 0.6*sin(p.y/70.0) - uWind*0.004;
  float rf = fract(ph);
  col *= 1.0 + 0.07*((rf < 0.78 ? rf/0.78 : 1.0 - (rf - 0.78)/0.22) - 0.5);
  col *= 0.96 + 0.08*h12(floor(p*0.6));
  col *= vec3(1.0, 0.95, 0.9);                              // evening
  col *= mix(0.6, 1.0, smoothstep(0.0, 46.0, p.y - lip));    // the rock edge shades the sand below it
  vec2 du = vec2(p.x/uDeltaBox.y, (p.y - uDeltaBox.x)/uDeltaBox.y)/uDeltaBox.zw;
  if (du.y > 0.0 && du.y < 1.0){
    vec4 dl = texture2D(uDelta, du);
    float bank = texture2D(uDelta, du, 3.2).r;
    float near = texture2D(uDelta, du, 1.4).r;
    // damp, darker sand beside the water
    col = mix(col, col*vec3(0.7, 0.66, 0.64), smoothstep(0.02, 0.3, bank));
    // dry channels: pale scars that fade out in the sand
    col = mix(col, S2L(vec3(0.97, 0.89, 0.74)), smoothstep(0.05, 0.6, dl.g)*0.75);
    float water = smoothstep(0.25, 0.7, dl.r);
    float deep = smoothstep(0.55, 0.95, near);
    vec3 wc = mix(S2L(vec3(0.46, 0.66, 0.64)), S2L(vec3(0.16, 0.38, 0.52)), deep);
    wc *= 1.0 + 0.06*sin(p.y/7.0 - uTime*1.5 + 4.0*nz(p/90.0));
    // the traced path: a little brighter and clearer than the rest
    wc = mix(wc, S2L(vec3(0.5, 0.82, 0.8)), smoothstep(0.3, 0.8, dl.b)*0.75);
    col = mix(col, wc, water);
  }
  return col;
}

vec3 sea(vec2 p, float coast, float shore){
  float d = p.y - coast;
  float dawn = smoothstep(uZ2.x - 500.0, uZ2.x + 300.0, p.y);
  // calm water: pale lapis by the delta in the evening, pale gold at first light
  vec3 eve = mix(S2L(vec3(0.5, 0.7, 0.71)), S2L(vec3(0.64, 0.75, 0.79)), smoothstep(0.0, 260.0, d));
  float lx = exp(-pow((p.x - uView.x*0.68)/(uView.x*0.22), 2.0));
  vec3 day = mix(S2L(vec3(0.76, 0.83, 0.84)), S2L(vec3(0.95, 0.89, 0.77)), 0.35 + 0.55*lx);
  day = mix(day, S2L(vec3(0.97, 0.92, 0.82)), smoothstep(uZ2.x, uZ2.y, p.y)*0.5);
  vec3 col = mix(eve, day, dawn);
  // sediment carried out from the river mouths
  vec2 du = vec2(p.x/uDeltaBox.y, (p.y - uDeltaBox.x)/uDeltaBox.y)/uDeltaBox.zw;
  if (du.y < 1.0) col = mix(col, S2L(vec3(0.78, 0.72, 0.58)), 0.55*smoothstep(0.0, 0.25, texture2D(uDelta, du, 4.5).r)*smoothstep(0.0, 30.0, d));
  col = mix(col, S2L(vec3(0.82, 0.7, 0.52)), smoothstep(14.0, 0.0, d)*0.6);
  // long, low swell
  col *= 1.0 + 0.025*sin((p.y + 30.0*vf(p/500.0))/11.0 - uTime*0.35);
  // glints: small, soft and long, gathering towards the light
  vec2 cs = vec2(80.0, 15.0);
  vec2 q = p + vec2(uWind*0.06, 0.0);
  vec2 c = floor(q/cs);
  float h = h12(c);
  float dens = 0.04 + 0.5*lx*dawn;
  if (h < dens){
    vec2 ctr = (c + 0.5 + 0.5*(vec2(h12(c + 2.3), h12(c + 7.9)) - 0.5))*cs;
    vec2 e = (q - ctr)/vec2(10.0 + 14.0*h12(c + 4.4), 1.1);
    float tw = 0.55 + 0.45*sin(uTime*(1.0 + 2.0*h12(c + 1.1)) + h*50.0);
    col += S2L(vec3(1.0, 0.97, 0.88))*exp(-dot(e, e))*tw*(0.25 + 0.4*dawn*lx);
  }
  return col;
}

vec3 shore(vec2 p, float s){
  float d = p.y - s;
  vec3 dry = mix(S2L(vec3(0.92, 0.82, 0.62)), S2L(vec3(0.95, 0.87, 0.7)), fbm(p/700.0));
  float ph = (p.x - uWind*0.03)/14.0 + 3.0*fbm(p/380.0) + p.y/90.0;
  float rf = fract(ph);
  dry *= 1.0 + 0.08*((rf < 0.8 ? rf/0.8 : 1.0 - (rf - 0.8)/0.2) - 0.5);
  vec3 wet = S2L(vec3(0.8, 0.7, 0.55));
  vec3 col = mix(wet, dry, smoothstep(10.0, 70.0 + 20.0*nz(p/200.0), d));
  // the foam line at the edge of the water
  float foam = smoothstep(7.0, 0.0, abs(d - 3.0))*smoothstep(0.3, 0.6, nz(vec2((p.x + uTime*8.0)/50.0, p.y/14.0)));
  return mix(col, S2L(vec3(0.98, 0.97, 0.93)), foam*0.85);
}

vec3 toSRGB(vec3 c){
  c = clamp(c, 0.0, 1.0);
  return mix(c*12.92, 1.055*pow(c, vec3(1.0/2.4)) - 0.055, step(0.0031308, c));
}

void main(){
  vec2 p = pagePos();
  vec3 col;
  float dl = digLine(p.x), rl = rockLine(p.x), ll = lipLine(p.x), cl = coastLine(p.x), sl = shoreLine(p.x);
  if (p.y < dl) col = hero(p);
  else if (p.y < rl) col = strata(p, dl);
  else if (p.y < ll) col = basalt(p, rl, ll);
  else if (p.y < cl) col = land(p, ll);
  else if (p.y < sl) col = sea(p, cl, sl);
  else col = shore(p, sl);
  // keep every line of text readable.
  // In the opening, only behind the text itself. Below it, the whole width of each place is held
  // within limits, with soft curves that keep the texture, and ramps that fall between sections.
  vec3 m = maskAt(p);
  float L = dot(col, vec3(0.2126, 0.7152, 0.0722));
  float hero = 1.0 - smoothstep(uZ.x - 60.0, uZ.x - 20.0, p.y);
  float darkZone = smoothstep(uZ.x - 10.0, uZ.x + 60.0, p.y)*(1.0 - smoothstep(uZ.z - 70.0, uZ.z, p.y));
  float lightZone = smoothstep(uZ.z + 30.0, uZ.z + 100.0, p.y);
  float kr = max(hero*smoothstep(0.0, 0.5, m.r), darkZone);
  float kg = max(hero*smoothstep(0.0, 0.5, m.g), lightZone);
  // the river is never altered where it passes near words; it keeps clear of the words themselves
  if (p.y > uZ.z && p.y < uZ.w) {
    vec2 du = vec2(p.x/uDeltaBox.y, (p.y - uDeltaBox.x)/uDeltaBox.y)/uDeltaBox.zw;
    kg *= 1.0 - smoothstep(0.25, 0.7, texture2D(uDelta, du).r)*step(m.g, 0.95);
  }
  if (kr > 0.0){
    float Lc = L/(1.0 + L/uLum.x);                       // a soft ceiling
    col = mix(col, col*(Lc/max(L, 1e-5)), kr);
  }
  L = dot(col, vec3(0.2126, 0.7152, 0.0722));
  if (kg > 0.0 && L < uLum.y + 0.08){
    float k = 0.08;
    float Lf = uLum.y + k*exp((L - uLum.y - k)/k);         // a soft floor
    // lift towards pale, hazy sand (not by scaling, which would turn the sand orange)
    vec3 pale = S2L(vec3(0.97, 0.9, 0.77));
    float Lp = dot(pale, vec3(0.2126, 0.7152, 0.0722));
    vec3 up = mix(col, pale, clamp((Lf - L)/(Lp - L), 0.0, 1.0));
    col = mix(col, up, kg);
  }
  gl_FragColor = vec4(toSRGB(col), 1.0);
}`;

// The backdrop is drawn at reduced resolution, then this pass scales it up and adds what needs to
// stay sharp: the windblown grains, and a fine still grain fixed to the page.
const blitFrag = /* glsl */ `
${COMMON}
uniform sampler2D uBack;
varying vec2 vUv;
float grains(vec2 p, float cell, float speed, float dens, float seed){
  vec2 q = vec2(p.x - uWind*speed, p.y + 9.0*sin(p.x/170.0 + seed + uTime*0.7));
  vec2 c = floor(q/cell);
  float h = h12(c + seed);
  if (h > dens) return 0.0;
  vec2 o = (c + 0.2 + 0.6*vec2(h12(c + seed + 3.1), h12(c + seed + 7.7)))*cell;
  vec2 d = (q - o)*vec2(0.33, 1.0);
  return smoothstep(1.3, 0.3, length(d))*(0.5 + 0.5*h/dens);
}
void main(){
  vec3 col = texture2D(uBack, vUv).rgb;
  vec2 p = pagePos();
  vec3 m = maskAt(p);
  float free = 1.0 - smoothstep(0.55, 0.95, max(m.r, m.g));
  // how much sand is in the air in each place
  float dens = p.y < uZ.x ? 0.09 : p.y < uZ.z ? 0.035 : p.y < uZ.w ? 0.07 : p.y < uZ2.y ? 0.03 : 0.1;
  float dark = (p.y > uZ.x + 60.0 && p.y < uZ.z) ? 1.0 : 0.0;
  float g = grains(p, 34.0, 1.0, dens, 0.0) + 0.8*grains(p, 61.0, 1.7, dens*0.7, 11.0);
  // near the hero's dune crests the air is thick with it
  if (p.y < uZ.x) g += 0.8*grains(p, 22.0, 2.2, 0.22*exp(-abs(p.y - uHero.x + 40.0)/70.0), 5.0);
  vec3 gc = dark > 0.5 ? vec3(0.85, 0.72, 0.52) : vec3(0.5, 0.33, 0.18);
  col = mix(col, gc, clamp(g, 0.0, 1.0)*(dark > 0.5 ? 0.4 : 0.55)*free);
  col += (h12(floor(p)) - 0.5)*0.03;
  gl_FragColor = vec4(col, 1.0);
}`;

const vert = /* glsl */ `
varying vec2 vUv;
void main(){ vUv = position.xy*0.5 + 0.5; gl_Position = vec4(position.xy, 0.0, 1.0); }`;

function tri() {
  const g = new BufferGeometry();
  g.setAttribute('position', new Float32BufferAttribute([-1, -1, 0, 3, -1, 0, -1, 3, 0], 3));
  return g;
}

export function startScene({ canvas }) {
  const renderer = new WebGLRenderer({ canvas, antialias: true, powerPreference: 'low-power' });
  if (!renderer.capabilities.isWebGL2) {
    renderer.dispose();
    throw new Error('WebGL2 needed');
  }
  renderer.autoClear = false;
  const cam = new OrthographicCamera(-1, 1, 1, -1, 0, 1);
  const rt = new WebGLRenderTarget(2, 2, { depthBuffer: false, minFilter: LinearFilter, magFilter: LinearFilter });

  const maskCanvas = document.createElement('canvas');
  const maskTex = new CanvasTexture(maskCanvas);
  maskTex.minFilter = maskTex.magFilter = LinearFilter;
  maskTex.generateMipmaps = false;
  maskTex.flipY = false;
  const deltaCanvas = document.createElement('canvas');
  const deltaTex = new CanvasTexture(deltaCanvas);
  deltaTex.minFilter = LinearMipmapLinearFilter;
  deltaTex.magFilter = LinearFilter;
  deltaTex.flipY = false;

  const shared = {
    uNoise: { value: noise() }, uMask: { value: maskTex }, uMaskS: { value: new Vector3(8, 1, 1) },
    uView: { value: new Vector2(1, 1) }, uFS: { value: 1 }, uScroll: { value: 0 }, uTime: { value: 0 }, uWind: { value: 0 },
    uHero: { value: new Vector4() }, uZ: { value: new Vector4() }, uZ2: { value: new Vector4() },
  };
  const back = new ShaderMaterial({
    vertexShader: vert, fragmentShader: backFrag, depthTest: false, depthWrite: false,
    uniforms: {
      ...shared, uFig: { value: new Vector4() }, uDeltaBox: { value: new Vector4(0, 2, 1, 1) }, uDelta: { value: deltaTex },
      uLum: { value: new Vector2(LMAX, LMIN) },
    },
  });
  const blit = new ShaderMaterial({
    vertexShader: vert, fragmentShader: blitFrag, depthTest: false, depthWrite: false,
    uniforms: { ...shared, uBack: { value: rt.texture } },
  });
  const quad = new Mesh(tri(), back);
  quad.frustumCulled = false;
  const flat = new Scene();
  flat.add(quad);

  // ----- measuring the page -----
  let stone = null, W = 1, H = 1, docH = 1;
  const pageRect = (el) => {
    const r = el.getBoundingClientRect();
    return { x: r.left, y: r.top + scrollY, w: r.width, h: r.height, b: r.bottom + scrollY };
  };
  const top = (sel) => pageRect(document.querySelector(sel)).y;
  const lum = (rgb) => {
    const m = rgb.match(/[\d.]+/g);
    if (!m) return 0;
    const c = m.slice(0, 3).map((v) => {
      v /= 255;
      return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
  };

  function measure() {
    W = document.documentElement.clientWidth;
    H = innerHeight;
    docH = document.documentElement.scrollHeight;
    const S = Math.max(6, Math.ceil(docH / 3800));
    if (maskCanvas.width !== Math.ceil(W / S) || maskCanvas.height !== Math.ceil(docH / S)) maskTex.dispose();
    maskCanvas.width = Math.ceil(W / S);
    maskCanvas.height = Math.ceil(docH / S);
    const ctx = maskCanvas.getContext('2d');
    ctx.fillStyle = '#000';
    ctx.fillRect(0, 0, maskCanvas.width, maskCanvas.height);
    ctx.globalCompositeOperation = 'lighter';
    const box = (r, pad, style) => {
      ctx.fillStyle = style;
      ctx.fillRect((r.x - pad) / S, (r.y - pad) / S, (r.w + pad * 2) / S, (r.h + pad * 2) / S);
    };
    for (const el of document.querySelectorAll(TEXT)) {
      if (el.closest('.code') || el.closest('.sr')) continue;
      const r = pageRect(el);
      if (r.w < 1 || r.h < 1) continue;
      const light = lum(getComputedStyle(el).color) > 0.3;
      const ch = light ? (a) => `rgba(255,0,0,${a})` : (a) => `rgba(0,255,0,${a})`;
      // a wide, soft falloff (about 150 px) so that any help the text gets has no edge anyone could see
      for (let k = 0; k < 12; k++) box(r, 160 - k * 12, ch(0.04));
      box(r, 8, ch(0.6));
    }
    for (const el of document.querySelectorAll('.laws li')) {
      const r = pageRect(el);
      box(r, 16, 'rgba(0,0,255,.5)');
      box(r, 10, 'rgba(0,0,255,.5)');
    }
    ctx.globalCompositeOperation = 'source-over';
    maskTex.needsUpdate = true;
    shared.uMaskS.value.set(S, maskCanvas.width, maskCanvas.height);

    // where each place begins
    const host = document.getElementById('stone');
    const sr = pageRect(host);
    const hz = sr.y + sr.h * 0.66;
    const narrow = W < 860;
    shared.uHero.value.set(hz, narrow ? W * 0.2 : Math.max(W * 0.16, 120), hz - (narrow ? 50 : 70), sr.x + sr.w / 2);
    const fig = pageRect(document.getElementById('delta-view'));
    const lip = top('#evolve');
    shared.uZ.value.set(top('#decree'), top('#principles'), lip, fig.y + fig.h * SEA);
    shared.uZ2.value.set(top('#program'), top('.foot'), docH, 0);
    back.uniforms.uFig.value.set(fig.x, fig.y, fig.w, fig.h);

    // the river: from under the rock, down beside the heading (never across it), into the delta
    const DS = W < 600 ? 1 : 2;
    const y0 = lip - 20, y1 = fig.b + 40;
    if (deltaCanvas.width !== Math.ceil(W / DS) || deltaCanvas.height !== Math.ceil((y1 - y0) / DS)) deltaTex.dispose();
    deltaCanvas.width = Math.ceil(W / DS);
    deltaCanvas.height = Math.ceil((y1 - y0) / DS);
    const dc = deltaCanvas.getContext('2d');
    dc.fillStyle = '#000';
    dc.fillRect(0, 0, deltaCanvas.width, deltaCanvas.height);
    const fh = fig.h * SEA;
    const tree = deltaTree();
    const map = (u, v) => [(fig.x + u * fig.w) / DS, (fig.y + v * fh - y0) / DS];
    const wpx = W < 600 ? 9 : 15;
    const head = document.getElementById('h-evolve'), tag = document.querySelector('#evolve .tag');
    const hb = Math.max(pageRect(head).b, pageRect(tag).b);
    const textRight = Math.max(pageRect(head).x + head.scrollWidth, pageRect(tag).x + pageRect(tag).w);
    const spring = textRight + 70 < W - 30 ? Math.max(textRight + 70, fig.x + fig.w * 0.7) : W - 9;
    const sx = fig.x + fig.w / 2;
    const px = [];
    // straight down past the heading, then a long bend into the top of the delta
    const bend = Math.min(hb + 30, fig.y - 40);
    for (let i = 0; i <= 12; i++) px.push([spring + Math.sin(i * 0.9) * 2, lip - 10 + ((bend - lip + 10) * i) / 12]);
    for (let i = 1; i <= 30; i++) {
      const t = i / 30, e = t * t * (3 - 2 * t);
      px.push([spring + (sx - spring) * e, bend + (fig.y - bend) * t]);
    }
    const upper = px.map(([x, y]) => [(x - fig.x) / fig.w, (y - fig.y) / fh, W < 600 ? 0.75 : 1]);
    drawDelta(dc, tree, map, wpx / DS, 'data', upper);
    deltaTex.needsUpdate = true;
    back.uniforms.uDeltaBox.value.set(y0, DS, deltaCanvas.width, deltaCanvas.height);
    dirty = true;
  }

  // ----- quality: lower the resolution when frames are slow -----
  const LEVELS = [1, 0.8, 0.64, 0.5];
  let level = 0, slow = 0, good = 0;
  const basePR = () => Math.min(devicePixelRatio || 1, W > 1100 ? 1.25 : 1.5);
  function size() {
    const pr = basePR() * LEVELS[level];
    renderer.setPixelRatio(pr);
    renderer.setSize(W, H, false);
    const bs = 0.5;
    rt.setSize(Math.max(1, Math.round(W * pr * bs)), Math.max(1, Math.round(H * pr * bs)));
    shared.uView.value.set(W, H);
    dirty = true;
    return pr;
  }

  // ----- the loop -----
  let pr = 1, dirty = true, last = performance.now(), lastY = scrollY, time = reduce.matches ? 40 : 0, wind = reduce.matches ? 900 : 0;
  let lastDraw = 0, raf = 0, frames = 0;
  function draw(now) {
    raf = requestAnimationFrame(draw);
    const dt = Math.min(0.1, (now - last) / 1000);
    last = now;
    const y = scrollY;
    const moved = y !== lastY;
    const vel = Math.abs(y - lastY) / Math.max(dt, 1e-3);
    lastY = y;
    const busy = !!stone && stone.api.busy();
    const still = reduce.matches;
    // animate at 30 frames a second when nothing is moving, at full rate while scrolling or turning
    if (still && !dirty && !moved && !busy) return;
    if (!still && !moved && !busy && now - lastDraw < 31) return;
    const interval = now - lastDraw;
    lastDraw = now;
    if (!still) {
      time += dt;
      wind += dt * 46 * (1 + Math.min(2.5, vel / 700));
    }
    shared.uTime.value = time;
    shared.uWind.value = wind % 100000;
    shared.uScroll.value = y;
    shared.uFS.value = pr * 0.5;
    renderer.setRenderTarget(rt);
    quad.material = back;
    renderer.render(flat, cam);
    renderer.setRenderTarget(null);
    shared.uFS.value = pr;
    quad.material = blit;
    renderer.clear();
    renderer.render(flat, cam);
    if (stone) {
      const r = stone.host.getBoundingClientRect();
      if (r.bottom > 0 && r.top < H && r.width > 0) {
        stone.api.update(dt);
        stone.api.frame(r, W, H, pr);
        renderer.clearDepth();
        renderer.render(stone.api.scene, stone.api.camera);
      }
    }
    dirty = false;
    frames++;
    // adapt: a frame that should take 33 ms (or 17 ms while busy) but keeps taking much longer
    if (!still && interval < 400) {
      const target = moved || busy ? 17 : 33;
      if (interval > target * 1.5) {
        slow++;
        good = 0;
      } else {
        good++;
        slow = Math.max(0, slow - 1);
      }
      if (slow > 20 && level < LEVELS.length - 1) {
        level++;
        slow = 0;
        pr = size();
      } else if (good > 300 && level > 0) {
        level--;
        good = 0;
        pr = size();
      }
    }
  }

  const refresh = () => {
    measure();
    pr = size();
  };
  refresh();
  let rto = 0;
  addEventListener('resize', () => {
    clearTimeout(rto);
    rto = setTimeout(refresh, 120);
  });
  new ResizeObserver(() => {
    clearTimeout(rto);
    rto = setTimeout(refresh, 120);
  }).observe(document.querySelector('main'));
  addEventListener('scene-wake', () => (dirty = true));
  reduce.addEventListener('change', () => (dirty = true));
  document.addEventListener('visibilitychange', () => {
    cancelAnimationFrame(raf);
    if (!document.hidden) {
      last = performance.now();
      raf = requestAnimationFrame(draw);
    }
  });
  raf = requestAnimationFrame(draw);

  return {
    renderer,
    attach(host, api) {
      stone = { host, api };
      dirty = true;
    },
    refresh,
    quality: () => `${LEVELS[level]}x${basePR().toFixed(2)}`,
    frames: () => frames,
  };
}
