//! Native perspective 3D Minecraft character renderer ported from RC8:
//! - Independent **Home** character (always fixed front-3/4 view, breathing/glance only)
//! - Independent **Studio** character (smooth drag-rotate, wave, flip, cape view)
//! - Tight flush shoulder/hip/neck joints matching real Minecraft geometry
//! - Native-resolution Home, half-resolution Studio drag and 2× supersampled Studio idle
//! - Zero WebGL/WebView dependencies.
use gpui::RenderImage;
use image::{Frame, Rgba, RgbaImage};
use std::sync::Arc;
use std::time::Instant;

pub const CHAR_W: u32 = 540;
pub const CHAR_H: u32 = 690;
const SS: u32 = 2;
const SW: u32 = CHAR_W * SS;
const SH: u32 = CHAR_H * SS;

pub const PORTRAIT_W: u32 = 120;
pub const PORTRAIT_H: u32 = 174;

pub const HOME_FACING: f32 = -std::f32::consts::FRAC_PI_6; // -30°
pub const HOME_FOOT_YAW: f32 = std::f32::consts::FRAC_PI_8; // ±22.5° per leg = 45° total V-stance
const IDLE_AMPLITUDE: f32 = 1.05;

#[inline]
fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp01((x - edge0) / (edge1 - edge0));
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn ease(v: f32) -> f32 {
    let x = clamp01(v);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

const BREATHS: &[[f32; 5]] = &[
    [1.64, 0.16, 2.35, 0.28, 0.32],
    [1.72, 0.12, 2.41, 0.32, 0.34],
    [1.58, 0.15, 2.26, 0.27, 0.30],
    [1.83, 0.18, 2.52, 0.31, 0.37],
    [1.68, 0.12, 2.30, 0.38, 0.31],
    [1.74, 0.17, 2.44, 0.24, 0.35],
    [1.61, 0.14, 2.28, 0.34, 0.30],
    [1.86, 0.16, 2.52, 0.33, 0.36],
];

const HOME_LOOKS: &[[f32; 6]] = &[
    [12.8, 0.98, 1.9, 1.35, -0.24, 0.018],
    [33.6, 1.15, 2.2, 1.48, 0.29, -0.028],
    [57.4, 0.94, 1.45, 1.36, -0.18, 0.05],
    [81.3, 1.22, 2.05, 1.55, 0.23, 0.014],
    [103.2, 1.06, 1.72, 1.4, -0.27, -0.022],
];

pub fn home_breath(time: f32) -> f32 {
    let period: f32 = BREATHS.iter().map(|b| b[0] + b[1] + b[2] + b[3]).sum();
    let mut local = time.rem_euclid(period);
    for b in BREATHS {
        let len = b[0] + b[1] + b[2] + b[3];
        if local >= len {
            local -= len;
            continue;
        }
        if local < b[0] {
            return b[4] * ease(local / b[0]);
        }
        if local < b[0] + b[1] {
            return b[4];
        }
        if local < b[0] + b[1] + b[2] {
            return b[4] * (1.0 - ease((local - b[0] - b[1]) / b[2]));
        }
        return 0.0;
    }
    0.0
}

fn home_look(time: f32) -> (f32, f32) {
    let t = time.rem_euclid(119.0);
    for l in HOME_LOOKS {
        let elapsed = t - l[0];
        if elapsed < 0.0 || elapsed >= l[1] + l[2] + l[3] {
            continue;
        }
        let amount = if elapsed < l[1] {
            ease(elapsed / l[1])
        } else if elapsed < l[1] + l[2] {
            1.0
        } else {
            1.0 - ease((elapsed - l[1] - l[2]) / l[3])
        };
        return (l[4] * amount, l[5] * amount);
    }
    (0.0, 0.0)
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub chest: f32,
    pub depth: f32,
    pub foot_yaw: f32,
    pub head_x: f32,
    pub head_y: f32,
    pub head_z: f32,
    pub body_x: f32,
    pub body_y: f32,
    pub body_z: f32,
    pub left_arm_x: f32,
    pub left_arm_z: f32,
    pub right_arm_x: f32,
    pub right_arm_z: f32,
    pub left_leg_x: f32,
    pub right_leg_x: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            chest: 0.0,
            depth: 0.0,
            foot_yaw: 0.0,
            head_x: 0.0,
            head_y: 0.0,
            head_z: 0.0,
            body_x: 0.0,
            body_y: 0.0,
            body_z: 0.0,
            left_arm_x: 0.0,
            left_arm_z: 0.04,
            right_arm_x: 0.0,
            right_arm_z: -0.04,
            left_leg_x: 0.0,
            right_leg_x: 0.0,
        }
    }
}

pub fn sample_home_idle(time: f32, gesture_elapsed: Option<f32>) -> Pose {
    let breath = home_breath(time) * IDLE_AMPLITUDE;
    let shoulder = home_breath(time - 0.16) * IDLE_AMPLITUDE;
    let neck = home_breath(time - 0.1) * IDLE_AMPLITUDE;
    let (look_yaw, look_pitch) = home_look(time);

    let mut p = Pose {
        chest: breath * 0.65,
        depth: breath * 0.08,
        body_x: 0.008 - breath * 0.025,
        head_x: 0.02 - neck * 0.035 + look_pitch * IDLE_AMPLITUDE,
        head_y: 0.14 + look_yaw * IDLE_AMPLITUDE,
        head_z: -0.012 - look_yaw * 0.04 * IDLE_AMPLITUDE,
        left_arm_x: 0.026 - shoulder * 0.055,
        right_arm_x: -0.038 - shoulder * 0.058,
        left_arm_z: 0.042 + shoulder * 0.04,
        right_arm_z: -0.048 - shoulder * 0.042,
        foot_yaw: HOME_FOOT_YAW,
        ..Pose::default()
    };
    if let Some(ge) = gesture_elapsed
        && (0.0..1.7).contains(&ge)
    {
        let env = (std::f32::consts::PI * clamp01(ge / 1.7)).sin();
        p.right_arm_x = -2.3 * env;
        p.right_arm_z = -0.2 - (ge * 12.0).sin() * 0.22 * env;
        p.body_y = -0.035 * env;
        p.head_y *= 0.4;
    }
    p
}

#[derive(Clone, Copy)]
struct Vec3(f32, f32, f32);

impl Vec3 {
    #[inline]
    fn add(self, o: Self) -> Self {
        Self(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
    #[inline]
    fn dot(self, o: Self) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    #[inline]
    fn norm(self) -> Self {
        let l = (self.0 * self.0 + self.1 * self.1 + self.2 * self.2).sqrt().max(1e-6);
        Self(self.0 / l, self.1 / l, self.2 / l)
    }
    #[inline]
    fn rot_x(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self(self.0, self.1 * c - self.2 * s, self.1 * s + self.2 * c)
    }
    #[inline]
    fn rot_y(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self(self.0 * c + self.2 * s, self.1, -self.0 * s + self.2 * c)
    }
    #[inline]
    fn rot_z(self, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self(self.0 * c - self.1 * s, self.0 * s + self.1 * c, self.2)
    }
    #[inline]
    fn rot_xyz(self, rx: f32, ry: f32, rz: f32) -> Self {
        self.rot_z(rz).rot_y(ry).rot_x(rx)
    }
}

#[inline]
fn contact_occlusion(p: Vec3, n: Vec3, part: u8, arm_w: f32) -> f32 {
    let mut ao = 0.0_f32;
    match part {
        0 => {
            ao = (-n.1).max(0.0) * 0.24;
            ao += (1.0 - smoothstep(-4.0, -2.0, p.1)) * (1.0 - n.1.abs()) * 0.045;
        }
        1 => {
            let neck = smoothstep(3.0, 6.0, p.1) * (1.0 - 0.35 * smoothstep(2.4, 4.3, p.0.abs()));
            let side = smoothstep(2.4, 4.2, p.0.abs()) * (1.0 - smoothstep(0.0, 1.0, n.1));
            ao = (neck * 0.20).max(side * 0.13);
            ao = ao.max((-n.1).max(0.0) * 0.11);
        }
        2 | 3 => {
            let ux = p.0 / arm_w;
            let uy = p.1 / 12.0;
            let inward = if part == 2 { (-n.0).max(0.0) } else { n.0.max(0.0) };
            let inner_edge = if part == 2 { -ux } else { ux };
            let shoulder = smoothstep(0.18, 0.5, uy);
            let side = smoothstep(0.18, 0.5, inner_edge) * (1.0 - smoothstep(-0.5, -0.12, -uy));
            ao = (inward * 0.19 * (0.35 + 0.65 * shoulder)).max(shoulder * 0.12);
            ao = ao.max(side * 0.10);
        }
        4 | 5 => {
            let inward = if part == 4 { (-n.0).max(0.0) } else { n.0.max(0.0) };
            ao = (smoothstep(3.0, 6.0, p.1) * 0.14)
                .max(inward * 0.14 * smoothstep(-4.0, 3.0, p.1));
        }
        _ => {}
    }
    1.0 - clamp01(ao).min(0.28)
}

#[derive(Clone, Copy)]
struct Vert {
    sx: f32,
    sy: f32,
    inv_z: f32,
    u_iz: f32,
    v_iz: f32,
    lx_iz: f32,
    ly_iz: f32,
    lz_iz: f32,
}

#[derive(Clone)]
pub struct Scratch {
    rgba: Vec<f32>,
    zbuf: Vec<f32>,
    width: u32,
    height: u32,
}

impl Scratch {
    pub fn new(width: u32, height: u32) -> Self {
        let len = (width * height) as usize;
        Self {
            rgba: vec![0.0; len * 4],
            zbuf: vec![f32::NEG_INFINITY; len],
            width,
            height,
        }
    }

    fn clear(&mut self) {
        self.rgba.fill(0.0);
        self.zbuf.fill(f32::NEG_INFINITY);
    }

    fn to_bgra(&self, out_w: u32, out_h: u32) -> RgbaImage {
        let mut out = RgbaImage::new(out_w, out_h);
        if self.width == out_w && self.height == out_h {
            // Direct BGRA conversion for Home and Studio drag.
            for oy in 0..out_h {
                let row = oy as usize * out_w as usize;
                for ox in 0..out_w {
                    let idx = (row + ox as usize) * 4;
                    let a = self.rgba[idx + 3];
                    if a > 1e-4 {
                        let rr = (self.rgba[idx] * 255.0).round().clamp(0.0, 255.0) as u8;
                        let gg = (self.rgba[idx + 1] * 255.0).round().clamp(0.0, 255.0) as u8;
                        let bb = (self.rgba[idx + 2] * 255.0).round().clamp(0.0, 255.0) as u8;
                        let aa = (a * 255.0).round().clamp(0.0, 255.0) as u8;
                        out.put_pixel(ox, oy, Rgba([bb, gg, rr, aa]));
                    }
                }
            }
            return out;
        }
        let sw = self.width as usize;
        for oy in 0..out_h {
            for ox in 0..out_w {
                let mut r = 0.0_f32;
                let mut g = 0.0_f32;
                let mut b = 0.0_f32;
                let mut a = 0.0_f32;
                for dy in 0..2 {
                    for dx in 0..2 {
                        let idx = ((oy * 2 + dy) as usize * sw + (ox * 2 + dx) as usize) * 4;
                        let sa = self.rgba[idx + 3];
                        r += self.rgba[idx] * sa;
                        g += self.rgba[idx + 1] * sa;
                        b += self.rgba[idx + 2] * sa;
                        a += sa;
                    }
                }
                if a > 1e-4 {
                    let inv = 1.0 / a;
                    let alpha = (a * 0.25).clamp(0.0, 1.0);
                    let rr = (r * inv * 255.0).round().clamp(0.0, 255.0) as u8;
                    let gg = (g * inv * 255.0).round().clamp(0.0, 255.0) as u8;
                    let bb = (b * inv * 255.0).round().clamp(0.0, 255.0) as u8;
                    let aa = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
                    out.put_pixel(ox, oy, Rgba([bb, gg, rr, aa]));
                }
            }
        }
        out
    }
}

struct Camera {
    yaw: f32,
    pitch: f32,
    cam_z: f32,
    focal: f32,
    cx: f32,
    cy: f32,
}

impl Camera {
    #[inline]
    fn project(&self, world: Vec3, u: f32, v: f32, local: Vec3) -> Option<Vert> {
        let r = world.rot_y(self.yaw).rot_x(self.pitch);
        let vz = self.cam_z - r.2;
        if vz <= 1.0 {
            return None;
        }
        let inv_z = 1.0 / vz;
        Some(Vert {
            sx: self.cx + r.0 * self.focal * inv_z,
            sy: self.cy - r.1 * self.focal * inv_z,
            inv_z,
            u_iz: u * inv_z,
            v_iz: v * inv_z,
            lx_iz: local.0 * inv_z,
            ly_iz: local.1 * inv_z,
            lz_iz: local.2 * inv_z,
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tri(
    scratch: &mut Scratch,
    tex: &RgbaImage,
    a: Vert,
    b: Vert,
    c: Vert,
    wn: Vec3,
    ln: Vec3,
    part: u8,
    arm_w: f32,
    outer: bool,
    uv_bounds: (f32, f32, f32, f32),
) {
    let area = (b.sx - a.sx) * (c.sy - a.sy) - (b.sy - a.sy) * (c.sx - a.sx);
    if area.abs() < 0.05 {
        return;
    }
    let w = scratch.width as i32;
    let h = scratch.height as i32;
    let min_x = a.sx.min(b.sx).min(c.sx).floor().max(0.0) as i32;
    let max_x = a.sx.max(b.sx).max(c.sx).ceil().min((w - 1) as f32) as i32;
    let min_y = a.sy.min(b.sy).min(c.sy).floor().max(0.0) as i32;
    let max_y = a.sy.max(b.sy).max(c.sy).ceil().min((h - 1) as f32) as i32;
    if max_x < min_x || max_y < min_y {
        return;
    }

    let tw_i = tex.width() as i32;
    let th_i = tex.height() as i32;
    let tex_scale_x = tex.width() as f32 / 64.0;
    let tex_scale_y = if tex.height() * 2 == tex.width() {
        tex.height() as f32 / 32.0
    } else {
        tex.height() as f32 / 64.0
    };
    let (fu_min, fv_min, fu_max, fv_max) = uv_bounds;
    let min_tx = (fu_min * tex_scale_x).floor() as i32;
    let max_tx = ((fu_max * tex_scale_x).ceil() as i32 - 1).max(min_tx);
    let min_ty = (fv_min * tex_scale_y).floor() as i32;
    let max_ty = ((fv_max * tex_scale_y).ceil() as i32 - 1).max(min_ty);
    let tx_lo = min_tx.clamp(0, tw_i - 1);
    let tx_hi = max_tx.clamp(tx_lo, tw_i - 1);
    let ty_lo = min_ty.clamp(0, th_i - 1);
    let ty_hi = max_ty.clamp(ty_lo, th_i - 1);
    let inv_area = 1.0 / area;

    let key_dir = Vec3(-0.36, 0.55, 0.75).norm();
    let face_dir = Vec3(-0.45, 0.80, 0.55).norm();
    let wn_n = wn.norm();
    let ndl = wn_n.dot(key_dir).max(0.0);
    let shade = (0.74 + ndl * 0.30) * (1.0 + 0.085 * ln.dot(face_dir));
    let rim_t = 1.0 - wn_n.2.clamp(0.0, 1.0);
    let rim = rim_t * rim_t * rim_t;
    let sw = scratch.width as usize;

    for py in min_y..=max_y {
        let fy = py as f32 + 0.5;
        let row = py as usize * sw;
        for px_i in min_x..=max_x {
            let fx = px_i as f32 + 0.5;
            let wa = ((b.sx - fx) * (c.sy - fy) - (b.sy - fy) * (c.sx - fx)) * inv_area;
            let wb = ((c.sx - fx) * (a.sy - fy) - (c.sy - fy) * (a.sx - fx)) * inv_area;
            let wc = 1.0 - wa - wb;
            let eps = if outer { -1e-4 } else { -1e-3 };
            if wa < eps || wb < eps || wc < eps {
                continue;
            }
            let iz = a.inv_z * wa + b.inv_z * wb + c.inv_z * wc;
            let zidx = row + px_i as usize;
            if iz <= scratch.zbuf[zidx] {
                continue;
            }
            let inv_iz = 1.0 / iz;
            let u = (a.u_iz * wa + b.u_iz * wb + c.u_iz * wc) * inv_iz;
            let v = (a.v_iz * wa + b.v_iz * wb + c.v_iz * wc) * inv_iz;
            let tx = ((u * tex_scale_x).floor() as i32).clamp(tx_lo, tx_hi) as u32;
            let ty = ((v * tex_scale_y).floor() as i32).clamp(ty_lo, ty_hi) as u32;
            let src = tex.get_pixel(tx, ty).0;
            if src[3] < 16 {
                continue;
            }
            let sa = src[3] as f32 * (1.0 / 255.0);
            if outer && sa < 0.08 {
                continue;
            }

            let lx = (a.lx_iz * wa + b.lx_iz * wb + c.lx_iz * wc) * inv_iz;
            let ly = (a.ly_iz * wa + b.ly_iz * wb + c.ly_iz * wc) * inv_iz;
            let lz = (a.lz_iz * wa + b.lz_iz * wb + c.lz_iz * wc) * inv_iz;
            let ao_shade = shade * contact_occlusion(Vec3(lx, ly, lz), ln, part, arm_w) * (1.0 / 255.0);

            let mut r = src[0] as f32 * ao_shade;
            let mut g = src[1] as f32 * ao_shade;
            let mut b_ch = src[2] as f32 * ao_shade;

            r += (r * 0.08 + 0.028) * rim;
            g += (g * 0.08 + 0.035) * rim;
            b_ch += (b_ch * 0.08 + 0.048) * rim;

            let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b_ch;
            let lift = 1.0 - smoothstep(0.015, 0.27, luma);
            r = (r + 0.026 * lift).clamp(0.0, 1.0);
            g = (g + 0.030 * lift).clamp(0.0, 1.0);
            b_ch = (b_ch + 0.038 * lift).clamp(0.0, 1.0);

            let pidx = zidx * 4;
            if sa >= 0.99 || !outer {
                scratch.rgba[pidx] = r;
                scratch.rgba[pidx + 1] = g;
                scratch.rgba[pidx + 2] = b_ch;
                scratch.rgba[pidx + 3] = sa;
                scratch.zbuf[zidx] = iz;
            } else {
                let da = scratch.rgba[pidx + 3];
                let out_a = sa + da * (1.0 - sa);
                if out_a > 1e-4 {
                    let inv_out = 1.0 / out_a;
                    let keep = da * (1.0 - sa);
                    scratch.rgba[pidx] = (r * sa + scratch.rgba[pidx] * keep) * inv_out;
                    scratch.rgba[pidx + 1] = (g * sa + scratch.rgba[pidx + 1] * keep) * inv_out;
                    scratch.rgba[pidx + 2] = (b_ch * sa + scratch.rgba[pidx + 2] * keep) * inv_out;
                    scratch.rgba[pidx + 3] = out_a;
                }
            }
        }
    }
}

struct BoxPart<'a> {
    dims: Vec3,
    box_offset: Vec3,
    pivot: Vec3,
    rot: (f32, f32, f32),
    scale: Vec3,
    uv: (f32, f32),
    inflate: f32,
    part_id: u8,
    arm_w: f32,
    mirror_u: bool,
    outer: bool,
    tex: &'a RgbaImage,
}

fn draw_box(scratch: &mut Scratch, cam: &Camera, bp: BoxPart<'_>) {
    let hw = bp.dims.0 * 0.5 + bp.inflate;
    let hh = bp.dims.1 * 0.5 + bp.inflate;
    let hd = bp.dims.2 * 0.5 + bp.inflate;
    let (w, h, d) = (bp.dims.0, bp.dims.1, bp.dims.2);
    let (u, v) = bp.uv;

    let faces: [([Vec3; 4], [f32; 4], Vec3); 6] = [
        (
            [Vec3(-hw, hh, hd), Vec3(hw, hh, hd), Vec3(hw, -hh, hd), Vec3(-hw, -hh, hd)],
            [u + d, v + d, w, h],
            Vec3(0.0, 0.0, 1.0),
        ),
        (
            [Vec3(hw, hh, -hd), Vec3(-hw, hh, -hd), Vec3(-hw, -hh, -hd), Vec3(hw, -hh, -hd)],
            [u + 2.0 * d + w, v + d, w, h],
            Vec3(0.0, 0.0, -1.0),
        ),
        (
            [Vec3(-hw, hh, -hd), Vec3(-hw, hh, hd), Vec3(-hw, -hh, hd), Vec3(-hw, -hh, -hd)],
            [u, v + d, d, h],
            Vec3(-1.0, 0.0, 0.0),
        ),
        (
            [Vec3(hw, hh, hd), Vec3(hw, hh, -hd), Vec3(hw, -hh, -hd), Vec3(hw, -hh, hd)],
            [u + d + w, v + d, d, h],
            Vec3(1.0, 0.0, 0.0),
        ),
        (
            [Vec3(-hw, hh, -hd), Vec3(hw, hh, -hd), Vec3(hw, hh, hd), Vec3(-hw, hh, hd)],
            [u + d, v, w, d],
            Vec3(0.0, 1.0, 0.0),
        ),
        (
            [Vec3(-hw, -hh, hd), Vec3(hw, -hh, hd), Vec3(hw, -hh, -hd), Vec3(-hw, -hh, -hd)],
            [u + d + w, v, w, d],
            Vec3(0.0, -1.0, 0.0),
        ),
    ];

    for (corners, uv_rect, ln) in faces {
        let [fu, fv, fw, fh] = uv_rect;
        // Most overlay faces are empty. A scan of at most 96 atlas texels
        // avoids projecting and shading thousands of transparent fragments.
        if bp.outer && bp.tex.width() == 64 {
            let painted = (fv as u32..(fv + fh) as u32).any(|y| {
                (fu as u32..(fu + fw) as u32).any(|x| bp.tex.get_pixel(x, y)[3] >= 21)
            });
            if !painted {
                continue;
            }
        }
        let wn = ln
            .rot_xyz(bp.rot.0, bp.rot.1, bp.rot.2)
            .rot_y(cam.yaw)
            .rot_x(cam.pitch);
        let (u0, u1) = if bp.mirror_u { (fu + fw, fu) } else { (fu, fu + fw) };
        let uvs = [(u0, fv), (u1, fv), (u1, fv + fh), (u0, fv + fh)];
        let mut verts = [None; 4];
        for (i, c) in corners.iter().enumerate() {
            let scaled = Vec3(
                (c.0 + bp.box_offset.0) * bp.scale.0,
                (c.1 + bp.box_offset.1) * bp.scale.1,
                (c.2 + bp.box_offset.2) * bp.scale.2,
            );
            let world = scaled.rot_xyz(bp.rot.0, bp.rot.1, bp.rot.2).add(bp.pivot);
            verts[i] = cam.project(world, uvs[i].0, uvs[i].1, *c);
        }
        if let [Some(v0), Some(v1), Some(v2), Some(v3)] = verts {
            // All six faces wind clockwise on screen. In perspective, the camera
            // can see under the chin even when its normal points away from the
            // view axis. Test the projected winding, not the normal's Z component.
            // Overlays remain double-sided so transparent clothing still works.
            let area = (v1.sx - v0.sx) * (v2.sy - v0.sy)
                - (v1.sy - v0.sy) * (v2.sx - v0.sx);
            if !bp.outer && area <= 0.0 {
                continue;
            }
            let uv_bounds = (fu, fv, fu + fw, fv + fh);
            draw_tri(scratch, bp.tex, v0, v1, v2, wn, ln, bp.part_id, bp.arm_w, bp.outer, uv_bounds);
            draw_tri(scratch, bp.tex, v0, v2, v3, wn, ln, bp.part_id, bp.arm_w, bp.outer, uv_bounds);
        }
    }
}

fn draw_cape(scratch: &mut Scratch, cam: &Camera, cape: &RgbaImage, p: &Pose) {
    let top_x = -12.0 * p.body_z;
    let top_z = 12.0 * p.body_x;
    let pivot = Vec3(top_x, 7.92 + p.chest, -2.0 + top_z);
    // The standard 10×16×1 block net places the exterior at (1,1), the
    // lining at (12,1), the sides at x=0/11 and the hems on row 0. Turn the
    // block around its local Y axis before applying the torso rotation so the
    // exterior faces the back without mirroring the art or moving the hinge.
    draw_box(
        scratch,
        cam,
        BoxPart {
            dims: Vec3(10.0, 16.0, 1.0),
            box_offset: Vec3(0.0, -8.0, 0.5),
            pivot,
            rot: (0.14 + p.body_x, p.body_y + std::f32::consts::PI, -p.body_z),
            scale: Vec3(1.0, 1.0, 1.0),
            uv: (0.0, 0.0),
            inflate: 0.0,
            part_id: 6,
            arm_w: 4.0,
            mirror_u: false,
            outer: false,
            tex: cape,
        },
    );
}

pub fn render_model_pixels(
    scratch: &mut Scratch,
    skin: &RgbaImage,
    cape: Option<&RgbaImage>,
    slim: bool,
    yaw_offset: f32,
    pose: &Pose,
) -> RgbaImage {
    scratch.clear();
    let legacy = skin.height() * 2 == skin.width();
    let arm_w = if slim && !legacy { 3.0 } else { 4.0 };
    let cam = Camera {
        yaw: HOME_FACING + yaw_offset,
        pitch: 0.065,
        cam_z: 62.0,
        focal: scratch.height as f32 * 1.56,
        cx: scratch.width as f32 * 0.5,
        cy: scratch.height as f32 * 0.5,
    };

    // Tight flush joints matching Minecraft proportions with zero visible gaps at shoulders/hips/neck.
    let top_x = -12.0 * pose.body_z;
    let top_z = 12.0 * pose.body_x;
    let dx_s = 3.94 * pose.body_y.cos();
    let dz_s = 3.94 * pose.body_y.sin();

    let draw_part = |s: &mut Scratch,
                     dims: Vec3,
                     box_offset: Vec3,
                     pivot: Vec3,
                     rot: (f32, f32, f32),
                     scale: Vec3,
                     uv_in: (f32, f32),
                     uv_out: Option<(f32, f32)>,
                     inflate: f32,
                     part_id: u8,
                     mirror_in: bool| {
        draw_box(
            s,
            &cam,
            BoxPart {
                dims,
                box_offset,
                pivot,
                rot,
                scale,
                uv: uv_in,
                inflate: 0.0,
                part_id,
                arm_w,
                mirror_u: mirror_in,
                outer: false,
                tex: skin,
            },
        );
        if let Some(out) = uv_out {
            draw_box(
                s,
                &cam,
                BoxPart {
                    dims,
                    box_offset,
                    pivot,
                    rot,
                    scale,
                    uv: out,
                    inflate,
                    part_id,
                    arm_w,
                    mirror_u: false,
                    outer: true,
                    tex: skin,
                },
            );
        }
    };

    // 0: Head (8x8x8), overlapping torso top at y=+8 by 0.06
    draw_part(
        scratch,
        Vec3(8.0, 8.0, 8.0),
        Vec3(0.0, 4.0, 0.0),
        Vec3(top_x, 7.94 + pose.chest, top_z),
        (pose.head_x, pose.head_y, pose.head_z),
        Vec3(1.0, 1.0, 1.0),
        (0.0, 0.0),
        Some((32.0, 0.0)),
        0.5,
        0,
        false,
    );
    // 1: Body (8x12x4)
    draw_part(
        scratch,
        Vec3(8.0, 12.0, 4.0),
        Vec3(0.0, 0.0, 0.0),
        Vec3(top_x * 0.5, 2.0 + pose.chest * 0.5, top_z * 0.5),
        (pose.body_x, pose.body_y, pose.body_z),
        Vec3(1.0, 1.0 + pose.chest / 12.0, 1.0 + pose.depth),
        (16.0, 16.0),
        if legacy { None } else { Some((16.0, 32.0)) },
        0.25,
        1,
        false,
    );
    // 2: Character's Right Arm (viewer's left, -X) pivoted at inner shoulder crease
    draw_part(
        scratch,
        Vec3(arm_w, 12.0, 4.0),
        Vec3(-arm_w * 0.5, -5.92, 0.0),
        Vec3(top_x - dx_s, 7.92 + pose.chest - 4.0 * pose.body_z, top_z + dz_s),
        (pose.right_arm_x, pose.body_y, pose.right_arm_z),
        Vec3(1.0, 1.0, 1.0),
        (40.0, 16.0),
        if legacy { None } else { Some((40.0, 32.0)) },
        0.25,
        2,
        false,
    );
    // 3: Character's Left Arm (viewer's right, +X) pivoted at inner shoulder crease
    draw_part(
        scratch,
        Vec3(arm_w, 12.0, 4.0),
        Vec3(arm_w * 0.5, -5.92, 0.0),
        Vec3(top_x + dx_s, 7.92 + pose.chest + 4.0 * pose.body_z, top_z - dz_s),
        (pose.left_arm_x, pose.body_y, pose.left_arm_z),
        Vec3(1.0, 1.0, 1.0),
        if legacy { (40.0, 16.0) } else { (32.0, 48.0) },
        if legacy { None } else { Some((48.0, 48.0)) },
        0.25,
        3,
        legacy,
    );
    // 4: Character's Right Leg (viewer's left, -X) flush under torso hip
    draw_part(
        scratch,
        Vec3(4.0, 12.0, 4.0),
        Vec3(0.0, -6.0, 0.0),
        Vec3(-2.02, -3.92, 0.0),
        (pose.right_leg_x, -pose.foot_yaw, 0.0),
        Vec3(1.0, 1.0, 1.0),
        (0.0, 16.0),
        if legacy { None } else { Some((0.0, 32.0)) },
        0.25,
        4,
        false,
    );
    // 5: Character's Left Leg (viewer's right, +X) flush under torso hip
    draw_part(
        scratch,
        Vec3(4.0, 12.0, 4.0),
        Vec3(0.0, -6.0, 0.0),
        Vec3(2.02, -3.92, 0.0),
        (pose.left_leg_x, pose.foot_yaw, 0.0),
        Vec3(1.0, 1.0, 1.0),
        if legacy { (0.0, 16.0) } else { (16.0, 48.0) },
        if legacy { None } else { Some((0.0, 48.0)) },
        0.25,
        5,
        legacy,
    );
    if let Some(cape_tex) = cape {
        draw_cape(scratch, &cam, cape_tex, pose);
    }

    if scratch.width == SW {
        scratch.to_bgra(CHAR_W, CHAR_H)
    } else {
        scratch.to_bgra(scratch.width, scratch.height)
    }
}

fn to_render_image(img: RgbaImage) -> Arc<RenderImage> {
    let frames: smallvec::SmallVec<[Frame; 1]> = smallvec::smallvec![Frame::new(img)];
    Arc::new(RenderImage::new(frames))
}

fn render_portrait(skin: &RgbaImage, slim: bool) -> Arc<RenderImage> {
    let mut scratch = Scratch::new(PORTRAIT_W * 2, PORTRAIT_H * 2);
    let legacy = skin.height() * 2 == skin.width();
    let arm_w = if slim && !legacy { 3.0 } else { 4.0 };
    let cam = Camera {
        yaw: -0.40,
        pitch: 0.14,
        cam_z: 66.0,
        focal: scratch.height as f32 * 1.62,
        cx: scratch.width as f32 * 0.5,
        cy: scratch.height as f32 * 0.5,
    };
    let draw = |s: &mut Scratch,
                dims: Vec3,
                off: Vec3,
                piv: Vec3,
                rot: (f32, f32, f32),
                uv: (f32, f32),
                out: Option<(f32, f32)>,
                inf: f32,
                id: u8,
                mirror: bool| {
        draw_box(
            s,
            &cam,
            BoxPart {
                dims,
                box_offset: off,
                pivot: piv,
                rot,
                scale: Vec3(1.0, 1.0, 1.0),
                uv,
                inflate: 0.0,
                part_id: id,
                arm_w,
                mirror_u: mirror,
                outer: false,
                tex: skin,
            },
        );
        if let Some(uv_out) = out {
            draw_box(
                s,
                &cam,
                BoxPart {
                    dims,
                    box_offset: off,
                    pivot: piv,
                    rot,
                    scale: Vec3(1.0, 1.0, 1.0),
                    uv: uv_out,
                    inflate: inf,
                    part_id: id,
                    arm_w,
                    mirror_u: false,
                    outer: true,
                    tex: skin,
                },
            );
        }
    };
    draw(&mut scratch, Vec3(8., 8., 8.), Vec3(0., 4., 0.), Vec3(0., 7.94, 0.), (0., 0.1, 0.), (0., 0.), Some((32., 0.)), 0.5, 0, false);
    draw(&mut scratch, Vec3(8., 12., 4.), Vec3(0., 0., 0.), Vec3(0., 2., 0.), (0., 0., 0.), (16., 16.), if legacy { None } else { Some((16., 32.)) }, 0.25, 1, false);
    draw(&mut scratch, Vec3(arm_w, 12., 4.), Vec3(-arm_w * 0.5, -5.92, 0.), Vec3(-3.94, 7.92, 0.), (0., 0., -0.045), (40., 16.), if legacy { None } else { Some((40., 32.)) }, 0.25, 2, false);
    draw(&mut scratch, Vec3(arm_w, 12., 4.), Vec3(arm_w * 0.5, -5.92, 0.), Vec3(3.94, 7.92, 0.), (0., 0., 0.045), if legacy { (40., 16.) } else { (32., 48.) }, if legacy { None } else { Some((48., 48.)) }, 0.25, 3, legacy);
    draw(&mut scratch, Vec3(4., 12., 4.), Vec3(0., -6., 0.), Vec3(-2.02, -3.92, 0.), (0., -0.08, 0.), (0., 16.), if legacy { None } else { Some((0., 32.)) }, 0.25, 4, false);
    draw(&mut scratch, Vec3(4., 12., 4.), Vec3(0., -6., 0.), Vec3(2.02, -3.92, 0.), (0., 0.08, 0.), if legacy { (0., 16.) } else { (16., 48.) }, if legacy { None } else { Some((0., 48.)) }, 0.25, 5, legacy);
    to_render_image(scratch.to_bgra(PORTRAIT_W, PORTRAIT_H))
}

pub fn fallback_skin(username: &str) -> RgbaImage {
    let id = username
        .to_lowercase()
        .encode_utf16()
        .fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32)) as usize
        % 4;
    let palettes = [
        [0xf1bb92, 0x4c302a, 0x794738, 0x244860, 0x74c8c6, 0xeff6ed],
        [0xbe805a, 0x281d26, 0x513546, 0x492e56, 0xc77376, 0xffe4c3],
        [0xf3c29e, 0x853b21, 0xcc7034, 0x254941, 0x82ad72, 0xffeeca],
        [0x92583e, 0x251a16, 0x472f27, 0x253353, 0x6781cb, 0xf5c66e],
    ];
    let [skin, hair, fringe, coat, trim, light] = palettes[id];
    let mut atlas = RgbaImage::new(64, 64);
    let mut rect = |x: u32, y: u32, w: u32, h: u32, c: u32| {
        let color = Rgba([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
        for v in y..y + h {
            for u in x..x + w {
                atlas.put_pixel(u, v, color);
            }
        }
    };
    rect(0, 0, 32, 16, hair);
    rect(0, 12, 24, 4, skin);
    rect(8, 10, 8, 6, skin);
    rect(8, 10, 2, 2, fringe);
    rect(14, 10, 2, 1, hair);
    for x in [9, 13] {
        rect(x, 12, 2, 1, 0xfff8f3);
        rect(if x == 9 { 10 } else { 13 }, 12, 1, 1, 0x203444);
    }
    rect(11, 14, 2, 1, 0x7f4339);
    rect(32, 8, 32, 2, hair);
    rect(40, 9, 4, 1, fringe);
    rect(40, 10, 1, 2, hair);
    rect(43, 10, 2, 1, hair);
    rect(46, 9, 2, 2, fringe);
    rect(16, 16, 24, 16, coat);
    rect(16, 23, 24, 3, trim);
    rect(16, 26, 24, 1, light);
    rect(22, 20, 4, 1, skin);
    rect(23, 21, 2, 1, skin);
    rect(21, 36, 1, 4, light);
    rect(26, 36, 1, 5, light);
    rect(32, 36, 8, 4, coat);
    rect(33, 40, 6, 1, trim);
    for (x, y) in [(40, 16), (32, 48)] {
        rect(x, y, 16, 16, coat);
        rect(x, y + 7, 16, 3, trim);
        rect(x, y + 10, 16, 1, light);
        rect(x, y + 14, 16, 2, skin);
        rect(x + 8, y, 4, 4, skin);
    }
    for (x, y) in [(0, 16), (16, 48)] {
        rect(x, y, 16, 16, 0x273044);
        rect(x + 4, y + 4, 1, 10, 0x343f54);
        rect(x, y + 13, 16, 2, coat);
        rect(x, y + 15, 16, 1, light);
        rect(x + 8, y, 4, 4, light);
    }
    atlas
}

fn face_head(skin: &RgbaImage) -> Arc<RenderImage> {
    let mut out = RgbaImage::new(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let overlay = skin.get_pixel(40 + x / 8, 8 + y / 8);
            let p = if overlay[3] > 0 {
                overlay
            } else {
                skin.get_pixel(8 + x / 8, 8 + y / 8)
            };
            out.put_pixel(x, y, Rgba([p[2], p[1], p[0], p[3]]));
        }
    }
    to_render_image(out)
}

pub fn decode_skin_png(bytes: &[u8]) -> Result<RgbaImage, String> {
    if bytes.len() > 1024 * 1024 {
        return Err("La skin supera 1 MB".into());
    }
    let mut img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|_| "El archivo no es un PNG válido".to_string())?
        .to_rgba8();
    if img.width() != 64 || (img.height() != 64 && img.height() != 32) {
        return Err("Elige una skin PNG de 64 × 64 o 64 × 32.".into());
    }
    // Some skins omit the underside entirely. Continue the lowest face
    // texels there, preserving any individually painted chin pixels.
    for x in 0..8 {
        let edge = *img.get_pixel(8 + x, 15);
        for y in 0..8 {
            if img.get_pixel(16 + x, y)[3] == 0 {
                img.put_pixel(16 + x, y, edge);
            }
        }
    }
    Ok(img)
}

pub fn decode_cape_png(bytes: &[u8]) -> Result<RgbaImage, String> {
    if bytes.len() > 1024 * 1024 {
        return Err("La capa supera 1 MB".into());
    }
    let mut img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|_| "La capa no es un PNG válido".to_string())?
        .to_rgba8();
    if img.width() < 64 || img.height() < 32 {
        return Err("Dimensiones de capa inválidas".into());
    }
    fill_cape_seams(&mut img);
    Ok(img)
}

// Capes with only the two large panels painted should still have thickness.
// Use neighbouring exterior texels for missing strips, respecting HD atlas scale.
fn fill_cape_seams(img: &mut RgbaImage) {
    let sx = img.width() / 64;
    let sy = if img.width() == 2 * img.height() {
        img.height() / 32
    } else {
        (img.height() / 64).max(1)
    };
    let mut extend = |x: u32, y: u32, from_x: u32, from_y: u32| {
        if img.get_pixel(x, y)[3] == 0 {
            let source = *img.get_pixel(from_x, from_y);
            img.put_pixel(x, y, source);
        }
    };
    for y in sy..17 * sy {
        for offset in 0..sx {
            extend(offset, y, sx, y);
            extend(11 * sx + offset, y, 11 * sx - 1, y);
        }
    }
    for y in 0..sy {
        for x in sx..11 * sx {
            extend(x, y, x, sy);
            extend(x + 10 * sx, y, x, 17 * sy - 1);
        }
    }
}

pub struct FrameJob {
    pub is_studio: bool,
    pub scratch: Scratch,
    pub skin: Arc<RgbaImage>,
    pub cape: Option<Arc<RgbaImage>>,
    pub slim: bool,
    pub yaw: f32,
    pub pose: Pose,
}

pub struct Character {
    skin: Arc<RgbaImage>,
    cape: Option<Arc<RgbaImage>>,
    custom_skin: bool,
    username: String,
    pub slim: bool,
    pub head: Arc<RenderImage>,
    pub portrait: Arc<RenderImage>,

    // Home character: ALWAYS fixed at HOME_FACING (never affected by Studio drag/flip/wave).
    pub home_image: Arc<RenderImage>,
    home_scratch: Option<Scratch>,
    home_old: Option<Arc<RenderImage>>,

    // Studio character: independent interactive rotation, wave, flip, fast 1x dragging.
    pub studio_image: Arc<RenderImage>,
    studio_scratch_2x: Option<Scratch>,
    studio_scratch_1x: Option<Scratch>,
    studio_old: Option<Arc<RenderImage>>,
    pub studio_angle: f32,
    pub studio_back_view: bool,
    studio_drag: Option<f32>,
    studio_dragged: bool,
    pub studio_dragging: bool,
    pub studio_dirty: bool,
    studio_gesture_start: Option<Instant>,

    start: Instant,
}

impl Character {
    pub fn new() -> Self {
        let username = String::from("Player");
        let skin = Arc::new(fallback_skin(&username));
        let head = face_head(&skin);
        let portrait = render_portrait(&skin, false);
        let pose = sample_home_idle(0.0, None);
        // Home is continuously animated. Rasterize directly into the final
        // resolution, avoiding four samples per output pixel and a resolve
        // on every frame. Studio keeps its 2× inspection path.
        let mut home_scratch = Scratch::new(CHAR_W, CHAR_H);
        let home_image = to_render_image(render_model_pixels(&mut home_scratch, &skin, None, false, 0.0, &pose));
        let mut studio_scratch_2x = Scratch::new(SW, SH);
        let studio_image = to_render_image(render_model_pixels(&mut studio_scratch_2x, &skin, None, false, 0.0, &pose));
        Self {
            skin,
            cape: None,
            custom_skin: false,
            username,
            slim: false,
            head,
            portrait,
            home_image,
            home_scratch: Some(home_scratch),
            home_old: None,
            studio_image,
            studio_scratch_2x: Some(studio_scratch_2x),
            studio_scratch_1x: Some(Scratch::new(CHAR_W / 2, CHAR_H / 2)),
            studio_old: None,
            studio_angle: 0.0,
            studio_back_view: false,
            studio_drag: None,
            studio_dragged: false,
            studio_dragging: false,
            studio_dirty: false,
            studio_gesture_start: None,
            start: Instant::now(),
        }
    }

    pub fn has_cape(&self) -> bool {
        self.cape.is_some()
    }

    pub fn set_username(&mut self, username: &str) -> Option<Vec<Arc<RenderImage>>> {
        if self.username == username {
            return None;
        }
        self.username = username.to_owned();
        if self.custom_skin {
            return None;
        }
        self.skin = Arc::new(fallback_skin(username));
        self.cape = None;
        self.rebuild_all()
    }

    pub fn set_remote_profile(
        &mut self,
        skin: RgbaImage,
        cape: Option<RgbaImage>,
        slim: bool,
    ) -> Option<Vec<Arc<RenderImage>>> {
        self.custom_skin = true;
        self.skin = Arc::new(skin);
        self.cape = cape.map(Arc::new);
        self.slim = slim;
        self.rebuild_all()
    }

    pub fn set_custom_skin(&mut self, skin: RgbaImage) -> Option<Vec<Arc<RenderImage>>> {
        self.custom_skin = true;
        self.skin = Arc::new(skin);
        self.rebuild_all()
    }

    pub fn set_slim(&mut self, slim: bool) -> Option<Vec<Arc<RenderImage>>> {
        if self.slim == slim {
            return None;
        }
        self.slim = slim;
        self.rebuild_all()
    }

    pub fn clear_custom_skin(&mut self) -> Option<Vec<Arc<RenderImage>>> {
        self.custom_skin = false;
        self.cape = None;
        self.skin = Arc::new(fallback_skin(&self.username));
        self.rebuild_all()
    }

    fn rebuild_all(&mut self) -> Option<Vec<Arc<RenderImage>>> {
        let old_head = std::mem::replace(&mut self.head, face_head(&self.skin));
        let old_portrait = std::mem::replace(&mut self.portrait, render_portrait(&self.skin, self.slim));
        let home_pose = self.home_pose();
        let mut hs = self.home_scratch.take().unwrap_or_else(|| Scratch::new(CHAR_W, CHAR_H));
        let home_img = to_render_image(render_model_pixels(&mut hs, &self.skin, self.cape.as_deref(), self.slim, 0.0, &home_pose));
        self.home_scratch = Some(hs);
        let old_home = std::mem::replace(&mut self.home_image, home_img);

        let studio_pose = self.studio_pose();
        let yaw = self.studio_yaw();
        let mut ss = self.studio_scratch_2x.take().unwrap_or_else(|| Scratch::new(SW, SH));
        let studio_img = to_render_image(render_model_pixels(&mut ss, &self.skin, self.cape.as_deref(), self.slim, yaw, &studio_pose));
        self.studio_scratch_2x = Some(ss);
        self.studio_scratch_1x.get_or_insert_with(|| Scratch::new(CHAR_W / 2, CHAR_H / 2));
        let old_studio = std::mem::replace(&mut self.studio_image, studio_img);
        self.studio_dirty = false;

        Some(vec![old_head, old_portrait, old_home, old_studio])
    }

    fn studio_yaw(&self) -> f32 {
        if self.studio_back_view {
            self.studio_angle + std::f32::consts::PI + 0.19 - HOME_FACING
        } else {
            self.studio_angle
        }
    }

    fn home_pose(&self) -> Pose {
        sample_home_idle(self.start.elapsed().as_secs_f32(), None)
    }

    fn studio_pose(&self) -> Pose {
        let t = self.start.elapsed().as_secs_f32();
        let g = self
            .studio_gesture_start
            .map(|gs| gs.elapsed().as_secs_f32())
            .filter(|&e| e < 1.7);
        sample_home_idle(t, g)
    }

    /// Checkout a single off-thread render job for Home or Studio.
    pub fn begin_frame(&mut self, is_studio: bool) -> Option<FrameJob> {
        if is_studio {
            if self.studio_old.is_some() {
                return None;
            }
            let scratch = if self.studio_dragging {
                self.studio_scratch_1x.take()?
            } else {
                self.studio_scratch_2x.take()?
            };
            self.studio_dirty = false;
            Some(FrameJob {
                is_studio: true,
                scratch,
                skin: self.skin.clone(),
                cape: self.cape.clone(),
                slim: self.slim,
                yaw: self.studio_yaw(),
                pose: self.studio_pose(),
            })
        } else {
            if self.home_old.is_some() {
                return None;
            }
            let scratch = self.home_scratch.take()?;
            Some(FrameJob {
                is_studio: false,
                scratch,
                skin: self.skin.clone(),
                cape: self.cape.clone(),
                slim: self.slim,
                yaw: 0.0, // Home NEVER rotates!
                pose: self.home_pose(),
            })
        }
    }

    pub fn finish_frame(&mut self, is_studio: bool, scratch: Scratch, pixels: RgbaImage, visible: bool) {
        if is_studio {
            // A profile change can rebuild both views while the worker is rendering.
            // In that case the old frame must not replace the new skin.
            if scratch.width == CHAR_W / 2 {
                if self.studio_scratch_1x.is_some() {
                    return;
                }
                self.studio_scratch_1x = Some(scratch);
            } else {
                if self.studio_scratch_2x.is_some() {
                    return;
                }
                self.studio_scratch_2x = Some(scratch);
            }
            if visible {
                self.studio_old = Some(std::mem::replace(&mut self.studio_image, to_render_image(pixels)));
            }
        } else {
            if self.home_scratch.is_some() {
                return;
            }
            self.home_scratch = Some(scratch);
            if visible {
                self.home_old = Some(std::mem::replace(&mut self.home_image, to_render_image(pixels)));
            }
        }
    }

    pub fn take_old(&mut self) -> Vec<Arc<RenderImage>> {
        let mut out = Vec::new();
        if let Some(old) = self.home_old.take() {
            out.push(old);
        }
        if let Some(old) = self.studio_old.take() {
            out.push(old);
        }
        out
    }

    pub fn studio_greet(&mut self) {
        self.studio_gesture_start = Some(Instant::now());
        self.studio_dirty = true;
    }

    pub fn studio_start_drag(&mut self, x: f32) {
        self.studio_drag = Some(x);
        self.studio_dragged = false;
    }

    /// Drag updates angle and dirty flag only. Rendering stays on the worker.
    pub fn studio_drag(&mut self, x: f32) -> bool {
        let Some(prev) = self.studio_drag else {
            return false;
        };
        if (x - prev).abs() < 1.5 {
            return false;
        }
        self.studio_drag = Some(x);
        self.studio_dragged = true;
        self.studio_dragging = true;
        self.studio_angle = (self.studio_angle + (x - prev) * 0.015).rem_euclid(std::f32::consts::TAU);
        self.studio_dirty = true;
        true
    }

    pub fn studio_end_drag(&mut self) -> bool {
        let was_drag = self.studio_dragged;
        self.studio_drag = None;
        self.studio_dragged = false;
        if self.studio_dragging {
            self.studio_dragging = false;
            self.studio_dirty = true; // Trigger crisp 2x supersampled settle frame
        }
        was_drag
    }

    pub fn studio_reset(&mut self) {
        self.studio_angle = 0.0;
        self.studio_drag = None;
        self.studio_dragged = false;
        self.studio_dragging = false;
        self.studio_back_view = false;
        self.studio_dirty = true;
    }

    pub fn studio_flip(&mut self) {
        self.studio_back_view = !self.studio_back_view;
        self.studio_dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perspective_keeps_the_chin_visible_above_the_camera() {
        // Only the head underside has colour. The old orthographic normal
        // test culled it entirely even though it faces the perspective camera.
        let mut skin = RgbaImage::new(64, 64);
        for y in 0..8 {
            for x in 16..24 {
                skin.put_pixel(x, y, Rgba([200, 140, 80, 255]));
            }
        }
        let mut scratch = Scratch::new(CHAR_W, CHAR_H);
        let pixels = render_model_pixels(
            &mut scratch, &skin, None, false, 0.0, &sample_home_idle(0.0, None),
        );
        assert!(pixels.pixels().filter(|p| p[3] > 0).count() > 20);
    }

    #[test]
    fn cape_uses_all_six_atlas_faces() {
        use std::f32::consts::{FRAC_PI_2, PI};
        let mut scratch = Scratch::new(160, 160);
        let pose = Pose { body_x: -0.14, ..Pose::default() };
        for (x, y, width, height, yaw, pitch) in [
            (1, 1, 10, 16, PI, 0.0),
            (12, 1, 10, 16, 0.0, 0.0),
            (0, 1, 1, 16, -FRAC_PI_2, 0.0),
            (11, 1, 1, 16, FRAC_PI_2, 0.0),
            (1, 0, 10, 1, 0.0, FRAC_PI_2),
            (11, 0, 10, 1, 0.0, -FRAC_PI_2),
        ] {
            scratch.clear();
            let mut atlas = RgbaImage::new(64, 32);
            for v in y..y + height {
                for u in x..x + width {
                    atlas.put_pixel(u, v, Rgba([255, 255, 255, 255]));
                }
            }
            let cam = Camera { yaw, pitch, cam_z: 62.0, focal: 420.0, cx: 80.0, cy: 80.0 };
            draw_cape(&mut scratch, &cam, &atlas, &pose);
            let coverage = scratch.rgba.chunks_exact(4).filter(|p| p[3] > 0.0).count();
            assert!(coverage > 100, "invisible cape face at ({x},{y})");
        }
    }

    #[test]
    fn cape_seams_preserve_authored_texels_and_extend_missing_hd_strips() {
        for k in [1, 2, 4] {
            let mut cape = RgbaImage::new(64 * k, 32 * k);
            let art = Rgba([34, 56, 78, 255]);
            let trim = Rgba([255, 160, 0, 255]);
            for y in k..17 * k {
                for x in k..11 * k {
                    cape.put_pixel(x, y, art);
                }
            }
            cape.put_pixel(0, k, trim);
            fill_cape_seams(&mut cape);
            assert_eq!(*cape.get_pixel(0, k), trim);
            for (x, y) in [(0, 2 * k), (11 * k, k), (k, 0), (11 * k, 0)] {
                assert_eq!(*cape.get_pixel(x, y), art);
            }
            assert_eq!(cape.get_pixel(22 * k, 0)[3], 0);
        }
    }

    #[test]
    fn home_worker_shares_atlas_and_ignores_stale_profile_frames() {
        let mut c = Character::new();
        let job = c.begin_frame(false).unwrap();
        assert_eq!((job.scratch.width, job.scratch.height), (CHAR_W, CHAR_H));
        assert!(Arc::ptr_eq(&job.skin, &c.skin));
        assert!(c.begin_frame(false).is_none());
        c.set_username("Alex").unwrap();
        let current = c.home_image.clone();
        c.finish_frame(false, job.scratch, RgbaImage::new(1, 1), true);
        assert!(Arc::ptr_eq(&current, &c.home_image));
    }

    #[test]
    fn palette_matches_rc8_alex() {
        let a = fallback_skin("Alex");
        assert_eq!(a.get_pixel(8, 8).0, [0x85, 0x3b, 0x21, 255]);
        assert_eq!(a.get_pixel(18, 25).0, [0x82, 0xad, 0x72, 255]);
        assert_eq!(a.get_pixel(63, 63).0, [0, 0, 0, 0]);
        assert_eq!(a, fallback_skin("aLeX"));
    }

    #[test]
    fn home_and_studio_are_decoupled() {
        let mut c = Character::new();
        c.studio_start_drag(100.0);
        assert!(c.studio_drag(180.0));
        assert!(c.studio_dragging);
        assert!(c.studio_angle > 0.0);
        // Home frame MUST remain fixed at yaw 0.0 regardless of Studio drag/flip!
        let home_job = c.begin_frame(false).expect("home job");
        assert_eq!(home_job.yaw, 0.0);
        let studio_job = c.begin_frame(true).expect("studio job");
        assert!(studio_job.yaw > 0.0);
        assert_eq!(studio_job.scratch.width, CHAR_W / 2); // Fast 1x half-res scratch while dragging
        assert!((HOME_FOOT_YAW - std::f32::consts::FRAC_PI_8).abs() < 1e-6);
        c.studio_end_drag();
        assert!(!c.studio_dragging);
        assert!(c.studio_dirty);
    }

    #[test]
    fn perspective_character_and_portrait_visible_unclipped() {
        let c = Character::new();
        let data = c.home_image.as_bytes(0).unwrap();
        let nonzero = data.chunks_exact(4).filter(|p| p[3] > 0).count();
        assert!(nonzero > (CHAR_W * CHAR_H) as usize / 8);
        assert!(nonzero < (CHAR_W * CHAR_H) as usize * 3 / 4);
        let (mut min_x, mut max_x, mut min_y, mut max_y) = (CHAR_W, 0, CHAR_H, 0);
        for y in 0..CHAR_H {
            for x in 0..CHAR_W {
                if data[((y * CHAR_W + x) * 4 + 3) as usize] > 16 {
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
        }
        assert!(min_y > 2 && max_y < CHAR_H - 2, "vertical clip: {min_y}..{max_y}");
        assert!(min_x > 2 && max_x < CHAR_W - 2, "horizontal clip: {min_x}..{max_x}");
        let pdata = c.portrait.as_bytes(0).unwrap();
        let pnz = pdata.chunks_exact(4).filter(|p| p[3] > 0).count();
        assert!(pnz > (PORTRAIT_W * PORTRAIT_H) as usize / 8);
    }

    #[test]
    fn classic_and_slim_differ_and_pose_animates() {
        let skin = fallback_skin("Alex");
        let mut s = Scratch::new(SW, SH);
        let p0 = sample_home_idle(0.0, None);
        let p1 = sample_home_idle(1.6, None);
        let wide = render_model_pixels(&mut s, &skin, None, false, 0.0, &p0);
        let slim = render_model_pixels(&mut s, &skin, None, true, 0.0, &p0);
        assert_ne!(wide.as_raw(), slim.as_raw());
        let breath = render_model_pixels(&mut s, &skin, None, false, 0.0, &p1);
        assert_ne!(wide.as_raw(), breath.as_raw());
    }

    #[test]
    fn legacy_64x32_skin_renders() {
        let mut legacy = RgbaImage::new(64, 32);
        for p in legacy.pixels_mut() {
            *p = Rgba([200, 120, 80, 255]);
        }
        let mut s = Scratch::new(SW, SH);
        let img = render_model_pixels(&mut s, &legacy, None, false, 0.0, &sample_home_idle(0.0, None));
        let nonzero = img.pixels().filter(|p| p.0[3] > 0).count();
        assert!(nonzero > (CHAR_W * CHAR_H) as usize / 8);
    }
}
