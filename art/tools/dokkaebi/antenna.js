import * as THREE from '../three/three.module.js';
// 빛나는 안테나 (US-151). props.js와 같은 방식: 4단 셀 셰이딩, 왼쪽 위 빛, 1칸 어두운 윤곽, 도트 해상도로 직접 렌더.
// 비율은 아이 그림에서 잰 값: 막대 421, 가로 막대 408, 고리 290x210. 월드 1 = 1픽셀.
const OUTLINE = [28, 14, 22], S = 96;
const gm = new THREE.DataTexture(new Uint8Array([105,100,110,255, 160,158,165,255, 215,212,218,255, 255,252,255,255]), 4, 1, THREE.RGBAFormat);
gm.minFilter = gm.magFilter = THREE.NearestFilter; gm.needsUpdate = true;
const toon = c => new THREE.MeshToonMaterial({ color: c, gradientMap: gm });
const flat = c => new THREE.MeshBasicMaterial({ color: c });
const BLACK = 0x34323e, YELLOW = 0xf7cf1d;
const JOINT = 53, FOOT = 5, BAR = 47, LOOP_H = 33, LOOP_W = 25; // 아래에서 위로 센 픽셀

// 고리 선: 가로 막대에 닿는 아래는 좁고 위는 넓은 물방울
function loopPoints(k = 1, n = 48) {
  const pts = [];
  for (let i = 0; i < n; i++) { const a = i / n * Math.PI * 2, t = (1 - Math.cos(a)) / 2; // t: 0=아래, 1=위
    pts.push(new THREE.Vector2(Math.sin(a) * LOOP_W/2 * k * (0.72 + 0.36*t), JOINT + LOOP_H/2 + (t - 0.5) * LOOP_H * k)); }
  return pts;
}
function antenna(glow) {
  const g = new THREE.Group(), m = toon(BLACK);
  const rod = (len, x, y, rz) => { const o = new THREE.Mesh(new THREE.CapsuleGeometry(2.1, len - 4.2, 8, 16), m); o.position.set(x, y, 0); o.rotation.z = rz; g.add(o); };
  rod(JOINT - FOOT, 0, (JOINT + FOOT) / 2, 0);
  rod(BAR, 0, JOINT, Math.PI / 2);
  // 왼쪽 위 빛: 세로 막대 왼쪽, 가로 막대 위쪽에 1픽셀 밝은 줄
  const lit = (w, h, x, y) => { const o = new THREE.Mesh(new THREE.PlaneGeometry(w, h), flat(0x676475)); o.position.set(x, y, 4); g.add(o); };
  lit(1, JOINT - FOOT - 8, -1, (JOINT + FOOT) / 2 - 1); lit(BAR - 8, 1, 0, JOINT + 0.5);
  const curve = new THREE.CatmullRomCurve3(loopPoints().map(p => new THREE.Vector3(p.x, p.y, 0)), true);
  g.add(new THREE.Mesh(new THREE.TubeGeometry(curve, 96, 1.3, 10, true), m));
  const fill = (k, z, mt) => { const o = new THREE.Mesh(new THREE.ShapeGeometry(new THREE.Shape(loopPoints(k))), mt); o.position.z = z; g.add(o); };
  if (glow) { fill(1, -1, flat(0xffe838)); fill(0.72, -0.8, flat(0xfff27a)); fill(0.44, -0.6, flat(0xfffbd0)); }
  else { // 살짝 볼록한 노랑: 오른쪽 아래가 어둡고 왼쪽 위에 밝은 점
    fill(1, -1, flat(0xd9a514));
    const top = new THREE.Mesh(new THREE.ShapeGeometry(new THREE.Shape(loopPoints(0.86))), flat(YELLOW)); top.position.set(-1.2, 1, -0.8); g.add(top);
    const hi = new THREE.Mesh(new THREE.CircleGeometry(2.2, 16), flat(0xffee8a)); hi.position.set(-5, JOINT + LOOP_H*0.72, -0.6); g.add(hi);
  }
  return g;
}
const renderer = new THREE.WebGLRenderer({ antialias: false, alpha: true, preserveDrawingBuffer: true });
renderer.setSize(S, S, false); renderer.setClearColor(0, 0);
const scene = new THREE.Scene(); scene.add(new THREE.AmbientLight(0xffffff, 0.7));
const dl = new THREE.DirectionalLight(0xffffff, 2.4); dl.position.set(-4, 5, 4); scene.add(dl);
const cam = new THREE.OrthographicCamera(-S/2 + 0.5, S/2 + 0.5, S, 0, 0.1, 100); cam.position.z = 50;

function shot(glow) {
  const model = antenna(glow); scene.add(model); renderer.render(scene, cam); scene.remove(model);
  const c = document.createElement('canvas'); c.width = c.height = S; const x = c.getContext('2d'); x.drawImage(renderer.domElement, 0, 0);
  const id = x.getImageData(0, 0, S, S), d = id.data, o = new Uint8ClampedArray(d);
  const near = (src, i, y) => [[1,0],[-1,0],[0,1],[0,-1]].some(([a,b]) => { const u = i+a, v = y+b; return u>=0 && v>=0 && u<S && v<S && src[(v*S+u)*4+3] > 100; });
  for (let y = 0; y < S; y++) for (let i = 0; i < S; i++) { const k = (y*S+i)*4;
    if (o[k+3] > 100) d[k+3] = 255; else if (near(o, i, y)) { d[k]=OUTLINE[0]; d[k+1]=OUTLINE[1]; d[k+2]=OUTLINE[2]; d[k+3]=255; } else d[k+3] = 0; }
  if (glow) { // 고리 둘레에만 부드러운 노란 빛 두 겹(빛줄기 없음)
    const pts = loopPoints(1, 96);
    for (let y = 0; y < S; y++) for (let i = 0; i < S; i++) { const k = (y*S+i)*4; if (d[k+3]) continue;
      const wx = i + 0.5 - S/2 + 0.5, wy = S - y - 0.5; if (wy < JOINT + 3) continue;
      const r = Math.min(...pts.map(p => Math.hypot(p.x - wx, p.y - wy)));
      const a = r < 4.4 ? 150 : r < 6.6 ? 70 : 0; if (a) { d[k]=255; d[k+1]=226; d[k+2]=60; d[k+3]=a; } }
  }
  x.putImageData(id, 0, 0); return c;
}
const pics = { idle: shot(false), glow: shot(true) };
const bbox = c => { const d = c.getContext('2d').getImageData(0,0,c.width,c.height).data; let b = [1e9,1e9,-1,-1];
  for (let y=0;y<c.height;y++) for (let i=0;i<c.width;i++) if (d[(y*c.width+i)*4+3]) b = [Math.min(b[0],i),Math.min(b[1],y),Math.max(b[2],i),Math.max(b[3],y)]; return b; };
const load = async s => { const i = new Image(); i.src = s; await i.decode(); return i; };
const photo = await load('/concept/2026-12-26-antenna.jpg'), niro = await load('/spritecook/niro.png');
const nc = document.createElement('canvas'); nc.width = niro.width; nc.height = niro.height; nc.getContext('2d').drawImage(niro, 0, 0);
document.getElementById('msg').textContent = JSON.stringify({ idle: bbox(pics.idle), glow: bbox(pics.glow), niro: [niro.width, niro.height, ...bbox(nc)], photo: [photo.width, photo.height] });

const small = (c, n) => { const o = document.createElement('canvas'); o.width = o.height = n; const x = o.getContext('2d'); x.imageSmoothingQuality = 'high'; x.drawImage(c, 0, 0, n, n); return o; };
const cmp = document.createElement('canvas'); cmp.width = 2060; cmp.height = 440; const x = cmp.getContext('2d');
x.fillStyle = '#bde'; x.fillRect(0, 0, cmp.width, cmp.height); x.font = '18px sans-serif'; x.fillStyle = '#000'; x.imageSmoothingEnabled = false;
const label = (t, px) => x.fillText(t, px, 24), Z = 3, base = 424;
const foot = (im, px, z, b) => x.drawImage(im, px, base - (b + 1) * z, im.width * z, im.height * z);
label('원화', 10); const k = photo.width / 2576; x.drawImage(photo, 860*k, 540*k, 900*k, 580*k, 10, 40, 450, 290);
label('idle (3배)', 480); foot(pics.idle, 480, Z, bbox(pics.idle)[3]);
label('glow (3배)', 780); foot(pics.glow, 780, Z, bbox(pics.glow)[3]);
const nb = bbox(nc)[3], s48 = small(pics.idle, 48), g48 = small(pics.glow, 48);
label('주인공 옆: 96 그대로', 1080); foot(niro, 1060, Z, nb); foot(pics.idle, 1290, Z, bbox(pics.idle)[3]);
label('주인공 옆: 48로 줄임', 1610); foot(niro, 1590, Z, nb); foot(g48, 1850, Z, bbox(g48)[3]);
label('48 실제 크기', 1930); x.drawImage(s48, 1930, 40); x.drawImage(g48, 1985, 40);
document.getElementById('views').append(cmp);
if (location.search.includes('save')) {
  for (const [n, c] of [...Object.entries(pics), ['compare', cmp]]) { const r = await fetch('/save/antenna/' + n + '.png', { method: 'POST', body: c.toDataURL('image/png') }); if (!r.ok) throw new Error(n); }
  document.getElementById('msg').textContent += ' saved';
}
