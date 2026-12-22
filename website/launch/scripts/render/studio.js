// Rendu par accumulation (anticrénelage, profondeur de champ, halo), hors ligne.
import * as T from 'three';
import {studio} from '../../src/deck3d/env.js';
let Wd,Hd,R,cam,accA,smp,quadS,quadC,mAdd,mFin,mBlur,b1,b2,b3,b4;export let env;
export function init(canvas,w,h){Wd=w;Hd=h;R=new T.WebGLRenderer({canvas,alpha:true,antialias:false,preserveDrawingBuffer:true,premultipliedAlpha:true});R.setSize(Wd,Hd,false);R.setClearColor(0,0);R.autoClear=false;env=studio(R);
 cam=new T.PerspectiveCamera(30,Wd/Hd,.05,60);
 const rt=(w,h,d)=>new T.WebGLRenderTarget(w,h,{type:T.HalfFloatType,depthBuffer:!!d});smp=rt(Wd,Hd,1);accA=rt(Wd,Hd);b1=rt(Wd/4,Hd/4);b2=rt(Wd/4,Hd/4);b3=rt(Wd/16,Math.ceil(Hd/16));b4=rt(Wd/16,Math.ceil(Hd/16));
 const vs='varying vec2 v;void main(){v=uv;gl_Position=vec4(position.xy,0.,1.);}';const fs=(u,f,o={})=>new T.ShaderMaterial({uniforms:u,vertexShader:vs,fragmentShader:'varying vec2 v;'+f,depthTest:false,depthWrite:false,...o});
 mAdd=fs({a:{value:null},w:{value:1}},'uniform sampler2D a;uniform float w;void main(){gl_FragColor=min(texture2D(a,v),vec4(14.))*w;}',{blending:T.CustomBlending,blendSrc:T.OneFactor,blendDst:T.OneFactor,transparent:true});
 mBlur=fs({a:{value:null},d:{value:new T.Vector2()},th:{value:0}},'uniform sampler2D a;uniform vec2 d;uniform float th;void main(){vec4 s=vec4(0.);float W=0.;for(int i=-8;i<=8;i++){float w=exp(-float(i*i)/22.);s+=texture2D(a,v+d*float(i))*w;W+=w;}s/=W;gl_FragColor=vec4(max(s.rgb-th,0.),1.);}');
 mFin=fs({a:{value:null},b:{value:null},c:{value:null},bl:{value:1},fade:{value:1}},`uniform sampler2D a,b,c;uniform float bl,fade;
 vec3 tm(vec3 x){vec3 k=max(x-.75,0.);return min(x,.75)+.25*(1.-exp(-k*2.2));}
 vec3 s(vec3 x){return mix(x*12.92,1.055*pow(max(x,1e-5),vec3(1./2.4))-.055,step(.0031308,x));}
 void main(){vec4 q=texture2D(a,v);float al=clamp(q.a,0.,1.);vec3 g=(texture2D(b,v).rgb*.5+texture2D(c,v).rgb*.8)*bl;vec3 col=al>.001?s(tm(q.rgb/al+g))*al:vec3(0.);vec3 h=s(tm(g))*(1.-al);float ga=max(h.r,max(h.g,h.b));gl_FragColor=vec4(col+h,al+ga*.9*(1.-al))*fade;}`,{blending:T.NoBlending});
 quadS=new T.Scene();quadC=new T.OrthographicCamera(-1,1,1,-1,0,1);quadS.add(new T.Mesh(new T.PlaneGeometry(2,2),mAdd));quadS.children[0].frustumCulled=false;
}
const pass=(m,to)=>{quadS.children[0].material=m;R.setRenderTarget(to);R.render(quadS,quadC)};
const rad=(b,i)=>{let f=1/b,r=0;while(i){r+=f*(i%b);i=Math.floor(i/b);f/=b}return r};
// Accumulation : flou de mouvement + profondeur de champ + anticrénelage réels.
export function accumulate(scene,upd,t,N,ap,bl){R.setRenderTarget(accA);R.clear();
 for(let i=0;i<N;i++){const u=rad(2,i+1),v=rad(3,i+1),q=(i+.5)/N;const o=upd(t+(q-.5)*.5/60);
  cam.fov=o.fov;cam.aspect=Wd/Hd;cam.position.copy(o.pos);cam.up.set(0,1,0);if(o.up)cam.up.copy(o.up);cam.lookAt(o.tgt);if(o.roll)cam.rotateZ(o.roll);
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
export const present=()=>{mFin.uniforms.fade.value=1;pass(mFin,null)};
