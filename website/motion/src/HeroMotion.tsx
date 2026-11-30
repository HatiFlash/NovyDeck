import React from 'react';
import {AbsoluteFill, Easing, Img, OffthreadVideo, Sequence, interpolate, staticFile, useCurrentFrame} from 'remotion';
import type {Locale} from './copy';

export type HeroMotionProps = {locale?: Locale};
const B = '#0B0F17', BLUE = '#3478F6', WHITE = '#E6E9EF';
const ease = Easing.bezier(0.16, 1, 0.3, 1);
const ramp = (f:number,a:number,b:number) => interpolate(f,[a,b],[0,1],{extrapolateLeft:'clamp',extrapolateRight:'clamp',easing:ease});
const asset = (s:string) => staticFile(s);
const frameStyle:React.CSSProperties = {border:'1px solid #222B3A',borderRadius:14,overflow:'hidden',boxShadow:'0 32px 80px rgba(0,0,0,.55), 0 8px 24px rgba(0,0,0,.3)',background:'#111723'};
const exit = (f:number,end:number) => 1-ramp(f,end,end+12);
const scene = (f:number,start:number,end:number) => ramp(f,start,start+12)*exit(f,end);
const caption = (f:number,start:number,end:number) => ramp(f,start+6,start+12)*(1-ramp(f,end,end+6));
const featureTitle:React.CSSProperties = {position:'absolute',left:80,top:56,width:1440,height:114,zIndex:12,display:'flex',alignItems:'center',fontFamily:'InterDisplay,Inter,sans-serif',fontWeight:700,fontSize:69,lineHeight:1.06,letterSpacing:'-0.045em',color:WHITE};
const featureWindow:React.CSSProperties = {position:'absolute',left:160,top:200,width:1280,height:750,...frameStyle};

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

const Feature:React.FC<{f:number,at:number,end:number,locale:Locale,title:string[],image?:string,video?:string,clipFrames?:number}> = ({f,at,end,locale,title,image,video,clipFrames})=>{
  return <AbsoluteFill style={{opacity:scene(f,at,end)}}>
    <div style={{...featureTitle,opacity:caption(f,at,end)}}>{title.join(' ')}</div>
    <div style={featureWindow}>
      {video && clipFrames ? <>
        <Sequence from={at} durationInFrames={clipFrames}>
          <OffthreadVideo muted src={asset(`clips/${video}-fr.mp4`)} style={{width:'100%',height:'100%',objectFit:'contain',objectPosition:'center'}} />
        </Sequence>
        {f>=at+clipFrames && <Img src={asset(`stills/${video}-last.png`)} style={{width:'100%',height:'100%',objectFit:'contain',objectPosition:'center'}}/>}
      </> : <Img src={asset(image==='store' ? `images/v0195-store-${locale}.png` : `crops/${image}-${locale}.png`)} style={{width:'100%',height:'100%',objectFit:'contain',objectPosition:'center'}}/>}
    </div>
  </AbsoluteFill>;
};

export const HeroMotion:React.FC<HeroMotionProps> = ({locale='fr'})=>{
 const f=useCurrentFrame(), fr=locale==='fr';
 const intro=f<117;
 // Identical opening and final geometry, including typography and glow.
 const loopF=f>=1168 ? Math.max(0,1228-f-1) : f;
 const drift=Math.min(loopF,80)/80;
 return <AbsoluteFill style={{background:B,color:WHITE,overflow:'hidden'}}>
 <style>{`@font-face{font-family:InterDisplay;src:url('${asset('fonts/InterDisplay-Bold.woff2')}') format('woff2');font-weight:700;font-display:block}`}</style>
 <div style={{position:'absolute',inset:0,background:'radial-gradient(ellipse 50% 55% at 67% 47%, rgba(52,120,246,.105), transparent 78%)'}}/>
 {intro&&<AbsoluteFill style={{opacity:exit(f,105)}}>
 <Title words={fr?['Votre deck,','vos règles.']:['Your deck,','your rules.']} f={40} start={0} size={86} top={765}/>
 <Window src={asset(`images/v0195-main-${locale}.png`)} x={340} y={190} w={1040} h={700} rotY={-8+5*drift} rotX={5-3*drift} scale={1+0.015*drift}/>
 </AbsoluteFill>}
 {f>=105&&f<222&&<AbsoluteFill style={{opacity:scene(f,105,210)}}><Layers f={f} locale={locale}/></AbsoluteFill>}
 {f>=210&&f<394&&<Feature f={f} at={210} end={382} locale={locale} title={fr?['Une touche, une macro en blocs.']:['One key, one block macro.']} video='v0195-workshop' clipFrames={154}/>}
 {f>=382&&f<592&&<Feature f={f} at={382} end={580} locale={locale} title={['ON / OFF']} video='v0195-onoff' clipFrames={180}/>}
 {f>=580&&f<760&&<Feature f={f} at={580} end={748} locale={locale} title={fr?['Profils & pages']:['Profiles & pages']} video='v0195-profiles' clipFrames={150}/>}
 {f>=748&&f<865&&<Feature f={f} at={748} end={853} locale={locale} title={['Plugins']} image='store'/>}
 {f>=853&&f<1075&&<Feature f={f} at={853} end={1063} locale={locale} title={['Assistant']} video='v0195-assistant' clipFrames={192}/>}
 {f>=1063&&f<1180&&<AbsoluteFill style={{opacity:scene(f,1063,1168)}}>
 <div style={{...featureTitle,opacity:caption(f,1063,1168)}}>{fr?'Thèmes.':'Themes.'}</div>
 <div style={featureWindow}>
 <Img src={asset(`images/v0195-main-${locale}.png`)} style={{width:'100%',height:'100%',objectFit:'contain'}}/>
 <Img src={asset(`images/v0195-main-light-${locale}.png`)} style={{position:'absolute',inset:0,width:'100%',height:'100%',objectFit:'contain',clipPath:`inset(0 ${100-(f<1128?ramp(f,1073,1120)*100:(1-interpolate(f,[1128,1161],[0,1],{extrapolateLeft:'clamp',extrapolateRight:'clamp'}))*100)}% 0 0)`}}/>
 </div>
 </AbsoluteFill>}
 {f>=1168&&<AbsoluteFill style={{opacity:ramp(f,1168,1180),background:B}}>
 <div style={{position:'absolute',inset:0,background:'radial-gradient(ellipse 50% 55% at 67% 47%, rgba(52,120,246,.105), transparent 78%)'}}/>
 <Title words={fr?['Votre deck,','vos règles.']:['Your deck,','your rules.']} f={40} start={0} size={86} top={765}/>
 <Window src={asset(`images/v0195-main-${locale}.png`)} x={340} y={190} w={1040} h={700} rotY={-8+5*drift} rotX={5-3*drift} scale={1+0.015*drift}/>
 </AbsoluteFill>}
 </AbsoluteFill>;
};
