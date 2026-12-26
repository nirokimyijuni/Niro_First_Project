import * as THREE from '../three/three.module.js';
// 귀요미 우체통 + 도깨비 골 큐브(저승문). 도깨비 v4와 같은 방식: 둥근 모서리, 4단 셀 셰이딩, 왼쪽 위 빛, 1칸 어두운 윤곽, 도트 해상도로 직접 렌더.
const OUTLINE = [28, 14, 22];
const gm = new THREE.DataTexture(new Uint8Array([105,100,110,255, 160,158,165,255, 215,212,218,255, 255,252,255,255]), 4, 1, THREE.RGBAFormat);
gm.minFilter = gm.magFilter = THREE.NearestFilter; gm.needsUpdate = true;
const mat = c => new THREE.MeshToonMaterial({ color: c, gradientMap: gm });
const put = (geo, m, x, y, z, p) => { const o = new THREE.Mesh(geo, m); o.position.set(x, y, z); p.add(o); return o; };
function rbox(w, h, d, r, c, x, y, z, p, b = r, material) {
  const iw = w - 2*b, ih = h - 2*b, rr = Math.max(0.01, r - b), hw = iw/2, hh = ih/2, s = new THREE.Shape();
  s.moveTo(-hw, -hh+rr); s.lineTo(-hw, hh-rr); s.quadraticCurveTo(-hw, hh, -hw+rr, hh); s.lineTo(hw-rr, hh); s.quadraticCurveTo(hw, hh, hw, hh-rr);
  s.lineTo(hw, -hh+rr); s.quadraticCurveTo(hw, -hh, hw-rr, -hh); s.lineTo(-hw+rr, -hh); s.quadraticCurveTo(-hw, -hh, -hw, -hh+rr);
  const dd = Math.max(0.001, d - 2*b);
  const g = new THREE.ExtrudeGeometry(s, { depth: dd, bevelEnabled: true, bevelThickness: b, bevelSize: b, bevelSegments: 5, curveSegments: 8 });
  g.translate(0, 0, -dd/2); return put(g, material || mat(c), x, y, z, p);
}
const ball = (rx, ry, rz, c, x, y, z, p, material) => { const o = put(new THREE.SphereGeometry(1, 16, 12), material || mat(c), x, y, z, p); o.scale.set(rx, ry, rz); return o; };
const BLUE = 0x1f5fc8, GREEN = 0x1d6b4a, GRAY = 0xc4c7cc, RED = 0xd23a3a, YELLOW = 0xf2c84b, BLACK = 0x15141c, PAPER = 0xf4f1ea;

function postbox(o = {}) { // o.mini: 작은 우체통(노란 모자, 빨간 목도리), o.letter: 편지 내밀기
  const g = new THREE.Group(), W = o.mini ? 1.5 : 1.9, H = o.mini ? 1.15 : 1.35;
  rbox(W, H, 1.1, 0.4, BLUE, 0, H/2+0.1, 0, g, 0.22);
  const top = H + 0.1, ey = o.mini ? 0.62 : H*0.62 + 0.1;
  // 눈 둘(검정, 작은 하이라이트로 귀엽게)
  for (const sx of [-1, 1]) { ball(0.2, 0.27, 0.09, BLACK, sx*W*0.24, ey, 0.55, g); ball(0.055, 0.075, 0.03, 0xffffff, sx*W*0.24-0.05, ey+0.09, 0.63, g, new THREE.MeshBasicMaterial({color:0xffffff})); }
  if (o.mini) {
    rbox(W+0.12, 0.22, 1.22, 0.1, RED, 0, top-0.12, 0, g, 0.06);       // 목도리
    rbox(0.2, 0.3, 0.2, 0.06, RED, 0.62, top-0.28, 0.56, g, 0.04);      // 늘어진 끝
    rbox(0.8, 0.45, 0.7, 0.18, YELLOW, 0, top+0.28, 0, g, 0.12);        // 모자
    rbox(1.0, 0.1, 0.9, 0.05, YELLOW, 0, top+0.08, 0, g, 0.04);
  } else {
    for (const sx of [-1, 1]) rbox(0.16, 0.55, 0.16, 0.05, GREEN, sx*0.6, top+0.22, 0, g, 0.04); // 초록 기둥 둘
    rbox(1.4, 0.14, 0.16, 0.05, GREEN, 0, top+0.5, 0, g, 0.04);                                       // 초록 틀 위
    rbox(1.55, 0.3, 0.85, 0.12, GRAY, 0, top+0.72, 0, g, 0.1);                                       // 회색 지붕
  }
  if (o.letter) { // 편지 내밀기: 틈에서 흰 편지가 앞으로 나온다
    const e = rbox(0.62, 0.42, 0.05, 0.05, PAPER, 0.0, 0.34, 0.74, g, 0.02); e.rotation.set(-0.35, 0, -0.12);
    const f = rbox(0.62, 0.12, 0.06, 0.03, 0xc9c4b6, 0.0, 0.48, 0.76, g, 0.015); f.rotation.set(-0.35, 0, -0.12);
    const s = rbox(0.12, 0.12, 0.06, 0.04, RED, 0.0, 0.42, 0.79, g, 0.02); s.rotation.set(-0.35, 0, -0.12);
    g.rotation.x = 0.05;
  }
  return g;
}
function cube(style) { // style: 'open'(기본, 금색 테두리·반짝이), 'closed'(이전 보통 모양), 'flash'(순간이동 중)
  const open = style !== 'closed', flash = style === 'flash';
  const g = new THREE.Group(), glow = new THREE.MeshBasicMaterial({ color: open ? 0xffffff : 0xefece6 });
  const gold = new THREE.MeshBasicMaterial({ color: flash ? 0xffe27a : 0xffc928 });
  rbox(2.5, 0.42, 1.5, 0.15, BLUE, 0, 0.21, 0, g, 0.1);                 // 바닥
  rbox(0.62, 1.25, 1.0, 0.12, RED, -0.8, 1.05, 0, g, 0.1);             // 기둥
  rbox(0.62, 1.25, 1.0, 0.12, RED, 0.8, 1.05, 0, g, 0.1);
  rbox(1.0, 1.2, 0.2, 0.05, 0, 0, 1.05, -0.3, g, 0.02, glow);           // 하얀 입구(앞에서만 보인다)
  rbox(1.0, 1.2, 0.12, 0.05, BLUE, 0, 1.05, -0.44, g, 0.02);            // 뒷면 파랑 판: 뒤에서는 입구가 안 보인다
  rbox(2.3, 0.85, 1.35, 0.2, BLUE, 0, 2.0, 0, g, 0.14);                 // 지붕
  rbox(1.0, 0.06, 0.3, 0.02, BLACK, 0, 1.64, 0.35, g, 0.01);            // 입구 위쪽 그림자 선
  if (open) { // 금색 테두리(앞·뒤 모두, 뒤는 입구 없이 테두리만)와 반짝이(앞)
    const t = 0.1;
    for (const z of flash ? [-0.52] : [0.52, -0.52]) for (const [fx,fy,fw,fh] of [[0,1.67,1.08,t],[0,0.43,1.08,t],[-0.5,1.05,t,1.3],[0.5,1.05,t,1.3]]) rbox(fw,fh,0.06,0.03,0,fx,fy,z,g,0.01,gold);
    if (!flash) for (const [sx, sy, sc] of [[-0.3,0.7,1],[0.3,1.1,0.8],[-0.1,1.3,0.6]]) { rbox(0.08*sc, 0.4*sc, 0.05, 0.02, 0, sx, sy, 0.58, g, 0.01, gold); rbox(0.4*sc, 0.08*sc, 0.05, 0.02, 0, sx, sy, 0.58, g, 0.01, gold); }
    if (flash) { // 번쩍: 입구를 크게 순백으로 키우고, 굵은 밝은 노랑 테두리와 짧은 방사형 빛살만 더한다
      const yel = new THREE.MeshBasicMaterial({ color: 0xffe14a }), wht = new THREE.MeshBasicMaterial({ color: 0xffffff });
      rbox(1.5, 1.62, 0.04, 0.12, 0, 0, 1.05, 0.7, g, 0.02, yel);   // 두꺼운 노랑 테두리(바깥판)
      rbox(1.24, 1.36, 0.05, 0.1, 0, 0, 1.05, 0.74, g, 0.02, wht);   // 더 크고 순백인 입구
      for (let k = 0; k < 8; k++) { if (k === 4) continue; const a = k * Math.PI / 4, r0 = k % 2 ? 1.05 : 1.15; // 짧고 굵은 빛살 8개
        const cx = Math.sin(a) * (r0 + 0.1), cy = 1.05 + Math.cos(a) * (r0 - 0.1);
        const ray = rbox(0.11, 0.32, 0.04, 0.03, 0, cx, cy, 0.8, g, 0.01, yel); ray.rotation.z = -a; }
    }
  }
  return g;
}

const renderer = new THREE.WebGLRenderer({ antialias:false, alpha:true, preserveDrawingBuffer:true });
const scene = new THREE.Scene();
scene.add(new THREE.AmbientLight(0xffffff,0.7));
const dl = new THREE.DirectionalLight(0xffffff,2.4); dl.position.set(-4,5,4); scene.add(dl);
function outline(src, W, H) {
  const c = document.createElement('canvas'); c.width = W; c.height = H; const x = c.getContext('2d');
  x.drawImage(src,0,0); const id = x.getImageData(0,0,W,H), d = id.data, o = new Uint8ClampedArray(d);
  for (let y=0;y<H;y++) for (let i=0;i<W;i++) { const k=(y*W+i)*4;
    if (d[k+3]>100) { d[k+3]=255; continue; } d[k+3]=0;
    for (const [dx,dy] of [[1,0],[-1,0],[0,1],[0,-1]]) { const xx=i+dx,yy=y+dy; if (xx<0||yy<0||xx>=W||yy>=H) continue;
      if (o[(yy*W+xx)*4+3]>100) { d[k]=OUTLINE[0];d[k+1]=OUTLINE[1];d[k+2]=OUTLINE[2];d[k+3]=255; break; } } }
  x.putImageData(id,0,0); return c;
}
function shot(model, ry, W, H, box) {
  renderer.setSize(W,H,false); renderer.setClearColor(0,0);
  const cam = new THREE.OrthographicCamera(...box,0.1,50); cam.position.set(0,0,10);
  model.rotation.y = ry; scene.add(model); renderer.render(scene, cam); scene.remove(model); return outline(renderer.domElement, W, H);
}
const SIDE = Math.PI/2;
const PB = [-1.3,1.3,2.95,-0.35];  // 96x128
const CB = [-1.45,1.45,2.9,-0.0-0.0]; // placeholder, 아래에서 덮어씀
const CBOX = [-1.5,1.5,2.75,-0.25];
const pb = {
  idle: shot(postbox(),0,96,128,PB), side: shot(postbox(),SIDE,96,128,PB), back: shot(postbox(),Math.PI,96,128,PB),
  letter: shot(postbox({letter:1}),0,96,128,PB), 'side-letter': shot(postbox({letter:1}),SIDE,96,128,PB),
  'mini-idle': shot(postbox({mini:1}),0,96,128,PB), 'mini-side': shot(postbox({mini:1}),SIDE,96,128,PB),
};
const cb = {
  front: shot(cube('open'),0,128,128,CBOX), side: shot(cube('open'),SIDE,128,128,CBOX), back: shot(cube('open'),Math.PI,128,128,CBOX), flash: shot(cube('flash'),0,128,128,CBOX),
  'closed-front': shot(cube('closed'),0,128,128,CBOX), 'closed-side': shot(cube('closed'),SIDE,128,128,CBOX), 'closed-back': shot(cube('closed'),Math.PI,128,128,CBOX),
};
const row = document.getElementById('views');
for (const set of [pb, cb]) for (const [n,c] of Object.entries(set)) { const b = document.createElement('canvas'); b.width = c.width*3; b.height = c.height*3; const x = b.getContext('2d'); x.imageSmoothingEnabled = false; x.drawImage(c,0,0,b.width,b.height); b.style.cssText='background:#bde;margin:4px'; b.title=n; row.append(b); }

if (location.search.includes('save')) {
  for (const [n,c] of Object.entries(pb)) await fetch('/save/postbox/'+n+'.png',{method:'POST',body:c.toDataURL('image/png')});
  for (const [n,c] of Object.entries(cb)) await fetch('/save/gol-cube/'+n+'.png',{method:'POST',body:c.toDataURL('image/png')});
  const load = async s => { const i = new Image(); i.src = s; await i.decode(); return i; };
  const op = await load('/concept/2026-12-26-gwiyomi-postbox-map.jpg'), oc = await load('/concept/2026-12-26-dokkaebi-gol-cube.jpg');
  const dk = await load('/three/dokkaebi/v4/front.png'), niro = await load('/spritecook/niro.png');
  const cmp = document.createElement('canvas'); cmp.width = 2750; cmp.height = 430; const x = cmp.getContext('2d');
  x.fillStyle = '#bde'; x.fillRect(0,0,2750,430); x.font = '18px sans-serif'; x.fillStyle = '#000'; x.imageSmoothingEnabled = false;
  let cx = 8; const sp = 340/op.height; x.drawImage(op,cx,30,op.width*sp,340); x.fillText('원화(우체통)',cx,22); cx += op.width*sp + 12;
  const sc = 340/oc.height; x.drawImage(oc,cx,30,oc.width*sc,340); x.fillText('원화(큐브)',cx,22); cx += oc.width*sc + 12;
  const S = 2.5;
  for (const [n,im] of [['우체통',pb.idle],['편지',pb.letter],['작은 우체통',pb['mini-idle']],['큐브(기본)',cb.front],['번쩍',cb.flash],['이전 큐브',cb['closed-front']],['도깨비 v4',dk],['니로',niro]]) {
    x.drawImage(im,cx,30,im.width*S,im.height*S); x.fillText(n,cx,22); cx += im.width*S + 10; }
  await fetch('/save/compare-new.png',{method:'POST',body:cmp.toDataURL('image/png')});
  { const old = await load('/three/gol-cube/flash-old.png'); const fc = document.createElement('canvas'); fc.width = 1250; fc.height = 440; const fx = fc.getContext('2d');
    fx.fillStyle = '#bde'; fx.fillRect(0,0,1250,440); fx.imageSmoothingEnabled = false; fx.font = '18px sans-serif'; fx.fillStyle = '#000';
    [['이전 번쩍',old],['기본 큐브',cb.front],['새 번쩍',cb.flash]].forEach(([n,im],i)=>{ fx.drawImage(im,10+i*410,40,384,384); fx.fillText(n,14+i*410,26); });
    await fetch('/save/gol-cube/flash-compare.png',{method:'POST',body:fc.toDataURL('image/png')}); }
  document.getElementById('msg').textContent = 'saved';
}
