// @ts-nocheck
// Éclairage de studio partagé par le site et par les rendus fixes.
import * as T from 'three';
export function studio(R){const s=new T.Scene();s.background=new T.Color(0x05070c);const L=(w,h,x,y,z,c,i)=>{const m=new T.Mesh(new T.PlaneGeometry(w,h),new T.MeshBasicMaterial({color:new T.Color(c).multiplyScalar(i),side:T.DoubleSide}));m.position.set(x,y,z);m.lookAt(0,0,0);s.add(m)};
 L(7,2.2,0,6,5,0xffffff,7);L(1.2,8,-8,1,2.5,0x4f8dff,11);L(1.2,8,8,0,2,0xbfd6ff,6);L(8,.7,0,-7,3,0x2f6bff,5);L(2,2,3,3,9,0xffffff,1.2);
 return new T.PMREMGenerator(R).fromScene(s,.015).texture}
