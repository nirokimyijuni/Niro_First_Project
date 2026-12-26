import * as THREE from '../three/three.module.js';
// v4: 막대 팔다리를 니로·좀비처럼 굵고 통통하게, 몸통은 모서리를 크게 둥글려 빛으로 어두운 면/밝은 면이 모든 방향에서 생기게 한다.
const BROWN = 0xa8472c, WHITE = 0xf6f1e4, DARKC = 0x2a1410, TAN = 0xe0bd80;
const OUTLINE = [32, 16, 12];
const gm = new THREE.DataTexture(new Uint8Array([105,95,95,255, 160,155,155,255, 215,210,210,255, 255,250,250,255]), 4, 1, THREE.RGBAFormat);
gm.minFilter = gm.magFilter = THREE.NearestFilter; gm.needsUpdate = true;
const mat = c => new THREE.MeshToonMaterial({ color: c, gradientMap: gm });
const put = (geo, c, x, y, z, p) => { const m = new THREE.Mesh(geo, mat(c)); m.position.set(x, y, z); p.add(m); return m; };
function rbox(w, h, d, r, c, x, y, z, p, b = r) { // 둥근 상자: 둘레는 둥글고, 앞뒤는 b만큼 둥글게 깎인다
  const iw = w - 2*b, ih = h - 2*b, rr = Math.max(0.01, r - b), hw = iw/2, hh = ih/2, s = new THREE.Shape();
  s.moveTo(-hw, -hh+rr); s.lineTo(-hw, hh-rr); s.quadraticCurveTo(-hw, hh, -hw+rr, hh); s.lineTo(hw-rr, hh); s.quadraticCurveTo(hw, hh, hw, hh-rr);
  s.lineTo(hw, -hh+rr); s.quadraticCurveTo(hw, -hh, hw-rr, -hh); s.lineTo(-hw+rr, -hh); s.quadraticCurveTo(-hw, -hh, -hw, -hh+rr);
  const dd = Math.max(0.001, d - 2*b);
  const g = new THREE.ExtrudeGeometry(s, { depth: dd, bevelEnabled: true, bevelThickness: b, bevelSize: b, bevelSegments: 5, curveSegments: 8 });
  g.translate(0, 0, -dd/2); return put(g, c, x, y, z, p);
}
function limb(a, b, r, c, p) { // 굵은 막대, 양 끝 둥글게
  const A = new THREE.Vector3(...a), B = new THREE.Vector3(...b), d = B.clone().sub(A);
  const m = new THREE.Mesh(new THREE.CylinderGeometry(r, r, d.length(), 14), mat(c));
  m.position.copy(A.clone().add(B).multiplyScalar(0.5)); m.quaternion.setFromUnitVectors(new THREE.Vector3(0,1,0), d.clone().normalize()); p.add(m);
  for (const e of [A, B]) { const s = new THREE.Mesh(new THREE.SphereGeometry(r, 14, 10), mat(c)); s.position.copy(e); p.add(s); }
}
const STAND = { footL:[-0.42,0.2,0.05], footR:[0.42,0.2,0.05], handL:[-1.0,0.75,-0.1], handR:[0.8,0.75,0.75], clubTilt:-0.3, bob:0 };
function build(pose) {
  const g = new THREE.Group(), P = { ...STAND, ...pose }, by = P.bob;
  rbox(1.6, 1.45, 1.0, 0.36, BROWN, 0, 1.55+by, 0, g, 0.2);  // 몸통(머리와 몸이 하나)
  // ㅜ 뿔
  rbox(0.6, 0.26, 0.4, 0.1, WHITE, 0, 2.43+by, 0, g, 0.05);
  limb([0,2.5+by,0],[0,2.78+by,0],0.06,DARKC,g);
  rbox(0.36,0.09,0.09,0.04,DARKC,0,2.84+by,0,g,0.03);
  // 얼굴: 흰 눈(두꺼운 검은 테두리), 검은 눈, 일자 입 - 앞면 z=0.5 근처
  rbox(0.54,0.66,0.04,0.08,DARKC, -0.36,1.75+by,0.5,g,0.015);
  rbox(0.32,0.44,0.05,0.06,WHITE, -0.36,1.75+by,0.52,g,0.015);
  rbox(0.32,0.42,0.05,0.07,DARKC, 0.38,1.75+by,0.51,g,0.015);
  rbox(0.62,0.09,0.04,0.04,DARKC, 0,1.25+by,0.5,g,0.015);
  // 굵은 막대 몸·다리·팔(몸통 아래에서 이어진다)
  const RL = 0.17, RA = 0.14, hip = [0,0.62,0];
  limb([0,0.9+by,0], hip, RL, DARKC, g);
  limb(hip, P.footL, RL, DARKC, g); limb(hip, P.footR, RL, DARKC, g);
  limb([-0.72,1.0+by,0], P.handL, RA, DARKC, g); limb([0.72,1.0+by,0.15], P.handR, RA, DARKC, g);
  const club = new THREE.Mesh(new THREE.SphereGeometry(0.5,18,14), mat(TAN));
  club.scale.set(0.5,1.25,0.5); club.position.set(P.handR[0]+0.06,P.handR[1]+0.3,P.handR[2]); club.rotation.z = P.clubTilt; g.add(club);
  return g;
}
const W = 96, H = 128;
const renderer = new THREE.WebGLRenderer({ antialias:false, alpha:true, preserveDrawingBuffer:true });
renderer.setSize(W,H,false); renderer.setClearColor(0,0);
const scene = new THREE.Scene();
scene.add(new THREE.AmbientLight(0xffffff,0.7));
const dl = new THREE.DirectionalLight(0xffffff,2.4); dl.position.set(-4,5,4); scene.add(dl); // 빛은 화면 왼쪽 위(방향이 바뀌어도 같다)
const cam = new THREE.OrthographicCamera(-1.3,1.3,3.1,-0.3,0.1,50); cam.position.set(0,0,10);
function outline(src) {
  const c = document.createElement('canvas'); c.width = W; c.height = H; const x = c.getContext('2d');
  x.drawImage(src,0,0); const id = x.getImageData(0,0,W,H), d = id.data, o = new Uint8ClampedArray(d);
  for (let y=0;y<H;y++) for (let i=0;i<W;i++) { const k=(y*W+i)*4;
    if (d[k+3]>100) { d[k+3]=255; continue; } d[k+3]=0;
    for (const [dx,dy] of [[1,0],[-1,0],[0,1],[0,-1]]) { const xx=i+dx,yy=y+dy; if (xx<0||yy<0||xx>=W||yy>=H) continue;
      if (o[(yy*W+xx)*4+3]>100) { d[k]=OUTLINE[0];d[k+1]=OUTLINE[1];d[k+2]=OUTLINE[2];d[k+3]=255; break; } } }
  x.putImageData(id,0,0); return c;
}
function shot(pose, ry) { const m = build(pose); m.rotation.y = ry; scene.add(m); renderer.render(scene, cam); scene.remove(m); return outline(renderer.domElement); }
const SIDE = Math.PI/2; // 옆모습은 오른쪽을 본다(화면 가로 = 앞뒤 z)
const out = {
  front: shot({},0), side: shot({},SIDE), back: shot({},Math.PI),
  'walk-1': shot({footL:[-0.42,0.5,0.2],footR:[0.42,0.2,0],handL:[-1.0,0.5,-0.1],handR:[0.8,1.05,0.75],bob:0.04},0),
  'walk-2': shot({footL:[-0.42,0.2,0],footR:[0.42,0.5,0.2],handL:[-1.0,1.0,-0.1],handR:[0.8,0.5,0.75],bob:0.04},0),
  // 옆 걷기: 발이 앞뒤(z)로 벌어지고 왼팔은 뒤로, 방망이 팔은 앞으로
  'side-walk-1': shot({footL:[-0.42,0.2,0.55],footR:[0.42,0.45,-0.5],handL:[-0.4,0.8,-0.75],handR:[0.5,0.85,0.8],bob:0.04},SIDE),
  'side-walk-2': shot({footL:[-0.42,0.45,-0.5],footR:[0.42,0.2,0.55],handL:[-0.4,0.8,0.7],handR:[0.5,0.6,0.35],bob:0.04},SIDE),
  attack: shot({handR:[0.85,1.85,0.5],clubTilt:-0.3,handL:[-1.0,0.6,-0.1]},0),
};
const row = document.getElementById('views');
for (const [n,c] of Object.entries(out)) { const b = document.createElement('canvas'); b.width = W*3; b.height = H*3; const x = b.getContext('2d'); x.imageSmoothingEnabled = false; x.drawImage(c,0,0,W*3,H*3); b.style.cssText='background:#bde;margin:4px'; b.title=n; row.append(b); }

if (location.search.includes('save')) {
  for (const [n,c] of Object.entries(out)) await fetch('/save/v4/'+n+'.png',{method:'POST',body:c.toDataURL('image/png')});
  const load = async s => { const i = new Image(); i.src = s; await i.decode(); return i; };
  const orig = await load('/concept/2026-12-26-dokkaebi-front-side-back.jpg'), v3 = await load('/three/dokkaebi/v3/front.png');
  const niro = await load('/spritecook/niro.png'), zom = await load('/spritecook/zombie.png');
  const cmp = document.createElement('canvas'); cmp.width = 1500; cmp.height = 440; const x = cmp.getContext('2d');
  x.fillStyle = '#bde'; x.fillRect(0,0,1500,440); x.font = '18px sans-serif'; x.fillStyle = '#000'; x.imageSmoothingEnabled = false;
  const s = 400/orig.height; x.drawImage(orig,0,30,orig.width*s,400); x.fillText('원화',10,22);
  [['도깨비 v3',v3],['도깨비 v4',out.front],['니로',niro],['좀비',zom]].forEach(([n,im],i)=>{ x.drawImage(im,330+i*290,30,288,384); x.fillText(n,340+i*290,22); });
  await fetch('/save/v4/compare-v4.png',{method:'POST',body:cmp.toDataURL('image/png')});
  document.getElementById('msg').textContent = 'saved';
}
