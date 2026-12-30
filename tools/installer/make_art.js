// Images de l'installateur, aux couleurs de NovyDeck : le grand panneau et le petit logo.
// À relancer seulement si le logo ou les couleurs changent.
// node tools/installer/make_art.js
const {chromium}=require('playwright'),fs=require('fs'),path=require('path');
const root=path.join(__dirname,'../..'),out=path.join(__dirname,'art');
const logo='data:image/png;base64,'+fs.readFileSync(path.join(root,'res/branding/novydeck-256.png')).toString('base64');
// Un petit deck : des touches plates, une seule allumée.
const icons={
 mic:'<rect x="17" y="4" width="14" height="27" rx="7"/><path d="M9 23C9 31 16 38 24 38C32 38 39 31 39 23M24 38V44"/>',
 play:'<path d="M15 11V37L37 24Z"/>',
 sound:'<path d="M24 6V42C17 42 12 33 12 33H6V15H12S17 6 24 6Z"/><path d="M32 15C34 17 36 20 36 24C36 28 34 31 32 33"/>',
 sun:'<circle cx="24" cy="24" r="9"/><path d="M24 4V8M24 40V44M4 24H8M40 24H44M10 10L13 13M35 35L38 38M10 38L13 35M35 13L38 10"/>',
 folder:'<path d="M5 8H19L24 14H43V40H5Z"/>',
 camera:'<path d="M15 12L18 6H30L33 12H43V41H5V12Z"/><circle cx="24" cy="26" r="8"/>',
};
const key=(name,on)=>`<div class="k${on?' on':''}"><svg viewBox="0 0 48 48">${icons[name]}</svg></div>`;
const keys=['mic','play','sound','sun','folder','camera'];
const page=`<style>*{box-sizing:border-box;margin:0}body{width:534px;height:1022px;background:#0b0f17;position:relative;overflow:hidden}
.d{position:absolute;left:64px;top:410px;display:grid;grid-template-columns:repeat(2,156px);gap:26px;padding:34px;background:#111723;border:3px solid #222b3a;border-radius:52px}
.k{width:156px;height:156px;border-radius:32px;background:#18202e;border:3px solid #222b3a;display:grid;place-items:center}
.k svg{width:76px;fill:none;stroke:#c7d1df;stroke-width:3.8;stroke-linecap:round;stroke-linejoin:round}
.on{background:BLUE;border-color:BLUE}.on svg{stroke:#fff}
.l{position:absolute;left:132px;top:88px;width:270px}</style>
<img class="l" src="${logo}"><div class="d">${keys.map((k,i)=>key(k,i===1)).join('')}</div>`;
(async()=>{
 const blue=/BLUE: Color32 = Color32::from_rgb\(([^)]*)\)/.exec(fs.readFileSync(path.join(root,'src/theme.rs'),'utf8'))[1];
 const b=await chromium.launch();
 for(const [w,h] of [[202,386],[336,643],[430,824]]){
  const p=await b.newPage({viewport:{width:w,height:h}});
  await p.setContent(page.replaceAll('BLUE',`rgb(${blue})`)+`<style>html{zoom:${w/534}}</style>`);
  await p.screenshot({path:path.join(out,`side-${w}.png`)});
 }
 for(const s of [58,97,124]){
  const p=await b.newPage({viewport:{width:s,height:s}});
  await p.setContent(`<style>*{margin:0}img{display:block;width:${s}px}</style><img src="${logo}">`);
  await p.screenshot({path:path.join(out,`logo-${s}.png`),omitBackground:true});
 }
 await b.close();
})();
