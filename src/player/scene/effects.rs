//! Depth-tested, unlit details. One streaming draw per view, no offscreen target.
use super::*;
use crate::trails::Trails;

fn halo(m: &mut Mesh, p: Vec3, across: Vec3, up: Vec3, color: u32, alpha: f32) {
    if alpha < 2. {
        return;
    }
    let center = Vertex::at(p, WHITE, color | ((alpha as u32) << 24));
    let edge = |i: usize| {
        let (s, c) = (TAU * i as f32 / 8.).sin_cos();
        Vertex::at(p + across * c + up * s, WHITE, color | 0x01000000)
    };
    let mut a = edge(0);
    for i in 1..=8 {
        let b = edge(i);
        m.extend([center, a, b]);
        a = b;
    }
}

pub(super) fn draw(
    b: &mut Batch,
    t: &Track,
    vp: Mat4,
    eye: Vec3,
    view: Vec3,
    car: Motion,
    vehicles: &[Motion],
    time: f32,
    fast: bool,
    history: Option<&Trails>,
) {
    let start = b.ui.len();
    let m = &mut b.ui;
    let right = Vec3::Y.cross(view).normalize_or_zero();
    let up = view.cross(right);
    let visible =
        |p: Vec3, max: f32| (p - eye).dot(view) > -0.5 && p.distance_squared(eye) < max * max;
    if let Some(trails) = history {
        for r in &trails.rubber {
            if !visible(r.b, if fast { 40. } else { 96. }) {
                continue;
            }
            let c = (((128. * (1. - (time - r.born) / 18.)).max(1.) as u32) << 24) | 0x17161b;
            quad(
                m,
                [r.a - r.half, r.a + r.half, r.b + r.half, r.b - r.half],
                29,
                c,
            );
        }
    }
    if !fast {
        if t.index == 6 {
            let k = (car.s / 70.).round() as i32;
            for j in k - 4..=k + 4 {
                let d = 70. * j as f32;
                if t.bridge(d) || t.tunnel(d) {
                    continue;
                }
                let f = t.frame(d);
                let p = f.at(-6., 5.91);
                if !visible(p, 225.) {
                    continue;
                }
                halo(m, p, right * 1.55, up * 1.52, 0xfdb757, 84.);
                halo(m, p, right * 0.45, up * 0.31, 0xffefac, 245.);
                halo(
                    m,
                    f.at(-4.3, 0.048),
                    f.right() * 6.1,
                    f.dir() * 9.,
                    0xf0a34e,
                    62.,
                );
            }
        }
        if t.index == 0 {
            let k = (car.s / 7.).floor() as i32;
            for j in k - 22..=k + 22 {
                let d = j as f32 * 7.;
                if t.bridge(d) {
                    continue;
                }
                let f = t.frame(d);
                let a = art::noise(j, 198) * 20.;
                let p = f.at(-27. - a, -5.65 - a * 0.015);
                if !visible(p, 145.) {
                    continue;
                }
                let light = (time * 1.9 + j as f32 * 35.24).cos();
                halo(
                    m,
                    p,
                    f.right() * (1.3 + light),
                    f.dir() * 0.42,
                    0xfffbdb,
                    80. + light * 77.,
                );
            }
        }
        for v in vehicles {
            if !visible(v.p, 124.) || v.p.distance_squared(eye) < 24. {
                continue;
            }
            let front = (eye - v.p).dot(v.q * Vec3::Z) > 1.;
            if front && (t.index == 6 || t.index == 3 || t.tunnel(v.s)) {
                let (y, half) = automotive::headlamp(v.id);
                for i in [-1., 1.] {
                    let p = v.p + v.q * vec3(i * 0.62, y + 0.052, half + 0.095);
                    halo(m, p, right * 1.0, up * 0.64, 0xffdf9d, 92.);
                    halo(m, p, right * 0.30, up * 0.14, 0xfff1ce, 245.);
                }
            } else if !front && v.brake {
                for i in [-1., 1.] {
                    let p = v.p + v.q * vec3(i * 0.56, 0.14, -HALF_LENGTH[v.id] - 0.08);
                    halo(m, p, right * 0.48, up * 0.28, 0xff3b16, 91.);
                }
            }
        }
        if let Some(trails) = history {
            for a in &trails.clouds {
                let age = time - a.born;
                let p = a.pos + a.drift * age;
                if !visible(p, 70.) {
                    continue;
                }
                let size = if a.dust { 0.47 } else { 0.38 } + age * 1.52;
                let color = if t.index == 6 {
                    0x9c958f
                } else if !a.dust {
                    0xc6cbca
                } else if t.index == 2 || t.index == 3 {
                    0xc1966b
                } else {
                    0xb4a889
                };
                halo(
                    m,
                    p,
                    right * size,
                    up * size * 0.84,
                    color,
                    (1. - age / 1.15) * if a.dust { 163. } else { 113. },
                );
            }
        }
    }
    b.effects(start, vp);
}
