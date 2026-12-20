//! Native, texture-mapped orthographic Minecraft character renderer.
//! RC8’s original name-derived 64x64 outfit atlas; a z-buffer resolves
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
// Port of src/lib/visual/offlineSkin.ts, including transparent overlay regions.
fn fallback_skin(username: &str) -> RgbaImage {
    let id=username.to_lowercase().encode_utf16().fold(0u32,|h,c|h.wrapping_mul(31).wrapping_add(c as u32)) as usize%4;
    let palettes=[
        [0xf1bb92,0x4c302a,0x794738,0x244860,0x74c8c6,0xeff6ed],
        [0xbe805a,0x281d26,0x513546,0x492e56,0xc77376,0xffe4c3],
        [0xf3c29e,0x853b21,0xcc7034,0x254941,0x82ad72,0xffeeca],
        [0x92583e,0x251a16,0x472f27,0x253353,0x6781cb,0xf5c66e],
    ];
    let [skin,hair,fringe,coat,trim,light]=palettes[id];
    let mut atlas=RgbaImage::new(64,64);
    let mut rect=|x:u32,y:u32,w:u32,h:u32,c:u32| {
        let color=Rgba([(c>>16) as u8,(c>>8) as u8,c as u8,255]);
        for v in y..y+h { for u in x..x+w {atlas.put_pixel(u,v,color);}}
    };
    rect(0,0,32,16,hair);rect(0,12,24,4,skin);rect(8,10,8,6,skin);
    rect(8,10,2,2,fringe);rect(14,10,2,1,hair);
    for x in [9,13] {rect(x,12,2,1,0xfff8f3);rect(if x==9{10}else{13},12,1,1,0x203444);}
    rect(11,14,2,1,0x7f4339);rect(32,8,32,2,hair);
    rect(40,9,4,1,fringe);rect(40,10,1,2,hair);rect(43,10,2,1,hair);rect(46,9,2,2,fringe);
    rect(16,16,24,16,coat);rect(16,23,24,3,trim);rect(16,26,24,1,light);
    rect(22,20,4,1,skin);rect(23,21,2,1,skin);
    rect(21,36,1,4,light);rect(26,36,1,5,light);rect(32,36,8,4,coat);rect(33,40,6,1,trim);
    for (x,y) in [(40,16),(32,48)]{
        rect(x,y,16,16,coat);rect(x,y+7,16,3,trim);rect(x,y+10,16,1,light);rect(x,y+14,16,2,skin);rect(x+8,y,4,4,skin);
    }
    for (x,y) in [(0,16),(16,48)]{
        rect(x,y,16,16,0x273044);rect(x+4,y+4,1,10,0x343f54);rect(x,y+13,16,2,coat);
        rect(x,y+15,16,1,light);rect(x+8,y,4,4,light);
    }
    atlas
}
fn face_head(skin:&RgbaImage)->Arc<RenderImage>{
    let mut out=RgbaImage::new(64,64);
    for y in 0..64{for x in 0..64{
        let overlay=skin.get_pixel(40+x/8,8+y/8);
        let p=if overlay[3]>0{overlay}else{skin.get_pixel(8+x/8,8+y/8)};
        out.put_pixel(x,y,Rgba([p[2],p[1],p[0],p[3]]));
    }}
    let frames:smallvec::SmallVec<[Frame;1]>=smallvec::smallvec![Frame::new(out)];
    Arc::new(RenderImage::new(frames))
}
pub struct Character {
    skin: RgbaImage,
    username:String,
    pub head: Arc<RenderImage>,
    pub image: Arc<RenderImage>,
    angle:f32,
    drag:Option<f32>,
}
impl Character {
    pub fn new()->Self {
        let username=String::from("Player");
        let skin=fallback_skin(&username);
        let head=face_head(&skin);
        let angle=-0.22;
        let view=render(&skin,angle);
        Self{skin,username,head,image:view,angle,drag:None}
    }
    pub fn set_username(&mut self, username:&str)->Option<[Arc<RenderImage>;2]> {
        if self.username==username{return None;}
        self.username=username.to_owned();self.skin=fallback_skin(username);
        self.angle=-0.22;
        let old_head=std::mem::replace(&mut self.head,face_head(&self.skin));
        let old_model=std::mem::replace(&mut self.image,render(&self.skin,self.angle));
        Some([old_head,old_model])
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
        self.angle=-0.22;self.drag=None;
        std::mem::replace(&mut self.image,render(&self.skin,self.angle))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn palette_matches_rc8_alex(){
        let a=fallback_skin("Alex");
        assert_eq!(a.get_pixel(8,8).0,[0x85,0x3b,0x21,255]);
        assert_eq!(a.get_pixel(18,25).0,[0x82,0xad,0x72,255]);
        assert_eq!(a.get_pixel(63,63).0,[0,0,0,0]);
        assert_eq!(a,fallback_skin("aLeX"));
    }
    #[test]fn native_character_is_visible(){
        let c=Character::new();
        let data=c.image.as_bytes(0).unwrap();
        let nonzero=data.chunks_exact(4).filter(|p|p[3]>0).count();
        assert!(nonzero>W as usize*H as usize/6);
        assert!(nonzero<W as usize*H as usize*3/4);
    }
}
