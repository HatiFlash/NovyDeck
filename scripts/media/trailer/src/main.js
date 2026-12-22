import * as G from './three.js';
import {clamp,P,eo,ei,io,oc,back,lerp,spring} from './util.js';
import {COPY} from './copy.js';
const q=new URLSearchParams(location.search),L=COPY[q.get('lang')||'fr'],v=q.get('v')==='1',W=v?1080:1920,H0=v?1920:1080,$=id=>document.getElementById(id);
const el=(p,css='',html='',cls='')=>{const d=document.createElement('div');d.style.cssText=css;d.innerHTML=html;d.className=cls;p.appendChild(d);return d};
// Texte cinétique : chaque lettre glisse dans son masque.
function kin(p,s,size,x,y,o={}){const d=el(p,`left:${x}px;top:${y}px;font-size:${size}px;color:${o.col||'#fff'};${o.css||''}`,'','k');if(v&&o.v){const[z,Y,w=960]=o.v;d.style.cssText+=`;left:${540-w/2}px;width:${w}px;top:${Y}px;font-size:${z}px;text-align:center;white-space:normal;text-wrap:balance;line-height:1.04`;const cs=[],ws=s.split(' ').map((wd,i)=>{if(i)d.append(' ');const n=document.createElement('span');n.style.cssText='white-space:nowrap;display:inline-block';[...wd].forEach(ch=>{const m=document.createElement('span');m.className='m';const c=document.createElement('span');c.className='c';c.textContent=ch;m.appendChild(c);n.appendChild(m);cs.push(c)});d.appendChild(n);return n});const mx=Math.max(...ws.map(n=>n.offsetWidth));if(mx>w)d.style.fontSize=Math.floor(z*w/mx)+'px';return anim(d,cs)}
 const cs=[...s].map(ch=>{const m=document.createElement('span');m.className='m';const c=document.createElement('span');c.className='c';c.textContent=ch===' '?'\u00a0':ch;m.appendChild(c);d.appendChild(m);return c});
 if(o.fit){const w=d.offsetWidth;if(w>o.fit)d.style.fontSize=size*o.fit/w+'px'}
 return anim(d,cs)}
const anim=(d,cs)=>({d,at(t,a,b=1e9,st=.024,du=.62){const on=t>=a-.001&&t<b+.45;d.style.visibility=on?'visible':'hidden';if(!on)return;cs.forEach((c,i)=>{const i1=eo(P(t,a+i*st,du)),o1=ei(P(t,b+i*st*.35,.26));c.style.transform=`translateY(${(1-i1)*125-o1*125}%) rotate(${(1-i1)*9}deg)`})}})
const show=(e,on)=>{e.style.display=on?'block':'none';return on};
const T0={};let icons={},upds=[];
const I=(n,c0,c1,c2='#fff')=>icons[n].replaceAll('@0@',c0).replaceAll('@1@',c1).replaceAll('@2@',c2).replaceAll('@3@',c2);
const cursor=`<svg width="62" height="62" viewBox="0 0 24 24"><path d="M4 2l15 11.5-7 .9 4 7-2.9 1.6-3.9-7L4 21z" fill="#fff" stroke="#0b0f17" stroke-width="1.3"/></svg>`;
const card=(p,[n,t,s,ic,col,tint,c0],y)=>{const d=el(p,`top:${y}px`,`<div class=bar style="background:${col}"></div><div class=grip>${'<i></i>'.repeat(6)}</div><div class=tile style="background:${tint}">${I(ic,c0,col)}</div><div><b><em>${n}</em>${t}</b><small>${s}</small></div><div class=fl></div>`,'card');d.fl=d.querySelector('.fl');return d};

function buildNeo(){const B=$('neob'),X=$('neot'),mid=`left:0;width:${W}px;text-align:center;`;
 // Marques, puis toute la gamme
 const cb=L.brands.map((b,i)=>el(B,`position:absolute;inset:0;background:${['radial-gradient(1400px 900px at 50% 60%,#1a4bb0,#070b14 78%)','#f4f6fa','#3478f6','radial-gradient(1400px 900px at 50% 60%,#5a2fd0,#0d0820 78%)'][i]}`));
 const cw=L.brands.map((b,i)=>kin(B,b[0],430,0,20,{css:mid,fit:0,col:i===1?'#0b0f17':'#fff',v:[430,300]})),cs=L.brands.map((b,i)=>kin(X,b[1],46,0,985,{css:mid+'font-weight:600;letter-spacing:-.02em;',col:i===1?'#434a55':'#fff',v:[50,1500]}));if(!v)cw[3].d.style.fontSize='385px';
 const fb=el(B,'position:absolute;inset:0;background:radial-gradient(1700px 1100px at 50% 55%,#1b4fc0,#0b1733 62%,#070b14)'),f1=kin(X,L.fleet,104,0,22,{css:mid,v:[86,110,1040]}),fn=el(X,`position:absolute;${v?'left:60px;top:120px':'left:90px;top:60px'};font:700 ${v?330:300}px/1 InterD;letter-spacing:-.05em;font-variant-numeric:tabular-nums;text-shadow:0 6px 60px rgba(4,12,40,.75)`),fm=el(X,`position:absolute;${v?'left:74px;top:440px':'left:104px;top:352px'};font:600 ${v?64:56}px Inter;letter-spacing:-.025em;text-shadow:0 3px 30px rgba(4,12,40,.9)`,L.models),
  fa=el(X,`position:absolute;left:${v?70:0}px;width:${v?940:W}px;top:${v?1656:984}px;text-align:center;text-wrap:balance;font:500 ${v?28:25}px/1.4 Inter;color:#dbe6ff`,L.also),fc=el(X,`position:absolute;left:0;width:${W}px;top:${v?1800:1030}px;text-align:center;font:500 ${v?24:20}px Inter;color:#b4c6ea`,L.compatNote);
 // + et − sur 1 touche ; court ou long
 const row=(a,b,y,ink,on)=>el(X,`position:absolute;left:${v?90:100}px;top:${y}px;width:${v?900:800}px;height:${b?(v?150:140):(v?108:98)}px;border-radius:28px;padding:0 40px;display:flex;flex-direction:column;justify-content:center;font:600 ${v?46:42}px/1.15 InterD;letter-spacing:-.025em;color:${ink}`,`${a}${b?`<span style="font:500 ${v?36:32}px/1.3 Inter;letter-spacing:-.015em">${b}</span>`:''}`);
 const kb=el(B,'position:absolute;inset:0;background:#ffcd38'),k0=kin(X,L.k0,118,100,150,{v:[116,230],col:'#0b0f17',fit:v?0:900}),k1=kin(X,L.k1,118,100,150,{v:[102,230],col:'#0b0f17',fit:v?0:900}),kr=L.ks.map((s,i)=>row(s,'',(v?1370:360)+i*(v?122:112),'#0b0f17')),kp=el(X,`position:absolute;${v?`left:0;width:${W}px;text-align:center;top:400px`:'left:100px;top:740px'};font:700 ${v?150:190}px/1 InterD;letter-spacing:-.05em;color:#0b0f17;font-variant-numeric:tabular-nums`);
 const lb=el(B,'position:absolute;inset:0;background:#5b35e8'),l0=kin(X,L.l0,138,100,190,{v:[150,230],fit:v?0:900}),lr=L.ls.map(([a,b],i)=>row(a,b,(v?1380:450)+i*(v?172:166),'#fff'));
 // L'application filmée
 const vb=el(B,'position:absolute;inset:0;background:radial-gradient(1500px 1000px at 50% 60%,#2456d8,#0a1330 72%)'),v1=kin(X,L.clip,118,0,40,{css:mid,v:[140,220]}),v2=el(X,`position:absolute;left:0;width:${W}px;top:${v?1660:1022}px;text-align:center;font:500 ${v?38:26}px Inter;color:#dbe6ff`,L.clipNote),vw=el(X,`position:absolute;left:${v?-420:295}px;top:${v?600:186}px;width:${v?1600:1330}px;height:${v?1000:831}px;border-radius:20px;overflow:hidden;box-shadow:0 60px 150px rgba(0,8,40,.6);background:#0d1420`),vi=el(vw,'');vi.remove();const im=new Image();im.style.cssText='width:100%;height:100%;display:block';vw.append(im);let last=-1;
 // ON/OFF
 const o0=el(B,'position:absolute;inset:0;background:#10141d'),o1=el(B,'position:absolute;inset:0;background:#12a877');const ow=[0,1,2,3].map(i=>kin(B,i%2?'ON':'OFF',520,110,190,{v:[520,270]})),os=kin(X,L.onoff,64,122,790,{v:[62,1530],css:'font-weight:600;letter-spacing:-.025em;'});
 // Profils
 const pb=el(B,'position:absolute;inset:0'),p1=kin(X,L.p1,118,100,150,{v:[140,270]}),p2=kin(X,L.p2,118,100,268,{v:[140,408]}),pl=L.apps.map((a,i)=>el(X,`position:absolute;left:${v?60+i%2*490:104}px;top:${v?1290+(i>>1)*114:470+i*112}px;width:${v?470:520}px;height:92px;border-radius:20px;border:2px solid #2c3850;background:#121926;font:600 36px/88px Inter;padding-left:78px;letter-spacing:-.02em`,`<i style="position:absolute;left:32px;top:34px;width:20px;height:20px;border-radius:10px;background:#5b6880"></i>${a}`)),pc=['#8b5cf6','#e5383b','#3478f6','#22c58b'];
 // Médias
 const mb=el(B,'position:absolute;inset:0;background:radial-gradient(1300px 900px at 70% 60%,#b4532f,#2a1430 70%,#140a1c)'),m1=kin(X,L.m1,126,100,70,{v:[136,240]}),m2=kin(X,L.m2,42,104,968,{v:[44,1560,860],css:'font-weight:600;letter-spacing:-.02em;',col:'#ffd9c4'});
 const ph=document.createElement('canvas');ph.width=1000;ph.height=625;const pw=el(X,`position:absolute;left:${v?40:100}px;top:${v?555:270}px;width:1000px;height:625px;border-radius:26px;overflow:hidden;box-shadow:0 50px 120px rgba(0,0,0,.5)`);pw.appendChild(ph);const cr=el(pw,'position:absolute;border:6px solid #fff;border-radius:22px;box-shadow:0 0 0 2000px rgba(8,4,14,.55)');
 const photo=t=>{const c=ph.getContext('2d');c.setTransform(6.25,0,0,6.25,0,0);let g=c.createLinearGradient(0,0,0,100);g.addColorStop(0,'#4d5fa8');g.addColorStop(.6,'#f0a77e');g.addColorStop(1,'#8c5a78');c.fillStyle=g;c.fillRect(0,0,160,100);c.fillStyle='#ffe6a8';c.beginPath();c.arc(112,40,11,0,7);c.fill();[['#6d5490',58,8],['#4a3d74',70,6],['#2b2650',84,4]].forEach(([k,y,a],i)=>{c.fillStyle=k;c.beginPath();c.moveTo(0,100);for(let x=0;x<=160;x+=2)c.lineTo(x,y+a*Math.sin(x*.06+i*2+t*.9*(i+1)));c.lineTo(160,100);c.fill()});c.strokeStyle='#1d1838';c.lineWidth=1.3;c.lineCap='round';for(let i=0;i<4;i++){const x=(20+i*9+t*7)%160,y=24+i%2*6,f=2.4*Math.sin(t*14+i);c.beginPath();c.moveTo(x-4,y-f);c.lineTo(x,y);c.lineTo(x+4,y-f);c.stroke()}};
 // Mur de fonctionnalités
 const wb=el(B,'position:absolute;inset:0;background:radial-gradient(1500px 1000px at 50% 40%,#15346f,#070a11 78%)'),w1=kin(X,L.wall,112,0,30,{css:mid,v:[108,230]}),wp=el(X,'position:absolute;inset:0;perspective:2400px'),wg=el(wp,`position:absolute;left:60px;top:${v?490:200}px;width:${v?960:1800}px;height:${v?1120:830}px;transform-style:preserve-3d`),nc=v?2:4;
 const pal=[['#3478f6','#16264a','#bcd4ff'],['#8b5cf6','#2a2150','#d9c8ff'],['#22a9ee','#123248','#bfe8ff'],['#22c58b','#123a31','#bdf3de'],['#f5ad42','#3b2c17','#ffe0ae'],['#f25f70','#401d2b','#ffc9cf']];
 const wt=L.tiles.map(([ic,a,b],i)=>{const[c,k,h]=pal[(i*5+Math.floor(i/4))%6];return el(wg,`position:absolute;left:${(i%nc)*(v?486:456)}px;top:${Math.floor(i/nc)*(v?141:210)}px;width:${v?474:432}px;height:${v?128:190}px;border-radius:24px;${v?'display:grid;grid-template-columns:62px 1fr;column-gap:20px;align-content:center;':''}background:linear-gradient(130deg,#1b2537,#111826);border:2px solid #2c3850;padding:24px 26px;`,`<div class=tile style="background:${k};width:62px;height:62px;border-radius:15px;display:grid;place-items:center;grid-row:1/3">${I(ic,h,c)}</div><b style="display:block;font:600 ${v?32:31}px Inter;letter-spacing:-.025em;margin-top:${v?0:13}px;white-space:nowrap">${a}</b><span style="display:block;font:400 23px Inter;color:#a9b4c5;margin-top:4px;white-space:nowrap">${b}</span>`)});
 return(t,N)=>{const gl=$('gl'),is=(a,b)=>t>=a-1e-6&&t<b-1e-6;show(gl,t<36||t>=112&&t<132);
  const C=is(8,12);cb.forEach((b,i)=>{show(b,C&&t>=8+i);const f=i?io(P(t,8+i,.3)):1;b.style.clipPath=`inset(0 0 0 ${100-100*f}%)`});
  cw.forEach((w,i)=>{w.at(t,8+i+.04,C?8.8+i:-9,.03,.5);cs[i].at(t,8+i+.2,C?8.8+i:-9,.005,.35)});if(C)G.line(t,N);
  const A=is(112,120);show(fb,A);{const n=Math.round(84*oc(P(t,112.1,3.6))),o=A?P(t,112.1,.3)*(1-P(t,115.75,.25)):0;fn.textContent=n;fn.style.opacity=fm.style.opacity=o;f1.at(t,116.2,A?119.6:-9,.016,.6);fa.style.opacity=A?P(t,117,.4)*(1-P(t,119.6,.2)):0;fc.style.opacity=A?P(t,117.4,.4)*(1-P(t,119.6,.2)):0}if(A)G.fleet(t,N);
  const lit=(r,on,bg,q)=>{r.style.background=on?bg[0]:bg[1];r.style.color=on?bg[2]:bg[3];r.style.transform=`translateX(${(1-q)*-1000+(on?16:0)}px)`};
  const Y=is(122,128);show(kb,Y);{const u=Y?io(P(t,122,.3)):0;kb.style.clipPath=`inset(0 0 0 ${100-100*u}%)`}k0.at(t,122.08,Y?123.55:-9,.02,.45);k1.at(t,124,Y?127.75:-9,.02,.45);
  {const act=t<124.4?-1:t<125.85?0:t<126.4?1:2;kr.forEach((r,i)=>{r.style.visibility=Y&&t>=123.95?'visible':'hidden';lit(r,i===act,['#0b0f17','rgba(11,15,23,.08)','#fff','#3b3006'],eo(P(t,124.05+i*.07,.5))-ei(P(t,127.72,.28)))});kp.textContent=Math.round(G.vol(t)*100)+L.pct;kp.style.opacity=Y?P(t,124.2,.25)*(1-P(t,127.75,.2)):0}if(Y)G.duo(t,N);
  const J=is(128,132);show(lb,J);if(J)lb.style.clipPath=`circle(${io(P(t,128,.34))*2200}px at ${v?'50% 55%':'74% 50%'})`;l0.at(t,128.05,J?131.7:-9,.018,.5);{const act=t<128.7?-1:t<129.4?0:t<131.15?1:0;lr.forEach((r,i)=>{r.style.visibility=J?'visible':'hidden';lit(r,i===act,['#fff','rgba(255,255,255,.14)','#2a1390','#fff'],eo(P(t,128.15+i*.08,.5))-ei(P(t,131.72,.28)))})}if(J)G.long(t,N);
  const Vd=is(150,154);show(vb,Vd);show(vw,Vd);v1.at(t,150.05,Vd?153.65:-9,.02,.5);v2.style.opacity=Vd?P(t,150.5,.3)*(1-P(t,153.7,.2)):0;let wait=null;
  if(Vd){const x=t-150,i=eo(P(t,150,.8)),q=ei(P(t,153.68,.32));vw.style.transform=`perspective(2400px) translate3d(0,${(1-i)*900}px,${q*1200}px) rotateX(${lerp(26,3,i)}deg) rotateY(${lerp(v?-4:-9,v?3:6,x/4)}deg)`;const k=Math.min(239,Math.max(0,Math.round(x*60)));if(k!==last){last=k;im.src=`out/clip-${L.shot}/${String(k+1).padStart(3,'0')}.jpg`}wait=im.decode();G.off()}
  const O=is(30,32);show(o0,O);show(o1,O);if(O){const on=(t>=30.5&&t<31)||t>=31.5,s=t>=31.5?31.5:t>=31?31:30.5,f=t<30.5?0:io(P(t,s,.26)),rd=(on?f:t<30.5?0:1-f)*2100;o1.style.clipPath=`circle(${rd}px at ${v?'540px 1130px':'1440px 540px'})`;G.solo(t,N,{face:'mute',on:on?oc(P(t,s,.22)):t<30.5?0:1-oc(P(t,s,.22)),t0:30,press:[30.5,31,31.5],vk:1.72,vy:.2,x:.5,spin:.9})}
  ow.forEach((w,i)=>w.at(t,30+i*.5+(i?.02:.05),O?(i<3?30.44+i*.5:99):-9,.03,.3));ow.forEach((w,i)=>{if(!O||(i<3&&t>=30.5+i*.5+.02))w.d.style.visibility='hidden'});os.at(t,30.2,O?99:-9,.008,.4);
  const Q=is(32,34);show(pb,Q);p1.at(t,32.05,Q?33.7:-9,.016,.5);p2.at(t,32.2,Q?33.72:-9,.016,.5);let j=0;G.PT.forEach((s,i)=>{if(t>=s)j=i});pb.style.background=`radial-gradient(1300px 900px at ${v?'50% 48%':'72% 52%'},${['#3b2a80','#6e1d2c','#1a439c','#125a46'][j]},#070a11 78%)`;
  pl.forEach((p,i)=>{show(p,Q);const a=eo(P(t,32.1+i*.05,.5)),k=i===j?Math.exp(-7*(t-G.PT[j])):0;p.style.transform=`translateX(${(1-a)*-800-ei(P(t,33.72,.28))*900+(i===j?18:0)}px) scale(${1+.05*k})`;p.style.borderColor=i===j?pc[i]:'#2c3850';p.style.background=i===j?pc[i]:'#121926';p.style.color=i===j?'#fff':'#8b98ad';p.firstChild.style.background=i===j?'#fff':'#5b6880'});if(Q)G.profiles(t,N);
  const M=is(34,36);show(mb,M);show(pw,M);m1.at(t,34.03,M?35.7:-9,.016,.5);m2.at(t,34.35,M?35.7:-9,.007,.4);
  if(M){photo(t);const a=io(P(t,34.35,.55)),b=io(P(t,35.05,.5)),S=lerp(lerp(500,300,a),390,b),x=lerp(lerp(60,540,a),330,b),y=lerp(lerp(60,90,a),200,b);cr.style.cssText+=`;left:${x}px;top:${y}px;width:${S}px;height:${S}px`;const e=eo(P(t,34,.6)),q=ei(P(t,35.72,.28));pw.style.transform=`perspective(2200px) translateX(${(1-e)*-1200-q*1400}px) rotateY(${lerp(30,(9-3*(t-34))*(v?.4:1),e)}deg) scale(${v?.93:1})`;
   G.solo(t,N,{src:(c,w)=>c.drawImage(ph,x,y,S,S,0,0,w,w),t0:34,press:[34.9,35.55],x:.56,y:-.02,vy:.36,vk:2.15,spin:.8,scale:1.05})}
  const Z=is(40,44);show(wb,Z);show(wp,Z);w1.at(t,40.03,Z?43.6:-9,.02,.5);
  if(Z){const u=P(t,40,4),q=ei(P(t,43.62,.38));wg.style.transform=`rotateX(${lerp(20,4,oc(u))}deg) rotateY(${lerp(-10,5,u)}deg) translateZ(${lerp(-120,10,oc(u))+q*1500}px)`;wg.style.opacity=1-P(t,43.8,.2);
   wt.forEach((d,i)=>{const s=40+i*.125,f=P(t,s-.16,.16),b=t>s?Math.exp(-9*(t-s)):0,sw=t>42.25?Math.exp(-Math.pow((t-42.25)*4.2-(i%nc+Math.floor(i/nc))*(v?.42:.62),2)*3):0;d.style.opacity=f;d.style.transform=`translateY(${(1-f*f)*46}px) translateZ(${b*Math.sin((t-s)*32)*22+sw*60}px) scale(${.84+.16*f*f})`;d.style.borderColor=`rgba(${b>.1||sw>.1?'130,180,255':'44,56,80'},1)`;d.style.filter=`brightness(${1+b*.9+sw*.45})`})}
  return wait
 }}
function build(){
 const o=$('ov'),w=$('words');
 // A–B
 const a1=kin(o,L.a1,170,120,130,{v:[190,330]});const nd=kin(w,'NovyDeck',395,0,34,{v:[395,350],css:`left:0;width:${W}px;text-align:center;`});
 const a2=kin(o,L.a2,54,0,962,{v:[60,1440,860],css:`left:0;width:${W}px;text-align:center;letter-spacing:-.025em;font-weight:600;`,col:'#c7d1df'});
 // C
 const cols=['#e5383b','#6d3df5','#0aa5c9','#1f5bff','#f39a2b'];
 const cw=L.c.map(([a,b],i)=>({w:kin(w,a,390,110,[300,340,300,340,300][i],{fit:1090,v:[390,300]}),s:kin(w,b,50,128,[720,760,720,760,720][i],{v:[54,665],css:'letter-spacing:-.02em;font-weight:600;'})}));
 const flood=cols.map(c=>el($('bgw'),`position:absolute;inset:0;background:${c}`));const bcol=['#6d3df5','#db2777','#0a94b8','#3478f6'];const burst=el($('bgw'),'position:absolute;inset:0');
 const bw=kin(o,L.burst,250,0,30,{v:[360,290],css:`left:0;width:${W}px;text-align:center;`}),bw2=kin(o,L.burst2,250,0,790,{v:[172,1420,1000],css:`left:0;width:${W}px;text-align:center;`});
 const ksh=el($('bgw'),'position:absolute;width:700px;height:560px;border-radius:50%;background:radial-gradient(closest-side,rgba(0,0,0,.5),transparent)');
 // D blocs
 const D=$('blocks');const d1=kin(D,L.d1,138,90,345,{v:[158,260]}),d2=kin(D,L.d2,138,90,492,{v:[158,415]}),d3=kin(D,L.d3,42,98,672,{v:[46,610],col:'#a9b4c5',css:'font-weight:500;letter-spacing:-.015em;font-family:Inter;'});
 const dp=el(D,'position:absolute;inset:0','','p3'),dr=el(dp,`position:absolute;left:${v?70:905}px;top:${v?760:150}px;width:940px;height:820px;transform-style:preserve-3d`);
 const C5=[['application-one','#3478f6','#16264a','#bcd4ff'],['hourglass-full','#f5ad42','#3b2c17','#ffe0ae'],['videocamera','#f25f70','#401d2b','#ffc9cf'],['volume-up','#22a9ee','#123248','#bfe8ff'],['remind','#22c58b','#123a31','#bdf3de']];
 const dw=[0,1,2,3].map(i=>el(dr,`left:60px;top:${i*164+124}px;height:40px`,'','wire'));
 const dc=C5.map((c,i)=>card(dr,[i+1,...L.blocks[i],...c],i*164));
 const dsh=C5.map((c,i)=>{const s=el(dr,`position:absolute;left:10px;top:${i*164+20}px;width:920px;height:110px;border-radius:30px;background:rgba(0,0,0,.75);filter:blur(22px)`);dr.insertBefore(s,dr.firstChild);return s});
 // E assistant
 const E=$('ask');const e1=kin(E,L.e1,140,0,96,{v:[150,280],css:`left:0;width:${W}px;text-align:center;`}),e2=kin(E,L.e2,140,0,96,{v:[150,280],css:`left:0;width:${W}px;text-align:center;`});
 const box=el(E,`position:absolute;left:${v?60:260}px;top:${v?760:440}px;width:${v?960:1400}px;height:${v?400:138}px;border-radius:28px;background:#111723;border:2px solid #2c3850;box-shadow:0 40px 120px rgba(20,60,160,.35);display:flex;align-items:${v?'flex-start':'center'};padding:${v?'44px 40px':'0 30px'};gap:26px`,`<div style="width:62px;height:62px" class=ri>${I('robot-one','#d9c8ff','#8b5cf6')}</div><div class=tx style="font:500 ${v?50:37}px/1.3 Inter;letter-spacing:-.02em;flex:1;white-space:${v?'normal':'nowrap'}"></div><div class=go style="${v?'position:absolute;right:36px;bottom:34px;':''}font:600 ${v?38:30}px Inter;background:#3478f6;border-radius:16px;padding:20px 30px">${L.send}</div>`);
 box.querySelector('svg').setAttribute('width',62);box.querySelector('svg').setAttribute('height',62);const tx=box.querySelector('.tx'),go=box.querySelector('.go');
 const ep=el(E,'position:absolute;inset:0','','p3');const tr=el(ep,`position:absolute;left:${v?-30:390}px;top:${v?700:340}px;width:1140px;height:560px;transform-style:preserve-3d`);
 const TC=[['branch-one','#8b5cf6','#2a2150','#d9c8ff'],['keyboard','#e86e22','#40281b','#ffd3b5'],['application-one','#3478f6','#16264a','#bcd4ff']];
 const tc=TC.map((c,i)=>{const d=card(tr,[['1','1.A','1.B'][i],...L.tree[i],...c],i*180);d.style.left=(i?120:0)+'px';d.style.width=(i?1020:1140)+'px';return d});
 const tl=[1,2].map(i=>{const d=el(tr,`position:absolute;left:52px;top:${i===1?124:304}px;width:68px;height:${i===1?118:180}px;border-left:4px solid #8b5cf6;border-bottom:4px solid #8b5cf6;border-bottom-left-radius:18px`);return d});
 const tg=[1,2].map(i=>el(tr,`position:absolute;right:28px;top:${i*180+38}px;font:600 24px Inter;padding:9px 18px;border-radius:14px;color:${i==1?'#7fe8c0':'#ffc48f'};background:${i==1?'#123a31':'#40281b'}`,L.br[i-1]));
 const add=el(E,`position:absolute;left:${v?410:830}px;top:${v?1310:940}px;font:600 36px Inter;background:#3478f6;border-radius:18px;padding:22px 0;width:260px;text-align:center`,L.add);const cur=el(E,'position:absolute;left:0;top:0',cursor);
 // F application
 const F=$('app');const fp=el(F,'position:absolute;inset:0;perspective:2000px');const fw=el(fp,`position:absolute;left:${v?-260:160}px;top:${v?420:40}px;width:1600px;height:1000px;transform-style:preserve-3d`);
 const win='position:absolute;inset:0;border-radius:18px;background-size:100% 100%;backface-visibility:hidden;';const S='/docs/images/';
 const lang=L.shot;const f1=el(fw,win+`box-shadow:0 60px 160px rgba(0,0,0,.45)`,`<img decoding=sync src=${S}v0234-main-mono-${lang}.png style="position:absolute;inset:0;width:100%;height:100%;border-radius:inherit">`),f2=el(fw,win,`<img decoding=sync src=${S}v0234-main-ios-${lang}.png style="position:absolute;inset:0;width:100%;height:100%;border-radius:inherit">`),wl=el(fw,'position:absolute;top:-40px;height:1080px;width:6px;background:#3478f6;box-shadow:0 0 40px 8px rgba(52,120,246,.7)');
 const st=el(fp,`position:absolute;left:${v?-260:160}px;top:${v?480:90}px;width:1600px;height:1000px;transform-style:preserve-3d`);const s0=el(st,win,`<img decoding=sync src=${S}v0235-store-${lang}.png style="position:absolute;inset:0;width:100%;height:100%;border-radius:inherit">`);
 const sc=[[24,173,1543,187],...[[24,374],[413,376],[802,376],[1191,376]].flatMap(([x,w])=>[[x,424,w,245],[x,684,w,245]])].map(([x,y,w,h])=>el(st,`position:absolute;left:${x}px;top:${y}px;width:${w}px;height:${h}px;border-radius:14px;overflow:hidden;box-shadow:0 30px 60px rgba(0,0,0,.6)`,`<img decoding=sync src=${S}v0235-store-${lang}.png style="position:absolute;width:1600px;height:1000px;left:${-x}px;top:${-y}px">`));
 const fg=(s,z,x,y,o)=>kin(F,s,z,x,y,o);const f3=fg(L.f1,150,0,840,{v:[170,1400,1000],css:`left:0;width:${W}px;text-align:center;`}),f4=fg(L.f2,130,0,38,{v:[150,240],css:`left:0;width:${W}px;text-align:center;`}),f5=fg(L.f3,118,0,60,{css:`left:0;width:${W}px;text-align:center;`}),note=el(F,`position:absolute;left:${v?120:0}px;width:${v?840:1920}px;top:${v?570:196}px;text-align:center;text-wrap:balance;font:500 ${v?36:27}px/1.35 Inter;color:#a9b4c5`,L.note);
 const fsh=el(F,`position:absolute;left:0;bottom:0;width:1920px;height:${v?860:520}px`);F.insertBefore(fsh,f3.d);const fst=el(F,`position:absolute;left:0;top:0;width:1920px;height:${v?820:330}px;background:linear-gradient(#070a11 ${v?78:55}%,transparent)`);F.insertBefore(fst,f3.d);
 // G faits
 const g=L.g.map((s,i)=>kin($('facts'),s,[430,300,310][i],0,[310,370,365][i],{v:[[300,300,300][i],[760,640,640][i]],col:['#0b0f17','#fff','#0b0f17'][i],css:`left:0;width:${W}px;text-align:center;`}));
 // H logo
 const H=$('logo');const hh=el(H,'position:absolute;inset:0;background:radial-gradient(1100px 700px at 50% 40%,#122a5c,#070b14 70%,#05070b)');const lw=el(H,`position:absolute;left:${v?140:560}px;top:${v?300:-40}px;width:800px;height:800px`);
 const U='url(/res/branding/novydeck-logo.png)';el(lw,`position:absolute;inset:0;background:${U} 0 0/100% 100%`);
 const poly=[[175,290,205,265,360,262,392,272,440,320,562,448,560,470,450,474,425,455,388,410,388,440,375,470,345,484,240,486,205,460,180,330],[428,300,440,272,470,260,590,260,625,290,648,400,640,440,615,464,562,468,562,448,440,322],[634,290,650,265,680,256,790,256,820,285,848,400,840,440,810,456,700,462,670,440,655,400],[218,510,235,485,265,480,390,478,425,505,452,640,440,685,410,704,300,708,260,690,240,650],[443,500,460,478,600,472,645,495,675,620,672,665,645,684,520,700,480,685,462,650],[666,500,685,475,715,466,835,464,870,490,898,620,890,660,860,684,745,690,700,670,685,620]].map(p=>{let s=[];for(let i=0;i<p.length;i+=2)s.push(`${p[i]/10.24}% ${p[i+1]/10.24}%`);return`polygon(${s.join(',')})`});
 const off=poly.map(c=>el(lw,`position:absolute;inset:0;background:#050a16;clip-path:${c}`)),kk=poly.map(c=>el(lw,`position:absolute;inset:0;background:${U} 0 0/100% 100%;clip-path:${c}`));
 const h1=kin(H,'NovyDeck',190,0,660,{v:[215,1040],css:`left:0;width:${W}px;text-align:center;`}),h2=kin(H,L.h1,56,0,868,{v:[64,1290],css:`left:0;width:${W}px;text-align:center;font-weight:600;letter-spacing:-.025em;`,col:'#c7d1df'}),h3=el(H,`position:absolute;left:0;width:${W}px;top:${v?1400:980}px;text-align:center;font:500 ${v?'38px/1.5':'30px'} Inter;color:#8fb4ff`,v?L.url.replaceAll('  ·  ','<br>'):L.url),fl=el(H,'position:absolute;inset:0;background:#dfeaff');

 const neo=buildNeo();
 const cut=t=>{
  const N=+(q.get('n')||10);
  // fonds
  const bg=$('bg');bg.style.background=t<4?'radial-gradient(1200px 800px at 65% 55%,#0b1326,#040509 75%)':`radial-gradient(1500px 1000px at 50% 55%,rgb(${lerp(70,24,eo(P(t,4,1.4)))},${lerp(140,60,eo(P(t,4,1.4)))},${lerp(255,150,eo(P(t,4,1.4)))}),#070b14 78%)`;
  if(t>=14)bg.style.background='#070a11';
  a1.at(t,.9,2.75);nd.at(t,4.55,7.35,.035,.8);a2.at(t,5.3,7.3,.012);
  // C
  const cOn=t>=8&&t<14.02;show($('bgw'),cOn);show($('words'),t<14);
  flood.forEach((f,i)=>{const s=8+i;const r=(i?io(P(t,s-.14,.42)):1)*2100;const v=t>=s-.14&&t<14&&cOn;f.style.display=v?'block':'none';f.style.clipPath=`circle(${r}px at ${v?'540px 1110px':'1460px 540px'})`});
  cw.forEach((c,i)=>{c.w.at(t,8+i+.04,i<4?8.78+i:12.76,.022,.5);c.s.at(t,8+i+.22,i<4?8.76+i:12.74,.006,.4)});
  burst.style.display=t>=13&&t<14?'block':'none';const bi=clamp(Math.floor((t-13+1e-4)/.25),0,3);burst.style.background=bcol[bi];bw.at(t,12.98,13.78,.008,.35);bw2.at(t,13.22,13.78,.008,.35);
  const cx=v?540:lerp(1460,960,io(P(t,12.82,.3)));ksh.style.left=cx-350+'px';ksh.style.top=v?'1010px':'430px';ksh.style.display=cOn&&t<13.8?'block':'none';
  const gl=$('gl');show(gl,t<14);if(t<8)G.deck(t,N);else if(t<14)G.key(t,N);
  // D
  if(show(D,t>=14&&t<19.3)){d1.at(t,14.1,18.7);d2.at(t,14.6,18.72);d3.at(t,15.2,18.6,.008);
   const m=io(P(t,14,4.4)),ex=ei(P(t,18.65,.5));dr.style.transform=`translateY(${-ex*1300}px) rotateX(${lerp(38,14,m)}deg) rotateY(${lerp(-26,v?-7:-15,m)}deg) rotateZ(${lerp(10,v?1.5:3,m)}deg) translateZ(${lerp(120,130,m)-(v?160:0)}px)`;D.style.background=`radial-gradient(900px 760px at ${v?50:lerp(80,68,m)}% ${lerp(30,55,m)}%,#17366f,#0a1428 62%,#070a11)`;
   dc.forEach((c,i)=>{const s=14+i*.5,x=eo(P(t,s,.0001)+P(t,s-.26,.26)*0),f=P(t,s-.3,.3),d=1-Math.pow(f,2.4),b=t>s?Math.exp(-9*(t-s))*Math.sin((t-s)*30)*16:0;const run=17+i*.25,rk=t>run?Math.exp(-4.5*(t-run)):0;
    c.style.opacity=f>0?1:0;c.style.transform=`translateZ(${d*1300+b+rk*70}px) rotateX(${d*40}deg)`;c.style.borderColor=rk>.03?`rgba(120,175,255,${.3+rk*.7})`:'#2c3850';c.style.filter=`brightness(${1+rk*.6})`;c.fl.style.transform=`translateX(${lerp(-100,100,P(t,run-.02,.36))}%)`;c.fl.style.opacity=t>run-.02&&t<run+.36?1:0;
    dsh[i].style.opacity=f*f*.8;dsh[i].style.transform=`translate3d(${d*200+rk*20}px,${d*260+rk*26}px,-40px)`});
   dw.forEach((w,i)=>{w.style.transformOrigin='top';w.style.transform=`scaleY(${oc(P(t,14.5+i*.5,.15))})`;const rk=Math.exp(-4*Math.max(0,t-17-i*.25))*(t>17+i*.25?1:0);w.style.boxShadow=`0 0 ${30*rk}px ${8*rk}px #6aa5ff`})}
  // E
  if(show(E,t>=18.9&&t<24)){e1.at(t,19.05,20.85);e2.at(t,21.25,23.55);
   E.style.background=`radial-gradient(1100px 700px at 50% ${lerp(70,58,P(t,19,4))}%,#33236f,#120f2c 60%,#070a11)`;const bi=back(eo(P(t,19.0,.7)),1),mv=io(P(t,20.9,.45));box.style.transform=`translateY(${(1-bi)*700-mv*240}px) scale(${lerp(1,.62,mv)})`;box.style.opacity=1-P(t,21.0,.3);
   const n=Math.floor(clamp((t-19.4)/1.15)*L.prompt.length);tx.innerHTML=L.prompt.slice(0,n)+`<span style="color:#3478f6;opacity:${t<20.6||Math.floor(t*4)%2?1:0}">|</span>`;
   const c1=t>20.75?Math.exp(-7*(t-20.75)):0;go.style.transform=`scale(${1-.12*c1})`;go.style.filter=`brightness(${1+c1*.6})`;
   const ex=ei(P(t,23.6,.4));tr.style.transform=`translateY(${-ex*900}px) rotateX(${lerp(24,6,oc(P(t,21,2.6)))}deg) rotateY(${lerp(-9,4,P(t,21,3))}deg) scale(${v?.84:1.08})`;
   tc.forEach((c,i)=>{const s=21+i*.25,x=P(t,s,.5),e=eo(x);c.style.opacity=clamp(x*6);c.style.transform=`translateY(${(1-e)*-190}px) translateZ(${(1-e)*400}px) scale(${lerp(.8,1,e)})`;const rk=t>22.75?Math.exp(-3*(t-22.75)):0;c.style.borderColor=t>22.75?`rgba(34,197,139,${.35+.65*rk})`:'#2c3850';c.fl.style.opacity=rk*.5;c.fl.style.transform=`translateX(${lerp(-100,100,P(t,22.75,.6))}%)`});
   tl.forEach((c,i)=>{c.style.clipPath=`inset(0 ${100-100*oc(P(t,21.45+i*.25,.3))}% ${100-100*oc(P(t,21.3+i*.25,.3))}% 0)`});tg.forEach((c,i)=>{c.style.transform=`scale(${back(P(t,21.6+i*.25,.3))})`});
   const ab=back(P(t,21.75,.4)),c2=t>22.75?Math.exp(-8*(t-22.75)):0;add.style.transform=`translateY(${ex*400}px) scale(${Math.max(0,ab)*(1-.13*c2)})`;add.style.background=t>22.75?'#1ba673':'#3478f6';add.textContent=t>22.75?L.added:L.add;
   const p1=io(P(t,20.2,.5)),p2=io(P(t,22.1,.55));let x=lerp(v?1150:2000,v?900:1530,p1),y=lerp(v?1500:1120,v?1085:515,p1);x=lerp(x,v?580:1000,p2);y=lerp(y,v?1360:985,p2);const ck=Math.max(c1,c2);cur.style.transform=`translate(${x}px,${y+ex*500}px) scale(${1-.2*ck})`}
  // F
  if(show(F,t>=24&&t<28)){const x=t-24;const i1=eo(P(t,24,1.1)),pr=P(t,24,2),wp=io(P(t,24.95,.55)),z=ei(P(t,25.55,.47));
   const v=t<26;show(fw,v);show(st,!v);fst.style.display=v?'none':'block';
   F.style.background=v?`linear-gradient(105deg,#4a2fc0 ${wp*140-20}%,#0a1020 ${wp*140-20+.1}%)`:'#070a11';
   fw.style.transform=`translate3d(${v?lerp(260,-60,pr):lerp(0,-40,pr)}px,${lerp(900,-60,i1)-0}px,${lerp(-500,120,i1)+z*2300}px) rotateX(${lerp(62,20-6*pr,i1)*(1-z)}deg) rotateY(${lerp(24,-11+10*pr,i1)*(1-z)}deg) rotateZ(${lerp(-10,2-1*pr,i1)}deg)`;
   f2.style.clipPath=`polygon(0 0,${wp*125}% 0,${wp*125-20}% 100%,0 100%)`;wl.style.display='none';
   f3.at(t,24.35,25.5);f3.d.style.color='#fff';fsh.style.background=v?(t>25.2?'linear-gradient(transparent,#4a2fc0 60%)':'linear-gradient(transparent,#0a1020 60%)'):'none';
   const y=t-26,i2=eo(P(t,26,1)),ex=ei(P(t,27.7,.3));st.style.transform=`translate3d(${v?lerp(330,-250,y/2):lerp(0,-30,y/2)}px,${lerp(120,185,i2)}px,${lerp(1500,60,i2)+ex*900}px) rotateX(${lerp(-10,26-5*y,i2)}deg) rotateY(${lerp(-30,14-10*y,i2)}deg) rotateZ(${lerp(8,-2,i2)}deg)`;
   sc.forEach((c,i)=>{const s=26.25+(i?((i-1)>>1)*.125+((i-1)%2)*.0625:0),k=t>s?spring(t-s,1.6,5):0;c.style.transform=`translateZ(${k*(i===0?70:i%3?40:62)}px)`});
   f4.at(t,26.1,27.75,.015);show(f5.d,false);note.style.opacity=t>26?clamp((t-26.5)*4)*.95:0}
  // G
  if(show($('facts'),t>=28&&t<30.02)){const i=t<28.5?0:t<29?1:2;$('facts').style.background=['#f4f6fa','#3478f6','#f4f6fa'][i];g.forEach((k,j)=>{k.d.style.display=i===j?'block':'none';k.at(t,28+j*.5-.02,j===2?29.7:99,.012,.32);const s=28+j*.5;k.d.style.transform=`scale(${1+.05*P(t,s,1)})`})}
  // H
  if(show(H,t>=30)){const r=P(t,30,2),hit=t>32?eo(P(t,32,1)):0,fx=t>32?Math.exp(-5*(t-32)):0;hh.style.opacity=.25+.75*hit;hh.style.transform=`scale(${1.3+.1*fx})`;
   lw.style.transform=`translateY(${lerp(180,-20,hit)}px) scale(${lerp(1.12+.13*r,.92,hit)+.0045*Math.max(0,t-32)}) rotate(${lerp(-3,0,hit)}deg)`;lw.style.opacity=P(t,30,.35);lw.style.filter=`drop-shadow(0 50px 70px rgba(0,40,140,${.6*hit})) brightness(${1+fx*.9})`;
   [0,1,2,3,4,5].forEach(i=>{const s=30.5+i*.25,f=P(t,s-.2,.2),d=1-f*f,b=t>s?Math.exp(-14*(t-s)):0;kk[i].style.opacity=f>0?clamp(f*3):0;kk[i].style.transform=`translate(${-d*24}px,${-d*190+b*7}px)`;kk[i].style.filter=`brightness(${1+b*1.6})`});
   h1.at(t,32.02,1e9,.03,.9);h2.at(t,32.7,1e9,.012);h3.style.opacity=clamp((t-33.4)*2.5);h3.style.transform=`translateY(${(1-eo(P(t,33.4,.8)))*20}px)`;fl.style.opacity=t>=32?.75*Math.exp(-9*(t-32)):0}
  // grain
  grain(t);
  $('black').style.opacity=Math.max(1-P(t,0,.35),P(t,35.2,.7))};
 // Table de montage : [début, fin, temps local de la scène, 1 = scènes de buildNeo]
 const EDL=[[0,8,0],[8,12,8,1],[12,20,112,1],[20,22,30,1],[22,28,122,1],[28,32,128,1],[32,48,8],[48,52,32,1],[52,56,150,1],[56,60,24],[60,64,40,1],[64,199,28]];
 return T=>{const e=EDL.find(([a,b])=>T>=a-1e-6&&T<b-1e-6),t=T-e[0]+e[2];['neob','neot'].forEach(i=>show($(i),!!e[3]));show($('ov'),!e[3]);if(!e[3])return cut(t);['bgw','words','blocks','ask','app','facts','logo'].forEach(i=>show($(i),false));$('black').style.opacity=0;const w=neo(t,+(q.get('n')||10));grain(T);return w};
}
const grain=t=>{const gc=$('grain').getContext('2d'),fr=Math.round(t*60);gc.setTransform(1,0,0,1,0,0);gc.fillStyle=gc.createPattern(T0.noise,'repeat');const ox=(fr*137)%256,oy=(fr*89)%256;gc.translate(-ox,-oy);gc.clearRect(0,0,2300,2300);gc.fillRect(0,0,2300,2300);};
(async()=>{if(v){const st=document.createElement('style');st.textContent='#stage,.full{width:1080px;height:1920px}';document.head.append(st);['gl','grain'].forEach(i=>{$(i).width=W;$(i).height=H0})}for(const n of['broadcast-radio','headset','speaker','music','lightning','doc-detail','folder-close','install','puzzle','play','save','web-page','layers','app-switch','robot-one','application-one','hourglass-full','videocamera','volume-up','remind','branch-one','keyboard'])icons[n]=await(await fetch(`/res/iconpark/${n}.svg`)).text();
 await Promise.all(['700 20px InterD','600 20px InterD','400 20px Inter','500 20px Inter','600 20px Inter'].map(f=>document.fonts.load(f)));
 const n=T0.noise=document.createElement('canvas');n.width=n.height=256;const c=n.getContext('2d'),d=c.createImageData(256,256);let s=7;for(let i=0;i<d.data.length;i+=4){s=(s*16807)%2147483647;const v=s%256;d.data[i]=d.data[i+1]=d.data[i+2]=v;d.data[i+3]=255}c.putImageData(d,0,0);
 await Promise.all(['v0234-main-mono','v0234-main-ios','v0235-store'].map(x=>{const i=new Image();i.src=`/docs/images/${x}-${L.shot}.png`;return i.decode()}));
 G.init($('gl'),v);const f=build();window.render=f;f(0);window.ready=true;
 if(q.get('play')){const t0=performance.now();const lp=()=>{f((performance.now()-t0)/1000%36);requestAnimationFrame(lp)};lp()}})().catch(e=>{console.error(e);window.err=String(e.stack)});
