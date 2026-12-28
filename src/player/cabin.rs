//! Blender dashboard shells and articulated steering assemblies in eye space.
use super::{gpu::*, scene::read_range};
use crate::sim::{Car, MPH, Motion, RED, TOP};
use glam::{Mat4, Quat, Vec3, camera::lh::proj::directx::perspective, vec3};
use std::f32::consts::PI;
pub struct Cabin {
    dash: Range,
    wheel: Range,
    dial: [f32; 5],
}
pub fn load_cabins(data: &[u8], mesh: &mut Mesh) -> [Cabin; 8] {
    let mut d = data.strip_prefix(b"CAB1").unwrap();
    let cabins = std::array::from_fn(|_| {
        let dial = std::array::from_fn(|_| {
            let (v, rest) = d.split_at(4);
            d = rest;
            f32::from_le_bytes(v.try_into().unwrap())
        });
        Cabin {
            dial,
            dash: read_range(&mut d, mesh),
            wheel: read_range(&mut d, mesh),
        }
    });
    assert!(d.is_empty());
    cabins
}

impl Cabin {
    pub fn draw(&self, b: &mut Batch, bar: Range, m: Motion, live: Option<&Car>, night: bool) {
        let id = m.id;
        let split = b.view[3] == 360;
        let projection = perspective(
            if split { 0.87 } else { 0.96 },
            1280. / b.view[3] as f32,
            0.035,
            2.,
        );
        let vp = projection * Mat4::from_translation(Vec3::Y * if split { 0.016 } else { 0. });
        let mph = m.v.abs() * MPH;
        // Legacy tape samples only contain road speed. Keep those saves readable.
        let (rpm, gear) = if let Some(c) = live {
            (c.rpm, c.gear)
        } else {
            let ratios = [0.25, 0.413, 0.592, 0.762, 0.916, 1.07];
            let f = mph / TOP[id] as f32;
            let i = ratios.iter().position(|&r| f < r * 0.947).unwrap_or(5);
            (
                (RED[id] as f32 * f / ratios[i]).max(930.),
                if m.v < 0. { -1 } else { i as i32 + 1 },
            )
        };
        let ink = if night {
            vec3(0.69, 0.76, 0.95)
        } else {
            Vec3::splat(1.10)
        };
        b.cabin = true;
        b.sheet = PageTexture::Interior;
        b.object(self.dash, vp, Mat4::IDENTITY, ink, [0.; 4], 0);
        b.object(
            self.wheel,
            vp,
            Mat4::from_rotation_translation(
                Quat::from_rotation_x(0.28) * Quat::from_rotation_z(-m.steer * 5.2),
                vec3(0., -0.237, 0.487),
            ),
            ink,
            [0.; 4],
            0,
        );
        b.sheet = PageTexture::Base;
        // The thin quads lie inside the 3D bezels, occluded by the wheel rim.
        let mut piece = |x: f32, y: f32, w: f32, h: f32, a: f32, c: u32| {
            let m = Mat4::from_scale_rotation_translation(
                vec3(w * 2., h / 0.12, 1.),
                Quat::from_rotation_z(a),
                vec3(x, y, 0.691),
            );
            b.object(bar, vp, m, rgb(c), [0.; 4], 0)
        };
        let [l, r, left, right, y] = self.dial;
        let digital = matches!(id, 1 | 5 | 7);
        let color = match id {
            1 => 0x73edbf,
            5 => 0xffb04c,
            7 => 0x8bd7ff,
            _ => 0xffbd56,
        };
        let rev = rpm / 8000.;
        if digital {
            for k in 0..32 {
                piece(
                    -0.143 + k as f32 * 0.0092,
                    -0.176,
                    0.0071,
                    0.013,
                    0.,
                    if k as f32 > rev * 32. {
                        0x293331
                    } else if k as f32 * 250. >= RED[id] as f32 {
                        0xff5031
                    } else {
                        color
                    },
                );
            }
        } else {
            for (x, r, t) in [
                (
                    l,
                    left,
                    rpm / [8000., 8000., 8000., 7000., 8000., 8000., 9000., 8000.][id],
                ),
                (r, right, mph / 240.),
            ] {
                let a = -PI * (0.76 + 1.48 * t.clamp(0., 1.));
                piece(
                    x + 0.32 * r * a.cos(),
                    y + 0.32 * r * a.sin(),
                    r * 0.89,
                    0.0042,
                    a,
                    0xff5225,
                );
                piece(x, y, 0.012, 0.012, 0., 0x878781);
            }
        }
        // Seven-segment glass for speed and gear. Include reverse and neutral.
        let numerals = [
            0x3f, 6, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 7, 0x7f, 0x6f, 0x50, 0x54,
        ];
        let s = mph.round() as usize;
        for (i, k) in [
            s / 100 % 10,
            s / 10 % 10,
            s % 10,
            match gear {
                -1 => 10,
                0 => 11,
                _ => gear as usize,
            },
        ]
        .into_iter()
        .enumerate()
        {
            if !digital && i != 3 {
                continue;
            }
            let scale = if digital { 1. } else { 0.68 };
            let y = if digital { -0.229 } else { -0.208 };
            let x = if !digital {
                if id == 4 { -0.094 } else { 0. }
            } else if i == 3 {
                0.079
            } else {
                -0.115 + i as f32 * 0.035
            };
            for (j, (u, v)) in [
                (0., 1.),
                (1., 0.5),
                (1., -0.5),
                (0., -1.),
                (-1., -0.5),
                (-1., 0.5),
                (0., 0.),
            ]
            .into_iter()
            .enumerate()
            {
                if numerals[k] & (1 << j) != 0 {
                    piece(
                        x + 0.011 * u * scale,
                        y + 0.019 * v * scale,
                        if u == 0. { 0.021 * scale } else { 0.004 },
                        if u == 0. { 0.004 } else { 0.017 * scale },
                        0.,
                        color,
                    )
                }
            }
        }
        if rpm > RED[id] as f32 * 0.91 {
            piece(0., -0.151, 0.023, 0.006, 0., 0xff2624);
        }
        b.cabin = false;
    }
}
