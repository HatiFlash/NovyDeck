const {chromium}=require('playwright'),fs=require('fs');(async()=>{const b=await chromium.launch(),p=await b.newPage();const [,,src,out,font]=process.argv;
let u=fs.readFileSync(src+'/util.js','utf8').replace(/export /g,''),f=fs.readFileSync(src+'/faces.js','utf8').replace(/^import.*$/m,'').replace(/export /g,'');
f=f.replace("txt(c,Math.round(12+v*15)+'°',52,51,29)","txt(c,'21°',52,51,29)");
await p.setContent('<canvas id=c width=504 height=504></canvas>');
await p.addScriptTag({content:`(async()=>{${u}\n${f}\nconst ff=new FontFace('InterD','url(data:font/woff2;base64,${fs.readFileSync(font).toString('base64')})',{weight:'700'});await ff.load();document.fonts.add(ff);window.draw=(n,t,o,s=504)=>{const c=document.getElementById('c');c.width=c.height=s;drawFace(c,n,t,o);return c.toDataURL('image/png').slice(22)}})().catch(e=>window.err=e+'')`});
await p.waitForFunction(()=>window.draw||window.err);if(await p.evaluate(()=>window.err))throw await p.evaluate(()=>window.err);
const L=[['live',.17,1],['cam',0,0],['mic',.22,0],['pad',0,0],['rec',.26,0],['play',2.4,0],['photo',1,0],['bulb',0,1],['thermo',0,0],['code',0,0],['timer',.4,0],['cpu',.1,0],['next',0,0],['lock',0,0],['chat',0,0],['folder',0,0]];
for(const[n,t,o]of L)fs.writeFileSync(`${out}/${n}.png`,Buffer.from(await p.evaluate(a=>draw(...a),[n,t,o]),'base64'));
fs.mkdirSync(out+'/eq',{recursive:true});for(let i=0;i<30;i++)fs.writeFileSync(`${out}/eq/${String(i).padStart(2,'0')}.png`,Buffer.from(await p.evaluate(a=>draw(...a),['eq',i*.05,0,256]),'base64'));await b.close()})()
