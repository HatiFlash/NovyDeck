// Toute la gamme reconnue par NovyDeck : une maquette par agencement physique du catalogue.
// Cotes reprises de src/deck_mockup.rs (en px, touche ≈ 100), couleurs d'après les photos des fabricants.
import * as T from 'three';
import {mergeGeometries} from 'three/addons/utils/BufferGeometryUtils.js';
import {rrShape,box} from './three.js';
import {drawFace} from './faces.js';
const K='#17181b',W='#e9ebf0',U=1/100;
export const ATL=['live','cam','volume','mic','pad','rec','play','photo','eq','bulb','thermo','code','timer','cpu','next','lock','chat','folder'];
const AC=6,AR=3,PX=192;
const R=(x,y,w,h)=>({x,y,w,h}),grow=(r,e)=>R(r.x-e,r.y-e,r.w+2*e,r.h+2*e),right=r=>r.x+r.w,bot=r=>r.y+r.h;
function B(){const b={keys:[],pan:[],knob:[],btn:[],strip:[],cap:[],ped:[],lev:[],port:[],wheel:[]};
 b.grid=(x,y,r,c,k,gx,gy=gx,n=r*c,kh=k)=>{for(let i=0;i<n;i++)b.keys.push(R(x+(i%c)*(k+gx),y+Math.floor(i/c)*(kh+gy),k,kh));return R(x,y,c*k+(c-1)*gx,r*kh+(r-1)*gy)};
 b.kb=(x,y,w,h,rows=6)=>{const p=h/rows,un=Math.max(5,Math.round(w/p)),u=w/un,g=p*.12;for(let r=0;r<rows;r++){const[f,l]=[[1.25,1.25],[2.25,1.75],[1.75,1.25],[1.5,1.5]][rows-r-1]||[1,1],m=un-f-l,n=rows-r===1?1:Math.floor(m);let X=x;for(let s=0;s<n+2;s++){const wd=u*(s===0?f:s===n+1?l:m/n);b.cap.push(R(X+g/2,y+p*r+g/2,wd-g,p-g));X+=wd}}};return b}
const plain=(r,c,k,g,m,rad)=>b=>{const q=b.grid(m,m*1.25,r,c,k,g[0],g[1]);b.pan.push([grow(q,m*.45),rad*.6]);return[right(q)+m,bot(q)+m*1.4,rad]};
const open=(r,c,k,g,m,rad)=>b=>{const q=b.grid(m,m*1.35,r,c,k,g[0],g[1]);return[right(q)+m,bot(q)+m*1.2,rad]}; // touches posées dans la façade, sans dalle visible
const below=(b,s,p,n)=>{b.strip.push(s);const y=bot(s)+148;for(let i=0;i<n;i++)b.knob.push([s.x+s.w/2+p*(i-(n-1)/2),y,104])};
const loupe=ct=>b=>{const q=b.grid(244,44,3,4,90,8),l=q.x-72,r=right(q)+14;b.pan.push([grow(R(l,q.y,r+58-l,q.h),10),16]);b.strip.push(R(l,q.y,58,q.h),R(r,q.y,58,q.h));for(let i=0;i<3;i++){const y=q.y+98*i+45;b.knob.push([l-76,y,62],[r+134,y,62])}
 const w=r+230,y=bot(q)+56;for(let i=0;i<8;i++)b.btn.push([w/2+84*(i-3.5),y,44]);let e=y+48;if(ct){const cy=e+142;b.wheel.push([w/2,cy,250]);for(let i=0;i<12;i++)b.cap.push(R(w/2+(i<6?-272:212)+62*(i%6%2)-25,cy+80*(Math.floor(i%6/2)-1)-25,50,50));e=cy+162}return[w,e,30]};
const kb=(b,q)=>[right(q)+36,bot(q)+52,26];
export const FLEET=[
 ['FIFINE D6',K,plain(3,5,100,[18,18],40,34),{rgb:1}],
 ['Elgato MK.2',K,open(3,5,84,[30,30],52,40)],
 ['Mirabox N4',W,b=>{const q=b.grid(62,58,2,5,108,26),s=R(q.x-14,bot(q)+30,q.w+28,112);b.strip.push(s);const y=bot(s)+86;for(let i=0;i<4;i++)b.knob.push([s.x+s.w*(i+.5)/4,y,84]);return[right(q)+62,y+80,38]}],
 ['AJAZZ AKP153',W,b=>{const q=b.grid(38,52,3,5,100,16),s=R(right(q)+34,q.y,88,q.h);b.pan.push([grow(s,8),14]);for(let i=0;i<3;i++)b.keys.push(R(s.x,s.y+s.h/3*i+(s.h/3-88)/2,88,88));return[right(s)+34,bot(q)+58,36]}],
 ['Elgato Plus',K,b=>{const q=b.grid(66,48,2,4,120,99,40);below(b,R(q.x-13,bot(q)+48,800,100),219,4);return[906,bot(q)+416,44]}],
 ['Elgato Mini',K,open(2,3,88,[28,28],60,44)],
 ['Loupedeck Live',K,loupe(0)],
 ['Mirabox N1',K,b=>{const q=b.grid(36,228,5,3,100,14);b.strip.push(R(q.x,134,q.w,76));b.btn.push([66,66,44],[128,66,44]);b.knob.push([right(q)-50,62,104]);return[right(q)+36,bot(q)+62,34]}],
 ['Elgato XL',K,open(4,8,96,[32,34],64,44)],
 ['AJAZZ AKP03',W,b=>{const q=b.grid(38,44,2,3,100,16);b.pan.push([grow(q,14),16]);b.knob.push([right(q)+158,q.y+q.h/2,140],[right(q)+75,bot(q)+76,72],[right(q)+225,bot(q)+76,72]);for(let i=0;i<3;i++)b.btn.push([q.x+50+116*i,bot(q)+76,48]);return[right(q)+316,bot(q)+142,36]}],
 ['Ulanzi D200',K,b=>{const q=b.grid(40,46,3,5,100,14,14,13);b.pan.push([grow(q,14),18]);b.strip.push(R(q.x+342,q.y+228,214,100));return[right(q)+40,bot(q)+50,30]}],
 ['Mirabox K1 Pro',W,b=>{const q=b.grid(708,156,2,3,100,12);b.pan.push([grow(q,12),14]);for(let i=0;i<3;i++)b.knob.push([q.x+50+112*i,82,58]);for(const[c,r]of[[1,0],[0,1],[1,1],[2,1]])b.cap.push(R(q.x+114*c,bot(q)+34+90*r,104,80));const h=bot(q)+246;b.kb(32,36,640,h-72);return[right(q)+36,h,26]}],
 ['Elgato Neo',W,b=>{const q=b.grid(48,50,2,4,96,30);b.strip.push(R(q.x+113,q.y+253,248,58));for(const x of[q.x,q.x+378])b.pan.push([R(x,q.y+269,96,26),13]);return[right(q)+48,q.y+357,70]}],
 ['Razer Stream Controller X',K,plain(3,5,96,[12,12],34,22)],
 ['Mirabox M3',W,b=>{const q=b.grid(42,54,3,5,100,16);b.pan.push([grow(q,18),18,'rgb']);for(let i=0;i<3;i++)b.knob.push([right(q)+96,q.y+50+116*i,78]);return[right(q)+176,bot(q)+52,34]}],
 ['Loupedeck CT',K,loupe(1)],
 ['Mirabox Mini',W,b=>{const q=b.grid(70,96,2,3,90,22);return[right(q)+70,bot(q)+62,34]},{lev:1}],
 ['Corsair Galleon 100 SD',K,b=>{const y0=40;b.kb(34,y0,760,470,6);const s=R(850,150,252,104);b.strip.push(s);b.knob.push([912,88,72],[1040,88,72]);b.grid(850,276,4,3,60,36,7);return[1136,556,26]}],
 ['Mirabox 293',K,plain(3,5,100,[18,18],40,34)],
 ['Elgato Plus XL',K,b=>{const q=b.grid(64,52,4,9,112,32);below(b,R(q.x+q.w/2-600,bot(q)+50,1200,100),206,6);return[right(q)+64,bot(q)+418,48]}],
 ['Mirabox M18',K,b=>{const q=b.grid(42,50,3,5,100,18);b.pan.push([grow(q,16),18]);for(let i=0;i<3;i++)b.btn.push([q.x+q.w/2+70*(i-1),bot(q)+58,42]);return[right(q)+42,bot(q)+110,38]}],
 ['Loupedeck Live S',K,b=>{const q=b.grid(176,42,3,5,90,8);b.pan.push([grow(q,10),16]);for(let i=0;i<2;i++)b.knob.push([84,q.y+45+98*i,64]);b.btn.push([84,bot(q)-45,44]);for(let i=0;i<3;i++)b.btn.push([right(q)+56,q.y+45+98*i,44]);return[right(q)+104,bot(q)+46,28]}],
 ['Elgato Pedal',K,b=>{b.ped.push(R(19,54,83,280),R(110,34,280,310),R(398,54,83,280));return[500,380,46]}],
 ['AJAZZ AKP815',W,b=>{const q=b.grid(640,52,5,3,100,10);b.pan.push([grow(q,12),14]);b.kb(32,40,576,bot(q)-28);return kb(b,q)}],
 ['Mirabox XL',K,b=>{const q=b.grid(56,100,4,8,90,22);return[right(q)+56,bot(q)+60,34]},{lev:1}],
 ['Mirabox H1 Pro',K,b=>{const q=b.grid(40,46,3,4,100,14);b.pan.push([grow(q,14),16]);for(let i=0;i<4;i++)b.port.push(R(right(q)+88,q.y+11+86*i,i%2?74:116,30));return[right(q)+270,bot(q)+50,26]}],
 ['Elgato Studio',K,b=>{const q=b.grid(300,34,2,16,144,16,16,32,112);b.knob.push([148,q.y+q.h/2,116],[right(q)+152,q.y+q.h/2,116]);return[right(q)+300,bot(q)+34,12]}],
];
export function buildFleet(){
 const cv=document.createElement('canvas');cv.width=AC*PX;cv.height=AR*PX;const tx=new T.CanvasTexture(cv);tx.colorSpace=T.SRGBColorSpace;tx.anisotropy=8;tx.minFilter=T.LinearMipmapLinearFilter;
 const sc=document.createElement('canvas');sc.width=1024;sc.height=128;const st=new T.CanvasTexture(sc);st.colorSpace=T.SRGBColorSpace;st.anisotropy=8;st.minFilter=T.LinearMipmapLinearFilter;
 const rc=document.createElement('canvas');rc.width=128;rc.height=8;{const x=rc.getContext('2d'),g=x.createLinearGradient(0,0,128,0);['#d022e8','#7a2cf0','#1fd060','#16a0e0','#3346e8'].forEach((c,i)=>g.addColorStop(i/4,c));x.fillStyle=g;x.fillRect(0,0,128,8)}const rt=new T.CanvasTexture(rc);rt.colorSpace=T.SRGBColorSpace;
 const lit=m=>new T.MeshBasicMaterial({map:m}),mk=lit(tx),ms=lit(st),mr=lit(rt),phy=(c,m,r,k=.12)=>new T.MeshPhysicalMaterial({color:c,metalness:m,roughness:r,clearcoat:k,clearcoatRoughness:.4});
 const shell={[K]:phy(0x1c1d21,.35,.5),[W]:Object.assign(phy(0xf4f5f9,0,.45),{emissive:new T.Color(0xdfe6ff),emissiveIntensity:.3})},glass=phy(0x050608,.1,.2,1),dark=phy(0x17181c,.6,.32,.4),capM={[K]:phy(0x2b2d33,.1,.6),[W]:Object.assign(phy(0xe6e8ef,0,.55),{emissive:new T.Color(0xdfe6ff),emissiveIntensity:.2})},cy=new T.MeshBasicMaterial({color:0x18d8e8});
 const flat=(w,h,r,uv)=>{const g=new T.ShapeGeometry(rrShape(w,h,Math.min(r,w/2-.001,h/2-.001)),6),p=g.attributes.position,u=g.attributes.uv;for(let i=0;i<p.count;i++){const a=p.getX(i)/w+.5,b=p.getY(i)/h+.5;u.setXY(i,uv[0]+a*uv[2],uv[1]+b*uv[3])}return g};
 let n=0;
 const decks=FLEET.map(([name,col,f,o={}],id)=>{const b=B(),[w,h,rad]=f(b),g=new T.Group(),X=x=>(x-w/2)*U,Y=y=>(h/2-y)*U,at=(q,r,z)=>q.translate(X(r.x+r.w/2),Y(r.y+r.h/2),z),add=(gs,m)=>{if(!gs.length)return;const q=new T.Mesh(mergeGeometries(gs.map(a=>{a=a.index?a.toNonIndexed():a;return a})),m);g.add(q);return q};
  g.add(new T.Mesh(box(w*U,h*U,rad*U,.42,.07,4),shell[col]));
  if(o.rgb){const q=new T.Mesh(box(w*U+.08,h*U+.08,rad*U+.05,.08,.02,2),mr);q.position.z=-.36;g.add(q)}
  if(o.lev){const q=[];for(const x of[w*.22,w*.78])q.push(box(.62,.12,.05,.2,.02,2).translate(X(x),Y(0)+.03,-.1));add(q,dark);const l=new T.Mesh(box(w*U+.02,.05,.02,.05,.01,2),cy);l.position.set(0,Y(h)-.0,-.2);g.add(l)}
  add(b.pan.filter(p=>!p[2]).map(([r,q])=>at(flat(r.w*U,r.h*U,q*U,[0,0,1,1]),r,.008)),glass);add(b.pan.filter(p=>p[2]).map(([r,q])=>at(flat(r.w*U,r.h*U,q*U,[0,0,1,1]),r,.008)),mr);
  add(b.keys.map(r=>at(box(r.w*U+.05,r.h*U+.05,.17,.09,.025,2),r,.05)),glass);
  const lc=add(b.keys.map((r,i)=>{const k=(i*7+id*5+Math.floor(i/5)*3)%ATL.length,c=k%AC,q=Math.floor(k/AC);n++;return at(flat(r.w*U-.05,r.h*U-.05,.12,[c/AC+.002,1-(q+1)/AR+.004,1/AC-.004,1/AR-.008]),r,.06)}),mk);
  add(b.strip.map(r=>{const v=r.h>r.w,fr=v?.25:Math.min(1,r.w/r.h/8);return at(flat(r.w*U,r.h*U,.06,v?[.782,0,.09,1]:[0,0,fr,1]),r,.02)}),ms);
  add(b.cap.map(r=>at(box(r.w*U,r.h*U,.07,.12,.04,2),r,.09)),capM[col]);
  add(b.ped.map((r,i)=>at(box(r.w*U,r.h*U,.35,.3,.08,4),r,i===1?.2:.1)),dark);
  add(b.port.map(r=>at(flat(r.w*U,r.h*U,.04,[0,0,1,1]),r,.006)),glass);
  const cyl=(R0,z)=>{const q=new T.LatheGeometry([[R0,0],[R0,z-.05],[R0-.03,z],[0,z]].map(a=>new T.Vector2(...a)),32);q.rotateX(Math.PI/2);return q};
  add([...b.knob.map(([x,y,d])=>cyl(d*U*.5,.16+d*U*.28).translate(X(x),Y(y),0)),...b.knob.map(([x,y,d])=>cyl(d*U*.6,.05).translate(X(x),Y(y),0)),...b.btn.map(([x,y,d])=>cyl(d*U*.5,.07).translate(X(x),Y(y),0)),...b.wheel.map(([x,y,d])=>cyl(d*U*.5,.12).translate(X(x),Y(y),0))],dark);
  if(b.wheel.length){const[x,y,d]=b.wheel[0];const q=new T.Mesh(new T.CircleGeometry(d*U*.36,40),mr);q.position.set(X(x),Y(y),.135);g.add(q)}
  // repère clair sur chaque molette
  add(b.knob.map(([x,y,d])=>flat(.03,d*U*.18,.01,[0,0,1,1]).translate(X(x),Y(y)+d*U*.32,.165+d*U*.28)),new T.MeshBasicMaterial({color:0xcfd6e4}));
  return{g,name,w:w*U,h:h*U}});
 console.log('flotte',decks.length,'decks',n,'touches');
 const draw=t=>{ATL.forEach((k,i)=>drawFace(cv,k,t,(t*.8+i*.37)%2>1?1:k==='bulb'||k==='live'?1:0,1,[i%AC*PX,Math.floor(i/AC)*PX,PX]));tx.needsUpdate=true;
  const x=sc.getContext('2d');x.setTransform(1,0,0,1,0,0);x.fillStyle='#070b14';x.fillRect(0,0,1024,128);x.textAlign='center';x.textBaseline='middle';const tt=(s,X,y,z,c='#fff')=>{x.fillStyle=c;x.font=`600 ${z}px InterD`;x.fillText(s,X,y)};
  tt('20:42',128,56,68);x.fillStyle='#3478f6';x.fillRect(48,100,160*(.5+.4*Math.sin(t*2)),8);tt('72 %',384,44,46);x.fillStyle='#2a3550';x.fillRect(290,86,190,14);x.fillStyle='#ff5582';x.fillRect(290,86,190*(.6+.2*Math.sin(t*1.7)),14);tt('21°',640,56,68,'#ffcf47');for(let i=0;i<9;i++){const h=18+70*Math.abs(Math.sin(t*(3+i*.4)+i*1.3));x.fillStyle=i%2?'#22c3ee':'#a05cff';x.fillRect(800+i*22,110-h,14,h)}st.needsUpdate=true};
 return{decks,draw}}
// Rangement par rangées équilibrées, chaque deck ramené à une surface comparable.
export function pack(decks,rows,gapX,gapY){const S=decks.map(d=>{const s=Math.min(Math.sqrt(26/(d.w*d.h)),9.4/d.w,4.9/d.h);return{s,w:d.w*s,h:d.h*s}});const tot=S.reduce((a,b)=>a+b.w+gapX,0)/rows;const L=[[]];let a=0;S.forEach((o,i)=>{if(a+o.w/2>tot*L.length&&L.length<rows)L.push([]);L.at(-1).push(i);a+=o.w+gapX});
 const hs=L.map(r=>Math.max(...r.map(i=>S[i].h))),H=hs.reduce((x,y)=>x+y,0)+gapY*(rows-1);let y=H/2;const P=[];let W=0;L.forEach((r,j)=>{const w=r.reduce((x,i)=>x+S[i].w,0)+gapX*(r.length-1);W=Math.max(W,w);let x=-w/2;r.forEach(i=>{P[i]={x:x+S[i].w/2,y:y-hs[j]/2,s:S[i].s,h:S[i].h,w:S[i].w,row:j,c:hs[j]/2};x+=S[i].w+gapX});y-=hs[j]+gapY});return{P,W,H}}
