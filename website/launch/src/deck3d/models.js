// @ts-nocheck
// Vrais modèles, reconstruits en 3D d'après les photos officielles des fabricants.
// Unité = pas entre deux touches ; x0,y0 = centre de la 1re touche depuis le coin haut gauche.
import * as T from 'three';
export function rrShape(w,h,r){const p=[],n=14;[[1,-1,-.5],[1,1,0],[-1,1,.5],[-1,-1,1]].forEach(([sx,sy,a])=>{for(let i=0;i<=n;i++){const t=(a+i/n*.5)*Math.PI;p.push(new T.Vector2(sx*(w/2-r)+r*Math.cos(t),sy*(h/2-r)+r*Math.sin(t)))}});return new T.Shape(p)}
// boîte arrondie biseautée dont la face avant est à z=0
export function box(w,h,r,d,bv,seg=6){const g=new T.ExtrudeGeometry(rrShape(w-2*bv,h-2*bv,Math.max(.01,r-bv)),{depth:d-2*bv,bevelSize:bv,bevelThickness:bv,bevelSegments:seg,curveSegments:14});g.translate(0,0,-d+bv);return g}
export function lcdGeo(w,r){const g=new T.ShapeGeometry(rrShape(w,w,r),14),p=g.attributes.position,u=g.attributes.uv;for(let i=0;i<p.count;i++)u.setXY(i,p.getX(i)/w+.5,p.getY(i)/w+.5);return g}
const G=a=>new T.CanvasTexture(a);
function plane(w,h,px,draw,o={}){const c=document.createElement('canvas');c.width=Math.round(w*px);c.height=Math.round(h*px);const x=c.getContext('2d');x.scale(px,px);draw(x,w,h);const t=G(c);t.colorSpace=T.SRGBColorSpace;t.anisotropy=8;t.minFilter=T.LinearMipmapLinearFilter;
 return new T.Mesh(new T.PlaneGeometry(w,h),o.lit?new T.MeshPhysicalMaterial({color:0x020304,roughness:1,specularIntensity:0,emissive:0xffffff,emissiveMap:t,envMapIntensity:0}):new T.MeshStandardMaterial({map:t,transparent:true,roughness:.45,metalness:.3,polygonOffset:true,polygonOffsetFactor:-2}))}
// Lettrage AMPLIGAME : capitales anguleuses, A sans barre
const GL={A:[[0,1,.5,0,1,1],[.42,.72,.86,.72]],M:[[0,1,0,0,.5,.6,1,0,1,1]],P:[[0,1,0,0,.9,0,1,.12,1,.5,.9,.62,.1,.62]],L:[[0,0,0,1,.9,1]],I:[[0,0,0,1]],G:[[1,0,.12,0,0,.14,0,.86,.12,1,1,1,1,.5,.55,.5]],E:[[1,0,0,0,0,1,1,1],[0,.5,.85,.5]]};
const ampli=(x,w,h)=>{x.strokeStyle='#b9bdc4';x.lineWidth=.042;x.lineJoin='miter';const wd=c=>c==='I'?0:c==='M'?.2:.165,gap=c=>c==='L'?.04:c==='I'?.085:.062,T=[...'AMPLIGAME'].reduce((a,c)=>a+wd(c)+gap(c),-.062);let X=(w-T)/2;x.transform(1,0,-.22,1,.11*h,0);for(const ch of 'AMPLIGAME'){const W=wd(ch);GL[ch].forEach(p=>{x.beginPath();for(let i=0;i<p.length;i+=2)x.lineTo(X+p[i]*W,.06+p[i+1]*(h-.12));x.stroke()});X+=W+gap(ch)}};
const elgato=(x,w,h)=>{const c='#e6e8ec';x.strokeStyle=x.fillStyle=c;x.lineWidth=.036;const r=h*.36,y=h/2,X=r+.05;x.beginPath();x.arc(X,y,r,.35,Math.PI*1.86);x.stroke();x.beginPath();x.moveTo(X-r*.3,y-r*.48);x.lineTo(X+r*.52,y);x.lineTo(X-r*.3,y+r*.48);x.closePath();x.stroke();x.beginPath();x.moveTo(X+r*.52,y);x.lineTo(X+r*1.02,y+r*.3);x.stroke();
 x.font=`600 ${h*.62}px InterD, Inter, sans-serif`;x.textBaseline='middle';x.fillText('STREAM DECK',X+r+.1,y+.012)};
const mirabox=(x,w,h)=>{x.fillStyle='#8f949c';const s=h*.2;for(let r=0;r<3;r++)for(let c=0;c<4;c++)if(!(r===2&&c===3)&&!(r===0&&c===0)){x.beginPath();x.roundRect(.03+c*s*1.32,h*.12+r*s*1.32,s,s,s*.2);x.fill()}x.font=`700 ${h*.74}px InterD, Inter, sans-serif`;x.textBaseline='middle';x.fillText('MiraBox',.03+s*5.7,h*.53)};
const status=(x,w,h)=>{const g=x.createLinearGradient(0,0,0,h);g.addColorStop(0,'#0a1220');g.addColorStop(1,'#04070d');x.fillStyle=g;x.fillRect(0,0,w,h);x.textAlign='center';const m=w/2,t=(s,y,z,c,b=600)=>{x.fillStyle=c;x.font=`${b} ${z}px InterD, Inter, sans-serif`;x.fillText(s,m,y)};
 x.fillStyle='#f4f6fa';x.beginPath();x.roundRect(w*.14,.1,w*.72,.52,.06);x.fill();x.fillStyle='#ff4b4b';x.beginPath();x.roundRect(w*.14,.1,w*.72,.13,[.06,.06,0,0]);x.fill();t('24',.52,.26,'#10141c',700);
 x.fillStyle='#ffc93c';x.beginPath();x.arc(m+.07,1.05,.1,0,7);x.fill();x.fillStyle='#e9eef7';for(const[a,b,r]of[[-.1,1.16,.08],[0,1.11,.1],[.1,1.17,.075]]){x.beginPath();x.arc(m+a,b,r,0,7);x.fill()}x.fillRect(m-.1,1.14,.2,.1);t('21°',1.48,.18,'#fff');
 t('CPU',1.86,.1,'#7fa8e8');x.fillStyle='#1b2a44';x.fillRect(w*.16,1.92,w*.68,.05);x.fillStyle='#4f9bff';x.fillRect(w*.16,1.92,w*.3,.05);t('20:00',2.38,.19,'#fff',700)};
export const SPEC={
 d6:{c:5,r:3,w:6.35,h:4.62,x0:1.175,y0:1.5,rad:.5,color:0x2a2c30,metal:.62,rough:.46,cap:.86,rim:.94,rimH:.05,logo:[2.4,.32,ampli,.62],chamfer:.26,depth:.62,rgb:1},
 xl:{c:8,r:4,w:9.55,h:5.75,x0:1.275,y0:1.55,rad:.42,color:0x0e0f11,metal:.1,rough:.52,cap:.8,rim:.9,rimH:.02,logo:[2.2,.34,elgato,.62],chamfer:.07,depth:.5,dome:1},
 m293:{c:5,r:3,w:6.83,h:4.16,x0:1.17,y0:1.08,rad:.34,color:0x1b1c1f,metal:.35,rough:.5,cap:.86,rim:.93,rimH:.035,logo:[1.35,.26,mirabox,.32],chamfer:.09,depth:.55,side:[6.09,2.08,.54,2.7,status]},
 // cotes relevées sur la notice AJAZZ AKP03, même façade que le Mirabox N3 ; couleurs d'après les photos officielles du N3
 n3:{c:3,r:2,w:6.92,h:4.25,x0:1.21,y0:1.095,rad:.3,color:0xeeeff4,metal:0,rough:.42,cap:.86,rim:.9,rimH:.015,up:.12,chamfer:.08,depth:.42,under:1,dark:1,logo:[1.35,.26,mirabox,.32],logoX:3.75,
  knobs:[[5.15,1.59,.69,.62,.62],[4.53,3.36,.35,.29,.52],[5.85,3.36,.35,.29,.52]],btns:[[1.21,3.46],[2.22,3.46],[3.23,3.46]]},
 // notice officielle AJAZZ AKP153 : 15 touches et écran latéral
 akp153:{c:5,r:3,w:6.83,h:4.16,x0:1.17,y0:1.08,rad:.34,color:0xeceef3,metal:0,rough:.45,cap:.86,rim:.93,rimH:.035,chamfer:.09,depth:.55,side:[6.09,2.08,.54,2.7,status]}};
// o.own(i) : écran propre à chaque touche ; dans ce cas la façade est réellement percée et les touches s'enfoncent
export function real(id,mats,off,o={}){const S=SPEC[id],g=new T.Group(),X=x=>x-S.w/2,Y=y=>S.h/2-y,add=(m,x,y,z)=>{m.position.set(x,y,z);g.add(m);return m};
 const shell=new T.MeshPhysicalMaterial({color:S.color,metalness:S.metal,roughness:S.rough,clearcoat:.12,clearcoatRoughness:.5});
 const bv=S.chamfer,bw=S.w-2*bv,bh=S.h-2*bv,bg=new T.ExtrudeGeometry(rrShape(bw,bh,Math.max(.12,S.rad-bv*.6)),{depth:S.depth-bv,bevelSize:bv,bevelThickness:bv,bevelSegments:bv>.2?1:5,curveSegments:14});bg.translate(0,0,-S.depth);
 // le biseau n'existe qu'à l'avant : on aplatit l'arrière
 const bp=bg.attributes.position;for(let i=0;i<bp.count;i++)if(bp.getZ(i)<-S.depth)bp.setZ(i,-S.depth);bg.computeVertexNormals();const own=o.own;g.add(new T.Mesh(bg,own?[new T.MeshBasicMaterial({visible:false}),shell]:shell));
 if(own){const f=rrShape(bw,bh,Math.max(.12,S.rad-bv*.6));for(let i=0;i<S.c*S.r;i++){const x=X(S.x0+i%S.c),y=Y(S.y0+Math.floor(i/S.c));f.holes.push(new T.Path(rrShape(S.rim-.02,S.rim-.02,.18).getPoints().map(p=>new T.Vector2(p.x+x,p.y+y))))}g.add(new T.Mesh(new T.ShapeGeometry(f,14),shell))}
 let glow=null;if(S.rgb){const e=new T.ExtrudeGeometry(rrShape(S.w+.05,S.h+.05,S.rad+.1),{depth:.09,bevelSize:.02,bevelThickness:.02,bevelSegments:3,curveSegments:14});e.translate(0,0,-S.depth-.1);const n=e.attributes.position.count;e.setAttribute('color',new T.BufferAttribute(new Float32Array(n*3),3));g.add(new T.Mesh(e,new T.MeshBasicMaterial({vertexColors:true})));glow=e;
  g.add(new T.Mesh(box(S.w-.1,S.h-.1,S.rad,.2,.04),shell));g.children.at(-1).position.z=-S.depth-.1}
 const gloss=new T.MeshPhysicalMaterial({color:0x050608,roughness:.16,clearcoat:1,clearcoatRoughness:.08});
 const ring=rrShape(S.rim,S.rim,.19);const gap=own?.045:.015;ring.holes.push(rrShape(S.cap+gap,S.cap+gap,.155));const rg=new T.ExtrudeGeometry(ring,{depth:S.rimH+(own?.4:0),bevelSize:.012,bevelThickness:.012,bevelSegments:3,curveSegments:10});
 if(own)rg.translate(0,0,-.4);const fl=new T.ShapeGeometry(rrShape(S.cap+.03,S.cap+.03,.16),8),flm=new T.MeshBasicMaterial({color:0}),up=S.up||.035,cg=box(S.cap,S.cap,.15,up+(own?.34:.065),S.dome?.045:.035,6),lg=lcdGeo(S.cap-.09,.1),keys=[];
 for(let i=0;i<S.c*S.r;i++){const c=i%S.c,r=Math.floor(i/S.c),x=X(S.x0+c),y=Y(S.y0+r),k=new T.Group();add(new T.Mesh(rg,gloss),x,y,0);const rm=add(new T.Mesh(fl,own?new T.MeshBasicMaterial({color:0}):flm),x,y,own?-.3:.003);k.position.set(x,y,0);
  const cap=new T.Mesh(cg,gloss),l=new T.Mesh(lg,own?own(i):mats[(i*7+off)%mats.length]);cap.position.z=S.rimH+up;l.position.z=S.rimH+up+.0015;k.add(cap,l);g.add(k);keys.push({k,rm,x,y,d:Math.hypot(c-(S.c-1)/2,r-(S.r-1)/2)})}
 if(S.logo){const[w,h,d,y]=S.logo;add(plane(w,h,220,d),S.logoX?X(S.logoX):0,Y(y),.004)}
 if(S.side){const[x,y,w,h,d]=S.side;add(new T.Mesh(box(w+.06,h+.06,.06,.03,.01),gloss),X(x),Y(y),.012);add(plane(w,h,260,d,{lit:1}),X(x),Y(y),.0135)}
 const turn=[],part=S.dark?new T.MeshPhysicalMaterial({color:0x15161a,metalness:.55,roughness:.34,clearcoat:.3}):shell;
 if(S.under){const b=new T.ExtrudeGeometry(rrShape(S.w-.5,S.h-.5,.3),{depth:.3,bevelSize:.14,bevelThickness:.14,bevelSegments:4,curveSegments:14});b.translate(0,0,-S.depth-.44);g.add(new T.Mesh(b,shell))}
 const knurl=(q,r,h)=>{const p=q.attributes.position,n=8;for(let i=0;i<p.count;i++){const z=p.getZ(i),R=Math.hypot(p.getX(i),p.getY(i));if(R>r-.005&&z>.17&&z<h-.09&&Math.floor(i/n)%2){const k=1-.018/r;p.setX(i,p.getX(i)*k);p.setY(i,p.getY(i)*k)}}q.computeVertexNormals();return q},cyl=(pts,n=72)=>{const q=new T.LatheGeometry(pts.map(a=>new T.Vector2(...a)),n);q.rotateX(Math.PI/2);return q};
 (S.knobs||[]).forEach(([x,y,R,r,h],i)=>{const k=new T.Group();add(k,X(x),Y(y),0);k.add(new T.Mesh(cyl([[R,0],[R,.06],[R-.02,.09],[R-.09,.1],[R-.1,.15],[r+.03,.16],[r,.16]]),part));
  const kb=new T.Group();kb.add(new T.Mesh(knurl(cyl([[r-.02,.12],[r,.16],[r,.18],[r,h-.1],[r,h-.08],[r-.012,h-.02],[r-.045,h],[0,h]],180),r,h),part));k.add(kb);turn.push([kb,i?1.6:-1.1])});
 (S.btns||[]).forEach(([x,y])=>{add(new T.Mesh(cyl([[.34,.0],[.34,.006],[.3,.012],[.27,-.01],[.25,-.01]]),shell),X(x),Y(y),.002);add(new T.Mesh(cyl([[.25,0],[.25,.07],[.235,.09],[.2,.1],[.2,.12],[.18,.135],[0,.135]]),part),X(x),Y(y),0)});
 return{g,keys,tick(t,e=1){turn.forEach(([k,v])=>k.rotation.z=v*Math.sin(t*2.2)*.8);if(!glow)return;const p=glow.attributes.position,c=glow.attributes.color,C=new T.Color();for(let i=0;i<p.count;i++){const a=Math.atan2(p.getY(i),p.getX(i))/Math.PI/2;C.setHSL((((.72+a*1.0+t*.18)%1)+1)%1,1,.56);c.setXYZ(i,C.r*1.7*e,C.g*1.7*e,C.b*1.7*e)}c.needsUpdate=true}}}
