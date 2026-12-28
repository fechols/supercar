//! Transitional structures at the shore, apron, tunnel mouths and service lots.
use super::*;

// The rock sits on the water plane, independently of road pitch and banking.
pub fn headland(m: &mut Mesh, center: Vec3, k: f32) {
    let pt = |i: i32, base: bool| {
        let (s, c) = (i as f32 * TAU / 12.).sin_cos();
        let r = if base {
            11.5 + 2. * art::noise(i.rem_euclid(12), 12)
        } else {
            7.5
        };
        center + vec3(c * r * k, if base { -11. } else { 0.10 }, s * r * k)
    };
    for i in 0..12 {
        quad(
            m,
            [pt(i, false), pt(i + 1, false), pt(i + 1, true), pt(i, true)],
            24,
            if i % 3 == 0 { 0x8d8980 } else { 0xa09c90 },
        );
        quad(
            m,
            [
                pt(i, false),
                pt(i + 1, false),
                pt(i + 1, false),
                center + Vec3::Y * 0.10,
            ],
            24,
            0x999187,
        );
    }
}

pub fn pole(t: &Track, s: f32) -> bool {
    !t.circuit
        && s > 0.
        && s < t.len + 76.
        && !t.tunnel(s)
        && !t.bridge(s)
        && art::lot(t, s, 1.) < 0.1
}

pub fn mouth(m: &mut Mesh, t: &Track, f: Frame, side: f32, enter: bool) {
    let along = f.dir() * if enter { 1. } else { -1. };
    let pt = |x: f32, y: f32, z: f32| f.at(side * x, y) + along * z;
    let stone = art::LIGHT[t.index].cliff;
    // Transition from the polygonal tunnel opening to a concrete surround.
    let inner = [(8.4, -0.3), (8.4, 4.4), (5., 7.3), (0., 7.3)];
    let outer = [(10.8, -0.3), (10.8, 5.6), (6., 9.), (0., 9.)];
    let slope = [(44., -8.), (34., 13.), (14., 18.), (0., 21.)];
    let band = |m: &mut Mesh,
                a: (f32, f32),
                b: (f32, f32),
                c: (f32, f32),
                d: (f32, f32),
                z: f32,
                w: f32,
                tile: usize,
                col: u32| {
        quad(
            m,
            [
                pt(a.0, a.1, z),
                pt(b.0, b.1, z),
                pt(c.0, c.1, w),
                pt(d.0, d.1, w),
            ],
            tile,
            col,
        );
    };
    for i in 0..3 {
        band(
            m,
            inner[i],
            inner[i + 1],
            outer[i + 1],
            outer[i],
            -0.16,
            -0.18,
            25,
            0xa79f96,
        );
        band(
            m,
            outer[i],
            outer[i + 1],
            slope[i + 1],
            slope[i],
            0.,
            16.,
            stone,
            0x999a93,
        );
    }
    beam(m, pt(9.5, -0.5, -0.5), pt(9.5, 5.25, -0.5), 0.48, 0x696961);
    for i in 0..5 {
        let y = 0.4 + i as f32 * 0.76;
        quad(
            m,
            [
                pt(9., y, -1.),
                pt(9.98, y + 0.37, -1.),
                pt(9.98, y + 0.7, -1.),
                pt(9., y + 0.33, -1.),
            ],
            29,
            0xf4b542,
        );
    }
    if enter && side > 0. {
        beam(m, pt(-2., 8.2, -0.28), pt(2., 8.2, -0.28), 0.2, 0x202724);
        for j in [-1., 1.] {
            beam(
                m,
                pt(j * 1.55, 8.2, -0.52),
                pt(j * 0.64, 8.2, -0.52),
                0.1,
                0x74ce8e,
            );
        }
    }
}

pub fn apron(m: &mut Mesh, t: &Track, a: Frame, b: Frame, s: f32, k: i32, side: f32) {
    let u = side * 9.1;
    if t.index == 1 {
        if k % 2 == 0 {
            strip(m, a, b, u, u + side * 0.15, 0.044, 0.044, 29, 0xdcb160);
        }
        if s < 550. && side > 0. && k % 5 == 2 {
            for i in 0..4 {
                let l = 9.9 + i as f32 * 1.6;
                strip(m, a, b, l, l + 0.82, 0.049, 0.049, 29, 0xc7c4b6);
            }
        }
    }
    if t.index == 0 && side < 0. {
        return;
    }
    if art::lot(t, s, side) > 0.94 && !t.circuit {
        let pt = |u: f32, d: f32| a.at(u * side, 0.042) + a.dir() * d;
        let lane = if k % 11 < 3 { 0xddc89f } else { 0xebe5d4 };
        if k % 11 >= 3 {
            quad(
                m,
                [pt(9.15, 0.), pt(9.15, 0.10), pt(13.7, 1.30), pt(13.7, 1.20)],
                29,
                lane,
            );
        }
        if k % 11 == 2 || k % 11 == 10 {
            beam(m, pt(13.5, 0.), pt(13.5, 0.76), 0.085, 0xb75623);
            beam(m, pt(13.5, 0.47), pt(13.5, 0.59), 0.087, 0xeee3c5);
        }
    }
}

pub fn business(m: &mut Mesh, t: &Track, id: usize, s: f32, x: f32) {
    let slot = match id {
        22 => 0,
        21 => 1,
        37 => 2,
        31 => 3,
        43 | 50 if s > 152. => 4,
        26 => 5,
        35 => 6,
        16 => 7,
        46 => 8,
        53 => 9,
        48 => 10,
        60 => 11,
        _ => return,
    };
    let f = t.frame(s - 29.);
    let x = x.signum() * 11.7;
    let y = if slot == 0 { 4.47 } else { 3.2 };
    beam(m, f.at(x, -0.8), f.at(x, y - 0.77), 0.115, 0x434440);
    let p = [
        f.at(x - 1.85, y + 0.77),
        f.at(x + 1.85, y + 0.77),
        f.at(x + 1.85, y - 0.77),
        f.at(x - 1.85, y - 0.77),
    ];
    quad(m, p.map(|v| v + f.dir() * 0.072), 25, 0x444544);
    let v = |i: usize| {
        Vertex::at(
            p[i],
            [
                ((1432 + (slot % 4) * 152) as f32 + if i == 1 || i == 2 { 149. } else { 2. })
                    / 2048.,
                ((1624 + (slot / 4) * 72) as f32 + if i > 1 { 68. } else { 2. }) / 2048.,
            ],
            0xfff7eb,
        )
    };
    m.extend([v(0), v(1), v(2), v(0), v(2), v(3)]);
}
