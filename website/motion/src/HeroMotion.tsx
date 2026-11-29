import React from 'react';
import {AbsoluteFill, Easing, Img, OffthreadVideo, Sequence, interpolate, staticFile, useCurrentFrame} from 'remotion';
import type {Locale} from './copy';

export type HeroMotionProps = {locale?: Locale};
const B = '#0B0F17', BLUE = '#3478F6', WHITE = '#E6E9EF';
const ease = Easing.bezier(0.16, 1, 0.3, 1);
const ramp = (f:number,a:number,b:number) => interpolate(f,[a,b],[0,1],{extrapolateLeft:'clamp',extrapolateRight:'clamp',easing:ease});
const asset = (s:string) => staticFile(s);
const frameStyle:React.CSSProperties = {border:'1px solid #222B3A',borderRadius:14,overflow:'hidden',boxShadow:'0 32px 80px rgba(0,0,0,.55), 0 8px 24px rgba(0,0,0,.3)',background:'#111723'};

const Title:React.FC<{words:string[],f:number,start:number,left?:boolean,size?:number,top?:number}> = ({words,f,start,left=true,size=86,top=260}) => <div style={{position:'absolute',left:left?95:905,top,width:left?660:610,zIndex:12,fontFamily:'InterDisplay,Inter,sans-serif',fontWeight:700,fontSize:size,lineHeight:1.04,letterSpacing:'-0.045em',color:WHITE}}>{words.map((word,i)=> <div key={i} style={{overflow:'hidden',minHeight:size*1.08}}><div style={{transform:`translateY(${(1-ramp(f,start+i*4,start+i*4+12))*110}%)`,opacity:ramp(f,start+i*4,start+i*4+10),color:i===words.length-1?BLUE:WHITE}}>{word}</div></div>)}</div>;

const Window:React.FC<{src:string,x:number,y:number,w:number,h:number,rotX?:number,rotY?:number,scale?:number,opacity?:number,clip?:string}> = ({src,x,y,w,h,rotX=0,rotY=0,scale=1,opacity=1,clip})=><div style={{position:'absolute',left:x,top:y,width:w,height:h,...frameStyle,opacity,clipPath:clip,transform:`perspective(1600px) rotateX(${rotX}deg) rotateY(${rotY}deg) scale(${scale})`,transformStyle:'preserve-3d'}}><Img src={src} style={{width:'100%',height:'100%',display:'block'}}/></div>;

const Layers:React.FC<{f:number,locale:Locale}> = ({f,locale})=>{
  const p=ramp(f,105,145);
  const layer=(name:string,x:number,y:number,w:number,h:number,dx:number,dy:number,z:number)=> <div key={name} style={{position:'absolute',left:x,top:y,width:w,height:h,...frameStyle,transform:`perspective(1200px) translate3d(${dx*p}px,${dy*p}px,${z*p}px) rotateY(${(name==='sidebar'?-14:9)*p}deg)`,transformStyle:'preserve-3d'}}><Img src={asset(`crops/${name}-${locale}.png`)} style={{width:'100%',height:'100%',display:'block'}}/></div>;
  return <AbsoluteFill style={{perspective:1400}}>
    <AbsoluteFill style={{transform:'scale(.63)',transformOrigin:'right center'}}>
    {layer('sidebar',150,130,170,780,-65,20,-95)}
    {layer('library',820,595,570,215,95,58,-65)}
    {layer('inspector',1240,160,220,625,85,-25,-55)}
    {layer('deck',375,200,830,460,0,-14,145)}
    {Array.from({length:15},(_,i)=>{const col=i%5,row=Math.floor(i/5),k=ramp(f,105+i*3,114+i*3);return <div key={i} style={{position:'absolute',left:375+(627+col*240-318)*830/1768,top:200+(296+row*224-78)*460/978,width:198*830/1768,height:189*460/978,zIndex:2,transform:`perspective(900px) translate3d(0,${-13*k}px,${(160+55*k)*p}px)`,borderRadius:8,boxShadow:k>0?'0 0 19px rgba(52,120,246,.65)':'none',border:k>0?'2px solid rgba(52,120,246,.8)':'2px solid transparent',overflow:'hidden'}}><Img src={asset(`crops/key-${row}-${col}-${locale}.png`)} style={{width:'100%',height:'100%'}}/></div>})}
    </AbsoluteFill>
    <Title words={locale==='fr'?['Vos touches.','Vos idées.']:['Your keys.','Your ideas.']} f={f} start={112} left size={72} top={340}/>
  </AbsoluteFill>;
};

const Feature:React.FC<{f:number,at:number,locale:Locale,title:string[],image?:string,video?:string,left?:boolean,crop?:string,size?:number,clipFrames?:number}> = ({f,at,locale,title,image,video,left=true,crop,size=83,clipFrames})=>{
  const p=ramp(f,at,at+12), x=left?700:32, workshop=video==='v0195-workshop';
  return <AbsoluteFill style={{opacity:p,clipPath:`inset(0 ${100*(1-p)}% 0 0)`}}>
    <Title words={title} f={f} start={at+5} left={left} size={size}/>
    <div style={{position:'absolute',left:x,top:workshop?235:175,width:workshop?880:880,height:workshop?550:620,...frameStyle,transform:`perspective(1300px) translateY(${(1-p)*95}px) rotateY(${(left?-11:11)*(1-p)+ (left?-7:7)}deg)`}}>
      {video ? <Sequence from={at} durationInFrames={clipFrames === undefined ? undefined : clipFrames+18}><OffthreadVideo muted src={asset(`clips/${video}-fr.mp4`)} startFrom={0} playbackRate={clipFrames === undefined ? 1 : clipFrames/(clipFrames+18)} style={{width:'100%',height:'100%',objectFit:workshop?'contain':'cover',objectPosition:'center'}} /></Sequence> : <Img src={asset(`crops/${image}-${locale}.png`)} style={{width:'100%',height:'100%',objectFit:'cover'}}/>}
      {crop&&<div style={{position:'absolute',bottom:0,left:0,right:0,height:8,background:BLUE,opacity:.75}}/>}
    </div>
  </AbsoluteFill>;
};

export const HeroMotion:React.FC<HeroMotionProps> = ({locale='fr'})=>{
 const f=useCurrentFrame(), fr=locale==='fr';
 const intro=f<105;
 // Identical opening and final geometry, including typography and glow.
 const loopF=f>=1048 ? Math.max(0,1108-f-1) : f;
 const drift=Math.min(loopF,80)/80;
 return <AbsoluteFill style={{background:B,color:WHITE,overflow:'hidden'}}>
 <style>{`@font-face{font-family:InterDisplay;src:url('${asset('fonts/InterDisplay-Bold.woff2')}') format('woff2');font-weight:700;font-display:block}`}</style>
 <div style={{position:'absolute',inset:0,background:'radial-gradient(ellipse 50% 55% at 67% 47%, rgba(52,120,246,.105), transparent 78%)'}}/>
 {intro&&<>
 <Title words={fr?['Votre deck,','vos règles.']:['Your deck,','your rules.']} f={40} start={0} size={86}/>
 <Window src={asset(`images/v0195-main-${locale}.png`)} x={660} y={190} w={880} h={550} rotY={-14+8*drift} rotX={9-4*drift} scale={1+0.045*drift}/>
 </>}
 {f>=105&&f<210&&<Layers f={f} locale={locale}/>}
 {f>=210&&f<382&&<Feature f={f} at={210} locale={locale} title={fr?['Une touche,','une macro','en blocs.']:['One key,','one block','macro.']} video='v0195-workshop' left size={72} clipFrames={154}/>}
 {f>=382&&f<580&&<Feature f={f} at={382} locale={locale} title={['ON /','OFF']} video='v0195-onoff' left={false} clipFrames={180}/>}
 {f>=580&&f<748&&<Feature f={f} at={580} locale={locale} title={fr?['Profils','& pages']:['Profiles','& pages']} video='v0195-profiles' left clipFrames={150}/>}
 {f>=748&&f<853&&<Feature f={f} at={748} locale={locale} title={['Plugins']} image='store-cards' left={false}/>}
 {f>=853&&f<943&&<Feature f={f} at={853} locale={locale} title={fr?['Assistant']:['Assistant']} image='assistant-panel' left/>}
 {f>=943&&f<1048&&<>
 <Title words={fr?['Thèmes.']:['Themes.']} f={f} start={949} left size={96}/>
 <Window src={asset(`images/v0195-main-${locale}.png`)} x={775} y={205} w={750} h={469} rotY={-9} rotX={7}/>
 <Window src={asset(`images/v0195-main-light-${locale}.png`)} x={775} y={205} w={750} h={469} rotY={-9} rotX={7} clip={`inset(0 ${100-(f<1008?ramp(f,953,1000)*100:(1-ramp(f,1008,1041))*100)}% 0 0 round 14px)`}/>
 </>}
 {f>=1048&&<AbsoluteFill style={{opacity:ramp(f,1048,1066),background:B}}>
 <div style={{position:'absolute',inset:0,background:'radial-gradient(ellipse 50% 55% at 67% 47%, rgba(52,120,246,.105), transparent 78%)'}}/>
 <Title words={fr?['Votre deck,','vos règles.']:['Your deck,','your rules.']} f={40} start={0} size={86}/>
 <Window src={asset(`images/v0195-main-${locale}.png`)} x={660} y={190} w={880} h={550} rotY={-14+8*drift} rotX={9-4*drift} scale={1+0.045*drift}/>
 </AbsoluteFill>}
 </AbsoluteFill>;
};
