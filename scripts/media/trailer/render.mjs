// node render.mjs stills fr 1,2,3 | node render.mjs video fr [workers]
import http from 'http';import fs from 'fs';import path from 'path';import {spawn,execFileSync} from 'child_process';import {createRequire} from 'module';
const {chromium}=createRequire(import.meta.url)(process.env.PLAYWRIGHT||'playwright');
const here=path.dirname(new URL(import.meta.url).pathname),root=path.resolve(here,'../../..');
execFileSync(path.join(here,'node_modules/.bin/esbuild'),['src/main.js','--bundle','--outfile=out/bundle.js','--log-level=warning'],{cwd:here,stdio:'inherit'});
const mt={html:'text/html',js:'text/javascript',svg:'image/svg+xml',png:'image/png',jpg:'image/jpeg',otf:'font/otf'};
const srv=http.createServer((q,r)=>{const f=path.join(root,decodeURI(q.url.split('?')[0]));if(!f.startsWith(root)||!fs.existsSync(f)){r.writeHead(404);return r.end()}r.writeHead(200,{'content-type':mt[f.split('.').pop()]||'application/octet-stream'});fs.createReadStream(f).pipe(r)}).listen(0,'127.0.0.1');
await new Promise(r=>srv.once('listening',r));const [,,mode,fmt='fr',arg='']=process.argv,lang=fmt.slice(0,2),V=fmt.endsWith('-v'),FPS=60,TOTAL=72*FPS;
const open=async()=>{const b=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']});const p=await b.newPage({viewport:V?{width:1080,height:1920}:{width:1920,height:1080}});p.on('console',m=>m.type()==='error'&&console.log(m.text()));await p.goto(`http://127.0.0.1:${srv.address().port}/scripts/media/trailer/index.html?lang=${lang}&v=${V?1:0}&n=${process.env.N||10}`);await p.waitForFunction('window.ready||window.err',null,{timeout:120000});const e=await p.evaluate('window.err');if(e)throw Error(e);return{b,p}};
const shot=async(p,t,o)=>{await p.evaluate(t=>render(t),t);return p.screenshot(o)};
if(mode==='stills'){const{b,p}=await open();for(const t of arg.split(',')){const s=Date.now();await shot(p,+t,{path:`${process.env.OUT||here+'/out'}/s-${(+t).toFixed(2).padStart(5,'0')}.png`});console.log(t,Date.now()-s,'ms')}await b.close()}
else{const W=+arg||4,CH=60,dir=process.env.OUT||here+'/out/seg-'+fmt;fs.mkdirSync(dir,{recursive:true});let next=0;const n=Math.ceil(TOTAL/CH);
 await Promise.all([...Array(W)].map(async()=>{let{b,p}=await open();while(next<n){const i=next++,f=`${dir}/${String(i).padStart(3,'0')}.mp4`;if(fs.existsSync(f))continue;
  const ff=spawn('ffmpeg',['-v','error','-y','-f','image2pipe','-framerate',FPS,'-c:v','mjpeg','-i','-','-vf','scale=in_range=pc:out_range=tv:in_color_matrix=bt601:out_color_matrix=bt709,format=yuv420p','-c:v','libx264','-preset','veryfast','-crf','8','-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709','-color_range','tv',f+'.tmp.mp4'],{stdio:['pipe','inherit','inherit']});
  for(let k=i*CH;k<Math.min(TOTAL,(i+1)*CH);k++){const d=await shot(p,k/FPS,{type:'jpeg',quality:98});if(!ff.stdin.write(d))await new Promise(r=>ff.stdin.once('drain',r))}
  ff.stdin.end();await new Promise(r=>ff.once('close',r));fs.renameSync(f+'.tmp.mp4',f);console.log('segment',i+1,'/',n)}await b.close()}));
 fs.writeFileSync(dir+'/list.txt',[...Array(n)].map((_,i)=>`file '${String(i).padStart(3,'0')}.mp4'`).join('\n'))}
srv.close();
