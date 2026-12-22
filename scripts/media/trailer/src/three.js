import * as T from 'three';
import {drawFace} from './faces.js';
import {real} from './decks.js';
import {buildFleet,pack} from './fleet.js';
import {P,eo,ei,io,oc,lerp,clamp,spring,back} from './util.js';
let Wd=1920,Hd=1080,VT=false; // VT : format vertical 9:16
let lineS,R,cam,accA,smp,quadS,quadC,mAdd,mFin,mBlur,b1,b2,b3,b4,deckS,keyS,desk,env,duoS,fl;
const V=(x,y,z)=>new T.Vector3(x,y,z);
export function rrShape(w,h,r){const p=[],n=14;[[1,-1,-.5],[1,1,0],[-1,1,.5],[-1,-1,1]].forEach(([sx,sy,a])=>{for(let i=0;i<=n;i++){const t=(a+i/n*.5)*Math.PI;p.push(new T.Vector2(sx*(w/2-r)+r*Math.cos(t),sy*(h/2-r)+r*Math.sin(t)))}});return new T.Shape(p)}
// boîte arrondie biseautée dont la face avant est à z=0
export function box(w,h,r,d,bv,seg=6){const g=new T.ExtrudeGeometry(rrShape(w-2*bv,h-2*bv,Math.max(.01,r-bv)),{depth:d-2*bv,bevelSize:bv,bevelThickness:bv,bevelSegments:seg,curveSegments:14});g.translate(0,0,-d+bv);return g}
export function lcdGeo(w,r){const g=new T.ShapeGeometry(rrShape(w,w,r),14),p=g.attributes.position,u=g.attributes.uv;for(let i=0;i<p.count;i++)u.setXY(i,p.getX(i)/w+.5,p.getY(i)/w+.5);return g}
function face(px){const c=document.createElement('canvas');c.width=c.height=px;const t=new T.CanvasTexture(c);t.colorSpace=T.SRGBColorSpace;t.anisotropy=8;t.generateMipmaps=true;t.minFilter=T.LinearMipmapLinearFilter;
 return{c,t,m:new T.MeshPhysicalMaterial({color:0x020304,roughness:1,specularIntensity:0,metalness:0,emissive:0xffffff,emissiveMap:t,emissiveIntensity:1,envMapIntensity:0})}}
function studio(){const s=new T.Scene();s.background=new T.Color(0x05070c);const L=(w,h,x,y,z,c,i)=>{const m=new T.Mesh(new T.PlaneGeometry(w,h),new T.MeshBasicMaterial({color:new T.Color(c).multiplyScalar(i),side:T.DoubleSide}));m.position.set(x,y,z);m.lookAt(0,0,0);s.add(m)};
 L(7,2.2,0,6,5,0xffffff,7);L(1.2,8,-8,1,2.5,0x4f8dff,11);L(1.2,8,8,0,2,0xbfd6ff,6);L(8,.7,0,-7,3,0x2f6bff,5);L(2,2,3,3,9,0xffffff,1.2);
 return new T.PMREMGenerator(R).fromScene(s,.015).texture}
export const NAMES=['live','cam','next','volume','mic','pad','rec','play','photo','eq','bulb','thermo','code','timer','cpu'];
const PX=1.13;
// Deck principal : vrai FIFINE AmpliGame D6, pas entre touches ramené à PX
function buildDeck(){const s=new T.Scene();s.environment=env;const g=new T.Group();s.add(g);
 const f=NAMES.map(()=>face(384)),D=real('d6',null,0,{own:i=>f[i].m});D.g.position.y=.19*PX;D.g.scale.setScalar(PX);g.add(D.g);
 const keys=D.keys.map((k,i)=>({...k,f:f[i],n:NAMES[i]}));
 const pl=new T.PointLight(0x4f9bff,0,9,1.4);pl.position.set(0,0,1.1);g.add(pl);
 deckS={s,g,keys,pl,tick:D.tick}}
function buildKey(s=new T.Scene()){s.environment=env;const g=new T.Group();s.add(g);
 const sh=rrShape(1.34,1.34,.32);sh.holes.push(rrShape(1.06,1.06,.23));const fg=new T.ExtrudeGeometry(sh,{depth:.34,bevelSize:.035,bevelThickness:.035,bevelSegments:6,curveSegments:20});fg.translate(0,0,-.40);
 g.add(new T.Mesh(fg,new T.MeshPhysicalMaterial({color:0x1b2230,metalness:.7,roughness:.32,clearcoat:.6})));
 const bk=new T.Mesh(box(1.2,1.2,.26,.05,.01),new T.MeshStandardMaterial({color:0x05070b,roughness:.7}));bk.position.z=-.36;g.add(bk);
 const f=face(1024),k=new T.Group();k.add(new T.Mesh(box(1,1,.2,.42,.06,10),new T.MeshPhysicalMaterial({color:0x10151f,roughness:.28,clearcoat:1,clearcoatRoughness:.1})));const l=new T.Mesh(lcdGeo(.86,.13),f.m);l.position.z=.0015;k.add(l);k.position.z=.1;g.add(k);return{s,g,k,f}}
export function init(canvas,v){if(v){VT=true;Wd=1080;Hd=1920}R=new T.WebGLRenderer({canvas,alpha:true,antialias:false,preserveDrawingBuffer:true,premultipliedAlpha:true});R.setSize(Wd,Hd,false);R.setClearColor(0,0);R.autoClear=false;env=studio();
 cam=new T.PerspectiveCamera(30,Wd/Hd,.05,220);
 const rt=(w,h,d)=>new T.WebGLRenderTarget(w,h,{type:T.HalfFloatType,depthBuffer:!!d});smp=rt(Wd,Hd,1);accA=rt(Wd,Hd);b1=rt(Wd/4,Hd/4);b2=rt(Wd/4,Hd/4);b3=rt(Wd/16,Math.ceil(Hd/16));b4=rt(Wd/16,Math.ceil(Hd/16));
 const vs='varying vec2 v;void main(){v=uv;gl_Position=vec4(position.xy,0.,1.);}';const fs=(u,f,o={})=>new T.ShaderMaterial({uniforms:u,vertexShader:vs,fragmentShader:'varying vec2 v;'+f,depthTest:false,depthWrite:false,...o});
 mAdd=fs({a:{value:null},w:{value:1}},'uniform sampler2D a;uniform float w;void main(){gl_FragColor=min(texture2D(a,v),vec4(14.))*w;}',{blending:T.CustomBlending,blendSrc:T.OneFactor,blendDst:T.OneFactor,transparent:true});
 mBlur=fs({a:{value:null},d:{value:new T.Vector2()},th:{value:0}},'uniform sampler2D a;uniform vec2 d;uniform float th;void main(){vec4 s=vec4(0.);float W=0.;for(int i=-8;i<=8;i++){float w=exp(-float(i*i)/22.);s+=texture2D(a,v+d*float(i))*w;W+=w;}s/=W;gl_FragColor=vec4(max(s.rgb-th,0.),1.);}');
 mFin=fs({a:{value:null},b:{value:null},c:{value:null},bl:{value:1},fade:{value:1}},`uniform sampler2D a,b,c;uniform float bl,fade;
 vec3 tm(vec3 x){vec3 k=max(x-.75,0.);return min(x,.75)+.25*(1.-exp(-k*2.2));}
 vec3 s(vec3 x){return mix(x*12.92,1.055*pow(max(x,1e-5),vec3(1./2.4))-.055,step(.0031308,x));}
 void main(){vec4 q=texture2D(a,v);float al=clamp(q.a,0.,1.);vec3 g=(texture2D(b,v).rgb*.5+texture2D(c,v).rgb*.8)*bl;vec3 col=al>.001?s(tm(q.rgb/al+g))*al:vec3(0.);vec3 h=s(tm(g))*(1.-al);float ga=max(h.r,max(h.g,h.b));gl_FragColor=vec4(col+h,al+ga*.9*(1.-al))*fade;}`,{blending:T.NoBlending});
 quadS=new T.Scene();quadC=new T.OrthographicCamera(-1,1,1,-1,0,1);quadS.add(new T.Mesh(new T.PlaneGeometry(2,2),mAdd));quadS.children[0].frustumCulled=false;
 buildDeck();keyS=buildKey();const ps=new T.Scene();duoS={s:ps,a:buildKey(ps),b:buildKey(ps)};buildLine();buildAll()}
const pass=(m,to)=>{quadS.children[0].material=m;R.setRenderTarget(to);R.render(quadS,quadC)};
const rad=(b,i)=>{let f=1/b,r=0;while(i){r+=f*(i%b);i=Math.floor(i/b);f/=b}return r};
// Accumulation : flou de mouvement + profondeur de champ + anticrénelage réels.
function accumulate(scene,upd,t,N,ap,bl){R.setRenderTarget(accA);R.clear();
 for(let i=0;i<N;i++){const u=rad(2,i+1),v=rad(3,i+1),q=(i+.5)/N;const o=upd(t+(q-.5)*.5/60);
  if(VT){o.sx=0;o.sy=o.vy||0}cam.fov=VT?2*Math.atan(Math.tan(o.fov*Math.PI/360)*(o.vk||1.7))*180/Math.PI:o.fov;cam.near=o.near||.05;cam.aspect=Wd/Hd;cam.position.copy(o.pos);cam.up.set(0,1,0);if(o.up)cam.up.copy(o.up);cam.lookAt(o.tgt);if(o.roll)cam.rotateZ(o.roll);
  cam.clearViewOffset();cam.updateProjectionMatrix();cam.updateMatrixWorld();
  const a=Math.sqrt(u)*ap,th=v*Math.PI*2,dx=Math.cos(th)*a,dy=Math.sin(th)*a,fd=o.focus;
  // décalage de lentille, plan net à la distance fd
  cam.translateX(dx);cam.translateY(dy);cam.updateMatrixWorld();
  const e=cam.projectionMatrix.elements;const jx=(rad(5,i+1)-.5)*2/Wd,jy=(rad(7,i+1)-.5)*2/Hd;
  e[8]+=-e[0]*dx/fd*1+jx+(o.sx||0);e[9]+=-e[5]*dy/fd*1+jy+(o.sy||0);cam.projectionMatrixInverse.copy(cam.projectionMatrix).invert();
  R.setRenderTarget(smp);R.clear();R.render(scene,cam);mAdd.uniforms.a.value=smp.texture;mAdd.uniforms.w.value=1/N;pass(mAdd,accA)}
 const B=(src,dst,x,y,th)=>{mBlur.uniforms.a.value=src.texture;mBlur.uniforms.d.value.set(x,y);mBlur.uniforms.th.value=th;pass(mBlur,dst)};
 B(accA,b1,1.6/(Wd/4),0,.35);B(b1,b2,0,1.6/(Hd/4),0);B(b2,b3,1.3/(Wd/16),0,0);B(b3,b4,0,1.3/(Hd/16),0);
 mFin.uniforms.a.value=accA.texture;mFin.uniforms.b.value=b2.texture;mFin.uniforms.c.value=b4.texture;mFin.uniforms.bl.value=bl}
const press=(t,a)=>{const x=t-a;return x<-.07?0:x<0?io((x+.07)/.07):x<.09?1:1-spring(x-.09,4.5,11)};
export function deck(t,N){if(t>3.95&&t<4.6||t>7.5)N=Math.round(N*2.4);const D=deckS;
 D.keys.forEach((k,i)=>{const at=4+k.d*.1;k.lit=clamp((t-at)/.3);if(k.lit>0||!k.done){drawFace(k.f.c,k.n,t,k.n==='bulb'?.5+.5*Math.sin(t*1.6):k.n==='volume'?.5+.5*Math.sin(t*1.9):(t%2>1?1:0),k.lit);k.f.t.needsUpdate=true;k.done=k.lit<=0}});
 D.tick(t,t<4?0:.95*eo(P(t,4,.5))+1.2*Math.exp(-4*(t-4)));
 const seq=[[5,7],[5.5,0],[6,9],[6.5,5],[6.75,12],[7,3],[7.25,14],[7.5,7]];
 const upd=t=>{const x=t-4;
  D.keys.forEach((k,i)=>{let p=i===7?Math.max(press(t,3)*.35,press(t,4)):0;for(const[a,j]of seq)if(j===i)p=Math.max(p,press(t,a)*.8);
   const w=x-k.d*.1;const bounce=w>0?.2*Math.exp(-5*w)*Math.sin(w*16):0;k.k.position.z=-.16*p+bounce*(i===7?0:1);
   const ph=i===7?.05+.05*Math.sin(t*3)+.5*ei(P(t,2.6,1.4)):0;const gl=ph+(w>0?2.6*Math.exp(-3*w)+.22:0)+p*(t>4.3?1.6:.0);k.rm.material.color.setRGB(.10*gl,.36*gl,1.1*gl)});
  D.g.scale.setScalar(lerp(1,.77,eo(P(t,4,1.5))));D.pl.intensity=x>0?26*Math.exp(-3.2*x):0;
  D.s.environmentRotation.set(0,0,0);
  if(x<0){D.s.environmentIntensity=lerp(.34,.62,io(P(t,.1,2.4)));D.s.environmentRotation.set(lerp(-1.1,.28,P(t,0,4)),lerp(1.3,-.5,P(t,0,4)),0);D.g.rotation.set(0,0,0);D.g.position.set(0,0,0);
   const k=t/4,z=io(P(t,2.6,1.4));return{pos:V(lerp(.75,.12,k),lerp(-2.5,-1.75,k)*(1-.12*z),lerp(1.5,2.25,k)*(1-.12*z)),tgt:V(lerp(-.62,-.38,k),.12,0),vk:1.35,fov:33,focus:lerp(2.95,2.86,k)*(1-.12*z),roll:lerp(-.16,-.05,k)}}
  const o=eo(P(t,4,1.5)),dv=ei(P(t,7.35,.65));D.s.environmentIntensity=1.25;
  D.s.environmentRotation.set(.55-.1*x,-.5+.32*x,0);
  D.g.rotation.set(lerp(0,-.86+.03*x,o)+.86*dv*.6,0,lerp(0,.30-.13*x,o));D.g.position.set(0,lerp(0,-.78,o)+.1*Math.sin(x*1.3)*o,0);
  return{pos:V(lerp(.12,0,o),lerp(-1.54,0,o),lerp(1.98,13.2,o)-10.6*dv),tgt:V(lerp(-.38,0,o),lerp(.12,0,o)-.85*dv,0),vk:lerp(1.35,1.62,o),fov:33,focus:lerp(2.52,13,o)-10.4*dv,roll:lerp(-.05,0,o)}};
 accumulate(D.s,upd,t,N,t<4?.034:lerp(.03,.06,P(t,4,1)),t<4?.6:.7);mFin.uniforms.fade.value=P(t,0,.35);pass(mFin,null)}
export const CK=[['live',8],['pad',9],['volume',10],['code',11],['bulb',12]];
const BURST=['rec','chat','eq','lock','cam','thermo','photo','play'];
export function key(t,N){const q=t%1;if(t<12.9&&t>8.5&&(q>.8||q<.24))N=Math.round(N*2.8);else if(t<8.35||t>13.7)N=Math.round(N*1.8);const K=keyS;let name,on=0;
 if(t<12.98){let i=0;CK.forEach(([n,s],j)=>{if(t>=s+.02)i=j});name=CK[i][0];on=eo(P(t,CK[i][1]+.5,.35))}else{name=BURST[clamp(Math.floor((t-13+1e-4)/.125),0,7)];on=1}
 drawFace(K.f.c,name,t,on,1);K.f.t.needsUpdate=true;
 const upd=t=>{let a=0,p=0;CK.forEach(([n,s],j)=>{if(j)a+=Math.PI*2*io(P(t,s-.17,.38));p=Math.max(p,press(t,s+.5))});
  let sc=1;if(t>=13){const q=((t-13)%.125)/.125;sc=1+.07*Math.exp(-5*q);p=.4*Math.exp(-6*q)}
  const inn=eo(P(t,8,.5)),out=ei(P(t,13.72,.28));K.k.position.z=.1-.15*p;K.g.scale.setScalar(sc*lerp(1.7,1,inn)*(1+9*out));
  const w=(t-8);K.g.rotation.set(-.42+.06*Math.sin(w*1.4)+.05*p,-.5+.09*Math.sin(w*1.1)+a+(1-inn)*1.2,.12+.03*Math.sin(w));
  K.s.environmentRotation.set(.4,.2*w,0);K.s.environmentIntensity=1.15;
  const c=io(P(t,12.82,.3));return{pos:V(0,0,5.2),tgt:V(0,0,0),fov:33,focus:5,vk:1.5,vy:lerp(.15,.08,c),sx:-lerp(.52,0,c),sy:lerp(.03,0,c)}};
 accumulate(K.s,upd,t,N,.02,.0);mFin.uniforms.fade.value=1;pass(mFin,null)}

// ---- Les 4 grandes marques, un vrai modèle chacune (voir decks.js)
const LN=[...NAMES,'lock','chat','folder'];
function buildLine(){const s=new T.Scene();s.environment=env;const f=LN.map(()=>face(256)),m=f.map(x=>x.m);
 const D=[real('d6',m,0),real('xl',m,3),real('akp153',m,5),real('n3',m,9)];D.forEach(d=>s.add(d.g));lineS={s,f,D}}
export const LT=[8,9,10,11];
const SOLO=[.92,.7,.94,.94];
export function line(t,N){const L=lineS;if(LT.some(s=>t>s-.2&&t<s+.35))N=Math.round(N*2.2);
 LN.forEach((n,i)=>{drawFace(L.f[i].c,n,t,n==='bulb'||n==='live'||(t+i*.3)%2>1?1:0,1);L.f[i].t.needsUpdate=true});
 L.D.forEach(d=>d.tick(t));
 const upd=t=>{L.D.forEach((d,i)=>{const s=LT[i],a=eo(P(t,s-.06,.75)),b=ei(P(t,s+.78,.22)),x=t-s;
   d.g.visible=t>=s-.06&&t<s+1;d.g.position.set((1-a)*13-b*14,-.72+.05*Math.sin(x*3),0);d.g.scale.setScalar(SOLO[i]);d.g.rotation.set(-.84+.08*x,(1-a)*.7-b*.5,(i%2?-1:1)*(.24-.12*x));
   d.keys.forEach(k=>{const w=t-s-.06-k.d*.05;k.k.position.z=w>0?.09*Math.exp(-6*w)*Math.abs(Math.sin(w*14)):0})});
  L.s.environmentRotation.set(.5,-.5+.28*(t-8),0);L.s.environmentIntensity=t>=10?1.02:1.35;
  return{pos:V(0,0,13.2),tgt:V(0,0,0),fov:33,focus:13.2,vk:1.76}};
 accumulate(L.s,upd,t,N,.05,.25);mFin.uniforms.fade.value=1;pass(mFin,null)}
// ---- Toute la gamme : la caméra survole les decks puis recule jusqu'à les montrer tous
function buildAll(){const s=new T.Scene();s.environment=env;const F=buildFleet(),L=pack(F.decks,VT?7:4,1.1,VT?1.55:1.75);
 F.decks.forEach((d,i)=>{const p=L.P[i],h=new T.Group();h.position.set(p.x,p.y,0);d.g.scale.setScalar(p.s);h.add(d.g);d.h=h;d.p=p;s.add(h);
  const c=document.createElement('canvas');c.width=768;c.height=80;const x=c.getContext('2d');x.font='600 50px Inter';x.textAlign='center';x.textBaseline='middle';x.fillStyle='#fff';x.fillText(d.name,384,42);const t=new T.CanvasTexture(c);t.colorSpace=T.SRGBColorSpace;t.anisotropy=8;t.minFilter=T.LinearMipmapLinearFilter;
  const m=new T.Mesh(new T.PlaneGeometry(8.4,.875),new T.MeshBasicMaterial({map:t,transparent:true,depthWrite:false}));m.position.set(0,-p.h/2-.72,.1);h.add(m);d.l=m});
 fl={s,F,L}}
export function fleet(t,N){const x=t-112;N=Math.round(N*(x<4.9?1.5:1));fl.F.draw(t);
 const{W,H}=fl.L,D=fl.F.decks;
 const upd=t=>{const x=t-112,o=eo(P(t,115.9,1.7)),out=ei(P(t,119.62,.38)),u=clamp(x/4.4);
  D.forEach((d,i)=>{const dist=Math.hypot(d.p.x,d.p.y*1.6),w=t-116.25-dist*.03,b=w>0?Math.exp(-4.5*w)*Math.sin(w*13):0;d.h.position.z=b*1.5;d.h.rotation.x=-b*.18;d.h.rotation.y=.05*Math.sin(x*1.1+i);});
  // survol : bas gauche vers haut droite, au ras des façades
  const gx=lerp(-W*.40,W*.27,io(u)*.45+u*.55),gy=lerp(-H*.36,H*.30,io(u)),z=5.4+1.5*Math.sin(u*Math.PI);
  const fz=(VT?Math.max(W/(2*.2962)*1.05,H/(2*.2962*1.7778)*1.42):Math.max(H*1.42/(2*.2962),W*1.06/(2*.2962*1.7778)))-1.2*P(t,117,3);
  s_.environmentIntensity=.95;s_.environmentRotation.set(.5,-.6+.12*x,0);
  return{near:lerp(1,9,o)*(1-out),pos:V(lerp(gx-1.4,0,o),lerp(gy-6.6,0,o),lerp(z,fz,o)*(1-.75*out)),tgt:V(lerp(gx+.9,0,o),lerp(gy+.6,0,o),0),fov:33,focus:lerp(8.6,fz,o),roll:lerp(-.13,0,o),vk:1.7778,vy:lerp(0,VT?-.05:0,o),sx:0,sy:lerp(0,.012,o)}},s_=fl.s;
 accumulate(fl.s,upd,t,N,lerp(.1,.0,eo(P(t,115.9,1.2))),.12);mFin.uniforms.fade.value=P(t,112,.12);pass(mFin,null)}
// maintien entre a et b
const holdP=(t,a,b)=>t<a-.07?0:t<a?io((t-a+.07)/.07):t<b?1:1-spring(t-b,4.5,11);
const put=(K,n,t,on)=>{drawFace(K.f.c,n,t,on,1);K.f.t.needsUpdate=true};
// ---- + et − : 2 touches, puis 1 seule
export const vol=t=>lerp(lerp(.3,.8,io(P(t,124.5,1))),.35,io(P(t,126.5,1)));
export function duo(t,N){const{s,a,b}=duoS,x=t-122,m=P(t,123.5,.5),dir=x<2?1:1-io(P(t,125.98,.16));if(m>0&&m<1||x<.3)N=Math.round(N*2);put(a,'vol',t,{v:vol(t),dir});if(x<2)put(b,'vol',t,{v:.3,dir:0});
 const upd=t=>{const i=eo(P(t,122,.6)),q=ei(P(t,123.5,.5)),w=t-124,bump=w>0?.16*Math.exp(-6*w)*Math.cos(w*17):0,ry=-.3+.05*Math.sin(x*1.3);
  a.g.position.set(lerp(.84,0,q),0,0);b.g.position.set(lerp(-.84,-.12,q),(1-i)*-3,-.5*q);b.g.visible=t<124;a.g.scale.setScalar(lerp(.84,1.1,t<124?0:1)+bump);b.g.scale.setScalar(.84*lerp(1,.5,q));
  a.g.rotation.set(-.36,ry+(1-i)*1.6,.06);b.g.rotation.set(-.36,ry-(1-i)*1.6-q*2,.06+q*.6);
  const p=Math.max(press(t,122.75),holdP(t,124.5,125.5),press(t,126),holdP(t,126.5,127.5));a.k.position.z=.1-.15*p;b.k.position.z=.1-.15*press(t,123.1);
  s.environmentRotation.set(.4,.2*x,0);s.environmentIntensity=1.2;return{pos:V(0,0,5.2),tgt:V(0,0,0),fov:33,focus:5,vk:1.88,vy:.02,sx:-lerp(.26,.47,io(P(t,123.5,.5))),sy:0}};
 accumulate(s,upd,t,N,.02,0);mFin.uniforms.fade.value=1;pass(mFin,null)}
// ---- Appui court, appui long
export function long(t,N){const K=keyS;put(K,'music',t,{play:!(t>=128.75&&t<131.25),hold:t>=129.5&&t<130.72?P(t,129.5,1):0,k:io(P(t,130.6,.34))});if(t<128.3)N=Math.round(N*2);
 const upd=t=>{const p=Math.max(press(t,128.75),holdP(t,129.5,130.55),press(t,131.25)),i=eo(P(t,128,.6)),x=t-128,w=t-130.55,b=w>0?.1*Math.exp(-6*w)*Math.cos(w*16):0;K.k.position.z=.1-.15*p;K.g.scale.setScalar(1.1+b);K.g.rotation.set(-.36+.05*p,-.4+.07*x+(1-i)*2.4,.08);K.s.environmentRotation.set(.4,.3*x,0);K.s.environmentIntensity=1.2;return{pos:V(0,0,5.2),tgt:V(0,0,0),fov:33,focus:5,vk:1.8,vy:.03,sx:-.5,sy:0}};
 accumulate(K.s,upd,t,N,.02,0);mFin.uniforms.fade.value=1;pass(mFin,null)}
// ---- Touche seule pilotée de l'extérieur (ON/OFF, recadrage)
export function solo(t,N,o){const K=keyS;if(o.src){const c=K.f.c.getContext('2d');c.setTransform(1,0,0,1,0,0);c.globalAlpha=1;o.src(c,K.f.c.width)}else drawFace(K.f.c,o.face,t,o.on,1);K.f.t.needsUpdate=true;
 if(t<o.t0+.3)N=Math.round(N*2);
 const upd=t=>{let p=0;o.press.forEach(a=>p=Math.max(p,press(t,a)));const i=eo(P(t,o.t0,.6)),w=t-o.t0;K.k.position.z=.1-.15*p;K.g.scale.setScalar(o.scale||1.12);
  K.g.rotation.set(-.38+.05*Math.sin(w*2)+.05*p,-.42+.1*w*(o.spin||1)+(1-i)*2.4,.1);K.s.environmentRotation.set(.4,.3*w,0);K.s.environmentIntensity=1.2;return{pos:V(0,0,5.2),tgt:V(0,0,0),fov:33,focus:5,vk:o.vk||1.5,vy:o.vy??.17,sx:-(o.x??.5),sy:o.y??0}};
 accumulate(K.s,upd,t,N,.02,0);mFin.uniforms.fade.value=1;pass(mFin,null)}
// ---- Profils automatiques sur le deck 5 × 3
const PR=[['pad','mic','chat','volume','rec','live','cpu','play','lock','timer','cam','photo','eq','folder','next'],['live','cam','rec','mic','volume','chat','photo','live','eq','cam','timer','bulb','play','folder','next'],['code','folder','cpu','lock','timer','code','play','code','cam','volume','thermo','bulb','chat','folder','next'],['play','eq','volume','next','photo','eq','volume','play','eq','mic','bulb','thermo','timer','folder','next']];
const PC=[[.5,.24,1.1],[1.1,.16,.2],[.1,.36,1.1],[.05,.8,.6]];
export const PT=[32,32.5,33,33.5];
export function profiles(t,N){const D=deckS;let j=0;PT.forEach((s,i)=>{if(t>=s)j=i});if(t<32.35)N=Math.round(N*1.8);
 D.keys.forEach(k=>{const w=t-PT[j]-k.d*.035,cur=w>=0||j===0?j:j-1,q=cur===j?clamp(w/.22):1;k.done=false;drawFace(k.f.c,PR[cur][D.keys.indexOf(k)],t,1,j===0?1:Math.max(.02,q));k.f.t.needsUpdate=true});
 D.tick(t,1);
 const upd=t=>{const x=t-32,a=eo(P(t,32,.8)),e=ei(P(t,33.75,.25));D.keys.forEach(k=>{const w=t-PT[j]-k.d*.035;k.k.position.z=w>0?.2*Math.exp(-7*w)*Math.sin(w*20):0;const gl=.25+(w>0?1.5*Math.exp(-5*w):0);k.rm.material.color.setRGB(...PC[j].map(v=>v*gl))});
  D.pl.intensity=0;D.g.scale.setScalar(.86);D.s.environmentIntensity=1.25;D.s.environmentRotation.set(.5,-.4+.3*x,0);D.g.position.set(0,0,0);D.g.rotation.set(lerp(-1.3,-.5+.06*x,a),lerp(.9,-.34+.1*x,a),lerp(.3,.05,a));
  return{pos:V(0,0,lerp(18,12.6,a)-e*7),tgt:V(0,0,0),fov:33,focus:12.6,vk:1.95,vy:-.02,sx:-.4*(1-e),sy:0}};
 accumulate(D.s,upd,t,N,.05,.5);mFin.uniforms.fade.value=1;pass(mFin,null)}
export const off=()=>{R.setRenderTarget(null);R.clear()};
