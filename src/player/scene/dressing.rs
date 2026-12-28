use super::*;
use crate::roadsides::{self as art, noise};
use std::f32::consts::FRAC_PI_2;

fn stamp(props: &mut Vec<Prop>, f: Frame, id: usize, x: f32, y: f32, scale: f32, angle: f32) {
    let pos = f.at(x, y);
    let angle = angle + f.dir().x.atan2(f.dir().z);
    props.push(Prop {
        model: id,
        pos,
        mat: Mat4::from_scale_rotation_translation(
            Vec3::splat(scale),
            Quat::from_rotation_y(angle),
            pos,
        ),
    })
}

fn sign(m: &mut Mesh, p: [Vec3; 4], tile: usize) {
    let v = |j: usize| {
        Vertex::at(
            p[j],
            [
                ((tile % 8 * 256) as f32 + if j == 1 || j == 2 { 251. } else { 5. }) / 2048.,
                (1856. + (tile / 8 * 64) as f32 + if j > 1 { 61. } else { 3. }) / 2048.,
            ],
            0xfffaed,
        )
    };
    m.extend([v(0), v(1), v(2), v(0), v(2), v(3)]);
}

pub fn cable(d: f32) -> f32 {
    13.8 - 0.68 * ((d - 2690.) * std::f32::consts::PI / 110.).sin().abs()
}
pub fn marker(m: &mut Mesh, t: &Track, s: f32, next: f32, f: Frame, k: i32) {
    if t.index == 5 && (2690.0..2910.0).contains(&s) {
        let end = t.frame(next);
        for x in [-18., -24.] {
            beam(
                m,
                f.at(x, cable(s)),
                end.at(x, cable(next)),
                0.035,
                0x383736,
            );
        }
    }
    let style = art::LIGHT[t.index];
    for n in 0..3 {
        let mark = t.len * n as f32 / 3. + if n == 0 { 80. } else { 20. };
        if s <= mark && next > mark {
            for u in [10., 14.] {
                beam(m, f.at(u, 0.), f.at(u, 2.4), 0.055, 0x686660);
            }
            sign(
                m,
                [
                    f.at(9.25, 3.82),
                    f.at(14.75, 3.82),
                    f.at(14.75, 2.4),
                    f.at(9.25, 2.4),
                ],
                3 * t.index + n,
            );
        }
    }
    if t.circuit {
        if k == 0 {
            // A different club sponsor, paint and light pod on each grid.
            sign(
                m,
                [f.at(-6., 8.7), f.at(6., 8.7), f.at(6., 5.9), f.at(-6., 5.9)],
                21 + t.index / 2,
            );
            for side in [-1., 1.] {
                beam(
                    m,
                    f.at(6.25 * side, 0.),
                    f.at(6.25 * side, 8.9),
                    0.14,
                    style.curb,
                );
                beam(
                    m,
                    f.at(6.25 * side, 8.9),
                    f.at(6.25 * side, 0.) + f.dir() * 5.,
                    0.075,
                    style.curb,
                );
            }
        }
        if k % 31 == 11 {
            let a = t.frame(s + 5.);
            sign(
                m,
                [
                    f.at(-8.12, 1.45),
                    a.at(-8.12, 1.45),
                    a.at(-8.12, 0.18),
                    f.at(-8.12, 0.18),
                ],
                21 + (k / 31 % 3) as usize,
            );
        }
    }
}

// One shelf on the same cross-section as the road. Neighboring sections
// share endpoint heights, including the closing circuit seam.
pub fn bank(m: &mut Mesh, t: &Track, a: Frame, b: Frame, s: f32, next: f32, side: f32) {
    let style = art::LIGHT[t.index];
    let station = |s: f32| if t.circuit { s.rem_euclid(t.len) } else { s };
    let pad = art::lot(t, s, side);
    let levels = |s: f32| art::heights(t, station(s), side, art::lot(t, s, side));
    let (l, r) = (levels(s), levels(next));
    let x = |v: f32| side * v;
    let sea = t.index == 0 && side < 0.;
    for (i, p) in [8.6, 14., 24.].into_iter().enumerate() {
        let q = [14., 24., 48.][i];
        let tile = if sea && i == 2 {
            28
        } else if pad > 0.48 {
            if i == 0 { 20 } else { 19 }
        } else if i == 2 {
            style.cliff
        } else if i == 0 && t.circuit {
            27
        } else {
            style.ground
        };
        let shade = if sea && i == 2 {
            0xcedce0
        } else if i == 2 && !sea {
            if side > 0. { 0xbec0bf } else { 0xe1dace }
        } else {
            0xf4f2eb
        };
        quad(
            m,
            [
                a.at(x(p), l[i]),
                a.at(x(q), l[i + 1]),
                b.at(x(q), r[i + 1]),
                b.at(x(p), r[i]),
            ],
            tile,
            shade,
        );
    }
    if sea {
        strip(m, a, b, -48., -140., -6., -7., 28, 0xbfcfdf);
        strip(m, a, b, -23.6, -24.5, -5.35, -5.41, 28, 0xffffff);
    }
    if s >= 0. && pad > 0.55 && !sea {
        strip(
            m,
            a,
            b,
            x(13.8),
            x(14.),
            l[1] + 0.055,
            l[1] + 0.055,
            29,
            0xcfc69e,
        );
    }
    // Drainage and retaining structures on the cut side of steep roads.
    if !sea && l[3] > 8. && r[3] > 8. && pad < 0.05 {
        let face = if t.index == 2 { 24 } else { 25 };
        strip(m, a, b, x(11.8), x(12.1), -0.12, 1.22, face, 0xafaa9f);
        strip(m, a, b, x(11.98), x(12.42), 1.23, 1.23, 25, 0xe6dfca);
        strip(m, a, b, x(9.52), x(9.98), 0.085, 0.1, 25, 0x716f69);
    }
}

pub fn furnish(
    m: &mut Mesh,
    t: &Track,
    props: &mut Vec<Prop>,
    s: f32,
    next: f32,
    k: i32,
    a: Frame,
    b: Frame,
) {
    for &(id, d, x, scale, yaw) in art::SITES[t.index] {
        if d < s || d >= next {
            continue;
        }
        let f = t.frame(d);
        structures::business(m, t, id, d, x);
        let (height, rot) = art::mounting(id, x, yaw);
        stamp(props, f, id, x, height, scale, rot);
        if id == 12 {
            structures::headland(m, f.at(x, height), scale);
        }
        if id == 28 {
            beam(m, f.at(x, 0.), f.at(x, 6.45), 0.065, 0x878d8a);
        }
        if matches!(
            id,
            16 | 19 | 21 | 22 | 27 | 37 | 43 | 46 | 49 | 50 | 53 | 59
        ) {
            // Continuous plinth to cover uphill and downhill lot edges.
            let half = if matches!(id, 16 | 19 | 37 | 59) {
                8.
            } else {
                16.
            } * scale;
            let u = x.signum() * (x.abs() - 10. * scale).max(10.);
            let v = x + 10. * scale * x.signum();
            let point = |x: f32, z: f32, y: f32| {
                f.at(x, 0.) + f.dir().with_y(0.).normalize() * z + Vec3::Y * y
            };
            for (j, h) in [(-half, half), (half, -half)] {
                let y = if j < 0. { u } else { v };
                quad(
                    m,
                    [
                        point(y, j, -3.),
                        point(y, h, -3.),
                        point(y, h, -0.10),
                        point(y, j, -0.10),
                    ],
                    25,
                    0x777574,
                );
                quad(
                    m,
                    [
                        point(u, j, -3.),
                        point(v, j, -3.),
                        point(v, j, -0.10),
                        point(u, j, -0.10),
                    ],
                    25,
                    0x8e8a80,
                );
            }
            quad(
                m,
                [
                    point(u, -half, -0.1),
                    point(v, -half, -0.1),
                    point(v, half, -0.1),
                    point(u, half, -0.1),
                ],
                19,
                0xe4ded6,
            );
        }
    }
    let zone = art::stretch(t, s).0 % 3;
    for side in [-1., 1.] {
        let seed = (side * 945.) as i32 + t.index as i32 * 8191;
        let v = noise(k, seed);
        let w = noise(k, seed + 4239);
        let l = art::lot(t, s, side);
        let x = |d: f32| side * d;
        let h = art::heights(t, s, side, l);
        let mut place = |id: usize, dist: f32, scale: f32, sink: f32| {
            stamp(
                props,
                a,
                id,
                x(dist),
                art::elevation(h, dist) - sink,
                scale,
                v * TAU,
            )
        };
        // Vary density over groups of 90 m. Don't obscure the landmarks.
        let group = noise(k.div_euclid(18), seed + 81);
        let clear = art::SITES[t.index]
            .iter()
            .any(|&(_, p, dx, _, _)| dx * side > 0. && t.delta(s, p).abs() < 38.);
        if !clear && l < 0.1 {
            match t.index {
                0 if side > 0. => {
                    if k % 4 == 0 && group > 0.21 {
                        place(
                            if zone == 0 || v > 0.68 { 13 } else { 23 },
                            14. + w * 3.,
                            0.66 + v * 0.48,
                            0.36,
                        );
                    }
                    if k % 13 == 4 && group > 0.35 {
                        place(24, 37. + v * 5., 0.70 + w * 0.50, 6.);
                    }
                }
                0 => {
                    if k % 9 == 3 && group > 0.56 {
                        place(24, 37., 0.34 + v * 0.40, 5.);
                    } else if k % 12 == 1 && zone == 0 {
                        place(13, 12., 0.88, 0.34);
                    }
                }
                1 => {
                    if k % 5 == 0 && zone != 0 && group > 0.24 {
                        stamp(props, a, 30, x(22. + w * 8.), -0.19, 0.96, FRAC_PI_2);
                    }
                }
                2 => {
                    if k % 9 == 1 && group > 0.19 {
                        place(
                            if v > 0.55 { 32 } else { 15 },
                            36. + w * 8.,
                            0.53 + 0.51 * w,
                            6.,
                        );
                    }
                    if k % 3 == 0 && group > 0.31 {
                        place(
                            if w > 0.52 { 34 } else { 33 },
                            12. + 6. * v,
                            0.7 + v * 0.52,
                            0.19,
                        );
                    }
                }
                3 => {
                    if k % 10 == 0 && zone != 2 && group > 0.3 {
                        place(
                            if zone == 1 && v > 0.36 { 15 } else { 39 },
                            29. + w * 11.,
                            0.5 + v * 0.47,
                            2.,
                        );
                    }
                    if k % 4 == 0 && group > 0.25 {
                        place(
                            if v > 0.80 { 40 } else { 41 },
                            12. + w * 7.,
                            0.68 + w * 0.49,
                            0.16,
                        );
                    }
                }
                _ => {
                    if k % 3 == 0 && group > 0.14 {
                        let id = if t.index == 5 && zone == 1 && w > 0.31 {
                            52
                        } else if v > 0.45 {
                            44
                        } else {
                            14
                        };
                        place(
                            id,
                            14.5 + 4. * w,
                            if id == 44 {
                                0.45 + v * 0.38
                            } else {
                                0.72 + 0.38 * v
                            },
                            0.65,
                        );
                    }
                    if k % 7 == 4 && group > 0.36 {
                        place(
                            if t.index == 6 {
                                61
                            } else if w > 0.6 {
                                45
                            } else {
                                44
                            },
                            27. + w * 6.,
                            0.61 + v * 0.51,
                            if w > 0.6 { 2.3 } else { 0.7 },
                        );
                    }
                }
            }
        }
        if t.circuit && k % 3 == 0 && a.curve.abs() < 0.0025 && (s < 360. || s > t.len - 250.) {
            let p = a.at(x(7.25), 0.);
            for i in 0..3 {
                let off = a.dir() * i as f32 * 0.40;
                beam(
                    m,
                    p + off,
                    p + off + Vec3::Y * 0.88,
                    0.19,
                    if i == 0 {
                        art::LIGHT[t.index].curb
                    } else {
                        0x413f3b
                    },
                );
            }
        }
        if (t.index == 1 || t.index == 5) && (zone != 1 || k % 45 < 28) && side < 0. {
            let p = |f: Frame, y: f32| f.at(x(10.), y);
            beam(m, p(a, 0.), p(a, 2.2), 0.047, 0x555d60);
            for y in [0.9, 1.45, 2.15] {
                beam(m, p(a, y), p(b, y), 0.018, 0x666e6c);
            }
        }
        structures::apron(m, t, a, b, s, k, side);
        if side > 0. && k % 11 == 0 && structures::pole(t, s) {
            let off = if t.index == 4 || t.index == 6 {
                9.6
            } else {
                10.6
            };
            let p = a.at(off, 0.);
            beam(m, p, p + Vec3::Y * 7.8, 0.095, 0x615446);
            beam(
                m,
                a.at(off - 1.1, 7.4),
                a.at(off + 1.1, 7.4),
                0.067,
                0x524b41,
            );
            if structures::pole(t, s + 55.) && !t.tunnel(s + 25.) && !t.bridge(s + 25.) {
                for dx in [-0.92, 0.92] {
                    let q = t.frame(s + 55.).at(off + dx, 7.5);
                    let p = a.at(off + dx, 7.5);
                    let pt = |u: f32| p.lerp(q, u) - Vec3::Y * (3.6 * u * (1. - u));
                    for j in 0..4 {
                        beam(
                            m,
                            pt(j as f32 * 0.25),
                            pt((j + 1) as f32 * 0.25),
                            0.012,
                            0x302e2c,
                        );
                    }
                }
            }
        }
        if t.index == 6 && side < 0. && k % 14 == 0 {
            beam(m, a.at(-9., 0.), a.at(-9., 6.), 0.075, 0x696462);
            beam(m, a.at(-9., 6.), a.at(-6., 6.), 0.09, 0xe5ad66);
        }
    }
}
