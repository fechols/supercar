//! Station distances are measured on the existing race spline, in metres.
//! Art direction never modifies wheel contact, navigation or timing.
use crate::track::Track;
use glam::{Vec3, vec3};

#[derive(Clone, Copy)]
pub struct Lighting {
    pub sky: [u32; 5], // zenith, horizon, two ridges, sea
    pub tint: u32,
    pub ground: usize,
    pub cliff: usize,
    pub sun: Vec3,
    pub curb: u32,
}
pub const LIGHT: [Lighting; 7] = [
    Lighting {
        sky: [0x537b98, 0xe2e6dd, 0x9db3bd, 0x6f8b97, 0x487688],
        tint: 0xf1f6f8,
        ground: 21,
        cliff: 24,
        sun: vec3(-0.76, 0.56, 0.72),
        curb: 0xa83733,
    },
    Lighting {
        sky: [0x717e89, 0xd3d2c8, 0x9ea6a4, 0x797d7c, 0x697b7b],
        tint: 0xe9ecec,
        ground: 19,
        cliff: 25,
        sun: vec3(0.55, 0.94, 0.76),
        curb: 0x375d78,
    },
    Lighting {
        sky: [0x587394, 0xeedbbb, 0xcaa687, 0xa37250, 0xa87d56],
        tint: 0xfff2d8,
        ground: 22,
        cliff: 24,
        sun: vec3(0.67, 1.45, 0.36),
        curb: 0x97332a,
    },
    Lighting {
        sky: [0x424c6b, 0xffc283, 0xc77b56, 0x945547, 0xd38b54],
        tint: 0xffe2c3,
        ground: 22,
        cliff: 27,
        sun: vec3(0.88, 0.53, -0.48),
        curb: 0x962d20,
    },
    Lighting {
        sky: [0x657e95, 0xd6e0dd, 0x9aafb8, 0x5b737c, 0x51655e],
        tint: 0xe2e9ef,
        ground: 23,
        cliff: 26,
        sun: vec3(0.82, 0.50, 0.57),
        curb: 0x693b32,
    },
    Lighting {
        sky: [0x335b86, 0xd9d8c3, 0x8498aa, 0x546876, 0x57685e],
        tint: 0xffefdb,
        ground: 23,
        cliff: 24,
        sun: vec3(-0.64, 0.86, -0.82),
        curb: 0xa33129,
    },
    Lighting {
        sky: [0x040917, 0x494c68, 0x323650, 0x1b2133, 0x13182b],
        tint: 0x727fa0,
        ground: 26,
        cliff: 26,
        sun: vec3(0.33, 0.39, 0.94),
        curb: 0x783929,
    },
];
pub fn stretch(t: &Track, s: f32) -> (usize, f32) {
    let d = if t.circuit {
        s.rem_euclid(t.len)
    } else {
        s.clamp(0., t.len)
    };
    let n = (3. * d / t.len).min(2.) as usize;
    (3 * t.index + n, d - n as f32 * t.len / 3.)
}
pub fn name(id: usize) -> &'static str {
    include_str!("../art/stretches.txt")
        .lines()
        .nth(id)
        .unwrap()
}

// Model, station, lateral offset, scale, yaw relative to the nearest lane.
// Separate groups intentionally leave gaps, views and long braking approaches.
pub type Site = (usize, f32, f32, f32, f32);
pub const SITES: [&[Site]; 7] = [
    &[
        (21, 172., 27., 0.92, 0.),
        (25, 202., -24., 1., 1.57),
        (20, 162., -41., 1., 0.1),
        (20, 277., -55., 0.8, 0.1),
        (16, 430., 19., 1., 0.),
        (12, 1440., -26., 1., 0.),
        (22, 3020., 23., 1., 0.),
        (21, 4590., 26., 0.95, 0.),
        (25, 4640., -23., 1., 1.57),
        (20, 4680., -45., 1., 0.2),
        (16, 5460., 18., 1., 0.),
        (22, 6250., 24., 1., 0.),
        (20, 7660., -75., 1.2, 0.5),
        (12, 8640., -25., 1.4, 0.),
        (25, 10020., -25., 1., 1.57),
        (21, 10030., 28., 1., 0.),
        (20, 10110., -41., 0.8, 0.3),
        (22, 11230., 22., 1., 0.),
        (12, 12230., -28., 1.25, 0.),
    ],
    &[
        (26, 215., -37., 1., 0.),
        (28, 127., -13., 1., 0.),
        (27, 258., 32., 1., 0.),
        (29, 248., 16., 1., 0.),
        (27, 324., 33., 1., 0.),
        (28, 662., 18., 1., 0.),
        (27, 874., -39., 1., 0.),
        (31, 1270., 22., 1., 0.),
        (29, 1285., 16., 1., 0.3),
        (17, 1480., -44., 1.1, 0.),
        (17, 1640., -46., 1.2, 0.),
        (31, 1920., -21., 1., 0.),
        (17, 2290., 42., 0.91, 0.),
        (17, 2620., -41., 1., 0.),
        (30, 3040., -28., 1., 0.),
        (26, 3220., 25., 0.68, 0.),
        (27, 3550., 32., 0.9, 0.),
    ],
    &[
        (37, 167., 22., 1., 0.),
        (16, 225., 19., 1., 0.),
        (35, 1910., -30., 1., 0.),
        (32, 2730., 42., 1.4, 0.1),
        (36, 4460., -33., 1., 0.2),
        (35, 4520., -22., 1.2, 0.),
        (36, 5660., 34., 1., 0.),
        (35, 5710., 28., 1., 0.),
        (35, 7900., -35., 1., 0.),
        (37, 9070., 27., 1., 0.),
        (16, 9110., 23., 1., 0.),
        (37, 11890., -19., 1., 0.),
        (16, 11940., -19., 1., 0.),
    ],
    &[
        (43, 120., 25., 1., 0.),
        (43, 156., 25., 1., 0.),
        (42, 217., -25., 1., 0.),
        (38, 438., -47., 1., 0.),
        (39, 702., 39., 1., 0.),
        (38, 1010., 45., 1., 0.),
        (39, 1480., -48., 1., 0.2),
        (15, 1780., -19.24, 0.2936, 0.7),
        (39, 2000., -41., 1., 0.),
        (38, 2140., 44., 1., 0.25),
        (42, 2530., -24., 0.88, 0.),
        (43, 3130., 24., 1., 0.),
        (43, 3170., 24., 1., 0.),
    ],
    &[
        (46, 198., 28., 1., 0.),
        (47, 145., -15., 1., 0.),
        (47, 175., 16., 1., 0.),
        (19, 787., -18., 1., 0.),
        (46, 2110., -27., 1., 0.),
        (47, 2160., -14., 1., 0.),
        (49, 3650., 26., 1., 0.),
        (48, 4170., -25., 1., 0.),
        (49, 5500., 24., 1., 0.),
        (19, 6370., -18., 1., 0.),
        (48, 7380., -30., 1., 0.),
        (45, 8850., 28., 1., 0.),
        (19, 9440., -21., 1., 0.),
        (48, 10300., 27., 1., 0.),
    ],
    &[
        (50, 169., 22., 1., 0.),
        (50, 204., 22., 1., 0.),
        (51, 135., -13., 1., 0.),
        (53, 319., -25., 1., 0.),
        (51, 873., 14., 0.88, 0.),
        (53, 1350., -22., 1., 0.),
        (50, 1600., -28., 1., 0.),
        (51, 1990., -15., 1., 0.),
        (53, 2370., 26., 1., 0.),
        (54, 2690., -21., 1., 0.),
        (54, 2800., -21., 1., 0.),
        (54, 2910., -21., 1., 0.),
        (51, 3300., 18., 1., 0.),
        (50, 3580., 22., 1., 0.),
    ],
    &[
        (60, 165., 21., 1., 0.),
        (59, 234., 22., 1., 0.),
        (56, 310., -30., 1., 0.),
        (58, 385., -19., 1., 0.),
        (56, 1930., 31., 1., 0.),
        (57, 2110., 31., 1., 0.),
        (59, 3220., -24., 1., 0.),
        (58, 4310., 19., 1., 0.),
        (56, 5420., -33., 1., 0.),
        (59, 7010., 18., 1., 0.),
        (60, 7620., -23., 1., 0.),
        (57, 8030., -34., 1., 0.),
        (56, 9340., 31., 1., 0.),
        (57, 10100., 27., 1., 0.),
        (59, 10710., 22., 1., 0.),
        (18, 10910., -35., 1.5, 0.),
        (57, 11010., -28., 1., 0.),
        (18, 11130., 29., 1.2, 0.),
    ],
];

pub fn noise(i: i32, seed: i32) -> f32 {
    let mut v = (i as u32).wrapping_mul(747796405).wrapping_add(seed as u32);
    v = ((v >> ((v >> 28) + 4)) ^ v).wrapping_mul(277803737);
    ((v >> 22) ^ v) as f32 / (u32::MAX as f32)
}
pub fn pad(id: usize) -> bool {
    !matches!(id,15|20|24|25|32..=34|38..=41|44|45|52|55|61)
}
// Flatten a lot at each building. Blend the bank into the adjoining strip,
// and use the same stations to seat shrubs and other objects on the surface.
pub fn lot(t: &Track, s: f32, side: f32) -> f32 {
    SITES[t.index]
        .iter()
        .filter(|&&(id, _, x, _, _)| pad(id) && x * side > 0.)
        .map(|&(_, p, _, _, _)| ((53. - t.delta(s, p).abs()) / 18.).clamp(0., 1.))
        .fold(0., f32::max)
}
pub fn heights(t: &Track, s: f32, side: f32, level: f32) -> [f32; 4] {
    if t.index == 0 && side < 0. {
        return [0., -1.4, -5.5, -6.];
    }
    let s = if t.circuit { s.rem_euclid(t.len) } else { s };
    let hills = |s: f32| {
        let rocky = side * (s * 0.0017).cos();
        let undulation =
            0.52 * (s * 0.031).sin() + 0.26 * (s * 0.076 + side).sin() + 0.22 * (s * 0.137).cos();
        match t.index {
            0 => 8. + 11. * undulation + 4. * rocky,
            1 => 0.2 + 0.5 * undulation,
            2 => 13. + 9. * rocky + 11. * undulation,
            3 => 1.9 + 3. * undulation + 1.6 * rocky,
            4 | 6 => 4. + 14. * rocky + 12. * undulation,
            _ => 3.5 + 6. * undulation + 2. * rocky,
        }
    };
    let h = if t.circuit && s > t.len - 115. {
        let x = (t.len - s) / 115.;
        hills(s - t.len) + (hills(s) - hills(s - t.len)) * x * x * (3. - 2. * x)
    } else {
        hills(s)
    } * (1. - level);
    [0., -0.12 + 0.038 * h, -0.16 + 0.29 * h, h]
}
pub fn elevation(h: [f32; 4], dist: f32) -> f32 {
    let l = [8.6, 14., 24., 48.];
    let i = if dist < 14. {
        0
    } else if dist < 24. {
        1
    } else {
        2
    };
    h[i] + (h[i + 1] - h[i]) * ((dist - l[i]) / (l[i + 1] - l[i])).clamp(0., 1.)
}
pub fn mounting(id: usize, x: f32, yaw: f32) -> (f32, f32) {
    use std::f32::consts::FRAC_PI_2;
    let on_water = id == 25 || id == 20;
    let height = if on_water {
        if id == 20 { -6.65 } else { -14.5 }
    } else if id == 15 {
        -1.8
    } else if id == 28 {
        6.
    } else if pad(id) {
        -0.16
    } else {
        -2.2
    };
    let rot = if matches!(id, 12 | 15 | 16 | 17 | 19 | 28 | 54 | 56) {
        yaw
    } else {
        yaw + x.signum() * FRAC_PI_2 * if matches!(id, 22 | 43 | 50) { -1. } else { 1. }
    };

    (height, rot)
}
