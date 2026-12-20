//! Native, texture-mapped orthographic Minecraft character renderer.
//! The source is the same 64x64 fallback atlas as RC8; a z-buffer resolves
//! overlapping limbs. It renders only when the selected rotation changes.
use gpui::RenderImage;
use image::{Frame, Rgba, RgbaImage};
use std::sync::Arc;

const W: u32 = 512;
const H: u32 = 640;
#[derive(Clone, Copy)]
struct V { x: f32, y: f32, z: f32, u: f32, v: f32 }
struct Raster<'a> { skin: &'a RgbaImage, buf: RgbaImage, z: Vec<f32>, yaw: f32, pitch: f32 }

impl<'a> Raster<'a> {
    fn new(skin: &'a RgbaImage, yaw: f32) -> Self {
        Self {skin,buf:RgbaImage::new(W,H),z:vec![f32::NEG_INFINITY;(W*H) as usize],yaw,pitch:0.06}
    }
    fn project(&self, p: [f32;3], uv: [f32;2]) -> V {
        let (sy,cy)=self.yaw.sin_cos();
        let (sp,cp)=self.pitch.sin_cos();
        let x=p[0]*cy+p[2]*sy;
        let z=-p[0]*sy+p[2]*cy;
        let y=p[1]-16.;
        V {x:W as f32*0.5+x*17.8,y:H as f32*0.5+(y*cp-z*sp)*17.8,z:y*sp+z*cp,u:uv[0],v:uv[1]}
    }
    fn triangle(&mut self, a:V,b:V,c:V,shade:f32) {
        let edge=|a:V,b:V,x:f32,y:f32|(b.x-a.x)*(y-a.y)-(b.y-a.y)*(x-a.x);
        let area=edge(a,b,c.x,c.y);
        if area.abs()<0.001{return;}
        let left=a.x.min(b.x).min(c.x).floor().max(0.) as u32;
        let right=a.x.max(b.x).max(c.x).ceil().min(W as f32-1.) as u32;
        let top=a.y.min(b.y).min(c.y).floor().max(0.) as u32;
        let bottom=a.y.max(b.y).max(c.y).ceil().min(H as f32-1.) as u32;
        for y in top..=bottom {for x in left..=right {
            let (x0,y0)=(x as f32+0.5,y as f32+0.5);
            let wa=edge(b,c,x0,y0)/area;let wb=edge(c,a,x0,y0)/area;let wc=1.-wa-wb;
            if wa<0.||wb<0.||wc<0.{continue;}
            let z=a.z*wa+b.z*wb+c.z*wc;
            let idx=(y*W+x) as usize;
            if z<self.z[idx]{continue;}
            let u=(a.u*wa+b.u*wb+c.u*wc).floor().clamp(0.,63.) as u32;
            let v=(a.v*wa+b.v*wb+c.v*wc).floor().clamp(0.,63.) as u32;
            let rgba=self.skin.get_pixel(u,v).0;
            if rgba[3]<16 {continue;}
            // GPUI RenderImage expects BGRA, not RGBA.
            self.buf.put_pixel(x,y,Rgba([(rgba[2] as f32*shade) as u8,(rgba[1] as f32*shade) as u8,(rgba[0] as f32*shade) as u8,rgba[3]]));
            self.z[idx]=z;
        }}
    }
    fn face(&mut self,corners:[[f32;3];4],uv:[f32;4],shade:f32) {
        let [u,v,w,h]=uv;
        let a=self.project(corners[0],[u,v]);
        let b=self.project(corners[1],[u+w,v]);
        let c=self.project(corners[2],[u+w,v+h]);
        let d=self.project(corners[3],[u,v+h]);
        self.triangle(a,b,c,shade);self.triangle(a,c,d,shade);
    }
    fn cube(&mut self, origin:[f32;3], dims:[f32;3], tex:[f32;2], inflate:f32, turn:f32) {
        let [x,y,z]=origin;let [w,h,d]=dims;let [u,v]=tex;
        let (x0,x1,y0,y1,z0,z1)=(x-inflate,x+w+inflate,y-inflate,y+h+inflate,z-inflate,z+d+inflate);
        let (s,c)=turn.sin_cos();
        let pivot=[x+w/2.,y,0.];
        let rot=|p:[f32;3]| {let (a,b)=(p[0]-pivot[0],p[1]-pivot[1]);[pivot[0]+a*c-b*s,pivot[1]+a*s+b*c,p[2]]};
        let mut face=|p:[[f32;3];4],uv:[f32;4],sh:f32|self.face(p.map(rot),uv,sh);
        // Front, back, left, right, top and bottom. All use the original atlas UVs.
        face([[x0,y0,z1],[x1,y0,z1],[x1,y1,z1],[x0,y1,z1]],[u+d,v+d,w,h],1.);
        face([[x1,y0,z0],[x0,y0,z0],[x0,y1,z0],[x1,y1,z0]],[u+2.*d+w,v+d,w,h],0.81);
        face([[x0,y0,z0],[x0,y0,z1],[x0,y1,z1],[x0,y1,z0]],[u,v+d,d,h],0.75);
        face([[x1,y0,z1],[x1,y0,z0],[x1,y1,z0],[x1,y1,z1]],[u+d+w,v+d,d,h],0.83);
        face([[x0,y0,z0],[x1,y0,z0],[x1,y0,z1],[x0,y0,z1]],[u+d,v,w,d],1.);
        face([[x0,y1,z1],[x1,y1,z1],[x1,y1,z0],[x0,y1,z0]],[u+d+w,v,w,d],0.65);
    }
}
fn render(skin:&RgbaImage, yaw:f32)->Arc<RenderImage> {
    let mut r=Raster::new(skin,yaw);
    let parts=[
        ([-4.,0.,-4.],[8.,8.,8.],[0.,0.],[32.,0.],0.),
        ([-4.,8.,-2.],[8.,12.,4.],[16.,16.],[16.,32.],0.),
        ([-8.,8.,-2.],[4.,12.,4.],[40.,16.],[40.,32.],0.105),
        ([4.,8.,-2.],[4.,12.,4.],[32.,48.],[48.,48.],-0.105),
        ([-4.,20.,-2.],[4.,12.,4.],[0.,16.],[0.,32.],0.),
        ([0.,20.,-2.],[4.,12.,4.],[16.,48.],[0.,48.],0.),
    ];
    for (origin,dims,uv,outer,turn) in parts {
        r.cube(origin,dims,uv,0.,turn);
        r.cube(origin,dims,outer,0.22,turn);
    }
    let frames: smallvec::SmallVec<[Frame;1]> = smallvec::smallvec![Frame::new(r.buf)];
    Arc::new(RenderImage::new(frames))
}
pub struct Character {
    skin: RgbaImage,
    pub image: Arc<RenderImage>,
    angle:f32,
    drag:Option<f32>,
}
impl Character {
    pub fn new()->Self {
        let skin=image::load_from_memory(include_bytes!("../../static/skins/steve.png")).expect("valid checked-in fallback skin").to_rgba8();
        let angle=0.12;
        let view=render(&skin,angle);
        Self{skin,image:view,angle,drag:None}
    }
    pub fn start_drag(&mut self,x:f32){self.drag=Some(x);}
    pub fn end_drag(&mut self){self.drag=None;}
    pub fn drag(&mut self,x:f32)->Option<Arc<RenderImage>> {
        let prev=self.drag?;
        // Threshold avoids reallocating the texture on subpixel pointer movement.
        if (x-prev).abs()<3. {return None;}
        self.drag=Some(x);
        self.angle=(self.angle+(x-prev)*0.011).rem_euclid(std::f32::consts::TAU);
        Some(std::mem::replace(&mut self.image,render(&self.skin,self.angle)))
    }
    pub fn reset(&mut self)->Arc<RenderImage> {
        self.angle=0.12;self.drag=None;
        std::mem::replace(&mut self.image,render(&self.skin,self.angle))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn native_character_is_visible(){
        let c=Character::new();
        let data=c.image.as_bytes(0).unwrap();
        let nonzero=data.chunks_exact(4).filter(|p|p[3]>0).count();
        assert!(nonzero>W as usize*H as usize/6);
        assert!(nonzero<W as usize*H as usize*3/4);
    }
}
