import * as G from './three.js';
import {clamp,P,eo,ei,io,oc,back,lerp,spring} from './util.js';
import {COPY} from './copy.js';
const q=new URLSearchParams(location.search),L=COPY[q.get('lang')||'fr'],$=id=>document.getElementById(id);
const el=(p,css='',html='',cls='')=>{const d=document.createElement('div');d.style.cssText=css;d.innerHTML=html;d.className=cls;p.appendChild(d);return d};
// Texte cinétique : chaque lettre glisse dans son masque.
function kin(p,s,size,x,y,o={}){const d=el(p,`left:${x}px;top:${y}px;font-size:${size}px;color:${o.col||'#fff'};${o.css||''}`,'','k');const cs=[...s].map(ch=>{const m=document.createElement('span');m.className='m';const c=document.createElement('span');c.className='c';c.textContent=ch===' '?'\u00a0':ch;m.appendChild(c);d.appendChild(m);return c});
 if(o.fit){const w=d.offsetWidth;if(w>o.fit)d.style.fontSize=size*o.fit/w+'px'}
 return{d,at(t,a,b=1e9,st=.024,du=.62){const on=t>=a-.001&&t<b+.45;d.style.visibility=on?'visible':'hidden';if(!on)return;cs.forEach((c,i)=>{const i1=eo(P(t,a+i*st,du)),o1=ei(P(t,b+i*st*.35,.26));c.style.transform=`translateY(${(1-i1)*125-o1*125}%) rotate(${(1-i1)*9}deg)`})}}}
const show=(e,on)=>{e.style.display=on?'block':'none';return on};
const T0={};let icons={},upds=[];
const I=(n,c0,c1,c2='#fff')=>icons[n].replaceAll('@0@',c0).replaceAll('@1@',c1).replaceAll('@2@',c2).replaceAll('@3@',c2);
const cursor=`<svg width="62" height="62" viewBox="0 0 24 24"><path d="M4 2l15 11.5-7 .9 4 7-2.9 1.6-3.9-7L4 21z" fill="#fff" stroke="#0b0f17" stroke-width="1.3"/></svg>`;
const card=(p,[n,t,s,ic,col,tint,c0],y)=>{const d=el(p,`top:${y}px`,`<div class=bar style="background:${col}"></div><div class=grip>${'<i></i>'.repeat(6)}</div><div class=tile style="background:${tint}">${I(ic,c0,col)}</div><div><b><em>${n}</em>${t}</b><small>${s}</small></div><div class=fl></div>`,'card');d.fl=d.querySelector('.fl');return d};

function build(){
 const o=$('ov'),w=$('words');
 // A–B
 const a1=kin(o,L.a1,170,120,130);const nd=kin(w,'NovyDeck',395,0,34,{css:'left:0;width:1920px;text-align:center;'});
 const a2=kin(o,L.a2,54,0,962,{css:'left:0;width:1920px;text-align:center;letter-spacing:-.025em;font-weight:600;',col:'#c7d1df'});
 // C
 const cols=['#e5383b','#6d3df5','#0aa5c9','#1f5bff','#f39a2b'];
 const cw=L.c.map(([a,b],i)=>({w:kin(w,a,390,110,[300,340,300,340,300][i],{fit:1090}),s:kin(w,b,50,128,[720,760,720,760,720][i],{css:'letter-spacing:-.02em;font-weight:600;'})}));
 const flood=cols.map(c=>el($('bgw'),`position:absolute;inset:0;background:${c}`));const bcol=['#0b0f17','#22c58b','#f4f6fa','#db2777','#22c3ee','#f39a2b','#6d3df5','#3478f6'];const burst=el($('bgw'),'position:absolute;inset:0');
 const bw=kin(o,L.burst,250,0,30,{css:'left:0;width:1920px;text-align:center;'}),bw2=kin(o,L.burst2,250,0,790,{css:'left:0;width:1920px;text-align:center;'});
 const ksh=el($('bgw'),'position:absolute;width:700px;height:560px;border-radius:50%;background:radial-gradient(closest-side,rgba(0,0,0,.5),transparent)');
 // D blocs
 const D=$('blocks');const d1=kin(D,L.d1,138,90,345),d2=kin(D,L.d2,138,90,492),d3=kin(D,L.d3,42,98,672,{col:'#a9b4c5',css:'font-weight:500;letter-spacing:-.015em;font-family:Inter;'});
 const dp=el(D,'position:absolute;inset:0','','p3'),dr=el(dp,'position:absolute;left:905px;top:150px;width:940px;height:820px;transform-style:preserve-3d');
 const C5=[['application-one','#3478f6','#16264a','#bcd4ff'],['hourglass-full','#f5ad42','#3b2c17','#ffe0ae'],['videocamera','#f25f70','#401d2b','#ffc9cf'],['volume-up','#22a9ee','#123248','#bfe8ff'],['remind','#22c58b','#123a31','#bdf3de']];
 const dw=[0,1,2,3].map(i=>el(dr,`left:60px;top:${i*164+124}px;height:40px`,'','wire'));
 const dc=C5.map((c,i)=>card(dr,[i+1,...L.blocks[i],...c],i*164));
 const dsh=C5.map((c,i)=>{const s=el(dr,`position:absolute;left:10px;top:${i*164+20}px;width:920px;height:110px;border-radius:30px;background:rgba(0,0,0,.75);filter:blur(22px)`);dr.insertBefore(s,dr.firstChild);return s});
 // E assistant
 const E=$('ask');const e1=kin(E,L.e1,140,0,96,{css:'left:0;width:1920px;text-align:center;'}),e2=kin(E,L.e2,140,0,96,{css:'left:0;width:1920px;text-align:center;'});
 const box=el(E,'position:absolute;left:260px;top:440px;width:1400px;height:138px;border-radius:28px;background:#111723;border:2px solid #2c3850;box-shadow:0 40px 120px rgba(20,60,160,.35);display:flex;align-items:center;padding:0 30px;gap:26px',`<div style="width:62px;height:62px" class=ri>${I('robot-one','#d9c8ff','#8b5cf6')}</div><div class=tx style="font:500 37px Inter;letter-spacing:-.02em;flex:1;white-space:nowrap"></div><div class=go style="font:600 30px Inter;background:#3478f6;border-radius:16px;padding:20px 30px">${L.send}</div>`);
 box.querySelector('svg').setAttribute('width',62);box.querySelector('svg').setAttribute('height',62);const tx=box.querySelector('.tx'),go=box.querySelector('.go');
 const ep=el(E,'position:absolute;inset:0','','p3');const tr=el(ep,'position:absolute;left:390px;top:340px;width:1140px;height:560px;transform-style:preserve-3d');
 const TC=[['branch-one','#8b5cf6','#2a2150','#d9c8ff'],['keyboard','#e86e22','#40281b','#ffd3b5'],['application-one','#3478f6','#16264a','#bcd4ff']];
 const tc=TC.map((c,i)=>{const d=card(tr,[['1','1.A','1.B'][i],...L.tree[i],...c],i*180);d.style.left=(i?120:0)+'px';d.style.width=(i?1020:1140)+'px';return d});
 const tl=[1,2].map(i=>{const d=el(tr,`position:absolute;left:52px;top:${i===1?124:304}px;width:68px;height:${i===1?118:180}px;border-left:4px solid #8b5cf6;border-bottom:4px solid #8b5cf6;border-bottom-left-radius:18px`);return d});
 const tg=[1,2].map(i=>el(tr,`position:absolute;right:28px;top:${i*180+38}px;font:600 24px Inter;padding:9px 18px;border-radius:14px;color:${i==1?'#7fe8c0':'#ffc48f'};background:${i==1?'#123a31':'#40281b'}`,L.br[i-1]));
 const add=el(E,'position:absolute;left:830px;top:940px;font:600 36px Inter;background:#3478f6;border-radius:18px;padding:22px 0;width:260px;text-align:center',L.add);const cur=el(E,'position:absolute;left:0;top:0',cursor);
 // F application
 const F=$('app');const fp=el(F,'position:absolute;inset:0;perspective:2000px');const fw=el(fp,'position:absolute;left:160px;top:40px;width:1600px;height:1000px;transform-style:preserve-3d');
 const win='position:absolute;inset:0;border-radius:18px;background-size:100% 100%;backface-visibility:hidden;';const S='/docs/images/';
 const lang=L.shot;const f1=el(fw,win+`box-shadow:0 60px 160px rgba(0,0,0,.45)`,`<img decoding=sync src=${S}v0195-main-${lang}.png style="position:absolute;inset:0;width:100%;height:100%;border-radius:inherit">`),f2=el(fw,win,`<img decoding=sync src=${S}v0195-main-light-${lang}.png style="position:absolute;inset:0;width:100%;height:100%;border-radius:inherit">`),wl=el(fw,'position:absolute;top:-40px;height:1080px;width:6px;background:#3478f6;box-shadow:0 0 40px 8px rgba(52,120,246,.7)');
 const st=el(fp,'position:absolute;left:160px;top:90px;width:1600px;height:900px;transform-style:preserve-3d');const s0=el(st,win,`<img decoding=sync src=${S}v0195-store-${lang}.png style="position:absolute;inset:0;width:100%;height:100%;border-radius:inherit">`);
 const k=1600/1920;const sc=[[36,358],[661,358],[1286,358],[36,776],[661,776],[1286,776]].map(([x,y],i)=>el(st,`position:absolute;left:${x*k}px;top:${y*k}px;width:${607*k}px;height:${(i<3?387:224)*k}px;border-radius:${14*k}px;overflow:hidden;box-shadow:0 30px 60px rgba(0,0,0,.6)`,`<img decoding=sync src=${S}v0195-store-${lang}.png style="position:absolute;width:1600px;height:900px;left:${-x*k}px;top:${-y*k}px">`));
 const fg=(s,z,x,y,o)=>kin(F,s,z,x,y,o);const f3=fg(L.f1,150,0,840,{css:'left:0;width:1920px;text-align:center;'}),f4=fg(L.f2,130,0,38,{css:'left:0;width:1920px;text-align:center;'}),f5=fg(L.f3,118,0,60,{css:'left:0;width:1920px;text-align:center;'}),note=el(F,'position:absolute;left:0;width:1920px;top:196px;text-align:center;font:500 27px Inter;color:#a9b4c5',L.note);
 const fsh=el(F,'position:absolute;left:0;bottom:0;width:1920px;height:520px');F.insertBefore(fsh,f3.d);const fst=el(F,'position:absolute;left:0;top:0;width:1920px;height:330px;background:linear-gradient(#070a11 55%,transparent)');F.insertBefore(fst,f3.d);
 // G faits
 const g=L.g.map((s,i)=>kin($('facts'),s,[430,300,560][i],0,[310,370,250][i],{col:['#0b0f17','#fff','#0b0f17'][i],css:'left:0;width:1920px;text-align:center;'}));
 // H logo
 const H=$('logo');const hh=el(H,'position:absolute;inset:0;background:radial-gradient(1100px 700px at 50% 40%,#122a5c,#070b14 70%,#05070b)');const lw=el(H,'position:absolute;left:560px;top:-40px;width:800px;height:800px');
 const U='url(/res/branding/novydeck-logo.png)';el(lw,`position:absolute;inset:0;background:${U} 0 0/100% 100%`);
 const poly=[[175,290,205,265,360,262,392,272,440,320,562,448,560,470,450,474,425,455,388,410,388,440,375,470,345,484,240,486,205,460,180,330],[428,300,440,272,470,260,590,260,625,290,648,400,640,440,615,464,562,468,562,448,440,322],[634,290,650,265,680,256,790,256,820,285,848,400,840,440,810,456,700,462,670,440,655,400],[218,510,235,485,265,480,390,478,425,505,452,640,440,685,410,704,300,708,260,690,240,650],[443,500,460,478,600,472,645,495,675,620,672,665,645,684,520,700,480,685,462,650],[666,500,685,475,715,466,835,464,870,490,898,620,890,660,860,684,745,690,700,670,685,620]].map(p=>{let s=[];for(let i=0;i<p.length;i+=2)s.push(`${p[i]/10.24}% ${p[i+1]/10.24}%`);return`polygon(${s.join(',')})`});
 const off=poly.map(c=>el(lw,`position:absolute;inset:0;background:#050a16;clip-path:${c}`)),kk=poly.map(c=>el(lw,`position:absolute;inset:0;background:${U} 0 0/100% 100%;clip-path:${c}`));
 const h1=kin(H,'NovyDeck',190,0,660,{css:'left:0;width:1920px;text-align:center;'}),h2=kin(H,L.h1,56,0,868,{css:'left:0;width:1920px;text-align:center;font-weight:600;letter-spacing:-.025em;',col:'#c7d1df'}),h3=el(H,'position:absolute;left:0;width:1920px;top:980px;text-align:center;font:500 30px Inter;color:#8fb4ff',L.url),fl=el(H,'position:absolute;inset:0;background:#dfeaff');

 return t=>{
  const N=+(q.get('n')||10);
  // fonds
  const bg=$('bg');bg.style.background=t<4?'radial-gradient(1200px 800px at 65% 55%,#0b1326,#040509 75%)':`radial-gradient(1500px 1000px at 50% 55%,rgb(${lerp(70,24,eo(P(t,4,1.4)))},${lerp(140,60,eo(P(t,4,1.4)))},${lerp(255,150,eo(P(t,4,1.4)))}),#070b14 78%)`;
  if(t>=14)bg.style.background='#070a11';
  a1.at(t,.9,2.75);nd.at(t,4.55,7.35,.035,.8);a2.at(t,5.3,7.3,.012);
  // C
  const cOn=t>=8&&t<14.02;show($('bgw'),cOn);show($('words'),t<14);
  flood.forEach((f,i)=>{const s=8+i;const r=(i?io(P(t,s-.14,.42)):1)*2100;const v=t>=s-.14&&t<14&&cOn;f.style.display=v?'block':'none';f.style.clipPath=`circle(${r}px at 1460px 540px)`});
  cw.forEach((c,i)=>{c.w.at(t,8+i+.04,i<4?8.78+i:12.76,.022,.5);c.s.at(t,8+i+.22,i<4?8.76+i:12.74,.006,.4)});
  burst.style.display=t>=13&&t<14?'block':'none';const bi=clamp(Math.floor((t-13+1e-4)/.125),0,7);burst.style.background=bcol[bi];const dk=bi===2?'#0b0f17':'#fff';bw.d.style.color=bw2.d.style.color=dk;bw.at(t,12.98,13.78,.008,.35);bw2.at(t,13.22,13.78,.008,.35);
  const cx=lerp(1460,960,io(P(t,12.82,.3)));ksh.style.left=cx-350+'px';ksh.style.top='430px';ksh.style.display=cOn&&t<13.8?'block':'none';
  const gl=$('gl');show(gl,t<14);if(t<8)G.deck(t,N);else if(t<14)G.key(t,N);
  // D
  if(show(D,t>=14&&t<19.3)){d1.at(t,14.1,18.7);d2.at(t,14.6,18.72);d3.at(t,15.2,18.6,.008);
   const m=io(P(t,14,4.4)),ex=ei(P(t,18.65,.5));dr.style.transform=`translateY(${-ex*1300}px) rotateX(${lerp(38,14,m)}deg) rotateY(${lerp(-26,-15,m)}deg) rotateZ(${lerp(10,3,m)}deg) translateZ(${lerp(-60,130,m)}px)`;D.style.background=`radial-gradient(900px 760px at ${lerp(80,68,m)}% ${lerp(30,55,m)}%,#17366f,#0a1428 62%,#070a11)`;
   dc.forEach((c,i)=>{const s=14+i*.5,x=eo(P(t,s,.0001)+P(t,s-.26,.26)*0),f=P(t,s-.3,.3),d=1-Math.pow(f,2.4),b=t>s?Math.exp(-9*(t-s))*Math.sin((t-s)*30)*16:0;const run=17+i*.25,rk=t>run?Math.exp(-4.5*(t-run)):0;
    c.style.opacity=f>0?1:0;c.style.transform=`translateZ(${d*1300+b+rk*70}px) rotateX(${d*40}deg)`;c.style.borderColor=rk>.03?`rgba(120,175,255,${.3+rk*.7})`:'#2c3850';c.style.filter=`brightness(${1+rk*.6})`;c.fl.style.transform=`translateX(${lerp(-100,100,P(t,run-.02,.36))}%)`;c.fl.style.opacity=t>run-.02&&t<run+.36?1:0;
    dsh[i].style.opacity=f*.9;dsh[i].style.transform=`translate(${d*200+rk*20}px,${d*260+rk*26}px)`});
   dw.forEach((w,i)=>{w.style.transformOrigin='top';w.style.transform=`scaleY(${oc(P(t,14.5+i*.5,.15))})`;const rk=Math.exp(-4*Math.max(0,t-17-i*.25))*(t>17+i*.25?1:0);w.style.boxShadow=`0 0 ${30*rk}px ${8*rk}px #6aa5ff`})}
  // E
  if(show(E,t>=18.9&&t<24)){e1.at(t,19.05,20.85);e2.at(t,21.25,23.55);
   E.style.background=`radial-gradient(1100px 700px at 50% ${lerp(70,58,P(t,19,4))}%,#33236f,#120f2c 60%,#070a11)`;const bi=back(eo(P(t,19.0,.7)),1),mv=io(P(t,20.9,.45));box.style.transform=`translateY(${(1-bi)*700-mv*240}px) scale(${lerp(1,.62,mv)})`;box.style.opacity=1-P(t,21.0,.3);
   const n=Math.floor(clamp((t-19.4)/1.15)*L.prompt.length);tx.innerHTML=L.prompt.slice(0,n)+`<span style="color:#3478f6;opacity:${t<20.6||Math.floor(t*4)%2?1:0}">|</span>`;
   const c1=t>20.75?Math.exp(-7*(t-20.75)):0;go.style.transform=`scale(${1-.12*c1})`;go.style.filter=`brightness(${1+c1*.6})`;
   const ex=ei(P(t,23.6,.4));tr.style.transform=`translateY(${-ex*900}px) rotateX(${lerp(24,6,oc(P(t,21,2.6)))}deg) rotateY(${lerp(-9,4,P(t,21,3))}deg) scale(1.08)`;
   tc.forEach((c,i)=>{const s=21+i*.25,x=P(t,s,.5),e=eo(x);c.style.opacity=clamp(x*6);c.style.transform=`translateY(${(1-e)*-190}px) translateZ(${(1-e)*400}px) scale(${lerp(.8,1,e)})`;const rk=t>22.75?Math.exp(-3*(t-22.75)):0;c.style.borderColor=t>22.75?`rgba(34,197,139,${.35+.65*rk})`:'#2c3850';c.fl.style.opacity=rk*.5;c.fl.style.transform=`translateX(${lerp(-100,100,P(t,22.75,.6))}%)`});
   tl.forEach((c,i)=>{c.style.clipPath=`inset(0 ${100-100*oc(P(t,21.45+i*.25,.3))}% ${100-100*oc(P(t,21.3+i*.25,.3))}% 0)`});tg.forEach((c,i)=>{c.style.transform=`scale(${back(P(t,21.6+i*.25,.3))})`});
   const ab=back(P(t,21.75,.4)),c2=t>22.75?Math.exp(-8*(t-22.75)):0;add.style.transform=`translateY(${ex*400}px) scale(${Math.max(0,ab)*(1-.13*c2)})`;add.style.background=t>22.75?'#1ba673':'#3478f6';add.textContent=t>22.75?L.added:L.add;
   const p1=io(P(t,20.2,.5)),p2=io(P(t,22.1,.55));let x=lerp(1900,1530,p1),y=lerp(1000,515,p1);x=lerp(x,1000,p2);y=lerp(y,985,p2);const ck=Math.max(c1,c2);cur.style.transform=`translate(${x}px,${y+ex*500}px) scale(${1-.2*ck})`}
  // F
  if(show(F,t>=24&&t<28)){const x=t-24;const i1=eo(P(t,24,1.1)),pr=P(t,24,2),wp=io(P(t,24.95,.55)),z=ei(P(t,25.55,.47));
   const v=t<26;show(fw,v);show(st,!v);fst.style.display=v?'none':'block';
   F.style.background=v?`linear-gradient(105deg,#e9edf5 ${wp*140-20}%,#0a1020 ${wp*140-20+.1}%)`:'#070a11';
   fw.style.transform=`translate3d(${lerp(0,-40,pr)}px,${lerp(900,-60,i1)-0}px,${lerp(-500,120,i1)+z*2300}px) rotateX(${lerp(62,20-6*pr,i1)*(1-z)}deg) rotateY(${lerp(24,-11+10*pr,i1)*(1-z)}deg) rotateZ(${lerp(-10,2-1*pr,i1)}deg)`;
   f2.style.clipPath=`polygon(0 0,${wp*125}% 0,${wp*125-20}% 100%,0 100%)`;wl.style.display='none';
   f3.at(t,24.35,25.5);f3.d.style.color=t>25.18?'#0b0f17':'#fff';fsh.style.background=v?(t>25.2?'linear-gradient(transparent,#e9edf5 60%)':'linear-gradient(transparent,#0a1020 60%)'):'none';
   const y=t-26,i2=eo(P(t,26,1)),ex=ei(P(t,27.7,.3));st.style.transform=`translate3d(${lerp(0,-30,y/2)}px,${lerp(120,185,i2)}px,${lerp(1500,60,i2)+ex*900}px) rotateX(${lerp(-10,26-5*y,i2)}deg) rotateY(${lerp(-30,14-10*y,i2)}deg) rotateZ(${lerp(8,-2,i2)}deg)`;
   sc.forEach((c,i)=>{const s=26.25+(i%3)*.125+Math.floor(i/3)*.25,k=t>s?spring(t-s,1.6,5):0;c.style.transform=`translateZ(${k*(i===1||i===5?80:45)}px)`});
   f4.at(t,26.1,27.75,.015);show(f5.d,false);note.style.opacity=t>26?clamp((t-26.5)*4)*.95:0}
  // G
  if(show($('facts'),t>=28&&t<30.02)){const i=t<28.5?0:t<29?1:2;$('facts').style.background=['#f4f6fa','#3478f6','#f4f6fa'][i];g.forEach((k,j)=>{k.d.style.display=i===j?'block':'none';k.at(t,28+j*.5-.02,j===2?29.7:99,.012,.32);const s=28+j*.5;k.d.style.transform=`scale(${1+.05*P(t,s,1)})`})}
  // H
  if(show(H,t>=30)){const r=P(t,30,2),hit=t>32?eo(P(t,32,1)):0,fx=t>32?Math.exp(-5*(t-32)):0;hh.style.opacity=.25+.75*hit;hh.style.transform=`scale(${1.3+.1*fx})`;
   lw.style.transform=`translateY(${lerp(180,-20,hit)}px) scale(${lerp(1.12+.13*r,.92,hit)+.0045*Math.max(0,t-32)}) rotate(${lerp(-3,0,hit)}deg)`;lw.style.opacity=P(t,30,.35);lw.style.filter=`drop-shadow(0 50px 70px rgba(0,40,140,${.6*hit})) brightness(${1+fx*.9})`;
   [0,1,2,3,4,5].forEach(i=>{const s=30.5+i*.25,f=P(t,s-.2,.2),d=1-f*f,b=t>s?Math.exp(-14*(t-s)):0;kk[i].style.opacity=f>0?clamp(f*3):0;kk[i].style.transform=`translate(${-d*24}px,${-d*190+b*7}px)`;kk[i].style.filter=`brightness(${1+b*1.6})`});
   h1.at(t,32.02,1e9,.03,.9);h2.at(t,32.7,1e9,.012);h3.style.opacity=clamp((t-33.4)*2.5);h3.style.transform=`translateY(${(1-eo(P(t,33.4,.8)))*20}px)`;fl.style.opacity=t>=32?.75*Math.exp(-9*(t-32)):0}
  // grain
  const gc=$('grain').getContext('2d'),fr=Math.round(t*60);gc.setTransform(1,0,0,1,0,0);gc.fillStyle=gc.createPattern(T0.noise,'repeat');const ox=(fr*137)%256,oy=(fr*89)%256;gc.translate(-ox,-oy);gc.clearRect(0,0,2300,1400);gc.fillRect(0,0,2300,1400);
  $('black').style.opacity=Math.max(1-P(t,0,.35),P(t,35.2,.7))};
}
(async()=>{for(const n of['robot-one','application-one','hourglass-full','videocamera','volume-up','remind','branch-one','keyboard'])icons[n]=await(await fetch(`/res/iconpark/${n}.svg`)).text();
 await Promise.all(['700 20px InterD','600 20px InterD','400 20px Inter','500 20px Inter','600 20px Inter'].map(f=>document.fonts.load(f)));
 const n=T0.noise=document.createElement('canvas');n.width=n.height=256;const c=n.getContext('2d'),d=c.createImageData(256,256);let s=7;for(let i=0;i<d.data.length;i+=4){s=(s*16807)%2147483647;const v=s%256;d.data[i]=d.data[i+1]=d.data[i+2]=v;d.data[i+3]=255}c.putImageData(d,0,0);
 await Promise.all(['main','main-light','store'].map(x=>{const i=new Image();i.src=`/docs/images/v0195-${x}-${L.shot}.png`;return i.decode()}));
 G.init($('gl'));const f=build();window.render=f;f(0);window.ready=true;
 if(q.get('play')){const t0=performance.now();const lp=()=>{f((performance.now()-t0)/1000%36);requestAnimationFrame(lp)};lp()}})().catch(e=>{console.error(e);window.err=String(e.stack)});
