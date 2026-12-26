import * as THREE from '../three/three.module.js';
// 게임용 48x48 작은 그림 셋 (US-155·158): 캐는 큐브, 잡은 도깨비, 다이아레어라이트 갑옷.
// props.js와 같은 방식(셀 셰이딩, 왼쪽 위 빛, 1칸 어두운 윤곽). 큰 그림을 줄이지 않고 48칸에 맞춰 다시 짠다. 월드 1 = 1픽셀, y는 아래에서 위로.
const S = 48, OUTLINE = [28, 14, 22];
const gm = new THREE.DataTexture(new Uint8Array([105,100,110,255, 160,158,165,255, 215,212,218,255, 255,252,255,255]), 4, 1, THREE.RGBAFormat);
gm.minFilter = gm.magFilter = THREE.NearestFilter; gm.needsUpdate = true;
const toon = c => new THREE.MeshToonMaterial({ color: c, gradientMap: gm }), flat = c => new THREE.MeshBasicMaterial({ color: c });
const BLUE = 0x1f5fc8, RED = 0xd23a3a, GOLD = 0xffc928, WHITE = 0xffffff, BROWN = 0xa8472c, DARK = 0x2a1410, CREAM = 0xf6f1e4;
// 갑옷 색은 item-diamond-pickaxe.png에서 잰 값: 숯색, 숯색 밝은 줄, 하늘색, 손잡이 주황
const COAL = 0x2c2c39, COAL_LIT = 0x565666, ICE = 0x7ad2f0, ICE_LIT = 0xc4f0fc, ICE_DARK = 0x4aa6cc, ORANGE = 0xf0a030, ORANGE_DARK = 0xc87818;

function rshape(x, y, w, h, r) { const s = new THREE.Shape(), X = x+w, Y = y+h;
  s.moveTo(x, y+r); s.lineTo(x, Y-r); s.quadraticCurveTo(x, Y, x+r, Y); s.lineTo(X-r, Y); s.quadraticCurveTo(X, Y, X, Y-r); s.lineTo(X, y+r); s.quadraticCurveTo(X, y, X-r, y); s.lineTo(x+r, y); s.quadraticCurveTo(x, y, x, y+r); return s; }
function box(g, x, y, w, h, r, c, z, b = 1.5) { // 왼쪽 아래 모서리 (x,y)에서 w x h, 앞면이 z
  const m = new THREE.Mesh(new THREE.ExtrudeGeometry(rshape(x+b, y+b, w-2*b, h-2*b, Math.max(.01, r-b)), { depth: 4, bevelEnabled: true, bevelThickness: b, bevelSize: b, bevelSegments: 4, curveSegments: 8 }), toon(c));
  m.position.z = z - 4 - b; g.add(m); }
const px = (g, x, y, w, h, c, z) => { const m = new THREE.Mesh(new THREE.PlaneGeometry(w, h), flat(c)); m.position.set(x+w/2, y+h/2, z); g.add(m); };
const poly = (g, pts, c, z) => { const m = new THREE.Mesh(new THREE.ShapeGeometry(new THREE.Shape(pts.map(p => new THREE.Vector2(...p)))), flat(c)); m.position.z = z; g.add(m); };
const plus = (g, x, y, n, c, z) => { px(g, x-n, y, 2*n+1, 1, c, z); px(g, x, y-n, 1, 2*n+1, c, z); };

function cubeBody(g, { base, pillar, open, roof, openW }) { // 가운데 x=24
  const o = 24 - openW/2, y = 1 + base, top = y + open;
  px(g, o-1, y, openW+2, open, WHITE, 1);
  box(g, o-pillar, y-1, pillar, open+3, 2, RED, 4); box(g, o+openW, y-1, pillar, open+3, 2, RED, 4);
  px(g, o-1, y, 1, open, GOLD, 5); px(g, o+openW, y, 1, open, GOLD, 5); px(g, o-1, y, openW+2, 1, GOLD, 5);
  box(g, 1, 1, 46, base, 3, BLUE, 8); box(g, 3, top, 42, roof, 4, BLUE, 8, 2);
  px(g, o-1, top-1, openW+2, 1, GOLD, 5);
  px(g, 8, top+roof-3, 16, 1, 0x4f8cf0, 9); px(g, 6, top+roof-5, 1, 2, 0x4f8cf0, 9); // 왼쪽 위 빛
}
function cube() { const g = new THREE.Group(); cubeBody(g, { base: 8, pillar: 11, open: 21, roof: 15, openW: 18 });
  plus(g, 19, 14, 2, GOLD, 3); plus(g, 28, 19, 2, GOLD, 3); plus(g, 21, 24, 1, GOLD, 3); return g; }
function caught() { const g = new THREE.Group(); cubeBody(g, { base: 6, pillar: 6, open: 28, roof: 11, openW: 30 });
  box(g, 12, 8, 24, 19, 5, BROWN, 3);                                         // 얼굴 (v4 앞모습 비율)
  px(g, 19, 27, 10, 4, DARK, 2.8); px(g, 20, 27, 8, 3, CREAM, 3); px(g, 23, 30, 2, 1, DARK, 3); px(g, 21, 31, 6, 2, DARK, 3); // ㅜ 뿔
  px(g, 15, 15, 8, 9, DARK, 4); px(g, 17, 17, 4, 5, CREAM, 5);               // 흰 눈
  px(g, 27, 16, 5, 7, DARK, 4); px(g, 20, 11, 9, 1, DARK, 4); return g; }     // 검은 눈, 일자 입
// 지금 갑옷(shop.rs draw_armor)과 같은 자리: 어깨 0.88x0.2, 몸통 0.6x0.66, 가운데 (24,24)
function armor() { const g = new THREE.Group();
  box(g, 10, 7, 28, 32, 3, COAL, 4); box(g, 3, 31, 42, 10, 3, COAL, 8);
  for (const [x, lit] of [[3,1],[36,0]]) { box(g, x, 31, 9, 10, 3, ICE, 9.5); if (lit) px(g, 5, 38, 5, 1, ICE_LIT, 11); else px(g, 38, 38, 4, 1, ICE_LIT, 11); }
  px(g, 13, 38, 5, 1, COAL_LIT, 9); px(g, 11, 14, 1, 17, COAL_LIT, 9); px(g, 36, 14, 1, 17, 0x3e3e4e, 9);        // 왼쪽 위 빛
  poly(g, [[24,30],[32,23],[24,14],[16,23]], ICE_DARK, 9); poly(g, [[24,30],[30,24],[24,16],[16,23]], ICE, 9.2); poly(g, [[24,30],[24,23],[16,23]], ICE_LIT, 9.4); // 가슴 보석
  px(g, 10, 10, 28, 3, ORANGE, 9); px(g, 10, 10, 28, 1, ORANGE_DARK, 9.1); px(g, 22, 9, 4, 5, ICE, 9.5); px(g, 22, 13, 2, 1, ICE_LIT, 9.6); // 허리띠
  poly(g, [[18,41.5],[30,41.5],[24,34]], 0x1c0e16, 12);                       // 목 자리
  plus(g, 28, 26, 2, WHITE, 13); plus(g, 7, 36, 1, WHITE, 13); return g; }

const renderer = new THREE.WebGLRenderer({ antialias: false, alpha: true, preserveDrawingBuffer: true }); renderer.setSize(S, S, false); renderer.setClearColor(0, 0);
const scene = new THREE.Scene(); scene.add(new THREE.AmbientLight(0xffffff, 0.7)); const dl = new THREE.DirectionalLight(0xffffff, 2.4); dl.position.set(-4, 5, 4); scene.add(dl);
const cam = new THREE.OrthographicCamera(0, S, S, 0, 0.1, 100); cam.position.z = 50;
function shot(m) { scene.add(m); renderer.render(scene, cam); scene.remove(m);
  const c = document.createElement('canvas'); c.width = c.height = S; const x = c.getContext('2d'); x.drawImage(renderer.domElement, 0, 0);
  const id = x.getImageData(0,0,S,S), d = id.data, o = new Uint8ClampedArray(d);
  for (let y=0;y<S;y++) for (let i=0;i<S;i++) { const k=(y*S+i)*4;
    if (o[k+3]>100) d[k+3]=255;
    else if ([[1,0],[-1,0],[0,1],[0,-1]].some(([a,b]) => { const u=i+a,v=y+b; return u>=0&&v>=0&&u<S&&v<S&&o[(v*S+u)*4+3]>100; })) { [d[k],d[k+1],d[k+2]]=OUTLINE; d[k+3]=255; } else d[k+3]=0; }
  x.putImageData(id,0,0); return c; }
const pics = { 'gol-cube/game-48': shot(cube()), 'dokkaebi-cube-caught/icon': shot(caught()), 'diarare-armor/icon': shot(armor()) };
const bbox = c => { const d = c.getContext('2d').getImageData(0,0,S,S).data; let b=[99,99,-1,-1]; for (let y=0;y<S;y++) for (let i=0;i<S;i++) if (d[(y*S+i)*4+3]) b=[Math.min(b[0],i),Math.min(b[1],y),Math.max(b[2],i),Math.max(b[3],y)]; return b; };
document.getElementById('msg').textContent = JSON.stringify(Object.fromEntries(Object.entries(pics).map(([n,c]) => [n, bbox(c)])));

// ---- 비교 그림: 기존 갑옷·광석은 게임 코드(shop.rs draw_armor, gather.rs)와 같은 비율로 캔버스에 옮겨 그린 것 ----
const load = async s => { const i = new Image(); i.src = s; await i.decode(); return i; };
const pick = await load('/spritecook/items/item-diamond-pickaxe.png');
const rgb = (r,g,b) => `rgb(${r*255|0},${g*255|0},${b*255|0})`;
const rainbow = t => { const h=((t%1)+1)%1*6, k=1-Math.abs(h%2-1), c=[[1,k,0],[k,1,0],[0,1,k],[0,k,1],[k,0,1],[1,0,k]][h|0]; return rgb(...c.map(v => .35+.65*v)); };
function oldArmor(x, cx, cy, s, kind) { const b=[cx-s*.3,cy-s*.3,s*.6,s*.66], h=[cx-s*.44,cy-s*.36,s*.88,s*.2], line=rgb(.2,.25,.45);
  if (kind==='rainbow') { x.fillStyle=rainbow(0); x.fillRect(...h); for (let i=0;i<6;i++) { x.fillStyle=rainbow(i/6); x.fillRect(b[0],b[1]+b[3]/6*i,b[2],b[3]/6+.5); } }
  else { x.fillStyle=rgb(.6,.92,1); x.fillRect(...h); x.fillRect(...b); }
  x.strokeStyle=line; x.lineWidth=Math.max(1,s/48); x.strokeRect(...h); x.strokeRect(...b);
  x.fillStyle=line; x.beginPath(); x.moveTo(cx-s*.12,h[1]); x.lineTo(cx+s*.12,h[1]); x.lineTo(cx,h[1]+s*.16); x.fill(); }
const ngon = (x,cx,cy,n,r,rot,f,l,w) => { x.beginPath(); for (let i=0;i<n;i++) { const a=i/n*Math.PI*2+rot*Math.PI/180; x.lineTo(cx+Math.cos(a)*r,cy+Math.sin(a)*r); } x.closePath(); x.fillStyle=f; x.fill(); if (l) { x.strokeStyle=l; x.lineWidth=w; x.stroke(); } };
const gem = (x,cx,cy,s,c) => { ngon(x,cx,cy,6,s*.5,0,rgb(...c),rgb(...c.map(v=>v*.55)),s/20); x.fillStyle='rgba(255,255,255,.8)'; x.beginPath(); x.arc(cx-s*.15,cy-s*.15,s*.1,0,7); x.fill(); };
const lump = (x,cx,cy,s) => { ngon(x,cx,cy,7,s*.5,10,'#8a8590','#5c5866',s/16); for (const [c,a,b] of [[[.55,.58,.63],-.2,-.1],[[.95,.55,.22],.18,-.18],[[.88,.9,.95],.05,.15],[[1,.82,.18],-.12,.2]]) ngon(x,cx+a*s,cy+b*s,4,s*.09,45,rgb(...c)); };
const cells = [['새: 캐는 큐브',(x,cx,cy,s)=>x.drawImage(pics['gol-cube/game-48'],cx-s/2,cy-s/2,s,s)], ['새: 잡은 도깨비',(x,cx,cy,s)=>x.drawImage(pics['dokkaebi-cube-caught/icon'],cx-s/2,cy-s/2,s,s)], ['새: 다이아레어라이트 갑옷',(x,cx,cy,s)=>x.drawImage(pics['diarare-armor/icon'],cx-s/2,cy-s/2,s,s)],
  ['다이아레어라이트 곡괭이',(x,cx,cy,s)=>{ x.imageSmoothingEnabled=true; x.drawImage(pick,cx-s/2,cy-s/2*pick.height/pick.width,s,s*pick.height/pick.width); x.imageSmoothingEnabled=false; }],
  ['다이아몬드 갑옷',(x,cx,cy,s)=>oldArmor(x,cx,cy,s,'d')], ['무지개 갑옷',(x,cx,cy,s)=>oldArmor(x,cx,cy,s,'rainbow')], ['다이아몬드·금 광석',(x,cx,cy,s)=>{ gem(x,cx-s*.26,cy,s*.5,[.6,.92,1]); gem(x,cx+s*.26,cy,s*.5,[1,.82,.18]); }], ['동굴 광석 덩이',lump]];
const CW=215, RH=300, cmp=document.createElement('canvas'); cmp.width=CW*cells.length+10; cmp.height=RH*2; const x=cmp.getContext('2d'); x.imageSmoothingEnabled=false;
[['#bbddee','#000'],['rgb(62,42,84)','#fff']].forEach(([bg,ink],r) => { x.fillStyle=bg; x.fillRect(0,r*RH,cmp.width,RH);
  cells.forEach(([n,f],i) => { const cx=i*CW+CW/2+5; x.fillStyle=ink; x.font='15px sans-serif'; x.textAlign='center'; x.fillText(n,cx,r*RH+20); f(x,cx,r*RH+128,192); f(x,cx-34,r*RH+262,48); f(x,cx+34,r*RH+262,24); }); });
x.textAlign='left'; x.fillStyle='#000'; x.font='13px sans-serif'; x.fillText('위: 4배', 4, 36); x.fillText('아래: 48, 24', 4, 238);
document.getElementById('views').append(cmp);
if (location.search.includes('save')) { for (const [n,c] of [...Object.entries(pics),['cube-set-compare',cmp]]) { const r = await fetch('/save/'+n+'.png',{method:'POST',body:c.toDataURL('image/png')}); if (!r.ok) throw new Error(n); } document.getElementById('msg').textContent += ' saved'; }
