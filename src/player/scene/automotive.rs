//! Outboard faces are built once and reflected across the chassis at draw time.
use super::*;

pub fn wheel(m: &mut Mesh, id: usize) {
    let spokes = [6, 8, 10, 5, 8, 7, 5, 6][id];
    let sides = if spokes > 7 { spokes * 2 } else { spokes * 3 };
    let alloy = [
        0xdad3bf, 0x98a0ac, 0xceb273, 0xa8a49a, 0xbdc2c3, 0x9ca6aa, 0xd0d2d5, 0xd6af68,
    ][id];
    let at = |angle: f32, r: f32, x: f32| {
        let (s, c) = angle.sin_cos();
        vec3(x, r * s, r * c)
    };
    for k in 0..sides {
        let a = k as f32 * TAU / sides as f32;
        let b = (k + 1) as f32 * TAU / sides as f32;
        let pts =
            |r: f32, s: f32, u: f32, v: f32| [at(a, r, u), at(b, r, u), at(b, s, v), at(a, s, v)];
        quad(
            m,
            pts(0.342, 0.342, -0.115, 0.101),
            29,
            if k % 2 == 0 { 0x141618 } else { 0x111419 },
        );
        quad(m, pts(0.342, 0.315, 0.101, 0.124), 29, 0x242429);
        quad(m, pts(0.315, 0.24, 0.124, 0.120), 29, 0x15171a);
        quad(m, pts(0.240, 0.217, 0.120, 0.128), 29, 0xd4d2cc);
        quad(m, pts(0.217, 0.203, 0.128, 0.100), 29, 0x585f69);
        quad(m, pts(0.203, 0.063, 0.100, 0.100), 29, 0x23272b);
        quad(m, pts(0.181, 0.092, 0.102, 0.102), 29, 0x636568);
        quad(m, pts(0.067, 0.041, 0.125, 0.138), 29, alloy);
        quad(m, pts(0.041, 0., 0.138, 0.138), 29, 0x383839);
        quad(m, pts(0.342, 0., -0.115, -0.115), 29, 0x14171a);
    }
    for k in 0..spokes {
        let a = k as f32 * TAU / spokes as f32;
        let b = a + [-0.07, 0.10, 0.05, 0., -0.11, 0.05, 0., -0.08][id];
        let w = [0.135, 0.084, 0.052, 0.156, 0.09, 0.13, 0.175, 0.14][id];
        let tip = at(b + w, 0.222, 0.129);
        let hub = at(a + w * 1.9, 0.056, 0.131);
        quad(
            m,
            [
                at(a - w * 1.9, 0.056, 0.131),
                at(b - w, 0.222, 0.129),
                tip,
                hub,
            ],
            29,
            alloy,
        );
        quad(
            m,
            [
                hub,
                tip,
                at(b + w + 0.04, 0.219, 0.113),
                at(a + w * 2.3, 0.048, 0.109),
            ],
            29,
            0x686b6f,
        );
    }
}
pub fn caliper(m: &mut Mesh) {
    beam(
        m,
        vec3(0.115, -0.064, -0.144),
        vec3(0.115, 0.064, -0.144),
        0.011,
        0xa02817,
    );
}

// Measured lens planes on the eight cooked bodies, independent of the
// spoiler or bumper that sets the model's maximum length.
pub fn headlamp(id: usize) -> (f32, f32) {
    if id >= 8 {
        return (0.12, HALF_LENGTH[id] + 0.01);
    }
    (
        [-0.045, -0.032, 0.035, 0.002, -0.064, -0.014, -0.092, -0.082][id],
        [1.825, 2.117, 2.127, 2.243, 2.065, 2.133, 2.267, 2.079][id],
    )
}

pub fn tail(id: usize) -> (f32, f32, f32, f32) {
    let z = [1.911, 2.034, 2.184, 2.248, 2.035, 2.068, 2.305, 2.238][id];
    let x = [0.507, 0.527, 0.537, 0.52, 0.518, 0.526, 0.59, 0.60][id];
    let w = [0.32, 0.45, 0.40, 0.49, 0.395, 0.404, 0.475, 0.416][id];
    let y = [0.11, 0.13, 0.163, 0.14, 0.12, 0.18, 0.062, 0.06][id];
    (x, y, -z, w)
}

pub fn brightwork(m: &mut Mesh, id: usize) {
    let half = [1.93, 2.14, 2.235, 2.32, 2.11, 2.20, 2.296, 2.226][id];
    let y = [0.044, 0.031, 0.032, 0.022, 0.03, -0.035, 0.018, 0.006][id];
    let z = -half - 0.018;
    // Recessed registration surround, pressed aluminum plate and bumper insert.
    let rect = |x: f32, y: f32, w: f32, h: f32, z: f32| {
        [
            vec3(x - w, y + h, z),
            vec3(x + w, y + h, z),
            vec3(x + w, y - h, z),
            vec3(x - w, y - h, z),
        ]
    };
    let mut housing = |q: [Vec3; 4], depth: f32| {
        for i in 0..4 {
            let (u, v) = (q[i], q[(i + 1) % 4]);
            let d = Vec3::Z * depth;
            quad(
                m,
                [u, v, v + d, u + d],
                29,
                if i == 0 { 0x37373c } else { 0x181617 },
            );
        }
    };
    housing(rect(0., y, 0.239, 0.088, z), 0.115);
    let (x, ty, tz, w) = tail(id);
    for side in [-1., 1.] {
        housing(rect(x * side, ty + 0.066, w * 0.50, 0.066, tz), 0.163);
    }
    quad(m, rect(0., y, 0.239, 0.088, z), 29, 0x1c1c20);
    let corners = rect(0., y, 0.203, 0.065, z - 0.006);
    let v = |i: usize| {
        Vertex::at(
            corners[i],
            [
                (1286. + if i == 1 || i == 2 { 116. } else { 0. }) / 2048.,
                (772. + id as f32 * 31. + if i > 1 { 25. } else { 0. }) / 2048.,
            ],
            0xf8e8cd,
        )
    };
    m.extend([v(0), v(1), v(2), v(0), v(2), v(3)]);
    for side in [-1., 1.] {
        let x = [0.50, 0.58, 0.59, 0.66, 0.57, 0.61, 0.382, 0.48][id] * side;
        let h = [
            -0.178, -0.269, -0.178, -0.174, -0.216, -0.182, -0.198, -0.274,
        ][id];
        let z = -[1.865, 2.043, 2.136, 2.244, 2.027, 2.159, 2.214, 2.257][id];
        let at = |i: i32, r: f32, z: f32| {
            let (s, c) = (i as f32 * TAU / 8.).sin_cos();
            vec3(x + c * r, h + s * r, z)
        };
        for i in 0..8 {
            quad(
                m,
                [
                    at(i, 0.052, z + 0.23),
                    at(i + 1, 0.052, z + 0.23),
                    at(i + 1, 0.052, z),
                    at(i, 0.052, z),
                ],
                29,
                if i < 4 { 0x888683 } else { 0x393b3c },
            );
            quad(
                m,
                [
                    at(i, 0.052, z),
                    at(i + 1, 0.052, z),
                    at(i + 1, 0.04, z),
                    at(i, 0.04, z),
                ],
                29,
                0xc9c3b6,
            );
            quad(
                m,
                [
                    at(i, 0.04, z),
                    at(i + 1, 0.04, z),
                    at(i + 1, 0., z),
                    at(i, 0., z),
                ],
                29,
                0x161316,
            );
        }
    }
}
