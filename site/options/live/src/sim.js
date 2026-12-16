// sim.js: a Physarum-style agent simulation on the GPU (WebGL2).
// Walkers live in a float texture (x, y, heading, life). Each step they sense the trail
// ahead, left and right, turn towards the strongest, move and deposit. The trail then
// spreads (3x3 tent blur) and fades. Everything stays in textures; nothing is read back
// to the CPU.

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
uniform sampler2D uT, uM; uniform vec2 uD, uView; uniform float uScroll, uScale, uK, uFront, uCalm, uTime, uHide, uFine;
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
  // below uFine (page px) the culture is finer: the same flow shows as threads and slimmer veins
  float fine = smoothstep(uFine - 100.0, uFine + 200.0, page.y);
  // only the dense core of a trunk is body; the rest of it shows as a thin translucent fringe
  float v = 1.0 - exp(-tv.x * 0.16);
  v = mix(v, clamp((v - 0.5) / 0.5, 0.0, 1.0), fine);
  float e = 1.0 - exp(-tv.y * mix(0.25, 0.12, fine));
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
  vec3 fresh = vec3(0.52, 0.78, 0.94), vein = vec3(0.16, 0.48, 0.80), old = vec3(0.06, 0.27, 0.58);
  vec3 vc = mix(fresh, vein, smoothstep(0.25, 0.8, vv));
  vc = mix(vc, old, smoothstep(0.35, 0.95, e) * 0.8);
  float rim = smoothstep(0.08, 0.2, vv) * (1.0 - smoothstep(0.22, 0.45, vv));
  vc = mix(vc, vec3(0.03, 0.15, 0.36), rim * 0.5);
  vec3 n = normalize(vec3(-gx * 0.6, gy * 0.6, 1.0));
  float spec = pow(max(dot(n, normalize(vec3(-0.5, 0.6, 0.65))), 0.0), 22.0);
  vc += spec * 0.16 * body;
  vc *= 1.0 + 0.05 * wave * body;
  float core = smoothstep(0.55, 0.95, vv);
  float va = body * mix(0.78, 0.92, rim) * (1.0 - 0.2 * core) * mix(1.0, 0.75, fan);
  float ta = thread * 0.32 * (1.0 - body);
  acc = vec4(vec3(0.30, 0.56, 0.80) * ta, ta) + acc * (1.0 - ta);
  acc = vec4(vc * va, va) + acc * (1.0 - va);
  // on a phone the culture passes under the words: hide it there
  // fade over the blurred wall first, so veins thin out before the words instead of being cut off at a ruled line
  // (on a desktop the walkers turn at the wall; the fade still tapers what reaches it, so no vein ends bluntly)
  float under = max(uHide * smoothstep(0.15, 0.7, texture(uM, uv).r), smoothstep(0.3, 0.85, wall) * mix(0.9, 1.0, uHide));
  acc *= 1.0 - under;
  o = acc;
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
  constructor(canvas, progs) {
    const gl = makeGL(canvas); if (!gl) throw new Error('no webgl2 float');
    this.gl = gl; this.canvas = canvas;
    this.vao = gl.createVertexArray();
    this.seed = (Math.random() * 1e9) >>> 0;
    if (progs) { this.p = progs; return; }
    const P = (vs, fs) => program(gl, vs, fs);
    this.p = {
      pUpdate: P(VS_FULL, PAGE_UPDATE), pDeposit: P(PAGE_DEPOSIT_VS2, DEPOSIT_FS), pDiffuse: P(VS_FULL, PAGE_DIFFUSE), pDisplay: P(VS_FULL, PAGE_DISPLAY),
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
    use(gl, this.p.pDisplay, { uD: [P.W, P.H], uView: [o.vw, o.vh], uScroll: o.scroll, uScale: o.scale, uK: o.k, uFront: o.front, uCalm: 0.85, uTime: o.time, uHide: o.hide, uFine: o.fine ?? 1e9 }, { uT: P.T, uM: P.M });
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT);
    this.draw(null, this.canvas.width, this.canvas.height);
  }
}

/* ---------------- scene culture ----------------
   The same walkers, trail and shading as the page, but guided. A guide texture, drawn on the CPU
   from the story, says where food lies (g), where the culture is starved (r) and where it is
   stained (b). The walkers find the food and lay the strands themselves; starved strands lose
   their flow, thin, pale and leave a dry trace (kept in the trail's b channel). */
const SCENE_UPDATE = GLSL_HEAD + `
uniform sampler2D uA, uT, uG; uniform vec2 uD, uO;
uniform float uSA, uRA, uSO, uSS, uThr, uFeed, uJit, uTire; uniform uint uSeed; uniform int uActive;
out vec4 o;
bool blocked(vec2 p){ return p.x < 1.0 || p.y < 1.0 || p.x > uD.x - 1.0 || p.y > uD.y - 1.0; }
float sens(vec2 p){ if (blocked(p)) return -10.0; vec4 g = texture(uG, p / uD); return texture(uT, p / uD).r + uFeed * g.g - 6.0 * g.r; }
void main(){
  ivec2 c = ivec2(gl_FragCoord.xy); vec4 a = texelFetch(uA, c, 0);
  int id = c.y * textureSize(uA, 0).x + c.x;
  if (id >= uActive) { o = vec4(a.xyz, -1.0); return; }
  uint s = hashu(uint(id) * 1664525u + uSeed);
  if (a.w <= 0.0 || blocked(a.xy) || texture(uG, a.xy / uD).r > 0.6) {
    for (int i = 0; i < 24; i++) {
      vec2 p = vec2(rnd(s) * uD.x, rnd(s) * uD.y);
      vec4 g = texture(uG, p / uD);
      if (g.r < 0.3 && g.g > 0.04 && (texture(uT, p / uD).r > uThr || g.g > 0.2 || rnd(s) < 0.12)) { o = vec4(p, rnd(s) * 6.2831853, 40.0 + rnd(s) * 220.0); return; }
    }
    // nothing found this time: rest a step, and only now and then start again from the source
    if (rnd(s) > 0.15) { o = vec4(a.xyz, -1.0); return; }
    vec2 q = uO + (vec2(rnd(s), rnd(s)) - 0.5) * 3.0; o = vec4(q, 1.5707963 + (rnd(s) - 0.5) * 1.2, 30.0 + rnd(s) * 160.0); return;
  }
  float h = a.z; vec2 p = a.xy;
  // a walker that strays from the food tires fast, so the culture keeps to the story's paths
  vec4 gh = texture(uG, p / uD);
  float tire = gh.g < 0.015 ? uTire : gh.g < 0.035 ? 2.0 : 1.0;
  vec2 edge = min(p, uD - p);
  if (min(edge.x, edge.y) < 6.0) tire += 6.0;
  float F = sens(p + vec2(cos(h), sin(h)) * uSO);
  float L = sens(p + vec2(cos(h - uSA), sin(h - uSA)) * uSO);
  float R = sens(p + vec2(cos(h + uSA), sin(h + uSA)) * uSO);
  float r = rnd(s);
  if (F >= L && F >= R) {} else if (F < L && F < R) h += (r < 0.5 ? -uRA : uRA); else if (L > R) h -= uRA; else h += uRA;
  h += (rnd(s) - 0.5) * uJit;
  vec2 np = p + vec2(cos(h), sin(h)) * uSS;
  if (blocked(np)) { h = rnd(s) * 6.2831853; np = p; }
  o = vec4(np, h, a.w - tire);
}`;
const SCENE_DIFFUSE = GLSL_HEAD + `
uniform sampler2D uT, uG; uniform vec2 uD; uniform float uDecay, uFood, uEst, uMix, uStarve, uDry, uDyeKeep;
out vec4 o;
void main(){
  vec2 px = 1.0 / uD, uv = gl_FragCoord.xy * px;
  vec4 c = texture(uT, uv);
  vec4 b = (texture(uT, uv + px * vec2(0.5, 0.5)) + texture(uT, uv + px * vec2(-0.5, 0.5)) + texture(uT, uv + px * vec2(0.5, -0.5)) + texture(uT, uv + px * vec2(-0.5, -0.5))) * 0.25;
  vec4 g = texture(uG, uv);
  // the thin food of a corridor only leads the walkers; richer food (a node, a growing tip) pools
  float t = mix(c.r, b.r, uMix) * (1.0 - uDecay) + max(g.g - 0.18, 0.0) * uFood * 1.6;
  t *= 1.0 - g.r * uStarve; t = min(t, 40.0);
  // where the culture has been, a dry trace stays and fades slowly
  float v = 1.0 - exp(-t * 0.16);
  // only what is starved leaves a husk; living veins have none
  float dry = max(c.b * uDry, v * step(0.04, g.r));
  // dye: taken up where the stain lies and the culture flows, carried a little along the vein,
  // and lost slowly where the stain is lifted; it never sits off the culture
  float dye = mix(c.a, max(c.a, b.a), 0.5) * uDyeKeep;
  dye = max(dye, g.b * smoothstep(0.1, 0.3, v));
  dye *= smoothstep(0.1, 0.3, v);
  o = vec4(t, mix(c.g, t, uEst), dry, min(dye, 1.0));
}`;
// the page's own shading, with the ground left to the page and three additions: the stain,
// the dry trace of what withered, and the goal, a flake of food people set
const SCENE_DISPLAY = PAGE_DISPLAY
  .replace('uniform sampler2D uT, uM;', 'uniform sampler2D uT, uM, uG, uF; uniform vec3 uGoal, uGoal2; uniform float uGoalA, uGoalA2, uPulse;')
  .replace('float al = (abs(mot - 0.5) * 0.10 + (grain - 0.5) * 0.04) * calm; al = max(al, 0.0);', 'float al = 0.0;')
  .replace('vc = mix(vc, old, smoothstep(0.35, 0.95, e) * 0.8);', `vc = mix(vc, old, smoothstep(0.35, 0.95, e) * 0.8);
  float dye = clamp(texture(uT, uv).a * 1.2, 0.0, 1.0) * (1.0 - uPulse);
  vec3 fu = mix(vec3(0.86, 0.36, 0.62), vec3(0.66, 0.11, 0.40), smoothstep(0.25, 0.8, vv));
  vc = mix(vc, fu, dye * 0.95);`)
  .replace('vc = mix(vc, vec3(0.03, 0.15, 0.36), rim * 0.5);', `vc = mix(vc, mix(vec3(0.03, 0.15, 0.36), vec3(0.36, 0.05, 0.20), dye), rim * 0.5);
  // a pulse of flow running along a vein: brighter than the vein it runs in
  float glow = texture(uG, uv).b * uPulse * smoothstep(0.03, 0.25, vv);
  vc = mix(vc, vec3(0.84, 0.97, 1.0), glow * 0.85); vc += glow * 0.18;`)
  .replace('acc = vec4(vec3(0.30, 0.56, 0.80) * ta, ta) + acc * (1.0 - ta);', `// the food people set: pale flakes under the culture
  acc = flakeOver(flakeOver(acc, tp, uGoal, uGoalA), tp, uGoal2, uGoalA2);
  // what withered: the empty husk of a tube, pale inside, a dry brown wall
  vec2 q = px * 1.3;
  float dd = (texture(uT, uv).b * 2.0 + texture(uT, uv + vec2(q.x, 0.0)).b + texture(uT, uv - vec2(q.x, 0.0)).b + texture(uT, uv + vec2(0.0, q.y)).b + texture(uT, uv - vec2(0.0, q.y)).b) / 6.0;
  float gone = 1.0 - smoothstep(0.05, 0.25, vv);
  float fill = smoothstep(0.35, 0.8, dd) * 0.34 * gone;
  float wall2 = smoothstep(0.12, 0.4, dd) * (1.0 - smoothstep(0.4, 0.8, dd)) * 0.32 * gone;
  acc = vec4(vec3(0.82, 0.87, 0.91) * fill, fill) + acc * (1.0 - fill);
  acc = vec4(vec3(0.50, 0.59, 0.70) * wall2, wall2) + acc * (1.0 - wall2);
  ta *= 1.0 - firm;
  float haze = trl * 0.55 * (1.0 - body) * (1.0 - 0.5 * thread);
  acc = vec4(vec3(0.42, 0.72, 0.94) * haze, haze) + acc * (1.0 - haze);
  acc = vec4(vec3(0.30, 0.56, 0.80) * ta, ta) + acc * (1.0 - ta);`)
  .replace('float core = smoothstep(0.55, 0.95, vv);', `float core = smoothstep(0.55, 0.95, vv);
  // worked out: the vein has set. A narrow, firm tube with a dark wall, a clear core and a hard gloss
  vec4 fld = texture(uF, uv); float firm = fld.r, trl = fld.g;
  float setb = smoothstep(0.14, 0.24, vv);
  float setrim = setb * (1.0 - smoothstep(0.26, 0.42, vv));
  vec3 tube = mix(vec3(0.10, 0.36, 0.68), vec3(0.03, 0.17, 0.40), setrim);
  float sspec = pow(max(dot(n, normalize(vec3(-0.4, 0.7, 0.6))), 0.0), 48.0);
  tube += sspec * 0.55 + smoothstep(0.6, 0.95, vv) * vec3(0.06, 0.10, 0.12);
  vc = mix(vc, tube, firm);
  body = mix(body, setb, firm);
  // a trail: a cool light laid on the vein by a right outcome, fading unless it is laid again
  // g: the trail's breadth, b: its bright core along the middle of the vein
  float trc = fld.b * smoothstep(0.05, 0.2, vv);
  vc = mix(vc, vec3(0.30, 0.62, 0.92), trl * 0.35 * body);
  vc = mix(vc, vec3(0.94, 0.995, 1.0), trc * 0.92); vc += trc * 0.08;
  body = max(body, trc * 0.9);`)
  .replace(/float under = [^;]*;/, 'float under = 0.0;')
  .replace('vec2 S(vec2 uv){', `vec4 flakeOver(vec4 acc, vec2 tp, vec3 g, float ga){
  if (ga <= 0.0) return acc;
  float gd = length((tp - g.xy) * vec2(1.0, 1.35)) / g.z;
  float fl = (1.0 - smoothstep(0.75, 1.0, gd + 0.08 * vh(tp * 0.9))) * ga;
  acc = vec4(vec3(0.07, 0.25, 0.50) * fl * 0.85, fl * 0.85) + acc * (1.0 - fl * 0.85);
  float e = fl * 0.25 * smoothstep(0.55, 1.0, gd);
  return vec4(vec3(0.62, 0.52, 0.36) * e, e) + acc * (1.0 - e);
}
vec2 S(vec2 uv){`);

class Culture extends Engine {
  constructor(canvas) {
    super(canvas, {});
    const P = (vs, fs) => program(this.gl, vs, fs);
    this.p = { sUpdate: P(VS_FULL, SCENE_UPDATE), sDeposit: P(PAGE_DEPOSIT_VS2, DEPOSIT_FS), sDiffuse: P(VS_FULL, SCENE_DIFFUSE), sDisplay: P(VS_FULL, SCENE_DISPLAY) };
  }
  init(W, H, aw, ah, origin) {
    const gl = this.gl, old = this.sc;
    if (old) [old.A, old.B, old.T, old.U, old.G, old.F, old.Z].forEach((x) => { gl.deleteTexture(x.t); gl.deleteFramebuffer(x.fb); });
    const n = aw * ah, a = new Float32Array(n * 4);
    for (let i = 0; i < n; i++) { a[i * 4] = origin[0] + (Math.random() - 0.5) * 2; a[i * 4 + 1] = origin[1] + (Math.random() - 0.5) * 2; a[i * 4 + 2] = Math.random() * 6.283; a[i * 4 + 3] = Math.random() * 120; }
    this.sc = { W, H, n, origin, A: texture(gl, aw, ah, 'agents', a), B: texture(gl, aw, ah, 'agents', a),
      T: texture(gl, W, H, 'f16', null, gl.LINEAR), U: texture(gl, W, H, 'f16', null, gl.LINEAR),
      G: texture(gl, W, H, 'u8', null, gl.LINEAR), F: texture(gl, W, H, 'u8', null, gl.LINEAR), Z: texture(gl, 1, 1, 'u8', new Uint8Array(4)) };
    for (const t of [this.sc.T, this.sc.U]) { gl.bindFramebuffer(gl.FRAMEBUFFER, t.fb); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT); }
  }
  guide(source) {
    const gl = this.gl; gl.bindTexture(gl.TEXTURE_2D, this.sc.G.t);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, source);
  }
  // the state of each part: r, how firmly it is worked out; g, the trail on it
  field(source) {
    const gl = this.gl; gl.bindTexture(gl.TEXTURE_2D, this.sc.F.t);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, source);
  }
  step(active) {
    const P = this.sc, p = this.p;
    const k = this.knobs || {};
    use(this.gl, p.sUpdate, { uD: [P.W, P.H], uO: P.origin, uSA: 0.5, uRA: 0.42, uSO: 8.0, uSS: 1.0, uThr: 0.6, uFeed: k.feed ?? 0.8, uJit: k.jit ?? 0.6, uTire: k.tire ?? 6.0, uSeed: this.nextSeed(), uActive: active }, { uA: P.A, uT: P.T, uG: P.G });
    this.draw(P.B.fb, P.B.w, P.B.h);
    [P.A, P.B] = [P.B, P.A];
    use(this.gl, p.sDeposit, { uD: [P.W, P.H], uActive: active, uDep: [k.dep ?? 0.6, 0, 0, 0], uBase: 0 }, { uA: P.A });
    this.points(P.T.fb, P.W, P.H, P.n);
    use(this.gl, p.sDiffuse, { uD: [P.W, P.H], uDecay: 0.09, uFood: 0.9, uEst: 0.006, uMix: 0.4, uStarve: 0.22, uDry: k.dry ?? 0.99985, uDyeKeep: 0.997 }, { uT: P.T, uG: P.G });
    this.draw(P.U.fb, P.W, P.H);
    [P.T, P.U] = [P.U, P.T];
  }
  display(o) {
    const gl = this.gl, P = this.sc;
    use(gl, this.p.sDisplay, { uD: [P.W, P.H], uView: [o.vw, o.vh], uScroll: 0, uScale: o.scale, uK: o.k, uFront: 1e5, uCalm: 0, uTime: o.time, uHide: 0, uFine: 1e9, uGoal: o.goal, uGoalA: o.goalA, uGoal2: o.goal2, uGoalA2: o.goalA2, uPulse: o.pulse || 0 }, { uT: P.T, uM: P.Z, uG: P.G, uF: P.F });
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT);
    this.draw(null, this.canvas.width, this.canvas.height);
  }
}
