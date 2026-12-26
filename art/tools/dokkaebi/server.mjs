// 임시 서버: art/ 폴더를 보여 주고, POST /save/<이름>.png 로 받은 그림을 art/three/dokkaebi/ 에 저장한다.
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path'; import {fileURLToPath} from 'node:url';
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const out = path.join(root, 'three');
const types = {'.html':'text/html','.js':'text/javascript','.mjs':'text/javascript','.png':'image/png','.jpg':'image/jpeg'};
http.createServer((req,res)=>{
  const u = decodeURIComponent(req.url.split('?')[0]);
  if (req.method==='POST' && /^\/save\/((postbox|gol-cube|antenna|jeoseungmun|dokkaebi-cube-caught|diarare-armor|dokkaebi-shop)\/)?[\w-]+\.png$/.test(u)) {
    const chunks=[]; req.on('data',c=>chunks.push(c)); req.on('end',()=>{
      fs.mkdirSync(path.dirname(path.join(out,u.slice(6))),{recursive:true});
      fs.writeFileSync(path.join(out,u.slice(6)), Buffer.from(Buffer.concat(chunks).toString().split(',')[1],'base64'));
      res.end('ok'); }); return; }
  const f = path.join(root, u); if (!f.startsWith(root) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { res.statusCode=404; return res.end('no'); }
  res.setHeader('Content-Type', types[path.extname(f)]||'application/octet-stream'); fs.createReadStream(f).pipe(res);
}).listen(8765,'127.0.0.1');
