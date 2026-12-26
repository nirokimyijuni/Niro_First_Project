import * as THREE from '../three/three.module.js';
// 도깨비 상점 시안 (US-160·161): 방망이 a·b·c, 감투 a·b·c. 48x48, cube-set.js와 같은 방식(셀 셰이딩, 왼쪽 위 빛, 1칸 어두운 윤곽).
// 방망이는 아이 그림의 도깨비 방망이(손 쪽이 뾰족하고 끝이 둥근 물방울)가 바탕. 월드 1 = 1픽셀, y는 아래에서 위로.
const S = 48, OUTLINE = [28, 14, 22];
const gm = new THREE.DataTexture(new Uint8Array([105,100,110,255, 160,158,165,255, 215,212,218,255, 255,252,255,255]), 4, 1, THREE.RGBAFormat);
gm.minFilter = gm.magFilter = THREE.NearestFilter; gm.needsUpdate = true;
const toon = c => new THREE.MeshToonMaterial({ color: c, gradientMap: gm, side: THREE.DoubleSide }), flat = c => new THREE.MeshBasicMaterial({ color: c });
const GOLD = 0xffc928, GOLD_LIT = 0xfff0a0, GOLD_DARK = 0xb87a10, WHITE = 0xffffff, TAN = 0xe0bd80, WOOD = 0x9a5a34, RED = 0xd23a3a;
const HORN = 0xffd65c, ROOF = 0x3d6b85, VIOLET = 0x5c4f96, VIOLET_LIT = 0x8f80cc, GHOST = 0xa8b8ff;
const add = (g, geo, m, x = 0, y = 0, z = 0) => { const o = new THREE.Mesh(geo, m); o.position.set(x, y, z); g.add(o); return o; };
const px = (g, x, y, w, h, c, z) => add(g, new THREE.PlaneGeometry(w, h), flat(c), x+w/2, y+h/2, z);
const plus = (g, x, y, n, c, z = 40) => { px(g, x-n, y, 2*n+1, 1, c, z); px(g, x, y-n, 1, 2*n+1, c, z); };
const lathe = (g, pts, c) => add(g, new THREE.LatheGeometry(new THREE.SplineCurve(pts.map(p => new THREE.Vector2(...p))).getPoints(60).map(p => new THREE.Vector2(Math.max(0, p.x), p.y)), 40), toon(c));
const ball = (g, x, y, z, r, c) => add(g, new THREE.SphereGeometry(r, 16, 12), toon(c), x, y, z);
const band = (g, y, r, h, c) => add(g, new THREE.CylinderGeometry(r, r, h, 32), toon(c), 0, y, 0);
const starGeo = R => { const s = new THREE.Shape(); for (let i = 0; i < 10; i++) { const a = Math.PI/2 + i*Math.PI/5, r = i % 2 ? R*.48 : R; s[i ? 'lineTo' : 'moveTo'](Math.cos(a)*r, Math.sin(a)*r); } return new THREE.ShapeGeometry(s); };
function coin(g, x, y, z, r) { add(g, new THREE.CircleGeometry(r+1, 32), flat(GOLD_DARK), x, y, z); add(g, new THREE.CircleGeometry(r, 32), flat(GOLD), x, y, z+.1); add(g, starGeo(r*.95), flat(WHITE), x, y, z+.2); }

// ---- 방망이: 세로로 세워 만들고(손잡이 아래) 오른쪽 위로 45도 눕힌다. 칼 그림처럼 오른쪽을 본다 ----
function club(make) { const g = new THREE.Group(), c = new THREE.Group(); make(c); c.position.set(4, 4, 0); c.rotation.z = -Math.PI/4; g.add(c); return g; }
const clubA = () => { const g = club(c => {
  lathe(c, [[0,-1],[2.2,0],[3,8],[5,20],[7.6,32],[8.6,42],[6.6,50],[0,53.5]], TAN);
  band(c, 11.5, 4.1, 3, GOLD);
  for (const [x,y,z] of [[-3,24,5],[3,30,6],[-4,35,6.5],[3.5,41,7],[-2,46,6]]) ball(c, x, y, z, 2.9, GOLD); });
  plus(g, 42, 25, 2, GOLD_LIT); plus(g, 20, 40, 1, GOLD_LIT); return g; };
const clubB = () => { const g = club(c => {
  lathe(c, [[0,-2],[3.4,-1],[3.4,2],[2.6,4],[2.8,16],[7,22],[8.8,31],[8.8,43],[5.5,50],[0,52]], WOOD);
  for (const y of [5,9,13]) band(c, y, 3.5, 2.4, RED);
  band(c, 17.5, 4.8, 2.4, GOLD);
  for (const [x,y,z] of [[-8.4,27,1],[8.4,30,1],[-9,37,1],[9,41,1],[0,28,8],[-3,36,8],[4,38,8],[0,45,7]]) ball(c, x, y, z, 2.9, GOLD); });
  return g; };
const clubC = () => { const g = club(c => {
  lathe(c, [[0,-1],[2.4,0],[2.8,8],[4,17],[8,27],[10,37],[8.4,46],[0,51]], GOLD);
  for (const y of [2,6,10]) band(c, y, 3.2, 2.6, WOOD);
  band(c, 15, 4.6, 2, WHITE); });
  coin(g, 29.5, 29.5, 20, 6); plus(g, 40, 21, 2, WHITE); plus(g, 17, 38, 2, WHITE); plus(g, 44, 44, 1, GOLD_LIT); return g; };

// ---- 감투: 가운데 x=24, 아래 끝이 이마에 닿는다. 살짝 위에서 본 모습 ----
function hat(make) { const g = new THREE.Group(), h = new THREE.Group(); make(h); h.position.set(24, 7, 0); h.rotation.x = .22; g.add(h); return g; }
const hatA = () => { const g = hat(h => { // 옛 감투: 앞은 낮고 뒤는 높은 두 단
  lathe(h, [[17,0],[16.6,10],[15.4,24],[13.5,29],[8,31],[0,31.5]], VIOLET);
  const f = add(h, new THREE.CylinderGeometry(18.6, 19.4, 13, 40, 1, true), toon(VIOLET_LIT), 0, 6.5, 0); f.scale.z = 1.1;
  const b = add(h, new THREE.CylinderGeometry(19.7, 19.9, 3, 40, 1, true), toon(GOLD), 0, 1.5, 0); b.scale.z = 1.1; });
  for (const y of [23,28,33]) for (let x = 13 + (y%2)*3; x < 37; x += 6) px(g, x, y, 2, 1, VIOLET_LIT, 30); // 말총 그물무늬
  plus(g, 33, 31, 2, WHITE); plus(g, 15, 14, 1, WHITE); plus(g, 38, 40, 1, GOLD_LIT); return g; };
const hatB = () => { const g = hat(h => { // 도깨비 상점 지붕: 청록 바탕, 노란 뿔 둘, 동전
  for (const s of [-1,1]) { const c = add(h, new THREE.ConeGeometry(5, 17, 20), toon(HORN), s*13, 27, -2); c.rotation.z = -s*.3; }
  lathe(h, [[17.5,0],[17.6,8],[16.5,16],[12,22],[0,24]], ROOF);
  const b = add(h, new THREE.CylinderGeometry(19, 19.4, 4.5, 40, 1, true), toon(RED), 0, 2.2, 0); b.scale.z = 1.1; });
  coin(g, 24, 18, 30, 5.5); return g; };
const hatC = () => { const g = hat(h => { // 요술 감투: 옅은 하늘보라, 오른쪽 아래로 갈수록 비친다
  lathe(h, [[17.5,0],[17,8],[16.5,18],[14,26],[8,30],[0,31]], GHOST);
  const b = add(h, new THREE.CylinderGeometry(18.8, 19.2, 5, 40, 1, true), toon(WHITE), 0, 2.5, 0); b.scale.z = 1.1; });
  add(g, starGeo(6.5), flat(GOLD), 23.5, 23, 30); plus(g, 34, 32, 2, WHITE); plus(g, 13, 27, 1, WHITE); plus(g, 34, 17, 1, WHITE); return g; };

const renderer = new THREE.WebGLRenderer({ antialias: false, alpha: true, preserveDrawingBuffer: true }); renderer.setSize(S, S, false); renderer.setClearColor(0, 0);
const scene = new THREE.Scene(); scene.add(new THREE.AmbientLight(0xffffff, 0.7)); const dl = new THREE.DirectionalLight(0xffffff, 2.4); dl.position.set(-4, 5, 4); scene.add(dl);
const cam = new THREE.OrthographicCamera(0, S, S, 0, 0.1, 200); cam.position.z = 100;
const canvas = (w, h) => { const c = document.createElement('canvas'); c.width = w; c.height = h; const x = c.getContext('2d', { willReadFrequently: true }); x.imageSmoothingEnabled = false; return [c, x]; };
function shot(m, line = OUTLINE, fade = null) { scene.add(m); renderer.render(scene, cam); scene.remove(m);
  const [c, x] = canvas(S, S); x.drawImage(renderer.domElement, 0, 0);
  const id = x.getImageData(0,0,S,S), d = id.data, o = new Uint8ClampedArray(d);
  for (let y=0;y<S;y++) for (let i=0;i<S;i++) { const k=(y*S+i)*4;
    if (o[k+3]>100) d[k+3] = fade ? fade(i, y) : 255;
    else if ([[1,0],[-1,0],[0,1],[0,-1]].some(([a,b]) => { const u=i+a,v=y+b; return u>=0&&v>=0&&u<S&&v<S&&o[(v*S+u)*4+3]>100; })) { [d[k],d[k+1],d[k+2]]=line; d[k+3]=255; } else d[k+3]=0; }
  x.putImageData(id,0,0); return c; }
const pics = { 'club-a': shot(clubA()), 'club-b': shot(clubB()), 'club-c': shot(clubC()), 'hat-a': shot(hatA()), 'hat-b': shot(hatB()),
  'hat-c': shot(hatC(), [58, 52, 120], (i, y) => Math.round(255 - 135 * Math.min(1, Math.max(0, (i + y - 34) / 34)))) };
const bbox = c => { const d = c.getContext('2d').getImageData(0,0,c.width,c.height).data; let b=[99,99,-1,-1]; for (let y=0;y<c.height;y++) for (let i=0;i<c.width;i++) if (d[(y*c.width+i)*4+3]) b=[Math.min(b[0],i),Math.min(b[1],y),Math.max(b[2],i),Math.max(b[3],y)]; return b; };

// ---- 캐릭터: 게임(view/assets.rs cut_character)과 같은 방법으로 아이 그림에서 잘라 낸다 ----
const load = async s => { const i = new Image(); i.src = s; await i.decode(); return i; };
const sheet = await load('/concept/' + encodeURIComponent('게임 케릭터.png'));
// cut, 몸 위 끝, 이름 조각은 assets.rs 값. brow: 감투 아래 끝(원화 y), cx: 머리 가운데(원화 x), top 위쪽에는 안테나만 있다
const WHO = {
  niro: { cut:[34,147,182,265], top:176, bits:[], cx:121, brow:236 },
  ellie: { cut:[232,150,132,230], top:199, bits:[[232,150,35,14],[296,150,10,5]], cx:296, brow:238 },
  logan: { cut:[382,115,130,255], top:163, bits:[[468,115,7,4]], cx:463, brow:232 } };
function cut(w) { const [X,Y,W,H]=w.cut, [c,x]=canvas(W,H); x.drawImage(sheet,-X,-Y); x.fillStyle='rgb(200,200,195)'; for (const [a,b,p,q] of w.bits) x.fillRect(a-X,b-Y,p,q);
  const id=x.getImageData(0,0,W,H), d=id.data, paper=i=>{ const [r,g,b]=[d[i*4],d[i*4+1],d[i*4+2]]; return Math.floor((r+g+b)/3)>=148 && Math.max(r,g,b)-Math.min(r,g,b)<=40; };
  const out=new Uint8Array(W*H), q=[], see=i=>{ if(!out[i]&&paper(i)){out[i]=1;q.push(i);} };
  for(let i=0;i<W;i++){see(i);see((H-1)*W+i);} for(let y=0;y<H;y++){see(y*W);see(y*W+W-1);}
  for(let n=0;n<q.length;n++){const i=q[n],a=i%W,b=i/W|0; if(a)see(i-1); if(a+1<W)see(i+1); if(b)see(i-W); if(b+1<H)see(i+W);}
  for(let i=0;i<W*H;i++){ if(out[i]) d[i*4+3]=0; else if(paper(i)) [d[i*4],d[i*4+1],d[i*4+2]]=[252,250,244]; else for(let k=0;k<3;k++) d[i*4+k]=(d[i*4+k]-50)*255/115; }
  x.putImageData(id,0,0); return c; }
for (const w of Object.values(WHO)) w.img = cut(w);
const HAT = 40, CLUB = 40, BODY = 84; // 게임 픽셀. 무기 40, 앞으로 34, 위로 44는 screens.rs와 같다
const HATS = { 'hat-a': 10, 'hat-b': 18, 'hat-c': 11 }; // 감투 꼭대기 조금 아래 줄: 안테나 밑동이 여기 꽂힌다 (감투 뒤)
// 발이 (fx,fy), 배율 k. side -1이면 왼쪽을 본다
function person(x, fx, fy, k, name, hatName, clubName, alpha = 1, side = 1) {
  const w = WHO[name], [X,Y,W,H] = w.cut, s = BODY / (Y + H - w.top), [c, y] = canvas(200*k, 160*k);
  y.translate(100*k, 150*k); y.scale(k*side, k);
  const gx = ox => (ox - X - W/2) * s, gy = oy => (oy - Y - H) * s;
  y.imageSmoothingEnabled = true; y.imageSmoothingQuality = 'high'; 
  const cutAt = hatName ? w.top - Y : 0, hatY = gy(w.brow) - HAT*47/48; // 47: 감투 아래 끝 줄
  if (hatName) y.drawImage(w.img, 0, 0, W, cutAt, -W*s/2, hatY + HATS[hatName]*HAT/48 - cutAt*s, W*s, cutAt*s); // 안테나만 감투 위로 올린다
  y.drawImage(w.img, 0, cutAt, W, H-cutAt, -W*s/2, (cutAt-H)*s, W*s, (H-cutAt)*s);
  y.imageSmoothingEnabled = false;
  if (hatName) y.drawImage(pics[hatName], gx(w.cx) - HAT/2, hatY, HAT, HAT);
  if (clubName) y.drawImage(pics[clubName], 34 - CLUB/2, -44 - CLUB/2, CLUB, CLUB);
  x.globalAlpha = alpha; x.drawImage(c, Math.round(fx - 100*k), Math.round(fy - 150*k)); x.globalAlpha = 1; }

const F = '"Malgun Gothic", sans-serif', words = (x, t, cx, y, size, color, bold = true) => { x.fillStyle = color; x.textAlign = 'center'; x.font = `${bold?'bold ':''}${size}px ${F}`; x.fillText(t, cx, y); };
const NIGHT = ['rgb(152,108,188)', 'rgb(92,70,96)'], DAY = ['#aee0f7', '#f0d9a0'], DARK = ['rgb(62,42,84)', 'rgb(40,28,56)'];
const bg = (x, [sky, ground], y, h, w, g) => { x.fillStyle = sky; x.fillRect(0, y, w, h); x.fillStyle = ground; x.fillRect(0, y+h-g, w, g); };
const best = { club: 'club-a', hat: 'hat-b' };

// ---- 보여 주는 그림 (폰 세로) ----
const W = 1080, [cmp, x] = canvas(W, 2310);
x.fillStyle = '#fff8ea'; x.fillRect(0, 0, W, cmp.height);
words(x, '도깨비 상점 시안', W/2, 74, 58, '#3a2420');
const LABEL = { 'club-a': ['방망이 가','아이 그림 모양'], 'club-b': ['방망이 나','울퉁불퉁 혹'], 'club-c': ['방망이 다','번쩍 황금'], 'hat-a': ['감투 가','옛날 감투'], 'hat-b': ['감투 나','노란 뿔'], 'hat-c': ['감투 다','비치는 요술'] };
Object.entries(LABEL).forEach(([n,[a,b]], i) => { const cx = 190 + (i%3)*350, y = 110 + (i/3|0)*510, star = Object.values(best).includes(n);
  x.fillStyle = star ? '#e8a000' : '#d8c8b0'; x.beginPath(); x.roundRect(cx-165, y, 330, 490, 26); x.fill(); x.fillStyle = '#d9ecf7'; x.beginPath(); x.roundRect(cx-155, y+10, 310, 470, 20); x.fill();
  if (star) { x.fillStyle = '#e8a000'; x.beginPath(); x.roundRect(cx-155, y+10, 120, 54, 14); x.fill(); words(x, '추천', cx-95, y+51, 40, '#fff'); }
  x.imageSmoothingEnabled = false; x.drawImage(pics[n], cx-144, y+68, 288, 288); words(x, a, cx, y+412, 52, '#3a2420'); words(x, b, cx, y+460, 36, '#5a4038'); });
[[DAY,'낮','#3a2420'],[NIGHT,'몬스터 세계의 밤','#fff']].forEach(([c,t,ink], r) => { const y = 1140 + r*590; bg(x, c, y, 580, W, 110);
  words(x, t, W/2, y+54, 46, ink);
  [['niro',1],['niro',.5],['ellie',1],['ellie',.5]].forEach(([n,a], i) => { const cx = 120 + i*262; person(x, cx, y+490, 3, n, best.hat, best.club, a);
    words(x, a < 1 ? '투명!' : '썼어요', cx, y+552, 42, r ? '#fff' : '#3a2420'); }); });

// ---- 확인 그림: 게임 크기 그대로(1배) + 2배, 배경 셋 ----
const [worn, v] = canvas(1500, 1500), sets = [['hat-a','club-a'],['hat-b','club-b'],['hat-c','club-c']];
[DAY,NIGHT,DARK].forEach((c,r) => { bg(v, c, r*500, 500, 1500, 60);
  sets.forEach(([h,cl],i) => { [['niro',1],['ellie',1],['logan',1],['niro',.5]].forEach(([n,a],j) => person(v, 60+i*500+j*118, r*500+170, 1, n, h, cl, a, j===1?-1:1));
    [['niro',1],['ellie',1],['logan',.5]].forEach(([n,a],j) => person(v, 70+i*500+j*155, r*500+460, 2, n, h, cl, a, 1)); }); });
document.getElementById('views').append(...Object.values(pics), cmp, worn);
document.getElementById('msg').textContent = JSON.stringify(Object.fromEntries(Object.entries(pics).map(([n,c]) => [n, bbox(c)])));
if (location.search.includes('save')) { for (const [n,c] of [...Object.entries(pics),['compare',cmp],['worn-check',worn]]) { const r = await fetch('/save/dokkaebi-shop/'+n+'.png',{method:'POST',body:c.toDataURL('image/png')}); if (!r.ok) throw new Error(n); } document.getElementById('msg').textContent += ' saved'; }
