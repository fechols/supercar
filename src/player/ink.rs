use super::gpu::*;
use glam::vec3;
pub const PAPER: u32 = 0xfff7e5;
pub const INK: u32 = 0x111a20;
pub const RED: u32 = 0xd43e28;
pub const GOLD: u32 = 0xf6bd45;
pub const ICE: u32 = 0x96cccf;
pub const MIST: u32 = 0xbcc8c6;
pub const BOLD: usize = 0;
pub const DISPLAY: usize = 1;
pub const MONO: usize = 2;
const WIDTHS: &[u8] = include_bytes!("../../game/font.bin");
pub fn width(face: usize, size: f32, s: &str) -> f32 {
    s.bytes()
        .map(|c| {
            (WIDTHS[96 * face + c.clamp(32, 127) as usize - 32] as f32
                + if face == 1 { 1. } else { 0. })
                * size
                / 40.
        })
        .sum()
}
impl Batch {
    pub fn sprite(&mut self, r: [f32; 4], a: [f32; 4], c: u32) {
        let [x, y, w, h] = r;
        let [s, t, u, v] = a;
        let p = |i: f32, j: f32| {
            Vertex::at(
                vec3(x + i * w, y + j * h, 0.),
                [(s + i * u) / 2048., (t + j * v) / 2048.],
                c,
            )
        };
        self.ui.extend([
            p(0., 0.),
            p(1., 0.),
            p(1., 1.),
            p(0., 0.),
            p(1., 1.),
            p(0., 1.),
        ]);
    }
    pub fn quad(&mut self, pts: [[f32; 2]; 4], a: u32, b: u32) {
        let p = |k: usize| {
            Vertex::at(
                vec3(pts[k][0], pts[k][1], 0.),
                WHITE,
                if k < 2 { a } else { b },
            )
        };
        self.ui.extend([p(0), p(1), p(2), p(0), p(2), p(3)]);
    }
    pub fn grad(&mut self, x: f32, y: f32, w: f32, h: f32, a: u32, b: u32) {
        self.quad([[x, y], [x + w, y], [x + w, y + h], [x, y + h]], a, b);
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32) {
        self.grad(x, y, w, h, c, c)
    }
    pub fn slash(&mut self, x: f32, y: f32, w: f32, h: f32, d: f32, c: u32) {
        self.quad(
            [[x + d, y], [x + d + w, y], [x + w, y + h], [x, y + h]],
            c,
            c,
        );
    }
    pub fn line(&mut self, x: f32, y: f32, xx: f32, yy: f32, w: f32, c: u32) {
        let (dx, dy) = (xx - x, yy - y);
        let l = 0.5 * w / (dx * dx + dy * dy).sqrt().max(0.01);
        let (a, b) = (dy * l, -dx * l);
        self.quad(
            [
                [x + a, y + b],
                [xx + a, yy + b],
                [xx - a, yy - b],
                [x - a, y - b],
            ],
            c,
            c,
        );
    }
    pub fn disk(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32) {
        let mut p = [x + rx, y];
        for i in 1..=36 {
            let (s, co) = (i as f32 * std::f32::consts::TAU / 36.).sin_cos();
            let q = [x + rx * co, y + ry * s];
            self.quad([[x, y], p, q, [x, y]], c, c);
            p = q;
        }
    }
    pub fn logo(&mut self, x: f32, y: f32, w: f32, c: u32) {
        self.sprite([x, y, w, w * 0.167], [8., 1610., 1410., 235.], c);
    }
    pub fn text(&mut self, mut x: f32, y: f32, face: usize, size: f32, c: u32, s: &str) {
        let l = size / 40.;
        for byte in s.bytes() {
            let k = byte.clamp(32, 127) as usize - 32;
            if k > 0 {
                self.sprite(
                    [x - 2. * l, y - 6. * l, 64. * l, 64. * l],
                    [
                        (k % 32 * 64) as f32,
                        (1024 + face * 192 + k / 32 * 64) as f32,
                        64.,
                        64.,
                    ],
                    c,
                );
            }
            x += (WIDTHS[96 * face + k] as f32 + if face == 1 { 1. } else { 0. }) * l;
        }
    }
    pub fn right(&mut self, x: f32, y: f32, face: usize, size: f32, c: u32, s: &str) {
        self.text(x - width(face, size, s), y, face, size, c, s)
    }
    pub fn center(&mut self, x: f32, y: f32, face: usize, size: f32, c: u32, s: &str) {
        self.text(x - width(face, size, s) * 0.5, y, face, size, c, s)
    }
    pub fn sky(&mut self, course: usize, yaw: f32, h: f32, fovy: f32, aspect: f32, clock: f32) {
        use crate::roadsides::{LIGHT, noise};
        let style = LIGHT[course];
        let [high, base, far, near, sea] = style.sky;
        let night = course == 6;
        let mountain = course >= 4;
        let desert = matches!(course, 2 | 3);
        let sea_level = course == 0;
        let blend = |a: u32, b: u32, u: f32| {
            let v = rgb(a).lerp(rgb(b), u.clamp(0., 1.)) * 255.;
            ((v.x as u32) << 16) | ((v.y as u32) << 8) | v.z as u32
        };
        let tint = match course {
            0 => 0xaabcbd,
            1 => 0x9ea6a7,
            2 => 0xcbbfa9,
            3 => 0xd48564,
            4 => 0x99afbf,
            5 => 0x94aec2,
            _ => 0x18233c,
        };
        self.grad(0., 0., 1280., h * 0.68, high, tint);
        self.grad(0., h * 0.68, 1280., h * 0.32 + 3., tint, base);
        self.grad(0., h, 1280., 720., sea, near);
        let fx = (if self.mirror { -640. } else { 640. }) / (aspect * (fovy * 0.5).tan());
        let stretch = aspect * 9. / 16.;
        let fy = 360. / (fovy * 0.5).tan();
        let screen = |angle: f32| 640. + fx * (angle - yaw).tan();
        if night {
            for i in 0..340 {
                let theta = noise(i, 27) * std::f32::consts::TAU;
                if (theta - yaw).cos() <= 0. {
                    continue;
                }
                let x = screen(theta);
                if x < 0. || x > 1280. {
                    continue;
                }
                let size = if i % 8 == 0 { 2. } else { 1. };
                self.rect(
                    x,
                    h - fy * (0.06 + noise(i, 15) * 0.74),
                    size,
                    size,
                    if i % 5 == 0 { 0xedeaec } else { 0x99acbbcd },
                );
            }
        }
        let bearing = style.sun.x.atan2(style.sun.z);
        let cx = screen(bearing);
        if (bearing - yaw).cos() > 0. && (-190. ..1470.).contains(&cx) && !matches!(course, 1 | 4) {
            let y = h - fy * [0.34, 0.31, 0.78, 0.156, 0.31, 0.52, 0.28][course];
            let r = if night {
                26.
            } else if desert {
                37.
            } else {
                25.
            };
            for j in (1..6).rev() {
                let radius = r * (1. + j as f32 * 0.62);
                self.disk(
                    cx,
                    y,
                    radius,
                    radius * stretch,
                    if night { 0x0788bdea } else { 0x0effd999 },
                );
            }
            self.disk(
                cx,
                y,
                r,
                r * stretch,
                if night { 0xe0dfcc } else { 0xffefd1 },
            );
            if night {
                self.disk(cx - 8., y - 3., r * 0.90, r * 0.91 * stretch, 0x273049);
            }
        }
        if !night {
            let haze = if course == 3 { 0x22ffe2c4 } else { 0x26f6f3ec };
            let thick = if course == 1 {
                2.7
            } else if desert {
                0.6
            } else {
                1.
            };
            // Low cloud banks drawn as irregular, windswept strips.
            for j in 0..48 {
                let angle = noise(j, 1) * std::f32::consts::TAU + clock * 0.00054;
                let x = screen(angle);
                if (angle - yaw).cos() < 0. || x < -320. || x > 1520. {
                    continue;
                }
                let y = h - (0.13 + noise(j, 199) * 0.42) * fy;
                let w = 60. + noise(j, 33) * 197.;
                let z = thick * (5. + noise(j, 44) * 12.);
                for k in 0..6 {
                    let e = |a: i32| {
                        if a == 0 || a == 6 {
                            0.
                        } else {
                            z * (0.36 + noise(j * 6 + a, 834) * 0.64)
                        }
                    };
                    let u = x + w * k as f32 / 6.;
                    self.quad(
                        [
                            [u, y - e(k)],
                            [u + w / 6., y - e(k + 1)],
                            [u + w / 6., y + 0.1 * e(k + 1)],
                            [u, y + 0.1 * e(k)],
                        ],
                        haze,
                        0x09fff4da,
                    );
                }
            }
        }
        // Each horizontal sample is anchored to a world azimuth. Integer
        // harmonics keep peaks continuous as the camera crosses +/- pi.
        let density = if self.mirror { 40 } else { 100 };
        for layer in 0..3 {
            let depth = layer as f32;
            let hue = [blend(far, base, 0.43), far, near][layer];
            let ridge = |i: i32| {
                let x = i as f32 * 1280. / density as f32;
                let theta = yaw + ((x - 640.) / fx).atan();
                let v = theta + depth * 2.7 + course as f32;
                let a = 0.52
                    + 0.31 * (v * 5.).sin()
                    + 0.19 * (v * 16.).cos()
                    + 0.083 * (v * 37.).sin()
                    + 0.05 * (v * 84.).cos();
                let peak = if desert {
                    (a * 1.4).min(0.87) + 0.032 * (v * 96.).cos()
                } else {
                    a
                };
                let amp = [0.096, 0.052, 0.21, 0.14, 0.29, 0.255, 0.192][course];
                let y = h - ((0.04 + peak * amp) * (1. - depth * 0.28) * fy).max(3.);
                (x, y)
            };
            let mut p = ridge(0);
            for k in 1..=density {
                let (x, y) = ridge(k);
                self.quad(
                    [[p.0, p.1], [x, y], [x, h + 2.], [p.0, h + 2.]],
                    hue,
                    blend(hue, base, 0.47),
                );
                if mountain && !night && layer == 0 && (h - y).max(h - p.1) > fy * 0.173 {
                    let snow = |u: f32| u + ((h - u - fy * 0.162) * 0.44).max(0.);
                    self.quad(
                        [[p.0, p.1], [x, y], [x, snow(y)], [p.0, snow(p.1)]],
                        0xe9e9df,
                        0xb8cad5,
                    );
                }
                p = (x, y);
            }
        }
        if sea_level {
            for i in 0..44 {
                let x =
                    (i as f32 * 319. + (clock * 0.8 + i as f32).sin() * 6.).rem_euclid(1390.) - 80.;
                self.rect(
                    x,
                    h + ((i * 71) % 124) as f32,
                    14. + i as f32 * 1.2,
                    1.4,
                    0x4eb6ccce,
                );
            }
        }
        if night || course == 1 {
            for j in 0..224 {
                let theta = noise(j, 166) * std::f32::consts::TAU;
                let x = screen(theta);
                if (theta - yaw).cos() < 0. || x < -60. || x > 1280. {
                    continue;
                }
                if night {
                    let y = h - 7. - noise(j, 55) * 22.;
                    for k in 0..3 {
                        self.rect(
                            x + k as f32 * 6.,
                            y,
                            2.4,
                            1.8,
                            if j % 4 == 0 { 0xf8e1bb } else { 0xc8a061 },
                        );
                    }
                } else {
                    let d = noise(j, 34) * 17. + 3.;
                    self.rect(x, h - d, 24., d + 1., 0x70777b);
                    if j % 7 == 0 {
                        self.rect(x + 3., h - 42., 4., 42., 0x77797c);
                    }
                }
            }
        }
    }
}
