// Écrans de touches vectoriels, dans le style du pack res/animated-icons (blanc, bleu, rouge, ambre).
import {clamp,lerp,eo} from './util.js';
const W='#fff',B='#2f7bff',R='#e5383b',G='#3a4150',A='#ffb454';
const st=(c,col,w=5)=>{c.strokeStyle=col;c.lineWidth=w;c.lineCap='round';c.lineJoin='round'};
const arc=(c,x,y,r,a,b,col,w)=>{st(c,col,w);c.beginPath();c.arc(x,y,r,a,b);c.stroke()};
const rr=(c,x,y,w,h,r,fill,stroke,lw)=>{c.beginPath();c.roundRect(x,y,w,h,r);if(fill){c.fillStyle=fill;c.fill()}if(stroke){st(c,stroke,lw);c.stroke()}};
const line=(c,p,col,w)=>{st(c,col,w);c.beginPath();p.forEach(([x,y],i)=>i?c.lineTo(x,y):c.moveTo(x,y));c.stroke()};
const txt=(c,s,x,y,z,col=W,wt=700)=>{c.fillStyle=col;c.font=`${wt} ${z}px InterD`;c.textAlign='center';c.textBaseline='middle';c.fillText(s,x,y)};
const mix=(a,b,k)=>`rgb(${a.map((v,i)=>Math.round(lerp(v,b[i],k))).join(',')})`;
const ring=(c,v,col=B,r=40,w=5)=>{const a=Math.PI*.75,s=Math.PI*1.5;arc(c,50,50,r,a,a+s,G,w);if(v>.004)arc(c,50,50,r,a,a+s*v,col,w)};
export const faces={
 mute(c,t,on){const m=mix([120,126,138],[255,255,255],on);rr(c,40,18,20,37,10,on>.5?B:m);arc(c,50,46,20,.15,Math.PI-.15,m,5);line(c,[[50,66],[50,78]],m,5);line(c,[[37,79],[63,79]],m,5);if(on<1){const k=1-on;line(c,[[22,20],[22+56*k,20+62*k]],R,6)}else{const k=.5+.5*Math.sin(t*9);c.globalAlpha=k;arc(c,50,40,33,-.6,.6,B,4);arc(c,50,40,33,Math.PI-.6,Math.PI+.6,B,4);c.globalAlpha=1}},
 live(c,t,on){const g=mix([120,126,138],[229,56,59],on);for(const k of[0,1]){c.globalAlpha=on>.5?.35+.65*Math.max(0,Math.sin(t*9-k*1.3)):1;const r=15+k*10;arc(c,50,38,r,-.75,.75,g,5);arc(c,50,38,r,Math.PI-.75,Math.PI+.75,g,5)}c.globalAlpha=1;c.fillStyle=g;c.beginPath();c.arc(50,38,7,0,7);c.fill();rr(c,22,68,56,20,10,on>.5?R:null,g,4);txt(c,'LIVE',50,78.8,13.5,on>.5?W:g)},
 rec(c,t){c.globalAlpha=1;arc(c,50,42,24,0,7,W,5);c.globalAlpha=.55+.45*Math.sin(t*6);c.fillStyle=R;c.beginPath();c.arc(50,42,15,0,7);c.fill();c.globalAlpha=1;txt(c,'REC',50,82,14)},
 play(c,t,on){ring(c,(t*.13)%1);c.fillStyle=W;if(on>.5){c.fillRect(38,35,8,30);c.fillRect(54,35,8,30)}else{c.beginPath();c.moveTo(41,34);c.lineTo(67,50);c.lineTo(41,66);c.fill();st(c,W,3);c.closePath();c.stroke()}},
 volume(c,t,on){const v=clamp(.28+.6*on+.02*Math.sin(t*5));ring(c,v);c.fillStyle=W;c.beginPath();c.moveTo(30,44);c.lineTo(38,44);c.lineTo(49,34);c.lineTo(49,66);c.lineTo(38,56);c.lineTo(30,56);c.closePath();c.fill();arc(c,50,50,9,-.8,.8,W,4);c.globalAlpha=clamp((v-.35)*5);arc(c,50,50,17,-.8,.8,W,4);c.globalAlpha=1;txt(c,Math.round(v*100)+'',50,86,13)},
 mic(c,t){rr(c,41,20,18,34,9,B);arc(c,50,45,19,.15,Math.PI-.15,W,5);line(c,[[50,64],[50,76]],W,5);line(c,[[38,77],[62,77]],W,5);const k=.5+.5*Math.sin(t*7);c.globalAlpha=k;arc(c,50,40,33,-.6,.6,B,4);arc(c,50,40,33,Math.PI-.6,Math.PI+.6,B,4);c.globalAlpha=1},
 pad(c,t,on){c.save();c.translate(50,52);c.rotate(Math.sin(t*22)*.05*on);c.translate(-50,-52);c.fillStyle=W;c.beginPath();c.moveTo(28,32);c.lineTo(72,32);c.bezierCurveTo(86,32,92,60,90,70);c.bezierCurveTo(88,80,76,78,68,64);c.lineTo(32,64);c.bezierCurveTo(24,78,12,80,10,70);c.bezierCurveTo(8,60,14,32,28,32);c.fill();line(c,[[24,47],[38,47]],'#0b0f17',5);line(c,[[31,40],[31,54]],'#0b0f17',5);const cs=[R,B,A,'#22c58b'];[[69,39],[77,47],[69,55],[61,47]].forEach(([x,y],i)=>{c.fillStyle=on>.5?cs[(i+Math.floor(t*8))%4]:'#0b0f17';c.beginPath();c.arc(x,y,3.7,0,7);c.fill()});c.restore()},
 photo(c,t){let g=c.createLinearGradient(0,0,0,100);g.addColorStop(0,'#4d5fa8');g.addColorStop(.6,'#f0a77e');g.addColorStop(1,'#8c5a78');c.fillStyle=g;c.fillRect(0,0,100,100);c.fillStyle='#ffe6a8';c.beginPath();c.arc(66,44+2*Math.sin(t),10,0,7);c.fill();[['#6d5490',58,8],['#4a3d74',70,6],['#2b2650',84,4]].forEach(([k,y,a],i)=>{c.fillStyle=k;c.beginPath();c.moveTo(0,100);for(let x=0;x<=100;x+=4)c.lineTo(x,y+a*Math.sin(x*.07+i*2+t*.4*(i+1)));c.lineTo(100,100);c.fill()})},
 eq(c,t){const g=c.createLinearGradient(0,18,0,82);g.addColorStop(0,'#a05cff');g.addColorStop(1,'#22c3ee');for(let i=0;i<5;i++){const h=18+42*Math.abs(Math.sin(t*(3.1+i*.6)+i*1.7));rr(c,17+i*14,80-h,10,h,4,g)}},
 bulb(c,t,on){const col=mix([92,98,112],[255,180,84],on);ring(c,.06+.88*on,A);if(on>0){const g=c.createRadialGradient(50,46,4,50,46,40);g.addColorStop(0,`rgba(255,190,100,${.55*on})`);g.addColorStop(1,'rgba(255,180,84,0)');c.fillStyle=g;c.fillRect(0,0,100,100)}c.fillStyle=col;c.beginPath();c.arc(50,43,16,Math.PI*.8,Math.PI*2.2);c.lineTo(57,62);c.lineTo(43,62);c.closePath();c.fill();line(c,[[44,68],[56,68]],W,4);line(c,[[46,74],[54,74]],W,4)},
 thermo(c,t){const v=.5+.12*Math.sin(t*1.3);ring(c,v);txt(c,Math.round(12+v*15)+'°',52,51,29)},
 code(c,t,on){line(c,[[32,32],[13,50],[32,68]],W,7);line(c,[[68,32],[87,50],[68,68]],W,7);line(c,[[56,26],[44,74]],B,7);if(on>.5){c.globalAlpha=Math.floor(t*6)%2?1:.2;line(c,[[40,87],[60,87]],B,5);c.globalAlpha=1}},
 folder(c,t){c.fillStyle=W;c.beginPath();c.roundRect(18,26,30,20,5);c.fill();rr(c,18,34,64,42,6,W);rr(c,18,42+1.5*Math.sin(t*3),64,34,6,B)},
 timer(c,t){arc(c,50,54,27,0,7,W,6);line(c,[[43,16],[57,16]],W,6);line(c,[[50,17],[50,26]],W,5);const a=t*2.4;line(c,[[50,54],[50+17*Math.sin(a),54-17*Math.cos(a)]],B,5)},
 cpu(c,t){rr(c,16,20,68,50,8,null,W,5);const p=[];for(let i=0;i<=8;i++)p.push([23+i*6.8,46+14*Math.sin(i*1.9+Math.floor(t*6))*Math.cos(i*.7+Math.floor(t*6)*1.3)]);line(c,p,R,4);line(c,[[36,82],[64,82]],W,5)},
 next(c,t){arc(c,50,50,31,0,7,W,5);const d=3*Math.sin(t*5);line(c,[[44+d,37],[57+d,50],[44+d,63]],B,6)},
 lock(c,t){rr(c,28,46,44,34,7,W);arc(c,50,44,14,Math.PI,0,B,6);c.fillStyle='#0b0f17';c.beginPath();c.arc(50,60,5,0,7);c.fill()},
 cam(c,t){rr(c,14,32,48,36,8,W);c.fillStyle=W;c.beginPath();c.moveTo(66,45);c.lineTo(86,33);c.lineTo(86,67);c.lineTo(66,55);c.fill();c.fillStyle=B;c.beginPath();c.arc(38,50,9,0,7);c.fill()},
 chat(c,t){rr(c,14,24,64,44,14,W);c.fillStyle=W;c.beginPath();c.moveTo(26,60);c.lineTo(24,82);c.lineTo(46,64);c.fill();c.fillStyle='#0b0f17';[32,46,60].forEach(x=>{c.beginPath();c.arc(x,46,4,0,7);c.fill()});c.fillStyle=R;c.beginPath();c.arc(78,26,13,0,7);c.fill();txt(c,'3',78,27,16)},
};
export function drawFace(cv,name,t,on=0,lit=1){const c=cv.getContext('2d'),s=cv.width/100;c.setTransform(1,0,0,1,0,0);c.globalAlpha=1;c.fillStyle='#05070b';c.fillRect(0,0,cv.width,cv.height);if(lit<=0)return;c.setTransform(s,0,0,s,0,0);
 const pop=lerp(.6,1,eo(lit));if(name!=='photo'){const g=c.createLinearGradient(0,0,0,100);g.addColorStop(0,'#161d2a');g.addColorStop(1,'#0c111a');c.fillStyle=g;c.fillRect(0,0,100,100);c.translate(50,50);c.scale(pop*.9,pop*.9);c.translate(-50,-50)}
 faces[name](c,t,on);c.setTransform(1,0,0,1,0,0);c.globalAlpha=1;if(lit<1){c.fillStyle=`rgba(5,7,11,${1-lit})`;c.fillRect(0,0,cv.width,cv.height)}}
