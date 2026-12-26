import * as THREE from '../three/three.module.js';
// 저승문 (US-152). antenna.js와 같은 방식: 셀 셰이딩, 왼쪽 위 빛, 1칸 어두운 윤곽, 도트 해상도로 직접 렌더. 월드 1 = 1픽셀.
// 점은 아이 사진(1659x2212로 본 좌표)에서 딴 것. 입구(y 880 아래)만 주인공이 들어가게 세로로 늘렸다.
const OUTLINE = [28, 14, 22], W = 208, H = 192, GROUND = 6, K = 0.1146, CX = 745;
const LINE = 0x4b2f8f, BODY = [0xa58be0, 0x967ad6, 0x886ccb], PANEL = [0x7c60c0, 0x7156b5, 0], LIGHT = [0xcdb8ff, 0xe3d6ff, 0xf6f0ff, 0xffffff];
const gm = new THREE.DataTexture(new Uint8Array([120,115,130,255, 170,166,178,255, 220,217,225,255, 255,252,255,255]), 4, 1, THREE.RGBAFormat);
gm.minFilter = gm.magFilter = THREE.NearestFilter; gm.needsUpdate = true;
const toon = c => new THREE.MeshToonMaterial({ color: c, gradientMap: gm }), flat = c => new THREE.MeshBasicMaterial({ color: c });
const OPEN_H = 76, sy = y => y < 880 ? (880 - y) * K + OPEN_H : (1250 - y) / 370 * OPEN_H;
const V = ([x, y]) => new THREE.Vector2((x - CX) * K, sy(y));
const curve = pts => pts.length < 3 ? pts.map(V) : new THREE.SplineCurve(pts.map(V)).getPoints(24);
const join = (...segs) => segs.flatMap(curve).filter((p, i, a) => !i || p.distanceTo(a[i-1]) > 0.05);

// a: 사진 선 그대로(기울기까지). 왼쪽에서 잘린 끝만 오른쪽 폭을 보고 채움
const A = {
  t1: [[[-72,590],[-80,420],[-68,245]], [[-68,245],[20,195],[200,152],[500,125],[1000,106],[1570,85]], [[1570,85],[1550,250],[1568,360],[1545,455]], [[1545,455],[1440,435],[1000,418],[700,422],[400,455],[150,500],[0,558],[-72,590]]],
  p1: [[[183,462],[178,360],[190,255]], [[190,255],[380,245],[650,205],[900,190],[1150,200],[1290,225],[1340,270],[1358,330],[1345,410]]],
  p1b: [[1345,425],[1000,418],[700,422],[400,455],[183,492]],
  t2: [[[5,960],[14,800],[12,690],[0,558]], [[0,558],[150,500],[400,455],[700,422],[1000,418],[1430,435]], [[1430,435],[1452,600],[1447,755]], [[1447,755],[1300,712],[1000,678],[700,700],[400,780],[230,850],[90,950],[5,960]]],
  p2: [[[238,845],[255,680],[275,548]], [[275,548],[550,543],[900,560],[1385,585]], [[1385,585],[1400,660],[1440,745]]],
  p2b: [[1440,752],[1300,712],[1000,678],[700,700],[400,780],[238,845]],
  t3: [[[10,1250],[35,1060],[90,950],[230,850],[400,780],[700,700],[1000,678],[1300,712],[1475,772]], [[1475,772],[1458,900],[1440,1080],[1428,1250]], [[1428,1250],[1090,1250]]],
  open: [[[310,1250],[325,1100],[350,985],[410,880]], [[410,880],[700,885],[950,915],[1130,960]], [[1130,960],[1135,1020],[1098,1100],[1090,1250]]],
};
// b: 같은 선을 좌우로 고르게 편 것 (성문이 똑바로 서게)
const mir = pts => pts.map(([x,y]) => [2*CX - x, y]).reverse(), sym = half => [...half, ...mir(half)];
const arc1 = sym([[-65,520],[60,480],[300,440],[600,422]]), arc2 = sym([[15,960],[80,880],[230,800],[450,725],[650,692]]);
const B = {
  t1: [[[-65,520],[-78,350],[-75,170]], sym([[-75,170],[60,140],[400,112],[650,105]]), [[1565,170],[1568,350],[1555,520]], [...arc1].reverse()],
  p1: [[[150,440],[150,340],[165,275]], sym([[165,275],[260,232],[480,205],[650,198]]), [[1325,275],[1340,340],[1340,440]], [[1340,405],[1000,375],[745,370],[490,375],[150,405]]],
  t2: [[[15,960],[30,700],[20,480]], sym([[20,480],[300,400],[600,390]]), [[1470,480],[1460,700],[1475,960]], [...arc2].reverse()],
  p2: [[[245,755],[255,650],[270,555]], sym([[270,555],[500,545],[650,543]]), [[1220,555],[1235,650],[1245,755]], [[1245,755],[1000,665],[745,645],[490,665],[245,755]]],
  t3: [[[10,1250],[14,1080],[15,960]], arc2, [[1475,960],[1476,1080],[1480,1250]], [[1480,1250],[1180,1250]]],
  open: [[[310,1250],[325,1080],[350,960],[410,885]], sym([[410,885],[600,872],[700,870]]), [[1080,885],[1140,960],[1165,1080],[1180,1250]]],
};
const shape = pts => new THREE.Shape(pts);
function slab(g, sh, z0, z1, mat, bevel) {
  const geo = new THREE.ExtrudeGeometry(sh, { depth: z1 - z0 - 2*bevel, bevelEnabled: bevel > 0, bevelSize: bevel, bevelThickness: bevel, bevelOffset: -bevel, bevelSegments: 3 });
  geo.translate(0, 0, z0 + bevel); const m = new THREE.Mesh(geo, mat); m.castShadow = m.receiveShadow = true; g.add(m);
}
function stroke(g, pts, z, r) {
  const c = new THREE.CurvePath(); for (let i = 1; i < pts.length; i++) c.add(new THREE.LineCurve3(new THREE.Vector3(pts[i-1].x, pts[i-1].y, z), new THREE.Vector3(pts[i].x, pts[i].y, z)));
  for (const p of pts) { const d = new THREE.Mesh(new THREE.CircleGeometry(r, 14), flat(LINE)); d.position.set(p.x, p.y, z); g.add(d); }
  for (const l of c.curves) { const a = l.v1, b = l.v2, m = new THREE.Mesh(new THREE.PlaneGeometry(a.distanceTo(b), 2*r), flat(LINE)); m.position.set((a.x+b.x)/2, (a.y+b.y)/2, z); m.rotation.z = Math.atan2(b.y-a.y, b.x-a.x); g.add(m); }
}
// 입구 빛: 가장자리 연보라에서 가운데 흰빛으로 네 겹
function glow(g, open, z) {
  const xs = open.map(p => p.x), cx = (Math.min(...xs) + Math.max(...xs)) / 2;
  [1, .86, .7, .5].forEach((k, i) => { const m = new THREE.Mesh(new THREE.ShapeGeometry(shape(open.map(p => new THREE.Vector2(cx + (p.x - cx) * k, p.y * (k + (1-k)*.25))))), flat(LIGHT[i])); m.position.z = z + i * .1; g.add(m); });
}
function gateA() {
  const g = new THREE.Group(), open = join(...A.open);
  slab(g, shape(join(...A.t2)), 0, 8, toon(BODY[1]), 3);
  slab(g, shape([...join(...A.t3), ...[...open].reverse()]), 0, 10, toon(BODY[2]), 3);
  slab(g, shape(join(...A.t1)), 0, 14, toon(BODY[0]), 3);
  const pan = (l, b, c, z) => { const m = new THREE.Mesh(new THREE.ShapeGeometry(shape(join(...l, b))), flat(c)); m.position.z = z; g.add(m); };
  pan(A.p2, A.p2b, PANEL[1], 11); pan(A.p1, A.p1b, PANEL[0], 15);
  glow(g, open, 2);
  for (const l of [[...A.t3], A.open, A.p2, A.p1, A.t1, A.t2.slice(0,1), A.t2.slice(2,3)]) stroke(g, join(...l), 20, 1.3);
  return g;
}
function gateB() {
  const g = new THREE.Group(), open = join(...B.open), BACK = -18;
  const tier = (t, p, i, z) => { const s = shape(join(...t)); slab(g, s, BACK, z - 5, toon(PANEL[i]), 0);
    const f = shape(join(...t)); f.holes.push(new THREE.Path(join(...p).reverse())); slab(g, f, z - 7, z, toon(BODY[i]), 1.5); };
  slab(g, shape([...join(...B.t3), ...[...open].reverse()]), BACK, 4, toon(BODY[2]), 1.5);
  tier(B.t2, B.p2, 1, 13); tier(B.t1, B.p1, 0, 24);
  // 두꺼운 벽 안쪽(문틀): 빛은 문틀 안에서만 보인다
  const cx = 0, inner = open.map(p => new THREE.Vector2(cx + (p.x - cx) * .9, p.y * .93));
  const jamb = new THREE.Mesh(new THREE.ShapeGeometry(shape(open)), flat(0x6448ab)); jamb.position.z = BACK + .5; g.add(jamb);
  const jx = open.map(p => p.x), jf = new THREE.Mesh(new THREE.PlaneGeometry(Math.max(...jx) - Math.min(...jx), 4 - BACK), flat(0x6448ab)); jf.rotation.x = -Math.PI/2; jf.position.z = (4+BACK)/2; g.add(jf);
  glow(g, inner, BACK + 1);
  // 층 가장자리와 안쪽 테두리(원화의 선)를 가는 보라 선으로
  stroke(g, open, 4.3, .8); stroke(g, join(...B.p2.slice(0,3)), 13.3, .6); stroke(g, join(...B.p1.slice(0,3)), 24.3, .6);
  stroke(g, join(B.t1[3]), 24.3, .8); stroke(g, join(arc2), 4.3, .6);
  const xs = inner.map(p => p.x), fl = new THREE.Mesh(new THREE.PlaneGeometry(Math.max(...xs) - Math.min(...xs), 4 - BACK), flat(LIGHT[1])); fl.rotation.x = -Math.PI/2; fl.position.set((Math.max(...xs)+Math.min(...xs))/2, .1, (4+BACK)/2); g.add(fl);
  // 살짝 위에서 본 것처럼 기울임: 앞으로 나온 층이 아래로 내려와 윗면이 보인다
  const o = new THREE.Group(); o.matrixAutoUpdate = false; o.matrix.set(1,0,0,0, 0,1,-.26,1, 0,0,1,0, 0,0,0,1); o.add(g); return o;
}
const renderer = new THREE.WebGLRenderer({ antialias: false, alpha: true, preserveDrawingBuffer: true });
renderer.setSize(W, H, false); renderer.setClearColor(0, 0); renderer.shadowMap.enabled = true; renderer.shadowMap.type = THREE.BasicShadowMap;
const scene = new THREE.Scene(); scene.add(new THREE.AmbientLight(0xc4a8ff, 1.35));
const dl = new THREE.DirectionalLight(0xffffff, 2.3); dl.position.set(-70, 190, 150); dl.target.position.set(0, 80, 0); scene.add(dl, dl.target);
dl.castShadow = true; dl.shadow.mapSize.set(2048, 2048); Object.assign(dl.shadow.camera, { left: -140, right: 140, top: 140, bottom: -140, near: 1, far: 500 }); dl.shadow.bias = -0.002; dl.shadow.normalBias = 0.5;
const cam = new THREE.OrthographicCamera(-W/2, W/2, H - GROUND, -GROUND, 0.1, 300); cam.position.z = 150;
function shot(model) {
  scene.add(model); renderer.render(scene, cam); scene.remove(model);
  const c = document.createElement('canvas'); c.width = W; c.height = H; const x = c.getContext('2d'); x.drawImage(renderer.domElement, 0, 0);
  x.clearRect(0, H - GROUND, W, GROUND); // 발은 바닥 줄에서 반듯하게 끝난다
  const id = x.getImageData(0, 0, W, H), d = id.data, o = new Uint8ClampedArray(d);
  for (let y = 0; y < H; y++) for (let i = 0; i < W; i++) { const k = (y*W+i)*4;
    if (o[k+3] > 100) d[k+3] = 255;
    else if ([[1,0],[-1,0],[0,1],[0,-1]].some(([a,b]) => { const u = i+a, v = y+b; return u>=0 && v>=0 && u<W && v<H && o[(v*W+u)*4+3] > 100; })) { d[k]=OUTLINE[0]; d[k+1]=OUTLINE[1]; d[k+2]=OUTLINE[2]; d[k+3]=255; } else d[k+3] = 0; }
  x.putImageData(id, 0, 0); return c;
}
const pics = { 'front-a': shot(gateA()), 'front-b': shot(gateB()) };
const bbox = (c, ok = (r,g,b,a) => a > 0) => { const w = c.width, d = c.getContext('2d').getImageData(0,0,w,c.height).data; let b = [1e9,1e9,-1,-1];
  for (let y=0;y<c.height;y++) for (let i=0;i<w;i++) { const k=(y*w+i)*4; if (ok(d[k],d[k+1],d[k+2],d[k+3])) b = [Math.min(b[0],i),Math.min(b[1],y),Math.max(b[2],i),Math.max(b[3],y)]; } return b; };
const isLight = (r,g,b,a) => a && LIGHT.some(l => Math.abs(r-(l>>16))<3 && Math.abs(g-(l>>8&255))<3 && Math.abs(b-(l&255))<3);
const load = async s => { const i = new Image(); i.src = s; await i.decode(); return i; };
const photo = await load('/concept/2026-12-26-jeoseungmun.jpg'), niro = await load('/spritecook/niro.png');
const nc = document.createElement('canvas'); nc.width = niro.width; nc.height = niro.height; nc.getContext('2d').drawImage(niro, 0, 0); const nb = bbox(nc);
const info = {}; for (const n in pics) info[n] = { size: [W,H], bbox: bbox(pics[n]), opening: bbox(pics[n], isLight) };
document.getElementById('msg').textContent = JSON.stringify({ ...info, niro: [niro.width, niro.height, ...nb], photo: [photo.width, photo.height] });

const Z = 2, PW = 440, cmp = document.createElement('canvas'); cmp.width = PW*4; cmp.height = 880; const x = cmp.getContext('2d');
x.fillStyle = '#e9e6ee'; x.fillRect(0,0,cmp.width,cmp.height); x.font = '18px sans-serif'; x.imageSmoothingEnabled = false;
const label = (t, i, r, c = '#000') => { x.fillStyle = c; x.fillText(t, i*PW + 12, r*440 + 26); };
const gate = (n, i, r, hero) => { const gx = i*PW + 12, gy = r*440 + 40; x.drawImage(pics[n], gx, gy, W*Z, H*Z);
  if (hero) { const o = info[n].opening, h = nb[3]-nb[1]+1, w = nb[2]-nb[0]+1, s = 64/h; x.drawImage(niro, nb[0], nb[1], w, h, gx + ((o[0]+o[2]+1)/2 - w*s/2)*Z, gy + (info[n].bbox[3]+1-64)*Z, w*s*Z, 64*Z); } };
const f = photo.width/1659; label('원화', 0, 0); x.drawImage(photo, 0, 0, 1659*f, 1400*f, 10, 40, 420, 420*1400/1659);
label('a (2배)', 1, 0); gate('front-a', 1, 0); label('b (2배)', 2, 0); gate('front-b', 2, 0);
label('실제 크기', 3, 0); x.drawImage(pics['front-a'], 3*PW+6, 60); x.drawImage(pics['front-b'], 3*PW+222, 60);
label('a + 주인공(높이 64)', 0, 1); gate('front-a', 0, 1, true); label('b + 주인공(높이 64)', 1, 1); gate('front-b', 1, 1, true);
x.fillStyle = '#141a3a'; x.fillRect(2*PW, 440, 2*PW, 440); label('밤 a', 2, 1, '#fff'); gate('front-a', 2, 1, true); label('밤 b', 3, 1, '#fff'); gate('front-b', 3, 1, true);
document.getElementById('views').append(cmp);
if (location.search.includes('save')) {
  for (const [n, c] of [...Object.entries(pics), ['compare', cmp]]) { const r = await fetch('/save/jeoseungmun/' + n + '.png', { method: 'POST', body: c.toDataURL('image/png') }); if (!r.ok) throw new Error(n); }
  document.getElementById('msg').textContent += ' saved';
}
