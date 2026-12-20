//! Native perspective 3D Minecraft character renderer ported from RC8:
//! - `src/lib/visual/character.ts` (stance, irregular breathing, glance, wave gesture)
//! - `src/lib/visual/characterLighting.ts` (analytic contact AO, directional + rim light, dark lift)
//! - `src/lib/visual/offlineSkin.ts` (name-derived 64x64 outfit atlas)
//! - `src/react/PlayerPortrait.tsx` (crisp 3/4 full-body portrait for the titlebar account pill)
//!
//! Renders off the UI thread with 2x supersampling (premultiplied 2x2 downsample) for smooth
//! silhouettes while keeping skin texels sharp. Zero WebGL/WebView dependencies.
use gpui::RenderImage;
use image::{Frame, Rgba, RgbaImage};
use std::sync::Arc;

pub const CHAR_W: u32 = 360;
pub const CHAR_H: u32 = 460;
const SS: u32 = 2;
const SW: u32 = CHAR_W * SS;
const SH: u32 = CHAR_H * SS;

pub const PORTRAIT_W: u32 = 120;
pub const PORTRAIT_H: u32 = 174;

pub const HOME_FACING: f32 = -std::f32::consts::FRAC_PI_6; // -30°
pub const HOME_FOOT_YAW: f32 = std::f32::consts::FRAC_PI_8; // 22.5°
const IDLE_AMPLITUDE: f32 = 1.2;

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

// Irregular authored breathing phrases from src/lib/visual/character.ts.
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
    pub foot_spread: f32,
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
            foot_spread: 0.0,
            head_x: 0.0,
            head_y: 0.0,
            head_z: 0.0,
            body_x: 0.0,
            body_y: 0.0,
            body_z: 0.0,
            left_arm_x: 0.0,
            left_arm_z: 0.055,
            right_arm_x: 0.0,
            right_arm_z: -0.055,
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
        chest: breath,
        depth: breath * 0.1,
        body_x: 0.009 - breath * 0.036,
        head_x: 0.025 - neck * 0.045 + look_pitch * IDLE_AMPLITUDE,
        head_y: 0.14 + look_yaw * IDLE_AMPLITUDE,
        head_z: -0.014 - look_yaw * 0.045 * IDLE_AMPLITUDE,
        left_arm_x: 0.033 - shoulder * 0.078,
        right_arm_x: -0.052 - shoulder * 0.082,
        left_arm_z: 0.079 + shoulder * 0.073,
        right_arm_z: -0.092 - shoulder * 0.077,
        foot_yaw: HOME_FOOT_YAW,
        foot_spread: 0.88,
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
    /// Three.js default Euler XYZ intrinsic rotation (equals Z then Y then X extrinsic).
    #[inline]
    fn rot_xyz(self, rx: f32, ry: f32, rz: f32) -> Self {
        self.rot_z(rz).rot_y(ry).rot_x(rx)
    }
}

/// Exact port of `tflContactOcclusion` from `src/lib/visual/characterLighting.ts`.
#[inline]
fn contact_occlusion(p: Vec3, n: Vec3, part: u8, arm_w: f32) -> f32 {
    let mut ao = 0.0_f32;
    match part {
        0 => {
            // Head: under chin + bottom rim.
            ao = (-n.1).max(0.0) * 0.24;
            ao += (1.0 - smoothstep(-4.0, -2.0, p.1)) * (1.0 - n.1.abs()) * 0.045;
        }
        1 => {
            // Torso: neck/shoulder crease and narrow gap beside arms.
            let neck = smoothstep(3.0, 6.0, p.1) * (1.0 - 0.35 * smoothstep(2.4, 4.3, p.0.abs()));
            let side = smoothstep(2.4, 4.2, p.0.abs()) * (1.0 - smoothstep(0.0, 1.0, n.1));
            ao = (neck * 0.20).max(side * 0.13);
            ao = ao.max((-n.1).max(0.0) * 0.11);
        }
        2 | 3 => {
            // Arms (normalized to unit-cube coords like skinview3d).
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
            // Legs: hip crease and inner trouser faces.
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
    u: f32,
    v: f32,
    lx: f32,
    ly: f32,
    lz: f32,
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

    /// Downsample 2x2 into a BGRA `RgbaImage` suitable for GPUI `RenderImage`.
    fn downsample_bgra(&self, out_w: u32, out_h: u32) -> RgbaImage {
        let mut out = RgbaImage::new(out_w, out_h);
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
                    // GPUI RenderImage expects BGRA byte order.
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
    y_offset: f32,
}

impl Camera {
    #[inline]
    fn project(&self, world: Vec3, u: f32, v: f32, local: Vec3) -> Option<Vert> {
        // Rotate by character facing yaw, then camera pitch around X.
        let r = world.rot_y(self.yaw).rot_x(self.pitch);
        let vz = self.cam_z - r.2;
        if vz <= 1.0 {
            return None;
        }
        let inv_z = 1.0 / vz;
        let sx = self.cx + r.0 * self.focal * inv_z;
        let sy = self.cy - (r.1 + self.y_offset) * self.focal * inv_z;
        Some(Vert {
            sx,
            sy,
            inv_z,
            u,
            v,
            lx: local.0,
            ly: local.1,
            lz: local.2,
        })
    }
}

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
    mirror_u: bool,
    outer: bool,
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

    let tw = tex.width() as f32;
    let th = tex.height() as f32;
    let tex_scale_x = tw / 64.0;
    let tex_scale_y = if tex.height() * 2 == tex.width() {
        th / 32.0
    } else {
        th / 64.0
    };
    let inv_area = 1.0 / area;

    // Directional + subtle ambient lights matching characterLighting.ts.
    let key_dir = Vec3(-0.36, 0.55, 0.75).norm();
    let face_dir = Vec3(-0.45, 0.80, 0.55).norm();
    let wn_n = wn.norm();
    let ndl = wn_n.dot(key_dir).max(0.0);
    let global_light = 0.74 + ndl * 0.30;
    let face_shade = 1.0 + 0.085 * ln.dot(face_dir);
    let view_dot = wn_n.2.clamp(0.0, 1.0);
    let rim = (1.0 - view_dot).powf(3.0);

    for py in min_y..=max_y {
        let fy = py as f32 + 0.5;
        for px_i in min_x..=max_x {
            let fx = px_i as f32 + 0.5;
            let wa = ((b.sx - fx) * (c.sy - fy) - (b.sy - fy) * (c.sx - fx)) * inv_area;
            let wb = ((c.sx - fx) * (a.sy - fy) - (c.sy - fy) * (a.sx - fx)) * inv_area;
            let wc = 1.0 - wa - wb;
            if wa < -1e-4 || wb < -1e-4 || wc < -1e-4 {
                continue;
            }
            let iz = a.inv_z * wa + b.inv_z * wb + c.inv_z * wc;
            let zidx = py as usize * scratch.width as usize + px_i as usize;
            if iz <= scratch.zbuf[zidx] {
                continue;
            }
            let inv_iz = 1.0 / iz;
            let u = (a.u * a.inv_z * wa + b.u * b.inv_z * wb + c.u * c.inv_z * wc) * inv_iz;
            let v = (a.v * a.inv_z * wa + b.v * b.inv_z * wb + c.v * c.inv_z * wc) * inv_iz;
            let mut tx = (u * tex_scale_x).floor() as i32;
            let ty = (v * tex_scale_y).floor().clamp(0.0, th - 1.0) as u32;
            if mirror_u {
                tx = tx.clamp(0, tex.width() as i32 - 1);
            } else {
                tx = tx.clamp(0, tex.width() as i32 - 1);
            }
            let src = tex.get_pixel(tx as u32, ty).0;
            let sa = src[3] as f32 / 255.0;
            if sa < (if outer { 0.08 } else { 0.99 }) && outer {
                continue;
            }
            if src[3] < 16 {
                continue;
            }

            let lx = (a.lx * a.inv_z * wa + b.lx * b.inv_z * wb + c.lx * c.inv_z * wc) * inv_iz;
            let ly = (a.ly * a.inv_z * wa + b.ly * b.inv_z * wb + c.ly * c.inv_z * wc) * inv_iz;
            let lz = (a.lz * a.inv_z * wa + b.lz * b.inv_z * wb + c.lz * c.inv_z * wc) * inv_iz;
            let ao = contact_occlusion(Vec3(lx, ly, lz), ln, part, arm_w);

            let mut r = (src[0] as f32 / 255.0) * global_light * ao * face_shade;
            let mut g = (src[1] as f32 / 255.0) * global_light * ao * face_shade;
            let mut b_ch = (src[2] as f32 / 255.0) * global_light * ao * face_shade;

            // Soft grazing rim light from characterLighting.ts.
            r += (r * 0.08 + 0.028) * rim;
            g += (g * 0.08 + 0.035) * rim;
            b_ch += (b_ch * 0.08 + 0.048) * rim;

            // Subtle dark-tone lift preserving saturated colors.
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
                // Blend translucent outer pixel over inner skin already in buffer.
                let da = scratch.rgba[pidx + 3];
                let out_a = sa + da * (1.0 - sa);
                if out_a > 1e-4 {
                    scratch.rgba[pidx] = (r * sa + scratch.rgba[pidx] * da * (1.0 - sa)) / out_a;
                    scratch.rgba[pidx + 1] =
                        (g * sa + scratch.rgba[pidx + 1] * da * (1.0 - sa)) / out_a;
                    scratch.rgba[pidx + 2] =
                        (b_ch * sa + scratch.rgba[pidx + 2] * da * (1.0 - sa)) / out_a;
                    scratch.rgba[pidx + 3] = out_a;
                }
            }
        }
    }
}

struct BoxPart<'a> {
    dims: Vec3,         // width, height, depth
    box_offset: Vec3,   // center of cuboid relative to part pivot
    pivot: Vec3,        // pivot in player model space (Y up)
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

    // 6 faces in Minecraft box UV layout (Y up, +Z front).
    let faces: [([Vec3; 4], [f32; 4], Vec3); 6] = [
        // Front (+Z)
        (
            [
                Vec3(-hw, hh, hd),
                Vec3(hw, hh, hd),
                Vec3(hw, -hh, hd),
                Vec3(-hw, -hh, hd),
            ],
            [u + d, v + d, w, h],
            Vec3(0.0, 0.0, 1.0),
        ),
        // Back (-Z)
        (
            [
                Vec3(hw, hh, -hd),
                Vec3(-hw, hh, -hd),
                Vec3(-hw, -hh, -hd),
                Vec3(hw, -hh, -hd),
            ],
            [u + 2.0 * d + w, v + d, w, h],
            Vec3(0.0, 0.0, -1.0),
        ),
        // Viewer's left / character's right (-X)
        (
            [
                Vec3(-hw, hh, -hd),
                Vec3(-hw, hh, hd),
                Vec3(-hw, -hh, hd),
                Vec3(-hw, -hh, -hd),
            ],
            [u, v + d, d, h],
            Vec3(-1.0, 0.0, 0.0),
        ),
        // Viewer's right / character's left (+X)
        (
            [
                Vec3(hw, hh, hd),
                Vec3(hw, hh, -hd),
                Vec3(hw, -hh, -hd),
                Vec3(hw, -hh, hd),
            ],
            [u + d + w, v + d, d, h],
            Vec3(1.0, 0.0, 0.0),
        ),
        // Top (+Y)
        (
            [
                Vec3(-hw, hh, -hd),
                Vec3(hw, hh, -hd),
                Vec3(hw, hh, hd),
                Vec3(-hw, hh, hd),
            ],
            [u + d, v, w, d],
            Vec3(0.0, 1.0, 0.0),
        ),
        // Bottom (-Y)
        (
            [
                Vec3(-hw, -hh, hd),
                Vec3(hw, -hh, hd),
                Vec3(hw, -hh, -hd),
                Vec3(-hw, -hh, -hd),
            ],
            [u + d + w, v, w, d],
            Vec3(0.0, -1.0, 0.0),
        ),
    ];

    for (corners, uv_rect, ln) in faces {
        let wn = ln
            .rot_xyz(bp.rot.0, bp.rot.1, bp.rot.2)
            .rot_y(cam.yaw)
            .rot_x(cam.pitch);
        // Backface cull opaque faces facing away from camera (outer layers may be seen from inside).
        if !bp.outer && wn.2 < -0.05 {
            continue;
        }
        let [fu, fv, fw, fh] = uv_rect;
        let (u0, u1) = if bp.mirror_u {
            (fu + fw, fu)
        } else {
            (fu, fu + fw)
        };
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
            draw_tri(
                scratch,
                bp.tex,
                v0,
                v1,
                v2,
                wn,
                ln,
                bp.part_id,
                bp.arm_w,
                bp.mirror_u,
                bp.outer,
            );
            draw_tri(
                scratch,
                bp.tex,
                v0,
                v2,
                v3,
                wn,
                ln,
                bp.part_id,
                bp.arm_w,
                bp.mirror_u,
                bp.outer,
            );
        }
    }
}

fn draw_cape(scratch: &mut Scratch, cam: &Camera, cape: &RgbaImage, p: &Pose) {
    let top_x = -12.0 * p.body_z;
    let top_z = 12.0 * p.body_x;
    let pivot = Vec3(top_x, 8.0 + p.chest, -2.0 + top_z);
    let rot = (0.14 + p.body_x, p.body_y, p.body_z);
    let hw = 5.0;
    let hh = 8.0;
    let hd = 0.5;
    let box_offset = Vec3(0.0, -8.0, -0.5);
    let faces = [
        // Back-facing outer texture (1, 1, 10, 16)
        (
            [
                Vec3(hw, hh, -hd),
                Vec3(-hw, hh, -hd),
                Vec3(-hw, -hh, -hd),
                Vec3(hw, -hh, -hd),
            ],
            [1.0_f32, 1.0, 10.0, 16.0],
            Vec3(0.0, 0.0, -1.0),
        ),
        // Front inner texture (12, 1, 10, 16)
        (
            [
                Vec3(-hw, hh, hd),
                Vec3(hw, hh, hd),
                Vec3(hw, -hh, hd),
                Vec3(-hw, -hh, hd),
            ],
            [12.0, 1.0, 10.0, 16.0],
            Vec3(0.0, 0.0, 1.0),
        ),
    ];
    for (corners, [fu, fv, fw, fh], ln) in faces {
        let wn = ln.rot_xyz(rot.0, rot.1, rot.2).rot_y(cam.yaw).rot_x(cam.pitch);
        if wn.2 < -0.05 {
            continue;
        }
        let uvs = [(fu, fv), (fu + fw, fv), (fu + fw, fv + fh), (fu, fv + fh)];
        let mut verts = [None; 4];
        for (i, c) in corners.iter().enumerate() {
            let world = c.add(box_offset).rot_xyz(rot.0, rot.1, rot.2).add(pivot);
            verts[i] = cam.project(world, uvs[i].0, uvs[i].1, *c);
        }
        if let [Some(v0), Some(v1), Some(v2), Some(v3)] = verts {
            draw_tri(scratch, cape, v0, v1, v2, wn, ln, 6, 4.0, false, false);
            draw_tri(scratch, cape, v0, v2, v3, wn, ln, 6, 4.0, false, false);
        }
    }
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
        pitch: 0.075,
        cam_z: 62.0,
        focal: scratch.height as f32 * 1.46,
        cx: scratch.width as f32 * 0.5,
        cy: scratch.height as f32 * 0.5,
        y_offset: 0.0, // Model spans y=-16..+16, exact center is y=0.
    };

    // Match transform hierarchy in `applyCharacterPose` (src/lib/visual/character.ts):
    // Hip anchor at y = -4, chest height = 12, head sits atop shoulders at y = +8.
    let top_x = -12.0 * pose.body_z;
    let top_z = 12.0 * pose.body_x;
    let dx = (4.0 + arm_w * 0.5) * pose.body_y.cos();
    let dz = (4.0 + arm_w * 0.5) * pose.body_y.sin();

    // Inner layers first, then outer layers (so transparent overlay blends correctly).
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

    // 0: Head (8x8x8)
    draw_part(
        scratch,
        Vec3(8.0, 8.0, 8.0),
        Vec3(0.0, 4.0, 0.0),
        Vec3(top_x, 8.0 + pose.chest, top_z),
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
    // 2: Character's Right Arm (viewer's left, -X)
    draw_part(
        scratch,
        Vec3(arm_w, 12.0, 4.0),
        Vec3(0.0, -4.0, 0.0),
        Vec3(top_x - dx, 6.0 + pose.chest - 5.0 * pose.body_z, top_z + dz),
        (pose.right_arm_x, pose.body_y, pose.right_arm_z),
        Vec3(1.0, 1.0, 1.0),
        (40.0, 16.0),
        if legacy { None } else { Some((40.0, 32.0)) },
        0.25,
        2,
        false,
    );
    // 3: Character's Left Arm (viewer's right, +X)
    draw_part(
        scratch,
        Vec3(arm_w, 12.0, 4.0),
        Vec3(0.0, -4.0, 0.0),
        Vec3(top_x + dx, 6.0 + pose.chest + 5.0 * pose.body_z, top_z - dz),
        (pose.left_arm_x, pose.body_y, pose.left_arm_z),
        Vec3(1.0, 1.0, 1.0),
        if legacy { (40.0, 16.0) } else { (32.0, 48.0) },
        if legacy { None } else { Some((48.0, 48.0)) },
        0.25,
        3,
        legacy,
    );
    // 4: Character's Right Leg (viewer's left, -X)
    draw_part(
        scratch,
        Vec3(4.0, 12.0, 4.0),
        Vec3(0.0, -6.0, 0.0),
        Vec3(-1.9 - pose.foot_spread, -4.0, 0.0),
        (pose.right_leg_x, -pose.foot_yaw, 0.0),
        Vec3(1.0, 1.0, 1.0),
        (0.0, 16.0),
        if legacy { None } else { Some((0.0, 32.0)) },
        0.25,
        4,
        false,
    );
    // 5: Character's Left Leg (viewer's right, +X)
    draw_part(
        scratch,
        Vec3(4.0, 12.0, 4.0),
        Vec3(0.0, -6.0, 0.0),
        Vec3(1.9 + pose.foot_spread, -4.0, 0.0),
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

    scratch.downsample_bgra(scratch.width / 2, scratch.height / 2)
}

fn to_render_image(img: RgbaImage) -> Arc<RenderImage> {
    let frames: smallvec::SmallVec<[Frame; 1]> = smallvec::smallvec![Frame::new(img)];
    Arc::new(RenderImage::new(frames))
}

/// Crisp 3/4 miniature full-body portrait matching `src/react/PlayerPortrait.tsx`.
fn render_portrait(skin: &RgbaImage, slim: bool) -> Arc<RenderImage> {
    let mut scratch = Scratch::new(PORTRAIT_W * 2, PORTRAIT_H * 2);
    let legacy = skin.height() * 2 == skin.width();
    let arm_w = if slim && !legacy { 3.0 } else { 4.0 };
    let pose = Pose {
        head_y: 0.1,
        left_arm_z: 0.055,
        right_arm_z: -0.055,
        foot_yaw: 0.08,
        foot_spread: 0.2,
        ..Pose::default()
    };
    let cam = Camera {
        yaw: -0.40,
        pitch: 0.14,
        cam_z: 66.0,
        focal: scratch.height as f32 * 1.62,
        cx: scratch.width as f32 * 0.5,
        cy: scratch.height as f32 * 0.5,
        y_offset: 0.0,
    };
    let dx = 4.0 + arm_w * 0.5;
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
    draw(&mut scratch, Vec3(8., 8., 8.), Vec3(0., 4., 0.), Vec3(0., 8., 0.), (0., pose.head_y, 0.), (0., 0.), Some((32., 0.)), 0.5, 0, false);
    draw(&mut scratch, Vec3(8., 12., 4.), Vec3(0., 0., 0.), Vec3(0., 2., 0.), (0., 0., 0.), (16., 16.), if legacy { None } else { Some((16., 32.)) }, 0.25, 1, false);
    draw(&mut scratch, Vec3(arm_w, 12., 4.), Vec3(0., -4., 0.), Vec3(-dx, 6., 0.), (0., 0., pose.right_arm_z), (40., 16.), if legacy { None } else { Some((40., 32.)) }, 0.25, 2, false);
    draw(&mut scratch, Vec3(arm_w, 12., 4.), Vec3(0., -4., 0.), Vec3(dx, 6., 0.), (0., 0., pose.left_arm_z), if legacy { (40., 16.) } else { (32., 48.) }, if legacy { None } else { Some((48., 48.)) }, 0.25, 3, legacy);
    draw(&mut scratch, Vec3(4., 12., 4.), Vec3(0., -6., 0.), Vec3(-2.1, -4., 0.), (0., -pose.foot_yaw, 0.), (0., 16.), if legacy { None } else { Some((0., 32.)) }, 0.25, 4, false);
    draw(&mut scratch, Vec3(4., 12., 4.), Vec3(0., -6., 0.), Vec3(2.1, -4., 0.), (0., pose.foot_yaw, 0.), if legacy { (0., 16.) } else { (16., 48.) }, if legacy { None } else { Some((0., 48.)) }, 0.25, 5, legacy);
    to_render_image(scratch.downsample_bgra(PORTRAIT_W, PORTRAIT_H))
}

/// Port of `src/lib/visual/offlineSkin.ts`, including transparent overlay regions.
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

/// Validates a PNG buffer as a 64x64 or 64x32 Minecraft skin (max 1 MB).
pub fn decode_skin_png(bytes: &[u8]) -> Result<RgbaImage, String> {
    if bytes.len() > 1024 * 1024 {
        return Err("La skin supera 1 MB".into());
    }
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|_| "El archivo no es un PNG válido".to_string())?
        .to_rgba8();
    if img.width() != 64 || (img.height() != 64 && img.height() != 32) {
        return Err("Elige una skin PNG de 64 × 64 o 64 × 32.".into());
    }
    Ok(img)
}

pub fn decode_cape_png(bytes: &[u8]) -> Result<RgbaImage, String> {
    if bytes.len() > 1024 * 1024 {
        return Err("La capa supera 1 MB".into());
    }
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|_| "La capa no es un PNG válido".to_string())?
        .to_rgba8();
    if img.width() < 64 || img.height() < 32 {
        return Err("Dimensiones de capa inválidas".into());
    }
    Ok(img)
}

pub struct Character {
    skin: RgbaImage,
    cape: Option<RgbaImage>,
    custom_skin: bool,
    username: String,
    pub slim: bool,
    pub head: Arc<RenderImage>,
    pub portrait: Arc<RenderImage>,
    pub image: Arc<RenderImage>,
    pub angle: f32,
    drag: Option<f32>,
    dragged: bool,
    start: std::time::Instant,
    gesture_start: Option<std::time::Instant>,
    scratch: Option<Scratch>,
    old_frame: Option<Arc<RenderImage>>,
    pub back_view: bool,
}

impl Character {
    pub fn new() -> Self {
        let username = String::from("Player");
        let skin = fallback_skin(&username);
        let head = face_head(&skin);
        let portrait = render_portrait(&skin, false);
        let mut scratch = Scratch::new(SW, SH);
        let pose = sample_home_idle(0.0, None);
        let image = to_render_image(render_model_pixels(&mut scratch, &skin, None, false, 0.0, &pose));
        Self {
            skin,
            cape: None,
            custom_skin: false,
            username,
            slim: false,
            head,
            portrait,
            image,
            angle: 0.0,
            drag: None,
            dragged: false,
            start: std::time::Instant::now(),
            gesture_start: None,
            scratch: Some(scratch),
            old_frame: None,
            back_view: false,
        }
    }

    pub fn set_username(&mut self, username: &str) -> Option<Vec<Arc<RenderImage>>> {
        if self.username == username {
            return None;
        }
        self.username = username.to_owned();
        if self.custom_skin {
            return None;
        }
        self.skin = fallback_skin(username);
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
        self.skin = skin;
        self.cape = cape;
        self.slim = slim;
        self.rebuild_all()
    }

    pub fn set_custom_skin(&mut self, skin: RgbaImage) -> Option<Vec<Arc<RenderImage>>> {
        self.custom_skin = true;
        self.skin = skin;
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
        self.skin = fallback_skin(&self.username);
        self.rebuild_all()
    }

    fn rebuild_all(&mut self) -> Option<Vec<Arc<RenderImage>>> {
        let old_head = std::mem::replace(&mut self.head, face_head(&self.skin));
        let old_portrait = std::mem::replace(&mut self.portrait, render_portrait(&self.skin, self.slim));
        let mut s = self.scratch.take().unwrap_or_else(|| Scratch::new(SW, SH));
        let pose = self.current_pose();
        let yaw = self.effective_yaw();
        let img = to_render_image(render_model_pixels(
            &mut s,
            &self.skin,
            self.cape.as_ref(),
            self.slim,
            yaw,
            &pose,
        ));
        self.scratch = Some(s);
        let old_model = std::mem::replace(&mut self.image, img);
        Some(vec![old_head, old_portrait, old_model])
    }

    fn effective_yaw(&self) -> f32 {
        if self.back_view {
            self.angle + std::f32::consts::PI + 0.19 - HOME_FACING
        } else {
            self.angle
        }
    }

    fn current_pose(&self) -> Pose {
        let t = self.start.elapsed().as_secs_f32();
        let g = self
            .gesture_start
            .map(|gs| gs.elapsed().as_secs_f32())
            .filter(|&e| e < 1.7);
        sample_home_idle(t, g)
    }

    /// Checkout a single in-flight animation job to execute off the UI thread.
    pub fn begin_frame(&mut self) -> Option<(Scratch, RgbaImage, Option<RgbaImage>, bool, f32, Pose)> {
        if self.old_frame.is_some() {
            return None;
        }
        let scratch = self.scratch.take()?;
        let pose = self.current_pose();
        let yaw = self.effective_yaw();
        Some((
            scratch,
            self.skin.clone(),
            self.cape.clone(),
            self.slim,
            yaw,
            pose,
        ))
    }

    pub fn finish_frame(&mut self, scratch: Scratch, pixels: RgbaImage, visible: bool) {
        self.scratch = Some(scratch);
        if visible {
            self.old_frame = Some(std::mem::replace(&mut self.image, to_render_image(pixels)));
        }
    }

    pub fn take_old(&mut self) -> Option<Arc<RenderImage>> {
        self.old_frame.take()
    }

    pub fn greet(&mut self) {
        self.gesture_start = Some(std::time::Instant::now());
    }

    pub fn start_drag(&mut self, x: f32) {
        self.drag = Some(x);
        self.dragged = false;
    }

    pub fn end_drag(&mut self) -> bool {
        let was_drag = self.dragged;
        self.drag = None;
        self.dragged = false;
        was_drag
    }

    pub fn drag(&mut self, x: f32) -> Option<Arc<RenderImage>> {
        let prev = self.drag?;
        if (x - prev).abs() < 3.0 {
            return None;
        }
        self.drag = Some(x);
        self.dragged = true;
        self.angle = (self.angle + (x - prev) * 0.012).rem_euclid(std::f32::consts::TAU);
        let mut s = self.scratch.take().unwrap_or_else(|| Scratch::new(SW, SH));
        let pose = self.current_pose();
        let yaw = self.effective_yaw();
        let img = to_render_image(render_model_pixels(
            &mut s,
            &self.skin,
            self.cape.as_ref(),
            self.slim,
            yaw,
            &pose,
        ));
        self.scratch = Some(s);
        Some(std::mem::replace(&mut self.image, img))
    }

    pub fn reset(&mut self) -> Arc<RenderImage> {
        self.angle = 0.0;
        self.drag = None;
        self.back_view = false;
        let mut s = self.scratch.take().unwrap_or_else(|| Scratch::new(SW, SH));
        let pose = sample_home_idle(0.0, None);
        let img = to_render_image(render_model_pixels(
            &mut s,
            &self.skin,
            self.cape.as_ref(),
            self.slim,
            0.0,
            &pose,
        ));
        self.scratch = Some(s);
        std::mem::replace(&mut self.image, img)
    }

    pub fn render_static_now(&mut self) -> Arc<RenderImage> {
        let mut s = self.scratch.take().unwrap_or_else(|| Scratch::new(SW, SH));
        let pose = sample_home_idle(0.0, None);
        let yaw = self.effective_yaw();
        let img = to_render_image(render_model_pixels(
            &mut s,
            &self.skin,
            self.cape.as_ref(),
            self.slim,
            yaw,
            &pose,
        ));
        self.scratch = Some(s);
        std::mem::replace(&mut self.image, img)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_matches_rc8_alex() {
        let a = fallback_skin("Alex");
        assert_eq!(a.get_pixel(8, 8).0, [0x85, 0x3b, 0x21, 255]);
        assert_eq!(a.get_pixel(18, 25).0, [0x82, 0xad, 0x72, 255]);
        assert_eq!(a.get_pixel(63, 63).0, [0, 0, 0, 0]);
        assert_eq!(a, fallback_skin("aLeX"));
    }

    #[test]
    fn perspective_character_and_portrait_visible() {
        let c = Character::new();
        let data = c.image.as_bytes(0).unwrap();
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
        assert!(min_y > 8 && max_y < CHAR_H - 8, "vertical clip: {min_y}..{max_y}");
        assert!(min_x > 8 && max_x < CHAR_W - 8, "horizontal clip: {min_x}..{max_x}");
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
