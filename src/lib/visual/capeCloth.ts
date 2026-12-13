import {BoxGeometry,type Mesh,type BufferAttribute} from 'three';
/** Constrained cloth ribbon, inspired by TFL Core: fixed shoulders,
 * damped bending, constant centerline length and limited transverse twist. */
export const CAPE_ROWS=16;
const clamp=(v:number,a:number,b:number)=>Math.max(a,Math.min(b,v));
export class CapeCloth {
 readonly angle=new Float64Array(CAPE_ROWS);
 readonly velocity=new Float64Array(CAPE_ROWS);
 readonly x=new Float64Array(CAPE_ROWS+1);
 readonly sideAngle=new Float64Array(CAPE_ROWS);
 readonly sideVelocity=new Float64Array(CAPE_ROWS);
 readonly y=new Float64Array(CAPE_ROWS+1);
 readonly z=new Float64Array(CAPE_ROWS+1);
 readonly twist=new Float64Array(CAPE_ROWS+1);
 private time=0;
 private lateral=0;
 private lateralVelocity=0;
 constructor(){this.rebuild();}
 step(delta:number,pitch:number,roll:number,yawSpeed=0){
  if(!Number.isFinite(delta)||!Number.isFinite(pitch)||!Number.isFinite(roll)||!Number.isFinite(yawSpeed))return;
  const dt=clamp(delta,0,0.1),n=Math.max(1,Math.ceil(dt*120)),h=dt/n;
  for(let k=0;k<n;k++){
   this.time+=h;
   const drive=clamp((pitch-0.19)*1.15+Math.abs(yawSpeed)*0.035,0,0.65);
   this.lateralVelocity+=((clamp(-yawSpeed*0.085+roll*0.5,-0.62,0.62)-this.lateral)*22-this.lateralVelocity*5.8)*h;
   this.lateral=clamp(this.lateral+this.lateralVelocity*h,-0.62,0.62);
   for(let i=0;i<CAPE_ROWS;i++){
    const u=(i+1)/CAPE_ROWS;
    const wave=0.035*Math.sin(this.time*2.6-u*5.5)+0.015*Math.sin(this.time*4.1-u*9);
    const target=clamp((0.035+drive+wave)*Math.sin(u*Math.PI*0.72),0,0.68);
    const neighbor=i===0?0:this.angle[i-1];
    this.velocity[i]+=((target-this.angle[i])*28+(neighbor-this.angle[i])*18-this.velocity[i]*5.2)*h;
    this.angle[i]=clamp(this.angle[i]+this.velocity[i]*h,0,0.70);
    const sideTarget=this.lateral*Math.pow(u,0.8);
    const previous=i===0?0:this.sideAngle[i-1];
    this.sideVelocity[i]+=((sideTarget-this.sideAngle[i])*22+(previous-this.sideAngle[i])*14-this.sideVelocity[i]*5)*h;
    this.sideAngle[i]=clamp(this.sideAngle[i]+this.sideVelocity[i]*h,-0.58,0.58);
   }
  }
  this.rebuild();
 }
 private rebuild(){
  this.x[0]=0;this.y[0]=8;this.z[0]=0;this.twist[0]=0;
  for(let i=1;i<=CAPE_ROWS;i++){
   const a=this.angle[i-1],u=i/CAPE_ROWS;
   const s=this.sideAngle[i-1];
   this.x[i]=this.x[i-1]+Math.sin(s);
   this.y[i]=this.y[i-1]-Math.cos(a)*Math.cos(s);
   this.z[i]=this.z[i-1]+Math.sin(a)*Math.cos(s);
   this.twist[i]=clamp(s*0.55+0.04*Math.sin(this.time*2.4-u*4)*u*u,-0.34,0.34);
  }
 }
 point(x:number,row:number,thickness:number,out:Float64Array){
  if(row===0){out[0]=x;out[1]=8;out[2]=thickness;return;}
  const a=this.angle[row-1],t=this.twist[row],localZ=thickness*Math.cos(a);
  out[0]=this.x[row]+x*Math.cos(t)-localZ*Math.sin(t);
  out[1]=this.y[row]+thickness*Math.sin(a)+x*Math.sin(this.sideAngle[row-1])*0.3;
  out[2]=this.z[row]+x*Math.sin(t)+localZ*Math.cos(t)+5*Math.abs(Math.sin(t));
 }
}
type MeshState={original:Mesh['geometry'];geometry:BoxGeometry;rest:Float32Array;point:Float64Array};
const meshes=new WeakMap<Mesh,MeshState>();
/** Preserve the original face UVs, material and thickness when subdividing. */
export function deformCape(mesh:Mesh,cloth:CapeCloth){
 let s=meshes.get(mesh);
 if(!s){
  const original=mesh.geometry,old=original.getAttribute('uv');
  if(!old||old.count!==24)return;
  const geometry=new BoxGeometry(10,16,1,5,CAPE_ROWS,1);
  const uv=geometry.getAttribute('uv') as BufferAttribute;
  const index=geometry.getIndex();if(!index){geometry.dispose();return;}
  for(const group of geometry.groups){
   const base=(group.materialIndex??0)*4,vertices=new Set<number>();
   for(let i=group.start;i<group.start+group.count;i++)vertices.add(index.getX(i));
   for(const v of vertices){
    const u=uv.getX(v),t=1-uv.getY(v);
    const blend=(a:number,b:number,c:number,d:number)=>(a*(1-u)+b*u)*(1-t)+(c*(1-u)+d*u)*t;
    uv.setXY(v,blend(old.getX(base),old.getX(base+1),old.getX(base+2),old.getX(base+3)),blend(old.getY(base),old.getY(base+1),old.getY(base+2),old.getY(base+3)));
   }
  }
  uv.needsUpdate=true;
  s={original,geometry,rest:new Float32Array(geometry.getAttribute('position').array),point:new Float64Array(3)};
  meshes.set(mesh,s);mesh.geometry=geometry;
 }
 const pos=s.geometry.getAttribute('position') as BufferAttribute;
 for(let i=0;i<pos.count;i++){
  cloth.point(s.rest[3*i],clamp(Math.round(8-s.rest[3*i+1]),0,CAPE_ROWS),s.rest[3*i+2],s.point);
  pos.setXYZ(i,s.point[0],s.point[1],s.point[2]);
 }
 pos.needsUpdate=true;s.geometry.computeVertexNormals();s.geometry.computeBoundingSphere();
}
export function restoreCape(mesh:Mesh){
 const s=meshes.get(mesh);if(!s)return;
 mesh.geometry=s.original;s.geometry.dispose();meshes.delete(mesh);
}
