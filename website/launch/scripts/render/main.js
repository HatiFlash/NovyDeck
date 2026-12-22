import * as T from 'three';
import {real,box,lcdGeo,rrShape} from '../../src/deck3d/models.js';
import {init,accumulate,present,env} from './studio.js';
const q=new URLSearchParams(location.search),W=+q.get('w'),H=+q.get('h'),N=+q.get('n')||40;
const V=(x,y,z)=>new T.Vector3(x,y,z);
const load=src=>new Promise((r,e)=>{const i=new Image();i.onload=()=>r(i);i.onerror=()=>e(Error(src));i.src=src});
const face=async(src,px=288)=>{const c=document.createElement('canvas');c.width=c.height=px;const x=c.getContext('2d');x.fillStyle='#000';x.fillRect(0,0,px,px);x.imageSmoothingQuality='high';x.drawImage(await load(src),0,0,px,px);
 const t=new T.CanvasTexture(c);t.colorSpace=T.SRGBColorSpace;t.anisotropy=8;t.minFilter=T.LinearMipmapLinearFilter;return new T.MeshPhysicalMaterial({color:0x020304,roughness:1,specularIntensity:0,emissive:0xffffff,emissiveMap:t,envMapIntensity:0})};
const ic=(n,s='ios')=>`/res/icons/base/${s}/png/${n}.png`;
const SETS={d6:['mic','play-pause','volume-up','volume-down','lightbulb-on','obs','live','gamepad','weather','discord','timer','lock','screenshot','launch-app','page-next'],
 xl:['live','obs','scene-switch','rec','replay-buffer','webcam','mic','headphones','gamepad','steam','discord','twitch','spotify','track-prev','play-pause','track-next','volume-down','volume-up','audio-mixer','soundboard','lightbulb-on','thermostat','plug-on','shutter','code','terminal','folder','browser','cpu','gpu','timer','page-next'],
 n3:['play-pause','mic','webcam','volume-up','settings','folder'],akp153:['obs','live','rec','mic','webcam','gamepad','discord','steam','spotify','play-pause','folder','code','lightbulb-on','timer','page-next']};
const POSE={d6:[-.62,.2,.16],xl:[-.62,.2,.13],n3:[-.72,.24,.2],akp153:[-.62,.2,.16]},SC={d6:1.02,xl:.7,n3:.96,akp153:.98};
async function deck(id,flat){const s=new T.Scene();s.environment=env;const m=await Promise.all(SETS[id].map(n=>face(ic(n)))),d=real(id,null,0,{own:i=>m[i]});s.add(d.g);d.tick(3.1,1);
 const p=flat||POSE[id];d.g.rotation.set(...p);d.g.scale.setScalar(SC[id]);s.environmentRotation.set(.5,-.35,0);s.environmentIntensity=1.35;
 accumulate(s,()=>({pos:V(0,0,flat?14.2:13.6),tgt:V(0,flat?-.1:0,0),fov:flat?30:id==='xl'?25:24.5,focus:13.6}),0,N,.03,id==='d6'?.3:0);present()}
async function key(n){const s=new T.Scene();s.environment=env;const g=new T.Group();s.add(g);
 const sh=rrShape(1.34,1.34,.32);sh.holes.push(rrShape(1.06,1.06,.23));const fg=new T.ExtrudeGeometry(sh,{depth:.34,bevelSize:.035,bevelThickness:.035,bevelSegments:6,curveSegments:20});fg.translate(0,0,-.40);
 g.add(new T.Mesh(fg,new T.MeshPhysicalMaterial({color:0x1b2230,metalness:.7,roughness:.32,clearcoat:.6})));
 const bk=new T.Mesh(box(1.2,1.2,.26,.05,.01),new T.MeshStandardMaterial({color:0x05070b,roughness:.7}));bk.position.z=-.36;g.add(bk);
 const k=new T.Group();k.add(new T.Mesh(box(1,1,.2,.42,.06,10),new T.MeshPhysicalMaterial({color:0x10151f,roughness:.28,clearcoat:1,clearcoatRoughness:.1})));const l=new T.Mesh(lcdGeo(.86,.13),await face(ic(n),576));l.position.z=.0015;k.add(l);k.position.z=.1;g.add(k);
 g.rotation.set(-.42,-.5,.12);s.environmentRotation.set(.4,.3,0);s.environmentIntensity=1.2;accumulate(s,()=>({pos:V(0,0,3.9),tgt:V(0,0,0),fov:33,focus:3.9}),0,N,.012,0);present()}
(async()=>{init(document.querySelector('canvas'),W,H);await Promise.all(['700 20px InterD'].map(f=>document.fonts.load(f)));
 const k=q.get('key');if(k)await key(k);else await deck(q.get('deck'));window.ready=true})().catch(e=>{window.err=String(e.stack)});
