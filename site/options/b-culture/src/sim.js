// sim.js: a Physarum-style agent simulation on the GPU (WebGL2).
// Walkers live in a float texture (x, y, heading, life). Each step they sense the trail
// ahead, left and right, turn towards the strongest, move and deposit. The trail then
// spreads (3x3 tent blur) and fades. Everything stays in textures; nothing is read back
// except two tiny probes in the dish.

const GLSL_HEAD = `#version 300 es
precision highp float; precision highp int; precision highp sampler2D;
uint hashu(uint x){ x ^= x >> 16; x *= 0x7feb352du; x ^= x >> 15; x *= 0x846ca68bu; x ^= x >> 16; return x; }
float rnd(inout uint s){ s = hashu(s); return float(s >> 8) / 16777216.0; }
`;
const VS_FULL = `#version 300 es
void main(){ vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2)); gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0); }`;

/* ---------------- page culture ---------------- */
const PAGE_UPDATE = GLSL_HEAD + `
uniform sampler2D uA, uT, uM; uniform vec2 uD, uO;
uniform float uTop, uBot, uFront, uFrontier, uSA, uRA, uSO, uSS, uDown, uThr, uBlock, uPrevBase, uBase; uniform uint uSeed; uniform int uActive;
out vec4 o;
float vn(vec2 p){ vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  float a = float(hashu(uint(i.x) * 73856093u ^ uint(i.y) * 19349663u)) / 4294967295.0, b = float(hashu(uint(i.x + 1.0) * 73856093u ^ uint(i.y) * 19349663u)) / 4294967295.0;
  float c = float(hashu(uint(i.x) * 73856093u ^ uint(i.y + 1.0) * 19349663u)) / 4294967295.0, d = float(hashu(uint(i.x + 1.0) * 73856093u ^ uint(i.y + 1.0) * 19349663u)) / 4294967295.0;
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y); }
float frontAt(vec2 p){ return uFront + 9.0 * sin(p.x * 0.051 + 1.3) + 26.0 * (vn(p * 0.07) - 0.5) + 14.0 * (vn(p * 0.19 + 9.0) - 0.5); }
bool blocked(vec2 p){ return p.x < 1.0 || p.y < 1.0 || p.x > uD.x - 1.0 || p.y > min(uD.y - 1.0, frontAt(p)) || (uBlock > 0.5 && texture(uM, p / uD).r > 0.5); }
float sens(vec2 p, vec2 from){ if (blocked(p)) return -10.0; return texture(uT, p / uD).r - 2.5 * texture(uM, p / uD).b + uDown * (p.y - from.y); }
void main(){
  ivec2 c = ivec2(gl_FragCoord.xy); vec4 a = texelFetch(uA, c, 0);
  a.y += uPrevBase;
  int id = c.y * textureSize(uA, 0).x + c.x;
  if (id >= uActive) { o = vec4(a.x, a.y - uBase, a.z, -1.0); return; }
  uint s = hashu(uint(id) * 1664525u + uSeed);
  if (a.w <= 0.0 || a.y < uTop || a.y > uBot || blocked(a.xy)) {
    float hi = min(uBot, uFront), lo = uTop;
    for (int i = 0; i < 10; i++) {
      float yl = (i % 2 == 0) ? max(lo, hi - uFrontier) : lo;
      vec2 p = vec2(rnd(s) * uD.x, mix(yl, hi, rnd(s)));
      if (!blocked(p) && texture(uT, p / uD).r > uThr) { o = vec4(p.x, p.y - uBase, rnd(s) * 6.2831853, 60.0 + rnd(s) * 260.0); return; }
    }
    if (uO.y >= uTop && uO.y <= uBot) { vec2 q = uO + (vec2(rnd(s), rnd(s)) - 0.5) * 3.0; o = vec4(q.x, q.y - uBase, rnd(s) * 6.2831853, 40.0 + rnd(s) * 200.0); return; }
    o = vec4(a.x, a.y - uBase, a.z, -1.0); return;
  }
  float h = a.z; vec2 p = a.xy;
  float F = sens(p + vec2(cos(h), sin(h)) * uSO, p);
  float L = sens(p + vec2(cos(h - uSA), sin(h - uSA)) * uSO, p);
  float R = sens(p + vec2(cos(h + uSA), sin(h + uSA)) * uSO, p);
  float r = rnd(s);
  if (F >= L && F >= R) {} else if (F < L && F < R) h += (r < 0.5 ? -uRA : uRA); else if (L > R) h -= uRA; else h += uRA;
  h += (rnd(s) - 0.5) * 0.3;
  vec2 np = p + vec2(cos(h), sin(h)) * uSS;
  if (blocked(np)) { h = rnd(s) * 6.2831853; np = p; }
  o = vec4(np.x, np.y - uBase, h, a.w - 1.0);
}`;
const PAGE_DEPOSIT_VS = `#version 300 es
precision highp float; precision highp sampler2D;
uniform sampler2D uA; uniform vec2 uD; uniform int uActive; uniform float uBase;
void main(){
  ivec2 sz = textureSize(uA, 0); int id = gl_VertexID;
  vec4 a = texelFetch(uA, ivec2(id % sz.x, id / sz.x), 0); a.y += uBase;
  gl_PointSize = 1.0;
  if (id >= uActive || a.w <= 0.0) { gl_Position = vec4(9.0, 9.0, 0.0, 1.0); return; }
  gl_Position = vec4(a.xy / uD * 2.0 - 1.0, 0.0, 1.0);
}`;
const DEPOSIT_FS = `#version 300 es
precision highp float; uniform vec4 uDep; flat in vec4 vC; out vec4 o; void main(){ o = uDep * vC; }`;
const PAGE_DEPOSIT_VS2 = PAGE_DEPOSIT_VS.replace('void main(){', 'flat out vec4 vC;\nvoid main(){ vC = vec4(1.0);');
const PAGE_DIFFUSE = GLSL_HEAD + `
uniform sampler2D uT, uM; uniform vec2 uD; uniform float uDecay, uFood, uEst, uMix, uBlock; uniform vec3 uPtr;
out vec4 o;
void main(){
  vec2 px = 1.0 / uD, uv = gl_FragCoord.xy * px;
  vec4 c = texture(uT, uv);
  vec4 b = (texture(uT, uv + px * vec2(0.5, 0.5)) + texture(uT, uv + px * vec2(-0.5, 0.5)) + texture(uT, uv + px * vec2(0.5, -0.5)) + texture(uT, uv + px * vec2(-0.5, -0.5))) * 0.25;
  vec4 m = texture(uM, uv);
  float t = mix(c.r, b.r, uMix) * (1.0 - uDecay) + m.g * uFood;
  vec2 d = gl_FragCoord.xy - uPtr.xy; t += uPtr.z * exp(-dot(d, d) / 5.0);
  t *= 1.0 - m.r * uBlock; t = min(t, 40.0);
  o = vec4(t, mix(c.g, t, uEst), 0.0, 1.0);
}`;
const PAGE_DISPLAY = GLSL_HEAD + `
uniform sampler2D uT, uM; uniform vec2 uD, uView; uniform float uScroll, uScale, uK, uFront, uCalm, uTime, uHide;
out vec4 o;
float vh(vec2 p){ vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  float a = float(hashu(uint(i.x) * 73856093u ^ uint(i.y) * 19349663u)) / 4294967295.0;
  float b = float(hashu(uint(i.x + 1.0) * 73856093u ^ uint(i.y) * 19349663u)) / 4294967295.0;
  float c = float(hashu(uint(i.x) * 73856093u ^ uint(i.y + 1.0) * 19349663u)) / 4294967295.0;
  float d = float(hashu(uint(i.x + 1.0) * 73856093u ^ uint(i.y + 1.0) * 19349663u)) / 4294967295.0;
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y); }
vec2 S(vec2 uv){ return texture(uT, uv).rg; }
void main(){
  vec2 css = vec2(gl_FragCoord.x, uView.y * uK - gl_FragCoord.y) / uK;
  vec2 page = css + vec2(0.0, uScroll);
  vec2 tp = page / uScale; vec2 uv = tp / uD; vec2 px = 1.0 / uD;
  // soft depth of field: further from the middle of the view, a little softer
  float r = 0.55 + 1.1 * smoothstep(0.15, 0.6, abs(css.y / uView.y - 0.48));
  vec2 s0 = S(uv);
  vec2 sb = (S(uv + px * vec2(r, r * 0.4)) + S(uv + px * vec2(-r * 0.4, r)) + S(uv - px * vec2(r, r * 0.4)) + S(uv - px * vec2(-r * 0.4, r))) * 0.25;
  vec2 tv = mix(s0, sb, 0.55);
  float gx = texture(uT, uv + vec2(px.x, 0.0)).r - texture(uT, uv - vec2(px.x, 0.0)).r;
  float gy = texture(uT, uv + vec2(0.0, px.y)).r - texture(uT, uv - vec2(0.0, px.y)).r;
  float v = 1.0 - exp(-tv.x * 0.16);
  float e = 1.0 - exp(-tv.y * 0.25);
  float wall = texture(uM, uv).b * 1.7;
  // ground: agar mottling and grain, calmer where text sits
  float mot = vh(page / 140.0) * 0.6 + vh(page / 47.0 + 7.3) * 0.4;
  float grain = float(hashu(uint(gl_FragCoord.x) * 2654435761u ^ uint(page.y * uK) * 2246822519u)) / 4294967295.0;
  float calm = 1.0 - uCalm * clamp(wall, 0.0, 1.0);
  vec3 col = mix(vec3(0.42, 0.33, 0.58), vec3(0.50, 0.62, 0.48), mot);
  float al = (abs(mot - 0.5) * 0.10 + (grain - 0.5) * 0.04) * calm; al = max(al, 0.0);
  vec4 acc = vec4(col * al, al);
  // a faint phase ring just outside the culture, kept quiet
  float halo = smoothstep(0.012, 0.05, v) * (1.0 - smoothstep(0.06, 0.16, v));
  acc = mix(acc, vec4(vec3(0.97, 0.98, 0.93), 1.0) * 0.3, halo * 0.22);
  // growing edge: a thin fan; behind it, veins of many widths, translucent at the core
  float fan = smoothstep(uFront * uScale - 220.0, uFront * uScale, page.y);
  float wave = sin(uTime * 0.7 - (page.y * 0.9 + page.x * 0.4) * 0.011);
  float vv = v * (1.0 + 0.06 * wave);
  float thread = smoothstep(0.035, 0.09, vv) * (1.0 - smoothstep(0.1, 0.2, vv));
  float body = smoothstep(mix(0.12, 0.06, fan), mix(0.5, 0.3, fan), vv);
  vec3 fresh = vec3(0.96, 0.88, 0.48), vein = vec3(0.90, 0.71, 0.12), old = vec3(0.74, 0.51, 0.06);
  vec3 vc = mix(fresh, vein, smoothstep(0.25, 0.8, vv));
  vc = mix(vc, old, smoothstep(0.35, 0.95, e) * 0.8);
  float rim = smoothstep(0.08, 0.2, vv) * (1.0 - smoothstep(0.22, 0.45, vv));
  vc = mix(vc, vec3(0.45, 0.32, 0.05), rim * 0.5);
  vec3 n = normalize(vec3(-gx * 0.6, gy * 0.6, 1.0));
  float spec = pow(max(dot(n, normalize(vec3(-0.5, 0.6, 0.65))), 0.0), 22.0);
  vc += spec * 0.16 * body;
  vc *= 1.0 + 0.05 * wave * body;
  float core = smoothstep(0.55, 0.95, vv);
  float va = body * mix(0.78, 0.92, rim) * (1.0 - 0.2 * core) * mix(1.0, 0.75, fan);
  float ta = thread * 0.32 * (1.0 - body);
  acc = vec4(vec3(0.78, 0.62, 0.18) * ta, ta) + acc * (1.0 - ta);
  acc = vec4(vc * va, va) + acc * (1.0 - va);
  // on a phone the culture passes under the words: hide it there
  float under = uHide * smoothstep(0.15, 0.7, texture(uM, uv).r);
  acc *= 1.0 - under;
  o = acc;
}`;

/* ---------------- the dish: several colonies, one per channel ---------------- */
const DISH_UPDATE = GLSL_HEAD + `
uniform sampler2D uA, uT, uM; uniform vec2 uD, uGoal, uO;
uniform vec4 uSA4, uRA4, uSO4, uGW4, uAlive, uWX4, uWY4; uniform float uSS, uWW; uniform uint uSeed;
out vec4 o;
float ch(vec4 v, int c){ return c == 0 ? v.r : c == 1 ? v.g : c == 2 ? v.b : v.a; }
bool blocked(vec2 p){ return length(p - uD * 0.5) > uD.x * 0.475 || texture(uM, p / uD).r > 0.5; }
vec2 way(int c){ return vec2(ch(uWX4, c), ch(uWY4, c)); }
float sens(vec2 p, int c, float gw){ if (blocked(p)) return -10.0; vec4 t = texture(uT, p / uD); float own = ch(t, c);
  return own - 2.2 * (t.r + t.g + t.b + t.a - own) - gw * length(p - uGoal) - uWW * length(p - way(c)); }
void main(){
  ivec2 cc = ivec2(gl_FragCoord.xy); ivec2 sz = textureSize(uA, 0); vec4 a = texelFetch(uA, cc, 0);
  int id = cc.y * sz.x + cc.x; int c = id % 4;
  uint s = hashu(uint(id) * 747796405u + uSeed);
  float alive = ch(uAlive, c);
  if (a.w <= 0.0) {
    if (alive < 0.5) { o = vec4(a.xyz, -1.0); return; }
    int k = int(rnd(s) * float(sz.x * sz.y / 4)) * 4 + c;
    vec4 b = texelFetch(uA, ivec2(k % sz.x, k / sz.x), 0);
    vec2 p = b.w > 0.0 ? b.xy : uO + (vec2(rnd(s), rnd(s)) - 0.5) * 3.0;
    o = vec4(p, rnd(s) * 6.2831853, 50.0 + rnd(s) * 250.0); return;
  }
  float sa = ch(uSA4, c), ra = ch(uRA4, c), so = ch(uSO4, c), gw = ch(uGW4, c);
  float h = a.z; vec2 p = a.xy;
  float F = sens(p + vec2(cos(h), sin(h)) * so, c, gw);
  float L = sens(p + vec2(cos(h - sa), sin(h - sa)) * so, c, gw);
  float R = sens(p + vec2(cos(h + sa), sin(h + sa)) * so, c, gw);
  float r = rnd(s);
  if (F >= L && F >= R) {} else if (F < L && F < R) h += (r < 0.5 ? -ra : ra); else if (L > R) h -= ra; else h += ra;
  h += (rnd(s) - 0.5) * 0.3;
  vec2 np = p + vec2(cos(h), sin(h)) * uSS;
  if (blocked(np)) { h = rnd(s) * 6.2831853; np = p; }
  o = vec4(np, h, a.w - (alive > 0.5 ? 1.0 : 3.0));
}`;
const DISH_DEPOSIT_VS = `#version 300 es
precision highp float; precision highp sampler2D;
uniform sampler2D uA; uniform vec2 uD; uniform vec4 uAlive; flat out vec4 vC;
void main(){
  ivec2 sz = textureSize(uA, 0); int id = gl_VertexID; int c = id % 4;
  vec4 a = texelFetch(uA, ivec2(id % sz.x, id / sz.x), 0);
  gl_PointSize = 1.0;
  vC = vec4(c == 0, c == 1, c == 2, c == 3) * uAlive;
  if (a.w <= 0.0) { gl_Position = vec4(9.0, 9.0, 0.0, 1.0); return; }
  gl_Position = vec4(a.xy / uD * 2.0 - 1.0, 0.0, 1.0);
}`;
const DISH_DIFFUSE = GLSL_HEAD + `
uniform sampler2D uT, uM; uniform vec2 uD; uniform vec4 uDecay4, uAlive, uGoalFood; uniform float uFood, uMix;
out vec4 o;
void main(){
  vec2 px = 1.0 / uD, uv = gl_FragCoord.xy * px;
  vec4 c = texture(uT, uv);
  vec4 b = (texture(uT, uv + px * vec2(0.5, 0.5)) + texture(uT, uv + px * vec2(-0.5, 0.5)) + texture(uT, uv + px * vec2(0.5, -0.5)) + texture(uT, uv + px * vec2(-0.5, -0.5))) * 0.25;
  vec4 m = texture(uM, uv);
  vec4 t = mix(c, b, uMix) * (1.0 - uDecay4) + m.g * uFood * uAlive + m.b * 2.0 * uGoalFood;
  t *= 1.0 - m.r; if (length(gl_FragCoord.xy - uD * 0.5) > uD.x * 0.48) t = vec4(0.0);
  o = min(t, vec4(40.0));
}`;
const DISH_GHOST = GLSL_HEAD + `
uniform sampler2D uT, uG; uniform vec2 uD; out vec4 o;
void main(){ vec2 uv = gl_FragCoord.xy / uD; o = max(texture(uG, uv) * 0.9992, texture(uT, uv)); }`;
const DISH_PROBE = GLSL_HEAD + `
uniform sampler2D uT; uniform vec2 uD, uGoal; out vec4 o;
void main(){ vec4 s = vec4(0.0);
  for (int i = 0; i < 25; i++) { vec2 q = vec2(float(i % 5) - 2.0, float(i / 5) - 2.0) * 2.2; s += texture(uT, (uGoal + q) / uD); }
  s /= 25.0; o = s / (s + 2.0); }`;
const DISH_PACK = GLSL_HEAD + `
uniform sampler2D uT; uniform vec2 uD; uniform float uK; out vec4 o;
void main(){ vec4 t = texture(uT, gl_FragCoord.xy / uD); o = t / (t + uK); }`;
const DISH_DISPLAY = GLSL_HEAD + `
uniform sampler2D uT, uG, uM; uniform vec2 uOff, uRes; uniform vec3 uC0, uC1, uC2, uC3; uniform vec4 uAlive; uniform float uWin;
out vec4 o;
void main(){
  vec2 uv = (gl_FragCoord.xy - uOff) / uRes; uv.y = 1.0 - uv.y;
  float rr = length(uv - 0.5);
  float inside = 1.0 - smoothstep(0.478, 0.488, rr);
  if (inside <= 0.0) { o = vec4(0.0); return; }
  vec4 m = texture(uM, uv);
  // the dish: cooler agar, a meniscus towards the rim, ridges where walkers cannot go
  float men = smoothstep(0.36, 0.485, rr);
  vec4 acc = vec4(vec3(0.80, 0.86, 0.86) * 0.10, 0.10) + vec4(vec3(0.55, 0.62, 0.72) * 0.16, 0.16) * men;
  float ridge = smoothstep(0.2, 0.8, m.r);
  float ridgeEdge = smoothstep(0.05, 0.4, m.r) * (1.0 - smoothstep(0.5, 0.95, m.r));
  acc = mix(acc, vec4(vec3(0.70, 0.72, 0.80) * 0.42, 0.42), ridge);
  acc = mix(acc, vec4(vec3(1.0) * 0.6, 0.6), ridgeEdge * 0.6);
  vec4 g = texture(uG, uv), t = texture(uT, uv);
  vec3 cs[4]; cs[0] = uC0; cs[1] = uC1; cs[2] = uC2; cs[3] = uC3;
  float tv[4]; tv[0] = t.r; tv[1] = t.g; tv[2] = t.b; tv[3] = t.a;
  float gv[4]; gv[0] = g.r; gv[1] = g.g; gv[2] = g.b; gv[3] = g.a;
  float al[4]; al[0] = uAlive.r; al[1] = uAlive.g; al[2] = uAlive.b; al[3] = uAlive.a;
  // dead colonies: a pale print of where they went
  for (int i = 0; i < 4; i++) {
    if (al[i] > 0.5) continue;
    float pv = smoothstep(0.1, 0.6, 1.0 - exp(-gv[i] * 0.3)) * 0.34;
    vec3 pc = mix(cs[i], vec3(0.97, 0.97, 0.94), 0.62);
    acc = vec4(pc * pv, pv) + acc * (1.0 - pv);
  }
  // living colonies: each pixel belongs to the strongest one, so stains never mix to grey
  int best = 0; float bv = -1.0;
  for (int i = 0; i < 4; i++) { float x = tv[i] * (al[i] > 0.5 ? 1.0 : 0.25); if (x > bv) { bv = x; best = i; } }
  float v = 1.0 - exp(-bv * 0.2);
  vec3 cb = best == 0 ? uC0 : best == 1 ? uC1 : best == 2 ? uC2 : uC3;
  float a = smoothstep(0.08, 0.42, v) * (0.6 + 0.35 * smoothstep(0.4, 0.95, v));
  vec3 col = mix(cb * 1.08, cb * 0.7, smoothstep(0.35, 0.95, v));
  acc = vec4(col * a, a) + acc * (1.0 - a);
  // goal and source wells
  o = acc * inside;
}`;

function makeGL(canvas) {
  const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false, preserveDrawingBuffer: false, powerPreference: 'low-power' });
  if (!gl) return null;
  const full = gl.getExtension('EXT_color_buffer_float');
  const half = full || gl.getExtension('EXT_color_buffer_half_float');
  if (!half) return null;
  gl.getExtension('EXT_float_blend');
  // render a test pixel into a 32-bit float target; many phones cannot
  let f32 = false;
  if (full) { const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, 1, 1, 0, gl.RGBA, gl.FLOAT, null);
    const fb = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0);
    f32 = gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE; gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.deleteFramebuffer(fb); gl.deleteTexture(t); }
  gl.__f32 = f32 && !/[?&]half/.test(location.search);
  return gl;
}
function program(gl, vs, fs) {
  const sh = (t, s) => { const o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); if (!gl.getShaderParameter(o, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(o) + '\n' + s.split('\n').map((l, i) => i + 1 + ': ' + l).join('\n')); return o; };
  const p = gl.createProgram(); gl.attachShader(p, sh(gl.VERTEX_SHADER, vs)); gl.attachShader(p, sh(gl.FRAGMENT_SHADER, fs)); gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p));
  const u = {}; const n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS);
  for (let i = 0; i < n; i++) { const info = gl.getActiveUniform(p, i); u[info.name.replace(/\[0\]$/, '')] = { loc: gl.getUniformLocation(p, info.name), type: info.type }; }
  return { p, u };
}
function texture(gl, w, h, kind, data = null, filter = gl.NEAREST) {
  const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
  if (kind === 'agents') kind = gl.__f32 ? 'f32' : 'f16';
  const f = { f32: [gl.RGBA32F, gl.FLOAT], f16: [gl.RGBA16F, gl.FLOAT], u8: [gl.RGBA8, gl.UNSIGNED_BYTE] }[kind];
  gl.texImage2D(gl.TEXTURE_2D, 0, f[0], w, h, 0, gl.RGBA, f[1], data);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  const fb = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  return { t, fb, w, h };
}
function use(gl, prog, uniforms, textures) {
  gl.useProgram(prog.p);
  let unit = 0;
  for (const [name, tex] of Object.entries(textures || {})) {
    if (!prog.u[name]) continue;
    gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(gl.TEXTURE_2D, tex.t || tex); gl.uniform1i(prog.u[name].loc, unit++);
  }
  for (const [name, v] of Object.entries(uniforms || {})) {
    const u = prog.u[name]; if (!u) continue;
    const T = u.type;
    if (T === gl.FLOAT) gl.uniform1f(u.loc, v);
    else if (T === gl.FLOAT_VEC2) gl.uniform2fv(u.loc, v);
    else if (T === gl.FLOAT_VEC3) gl.uniform3fv(u.loc, v);
    else if (T === gl.FLOAT_VEC4) gl.uniform4fv(u.loc, v);
    else if (T === gl.INT) gl.uniform1i(u.loc, v);
    else if (T === gl.UNSIGNED_INT) gl.uniform1ui(u.loc, v >>> 0);
  }
}

class Engine {
  constructor(canvas) {
    const gl = makeGL(canvas); if (!gl) throw new Error('no webgl2 float');
    this.gl = gl; this.canvas = canvas;
    this.vao = gl.createVertexArray();
    const P = (vs, fs) => program(gl, vs, fs);
    this.p = {
      pUpdate: P(VS_FULL, PAGE_UPDATE), pDeposit: P(PAGE_DEPOSIT_VS2, DEPOSIT_FS), pDiffuse: P(VS_FULL, PAGE_DIFFUSE), pDisplay: P(VS_FULL, PAGE_DISPLAY),
      dUpdate: P(VS_FULL, DISH_UPDATE), dDeposit: P(DISH_DEPOSIT_VS, DEPOSIT_FS), dDiffuse: P(VS_FULL, DISH_DIFFUSE), dGhost: P(VS_FULL, DISH_GHOST),
      dProbe: P(VS_FULL, DISH_PROBE), dPack: P(VS_FULL, DISH_PACK), dDisplay: P(VS_FULL, DISH_DISPLAY),
    };
    this.seed = (Math.random() * 1e9) >>> 0;
  }
  draw(fb, w, h, scissor) {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.viewport(0, 0, w, h);
    if (scissor) { gl.enable(gl.SCISSOR_TEST); gl.scissor(scissor[0], scissor[1], scissor[2], scissor[3]); } else gl.disable(gl.SCISSOR_TEST);
    gl.bindVertexArray(this.vao); gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.disable(gl.SCISSOR_TEST);
  }
  points(fb, w, h, n) {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.viewport(0, 0, w, h);
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE);
    gl.bindVertexArray(this.vao); gl.drawArrays(gl.POINTS, 0, n);
    gl.disable(gl.BLEND);
  }
  nextSeed() { this.seed = (this.seed * 1664525 + 1013904223) >>> 0; return this.seed; }

  /* ---------- page ---------- */
  pageInit(W, H, agentsW, agentsH, origin) {
    const gl = this.gl;
    const old = this.page;
    if (old) [old.A, old.B, old.T, old.U, old.M].forEach((x) => { gl.deleteTexture(x.t); gl.deleteFramebuffer(x.fb); });
    const n = agentsW * agentsH, a = new Float32Array(n * 4);
    for (let i = 0; i < n; i++) { a[i * 4] = origin[0] + (Math.random() - 0.5) * 2; a[i * 4 + 1] = origin[1] + (Math.random() - 0.5) * 2; a[i * 4 + 2] = Math.random() * Math.PI * 2; a[i * 4 + 3] = Math.random() * 200; }
    this.page = {
      W, H, n, origin,
      A: texture(gl, agentsW, agentsH, 'agents', a), B: texture(gl, agentsW, agentsH, 'agents', a), base: 0,
      T: texture(gl, W, H, 'f16', null, gl.LINEAR), U: texture(gl, W, H, 'f16', null, gl.LINEAR),
      M: texture(gl, W, H, 'u8', null, gl.LINEAR),
    };
    for (const t of [this.page.T, this.page.U]) { gl.bindFramebuffer(gl.FRAMEBUFFER, t.fb); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT); }
  }
  pageMask(source) {
    const gl = this.gl; gl.bindTexture(gl.TEXTURE_2D, this.page.M.t);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, source);
  }
  pageStep(o) {
    const P = this.page, p = this.p;
    const band = [0, Math.max(0, Math.floor(o.top) - 2), P.W, Math.ceil(o.bot - o.top) + 4];
    use(this.gl, p.pUpdate, { uD: [P.W, P.H], uO: P.origin, uTop: o.top, uBot: o.bot, uFront: o.front, uFrontier: o.frontier, uSA: 0.5, uRA: 0.42, uSO: 8.0, uSS: 1.0, uDown: o.down, uThr: 0.6, uSeed: this.nextSeed(), uActive: o.active, uBlock: o.block, uPrevBase: P.base, uBase: o.base }, { uA: P.A, uT: P.T, uM: P.M });
    this.draw(P.B.fb, P.B.w, P.B.h);
    [P.A, P.B] = [P.B, P.A];
    P.base = o.base;
    use(this.gl, p.pDeposit, { uD: [P.W, P.H], uActive: o.active, uDep: [o.dep, 0, 0, 0], uBase: o.base }, { uA: P.A });
    this.points(P.T.fb, P.W, P.H, P.n);
    use(this.gl, p.pDiffuse, { uD: [P.W, P.H], uDecay: 0.09, uFood: 1.6, uEst: 0.006, uMix: 0.4, uPtr: o.ptr, uBlock: o.block }, { uT: P.T, uM: P.M });
    this.draw(P.U.fb, P.W, P.H, band);
    [P.T, P.U] = [P.U, P.T];
  }
  pageDisplay(o) {
    const gl = this.gl, P = this.page;
    use(gl, this.p.pDisplay, { uD: [P.W, P.H], uView: [o.vw, o.vh], uScroll: o.scroll, uScale: o.scale, uK: o.k, uFront: o.front, uCalm: 0.85, uTime: o.time, uHide: o.hide }, { uT: P.T, uM: P.M });
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT);
    this.draw(null, this.canvas.width, this.canvas.height);
  }

  /* ---------- dish ---------- */
  dishInit(N, agentsSide, origin, goal, maskCanvas) {
    const gl = this.gl; const old = this.dish;
    if (old) [old.A, old.B, old.T, old.U, old.G, old.H, old.M, old.probe, old.pack].forEach((x) => { gl.deleteTexture(x.t); gl.deleteFramebuffer(x.fb); });
    const n = agentsSide * agentsSide, a = new Float32Array(n * 4);
    for (let i = 0; i < n; i++) { a[i * 4] = origin[0]; a[i * 4 + 1] = origin[1]; a[i * 4 + 2] = Math.random() * Math.PI * 2; a[i * 4 + 3] = 1 + Math.random() * 160; }
    const D = this.dish = {
      N, n, origin, goal,
      A: texture(gl, agentsSide, agentsSide, 'agents', a), B: texture(gl, agentsSide, agentsSide, 'agents', a),
      T: texture(gl, N, N, 'f16', null, gl.LINEAR), U: texture(gl, N, N, 'f16', null, gl.LINEAR),
      G: texture(gl, N, N, 'f16', null, gl.LINEAR), H: texture(gl, N, N, 'f16', null, gl.LINEAR),
      M: texture(gl, N, N, 'u8', null, gl.LINEAR), probe: texture(gl, 1, 1, 'u8'), pack: texture(gl, N, N, 'u8'),
    };
    for (const t of [D.T, D.U, D.G, D.H]) { gl.bindFramebuffer(gl.FRAMEBUFFER, t.fb); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT); }
    gl.bindTexture(gl.TEXTURE_2D, D.M.t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, maskCanvas);
  }
  dishStep(o, ghost) {
    const D = this.dish, p = this.p, gl = this.gl;
    use(gl, p.dUpdate, { uD: [D.N, D.N], uGoal: D.goal, uO: D.origin, uSA4: o.sa, uRA4: o.ra, uSO4: o.so, uGW4: o.gw, uAlive: o.alive, uWX4: o.wx, uWY4: o.wy, uWW: o.ww, uSS: 0.6, uSeed: this.nextSeed() }, { uA: D.A, uT: D.T, uM: D.M });
    this.draw(D.B.fb, D.B.w, D.B.h); [D.A, D.B] = [D.B, D.A];
    use(gl, p.dDeposit, { uD: [D.N, D.N], uAlive: o.alive, uDep: [o.dep, o.dep, o.dep, o.dep] }, { uA: D.A });
    this.points(D.T.fb, D.N, D.N, D.n);
    use(gl, p.dDiffuse, { uD: [D.N, D.N], uDecay4: o.decay, uAlive: o.alive, uGoalFood: o.goalFood, uFood: 1.2, uMix: 0.4 }, { uT: D.T, uM: D.M });
    this.draw(D.U.fb, D.N, D.N); [D.T, D.U] = [D.U, D.T];
    if (ghost) { use(gl, p.dGhost, { uD: [D.N, D.N] }, { uT: D.T, uG: D.G }); this.draw(D.H.fb, D.N, D.N); [D.G, D.H] = [D.H, D.G]; }
  }
  dishProbe() {
    const D = this.dish, gl = this.gl;
    use(gl, this.p.dProbe, { uD: [D.N, D.N], uGoal: D.goal }, { uT: D.T });
    this.draw(D.probe.fb, 1, 1);
    const px = new Uint8Array(4); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
    return Array.from(px, (v) => { const x = v / 255; return x >= 0.999 ? 999 : 2 * x / (1 - x); });
  }
  dishRead(which, k) {
    const D = this.dish, gl = this.gl;
    use(gl, this.p.dPack, { uD: [D.N, D.N], uK: k }, { uT: which === 'ghost' ? D.G : D.T });
    this.draw(D.pack.fb, D.N, D.N);
    const px = new Uint8Array(D.N * D.N * 4); gl.readPixels(0, 0, D.N, D.N, gl.RGBA, gl.UNSIGNED_BYTE, px);
    return px; // rows from y = 0 (top of the dish domain)
  }
  dishDisplay(o) {
    const gl = this.gl, D = this.dish;
    use(gl, this.p.dDisplay, { uOff: o.off, uRes: o.res, uC0: o.c[0], uC1: o.c[1], uC2: o.c[2], uC3: o.c[3], uAlive: o.alive }, { uT: D.T, uG: D.G, uM: D.M });
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(o.off[0], o.off[1], o.res[0], o.res[1]);
    gl.enable(gl.SCISSOR_TEST); gl.scissor(Math.max(0, o.off[0]), Math.max(0, o.off[1]), o.res[0], o.res[1]);
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.bindVertexArray(this.vao); gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.disable(gl.BLEND); gl.disable(gl.SCISSOR_TEST);
  }
}
