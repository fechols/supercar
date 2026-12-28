use super::{
    cabin::{Cabin, load_cabins},
    gpu::*,
};
mod automotive;
mod dressing;
mod effects;
mod structures;
const HALF_LENGTH: [f32; 12] = [
    1.93, 2.14, 2.235, 2.32, 2.11, 2.26, 2.32, 2.26, 2.28, 2.465, 2.51, 2.45,
];
use crate::{
    roadsides as art,
    shadow::{Bounds, Cascades},
    sim::*,
    track::*,
};
use glam::camera::lh::{proj::directx::perspective, view::look_at_mat4};
use glam::{Mat4, Quat, Vec3, vec3};
use std::f32::consts::TAU;
#[derive(Default, Clone, Copy)]
struct Model {
    lod: [Range; 3],
    page: PageTexture,
    kind: u32,
    bounds: Bounds,
    width: f32,
    front: f32,
    rear: f32,
}
struct Prop {
    pos: Vec3,
    mat: Mat4,
    model: usize,
}
#[derive(Default)]
struct Section {
    center: f32,
    bounds: Bounds,
    range: Range,
    props: Vec<Prop>,
}
pub struct Scene {
    models: Vec<Model>,
    pub cabins: [Cabin; 8],
    wheel: [Range; 8],
    caliper: Range,
    trim: [Range; 8],
    shadow: Range,
    pub lamp: Range,
    sections: Vec<Section>,
    base: Mesh,
}
fn quad(m: &mut Mesh, p: [Vec3; 4], tile: usize, c: u32) {
    let (x, y) = ((tile % 8 * 256 + 10) as f32, (tile / 8 * 256 + 10) as f32);
    let v = |i: usize| {
        Vertex::at(
            p[i],
            if tile >= 29 {
                WHITE
            } else {
                [
                    (x + if i == 1 || i == 2 { 236. } else { 0. }) / 2048.,
                    (y + if i > 1 { 236. } else { 0. }) / 2048.,
                ]
            },
            c,
        )
    };
    m.extend([v(0), v(1), v(2), v(0), v(2), v(3)]);
}
fn strip(m: &mut Mesh, a: Frame, b: Frame, l: f32, r: f32, y: f32, h: f32, tile: usize, c: u32) {
    quad(m, [a.at(l, y), a.at(r, h), b.at(r, h), b.at(l, y)], tile, c)
}
fn beam(m: &mut Mesh, p: Vec3, q: Vec3, w: f32, c: u32) {
    let d = (q - p).normalize_or_zero();
    let x = if d.y.abs() > 0.93 {
        Vec3::X
    } else {
        d.cross(Vec3::Y).normalize()
    } * w;
    let z = d.cross(x);
    for (a, b) in [(x, z), (z, -x), (-x, -z), (-z, x)] {
        quad(m, [p + a + b, p + a - b, q + a - b, q + a + b], 29, c);
    }
}
fn word_mark(m: &mut Mesh, f: Frame) {
    // Checker gantry, alternating painted panels are visible from either approach.
    for x in [-7.5, 7.5] {
        beam(m, f.at(x, 0.), f.at(x, 6.8), 0.18, 0x313a48);
    }
    for k in 0..24 {
        let x = k as f32 * 0.64 - 7.68;
        for j in 0..2 {
            let y = 5.5 + j as f32 * 0.64;
            quad(
                m,
                [
                    f.at(x, y),
                    f.at(x + 0.64, y),
                    f.at(x + 0.64, y + 0.64),
                    f.at(x, y + 0.64),
                ],
                29,
                if (k + j) % 2 == 0 { 0xfdf8dd } else { 0x111826 },
            );
        }
    }
}
fn section(m: &mut Mesh, t: &Track, start: f32, end: f32, props: &mut Vec<Prop>) {
    let style = art::LIGHT[t.index];
    let circuit = t.circuit;
    let ground = style.ground;
    let mut s = start;
    while s < end - 0.01 {
        let next = (s + 5.).min(end);
        let k = (s / 5.).round() as i32;
        let a = t.frame(s);
        let b = t.frame(next);
        let tunnel = t.tunnel(s);
        let bridge = t.bridge(s);
        if !tunnel && !bridge {
            dressing::furnish(m, t, props, s, next, k, a, b);
        }
        dressing::marker(m, t, s, next, a, k);
        let lamp = t.index == 6 && (k + 1).rem_euclid(14) < 2;
        let sun = if lamp {
            0xffcd95
        } else if tunnel {
            if k % 5 == 0 { 0x9c916f } else { 0x646877 }
        } else if art::noise(k, 67) < 0.05 {
            0xdad7d2
        } else {
            0xf6f3ee
        };
        let road = if bridge || tunnel { 20 } else { 12 + t.index };
        // Align the asphalt edges with lane paint so a changing bank can't
        // pull the diagonal of a wide triangle up through a stripe. Extra
        // samples under headlights let the beam sweep across the pavement.
        let divisions = if tunnel || t.index == 6 {
            8
        } else if t.index == 3 {
            6
        } else if !circuit {
            4
        } else {
            1
        };
        if divisions > 1 {
            for n in 0..divisions {
                let x = |n: i32| HALF * (2. * n as f32 / divisions as f32 - 1.);
                let first = m.len();
                strip(m, a, b, x(n), x(n + 1), 0., 0., road, sun);
                for v in &mut m[first..] {
                    let base = (road % 8 * 256 + 10) as f32 / 2048.;
                    v.uv[0] = base + (236. * n as f32 / 2048. + v.uv[0] - base) / divisions as f32;
                }
            }
        } else {
            strip(m, a, b, -HALF, HALF, 0., 0., road, sun);
        }
        if k.rem_euclid(23) == 2 {
            let u = art::noise(k, 42) * 10. - 5.;
            strip(m, a, b, u, u + 1.1, 0.007, 0.007, 20, 0xd7d4d4);
        }
        let white = if tunnel {
            0xb9b08b
        } else if k % 7 == 0 {
            0xc8c3b9
        } else {
            0xe7e0cf
        };
        if !circuit {
            for x in [-0.145, 0.145] {
                strip(m, a, b, x - 0.065, x + 0.065, 0.016, 0.016, 29, 0xdbc26d);
            }
            if k % 2 == 0 {
                for x in [-3.25, 3.25] {
                    strip(m, a, b, x - 0.065, x + 0.065, 0.012, 0.012, 29, white);
                }
            }
        }
        for sign in [-1., 1.] {
            let x = |v: f32| sign * v;
            let band = if k % 2 == 0 { style.curb } else { white };
            strip(m, a, b, x(6.18), x(6.36), 0.014, 0.014, 29, white);
            strip(
                m,
                a,
                b,
                x(6.4),
                x(7.),
                0.,
                0.026,
                if circuit { 29 } else { 25 },
                if circuit { band } else { sun },
            );
            strip(
                m,
                a,
                b,
                x(7.),
                x(8.6),
                0.026,
                0.,
                if bridge || tunnel { 25 } else { ground },
                sun,
            );
            if tunnel && !t.tunnel(s - 1.) {
                structures::mouth(m, t, a, sign, true);
            }
            if tunnel && !t.tunnel(next) {
                structures::mouth(m, t, b, sign, false);
            }
            if tunnel {
                strip(m, a, b, x(8.4), x(8.4), 0., 4.4, 25, 0x686470);
                strip(m, a, b, x(8.4), x(5.), 4.4, 7.3, 25, 0x777781);
                strip(m, a, b, x(5.), x(0.), 7.3, 7.3, 26, 0x999999);
                if k % 3 != 0 {
                    strip(m, a, b, x(4.1), x(4.4), 7.25, 7.25, 29, 0xffd96b);
                }
            } else if bridge {
                if k % 16 == 0 {
                    beam(m, a.at(x(8.), -2.), a.at(x(8.), 24.), 0.53, 0xcc4126);
                    beam(m, a.at(-8., 21.), a.at(8., 21.), 0.55, 0xd44b32);
                }
                let cable = |i: i32| 8. + ((i.rem_euclid(16) - 8) as f32).powi(2) * 0.23;
                beam(
                    m,
                    a.at(x(8.), cable(k)),
                    b.at(x(8.), cable(k + 1)),
                    0.16,
                    0xcd4920,
                );
                beam(m, a.at(x(8.), 0.), a.at(x(8.), cable(k)), 0.07, 0x993822);
            } else {
                dressing::bank(m, t, a, b, s, next, sign);
            }
            if (bridge || circuit || sign < 0. || a.curve.abs() > 0.0035)
                && (circuit || art::lot(t, s, sign) < 0.85)
            {
                strip(
                    m,
                    a,
                    b,
                    x(8.35),
                    x(8.35),
                    0.32,
                    0.73,
                    29,
                    if bridge {
                        0x973e2c
                    } else if circuit && k % 8 < 3 {
                        style.curb
                    } else {
                        0xa8aaaa
                    },
                );
                strip(m, a, b, x(8.35), x(8.22), 0.73, 0.79, 29, white);
                beam(m, a.at(x(8.4), 0.), a.at(x(8.4), 0.81), 0.085, 0x505566);
            }
            if k % 5 == 0 && a.curve * sign < -0.004 {
                let panel = |u: f32, h: f32| a.at(x(8. + u), h);
                beam(m, panel(0., 0.), panel(0., 2.), 0.06, 0x46474c);
                quad(
                    m,
                    [
                        panel(-0.68, 1.1),
                        panel(0.68, 1.1),
                        panel(0.68, 2.5),
                        panel(-0.68, 2.5),
                    ],
                    29,
                    0xffc32a,
                );
                for d in [-1., 1.] {
                    let p = |u: f32, h: f32| panel(u, h) - a.dir() * 0.03;
                    quad(
                        m,
                        [
                            p(-0.53, 1.8),
                            p(0.09, 1.8 + d * 0.63),
                            p(0.51, 1.8 + d * 0.63),
                            p(-0.10, 1.8),
                        ],
                        29,
                        0x121820,
                    );
                }
            }
        }
        if k == 0 || (!circuit && s < t.len && next >= t.len - 0.01) {
            word_mark(m, if k == 0 { a } else { b });
        }
        if !circuit
            && [t.len / 3., t.len * 2. / 3.]
                .iter()
                .any(|&g| g >= s && g < next)
        {
            for sign in [-1., 1.] {
                beam(m, a.at(sign * 7., 0.), a.at(sign * 7., 6.), 0.24, 0x13a6cc);
            }
            beam(m, a.at(-7., 5.9), a.at(7., 5.9), 0.36, 0x10b5d5);
        }
        s = next;
    }
}
pub(super) fn read_range(d: &mut &[u8], base: &mut Mesh) -> Range {
    let n = u32::from_le_bytes(d[..4].try_into().unwrap()) as usize;
    let start = base.len();
    let (a, b) = d[4..].split_at(n * 24);
    *d = b;
    base.extend(
        a.chunks_exact(24)
            .map(|p| unsafe { std::ptr::read_unaligned(p.as_ptr().cast::<Vertex>()) }),
    );
    Range {
        start: start as u32,
        count: n as u32,
    }
}
impl Scene {
    pub fn new(data: &[u8], interiors: &[u8]) -> Self {
        let mut d = data.strip_prefix(b"SCM2").unwrap();
        let mut base = Mesh::new();
        fn take(d: &mut &[u8]) -> [u8; 4] {
            let (a, b) = d.split_at(4);
            *d = b;
            a.try_into().unwrap()
        }
        let count = u32::from_le_bytes(take(&mut d)) as usize;
        let models = (0..count)
            .map(|_| {
                let width = f32::from_le_bytes(take(&mut d));
                let front = f32::from_le_bytes(take(&mut d));
                let rear = f32::from_le_bytes(take(&mut d));
                let page = match u32::from_le_bytes(take(&mut d)) {
                    0 => PageTexture::Base,
                    1 => PageTexture::Scenery,
                    _ => unreachable!(),
                };
                let kind = u32::from_le_bytes(take(&mut d));
                let first = base.len();
                let lod = std::array::from_fn(|_| read_range(&mut d, &mut base));
                Model {
                    kind,
                    page,
                    bounds: Bounds::from_points(
                        base[first..].iter().map(|v| Vec3::from_array(v.p)),
                    ),
                    lod,
                    width,
                    front,
                    rear,
                }
            })
            .collect();
        assert!(d.is_empty());
        let cabins = load_cabins(interiors, &mut base);
        let mut temp = Mesh::new();
        let wheel = std::array::from_fn(|id| {
            temp.clear();
            automotive::wheel(&mut temp, id);
            append(&mut base, &temp)
        });
        temp.clear();
        automotive::caliper(&mut temp);
        let caliper = append(&mut base, &temp);
        let trim = std::array::from_fn(|id| {
            temp.clear();
            automotive::brightwork(&mut temp, id);
            append(&mut base, &temp)
        });
        temp.clear();
        for k in 0..24 {
            let point = |i: i32| {
                let (s, c) = (i as f32 * TAU / 24.).sin_cos();
                vec3(s * 1.16, 0., c * 2.55)
            };
            quad(
                &mut temp,
                [Vec3::ZERO, point(k), point(k + 1), Vec3::ZERO],
                29,
                0x1d222b,
            );
        }
        let shadow = append(&mut base, &temp);
        temp.clear();
        quad(
            &mut temp,
            [
                vec3(-0.25, 0., 0.),
                vec3(0.25, 0., 0.),
                vec3(0.25, 0.12, 0.),
                vec3(-0.25, 0.12, 0.),
            ],
            29,
            0xffffff,
        );
        let lamp = append(&mut base, &temp);
        Self {
            models,
            cabins,
            wheel,
            trim,
            caliper,
            shadow,
            lamp,
            base,
            sections: Vec::new(),
        }
    }
    pub fn build(&mut self, t: &Track, renderer: &mut Renderer) -> zeus::Result<()> {
        let mut sections = Vec::new();
        let mut mesh = self.base.clone();
        let mut s = if t.circuit { 0. } else { -90. };
        let last = if t.circuit { t.len } else { t.len + 130. };
        while s < last {
            let mut sec = Section::default();
            let end = (s + 50.).min(last);
            sec.center = (s + end) * 0.5;
            let index = mesh.len();
            section(&mut mesh, t, s, end, &mut sec.props);
            sec.bounds = Bounds::from_points(mesh[index..].iter().map(|v| Vec3::from_array(v.p)));
            sec.range = Range {
                start: index as u32,
                count: (mesh.len() - index) as u32,
            };
            sections.push(sec);
            s = end;
        }
        renderer.geometry(&mesh)?;
        self.sections = sections;
        Ok(())
    }
    fn car(
        &self,
        b: &mut Batch,
        view: Mat4,
        m: Motion,
        lod: usize,
        fog: [f32; 4],
        tint: Vec3,
        ground: Mat4,
        time: f32,
        hero: bool,
        headlights: bool,
    ) {
        let model = self.models[m.id];
        let mx = Mat4::from_rotation_translation(m.q, m.p);
        let cast = b.coverage(mx, model.bounds);
        if cast == 0 {
            b.object(self.shadow, view, ground, Vec3::ONE, fog, 0);
        }
        b.paint = true;
        let proxy = !hero && lod == 0 && m.id < 8 && cast != 0;
        b.with_depth(
            model.lod[lod],
            model.lod[if proxy { 1 } else { lod }],
            view,
            mx,
            tint,
            fog,
            cast,
        );
        b.paint = false;
        if lod == 0 && m.id < 8 {
            b.object(self.trim[m.id], view, mx, tint, fog, 0);
            for j in 0..4 {
                let x = (model.width * 0.5 - 0.095) * if j % 2 == 0 { -1. } else { 1. };
                let pos = vec3(
                    x,
                    -0.19 + m.wheels[j],
                    if j < 2 { model.front } else { model.rear },
                );
                let steer = Quat::from_rotation_y(if j < 2 { m.steer } else { 0. });
                let wheel = mx
                    * Mat4::from_scale_rotation_translation(vec3(x.signum(), 1., 1.), steer, pos);
                b.object(self.caliper, view, wheel, tint, fog, 0);
                b.with_depth(
                    self.wheel[m.id],
                    if proxy {
                        Range::default()
                    } else {
                        self.wheel[m.id]
                    },
                    view,
                    wheel * Mat4::from_rotation_x(m.spin),
                    tint,
                    fog,
                    cast,
                );
            }
        }
        if lod < 2 && !b.hidden {
            let steady = b.access.steady;
            let mut lens = |p: Vec3, w: f32, h: f32, color: u32| {
                let at = Mat4::from_translation(p) * Mat4::from_scale(vec3(w, h, 1.));
                b.object(self.lamp, view, mx * at, rgb(color), fog, 0);
            };
            for j in [-1., 1.] {
                if headlights {
                    let (y, z) = automotive::headlamp(m.id);
                    lens(vec3(j * 0.625, y, z), 0.68, 0.85, 0xffebbe);
                    lens(vec3(j * 0.63, y + 0.033, z + 0.004), 0.56, 0.43, 0xfff9e0);
                }
                if m.id == 10 {
                    lens(
                        vec3(j * 0.3, 1.03, -0.1),
                        1.,
                        1.,
                        if (steady || (time * 7.) as i32 % 2 == 0) == (j > 0.) {
                            0xff302a
                        } else {
                            0x3c82ff
                        },
                    );
                } else if m.id < 8 {
                    let (x, y, z, w) = automotive::tail(m.id);
                    let x = x * j;
                    if lod == 1 {
                        lens(
                            vec3(x, y, z),
                            w * 1.86,
                            0.96,
                            if m.brake { 0xff4427 } else { 0xcd2d22 },
                        );
                        continue;
                    }
                    lens(vec3(x, y, z), w * 2., 1.10, 0x281a24);
                    lens(
                        vec3(x - j * w * 0.09, y + 0.02, z - 0.006),
                        w * 1.35,
                        0.78,
                        if m.brake { 0xff4730 } else { 0xa51618 },
                    );
                    lens(
                        vec3(x + j * w * 0.36, y + 0.02, z - 0.007),
                        w * 0.32,
                        0.78,
                        0xff9a30,
                    );
                    lens(
                        vec3(x - j * w * 0.09, y + 0.058, z - 0.009),
                        w * 1.25,
                        0.19,
                        if m.brake { 0xffedd0 } else { 0xf53c26 },
                    );
                }
            }
        }
    }
    pub fn studio(&self, b: &mut Batch, id: usize, angle: f32, rect: [u32; 4]) {
        b.view = rect;
        let eye = vec3(6.36 * angle.sin(), 1.44, 6.36 * angle.cos());
        let vp = perspective(0.5, rect[2] as f32 / rect[3] as f32, 0.1, 50.)
            * look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
        self.car(
            b,
            vp,
            Motion {
                id,
                q: Quat::IDENTITY,
                ..Default::default()
            },
            0,
            [0.; 4],
            Vec3::splat(1.035),
            Mat4::from_translation(vec3(0., -0.542, 0.)),
            0.,
            true,
            false,
        );
        b.view = FULL;
    }
    pub fn road(
        &self,
        b: &mut Batch,
        t: &Track,
        vehicles: &[Motion],
        index: usize,
        cam: usize,
        rear: bool,
        fast: bool,
        shadows: usize,
        time: f32,
        ghost: Option<Motion>,
        history: Option<&crate::trails::Trails>,
    ) {
        let car = vehicles[index];
        let f = t.frame(car.s);
        let flip = if rear { -1. } else { 1. };
        let focus = f.at(car.x, 0.5);
        let aspect = b.view[2] as f32 / b.view[3] as f32;
        let mirror = b.mirror;
        let (eye, aim) = crate::camera::view(t, f, car, cam, rear, aspect > 2.5, b.access.motion);
        let style = art::LIGHT[t.index];
        let c = style.sky[1];
        let distance = if mirror {
            155.
        } else if fast {
            330.
        } else {
            530.
        };
        let fog = rgb(c).extend(1. / distance).to_array();
        let fovy = if mirror {
            0.49
        } else if cam == 5 {
            0.50
        } else if cam == 4 {
            0.83
        } else if aspect > 2.5 {
            0.73
        } else {
            0.96
        };
        let vp = perspective(fovy, aspect, 0.35, distance + 18.) * look_at_mat4(eye, aim, Vec3::Y);
        let vp = if mirror {
            Mat4::from_scale(vec3(-1., 1., 1.)) * vp
        } else {
            vp
        };
        let viewdir = (aim - eye).normalize();
        let sun = viewdir.x.atan2(viewdir.z);
        let start = b.ui.len();
        b.sky(
            t.index,
            sun,
            (360. + viewdir.y * 720. / fovy).clamp(130., 600.),
            fovy,
            aspect,
            time,
        );
        b.overlay(start);
        let tint = rgb(style.tint);
        if !mirror
            && !rear
            && (t.index == 6 || t.index == 3 || t.tunnel(car.s) || t.tunnel(car.s + 52.))
        {
            b.headlights = Some((
                car.p + car.q * vec3(0., 0.10, 1.6),
                car.q * vec3(0., -0.042, 1.),
                if t.index == 3 { 0.35 } else { 1.12 },
            ));
        }
        if (!fast || mirror) && shadows > 0 {
            let level = shadows - 1;
            let far = (b.far_level > 0).then(|| {
                let ahead = t.frame(car.s + flip * 46.);
                (ahead.at(0., 0.5), FAR_SIZES[b.far_level - 1])
            });
            let light = Cascades::oriented(
                style.sun,
                focus + f.dir() * flip * 11.,
                SHADOW_SIZES[level],
                far,
            );
            // In solo, the rear camera can use the otherwise idle second set.
            let slot = if mirror { 1 } else { index };
            b.light = Some((2 * level + slot, light));
        }
        let mut props = Vec::with_capacity(96);
        for sec in &self.sections {
            let ds = t.delta(sec.center, car.s) * flip;
            let behind = cam != 3 && cam != 5 && ds < -62.;
            if ds.abs() > distance + 80. || behind && b.light.is_none() {
                continue;
            }
            // Off-camera objects can still shade the road. Test against both
            // light projections before applying camera-only visibility cuts.
            let caster = b.coverage(Mat4::IDENTITY, sec.bounds);
            if !behind || caster != 0 {
                b.hidden = behind;
                b.object(sec.range, vp, Mat4::IDENTITY, tint, fog, caster);
                b.hidden = false;
            }
            for p in &sec.props {
                let v = p.pos - eye;
                let len = v.length();
                let mat = match p.model {
                    28 => {
                        p.mat
                            * Mat4::from_rotation_z(0.14 * (time * 3.).sin())
                            * Mat4::from_translation(vec3(-1.78, 0., 0.))
                    }
                    57 => p.mat * Mat4::from_rotation_y(time * 0.22),
                    20 => {
                        Mat4::from_translation(Vec3::Y * 0.21 * (time * 1.63 + p.pos.x).sin())
                            * p.mat
                    }
                    _ => p.mat,
                };
                let caster = b.coverage(mat, self.models[p.model].bounds);
                let outside = behind
                    || len > distance
                    || v.dot(viewdir) < -36.
                    || len >= 50.
                        && v.dot(viewdir) < len * (if aspect > 2.5 { 0.44 } else { 0.58 }) - 30.;
                if caster == 0 && outside {
                    continue;
                }
                let class = self.models[p.model].kind;
                let landmark = class == 3;
                let rock = class == 2;
                if mirror && len > 90.
                    || fast && len > 225. && class == 1
                    || matches!(p.model, 33 | 34 | 41) && len > 130.
                {
                    continue;
                }
                let l = if !mirror && !fast && !rock && (len < 24. || landmark && len < 76.) {
                    0
                } else if !mirror
                    && (len < 74. || landmark && len < 190. || rock && len < 187. && !fast)
                {
                    1
                } else {
                    2
                };
                props.push((p.model, l, caster, mat, outside));
            }
        }
        if t.index == 5 && !mirror {
            for j in 0..8 {
                let d = 2690. + (time * 3.1 + 27.5 * j as f32).rem_euclid(220.);
                let f = t.frame(d);
                let pos = f.at(-18., dressing::cable(d) - 3.75);
                if pos.distance(eye) < distance {
                    let mat = Mat4::from_rotation_translation(f.q, pos);
                    props.push((55, 1, b.coverage(mat, self.models[55].bounds), mat, false));
                }
            }
        }
        props.sort_unstable_by_key(|p| (p.4, p.2, p.0, p.1));
        for (id, l, caster, mat, outside) in props {
            b.hidden = outside;
            b.sheet = self.models[id].page;
            b.object(self.models[id].lod[l], vp, mat, tint, fog, caster);
        }
        b.hidden = false;
        b.sheet = PageTexture::Base;
        for (j, m) in vehicles.iter().copied().chain(ghost).enumerate() {
            if m.retired() || (j == index && cam == 4) {
                continue;
            }
            // A close pursuer can sit directly between the chase camera and
            // the player. Keep its silhouette in the light passes only.
            let offset = m.p - car.p;
            let blocked = j != index
                && cam == 0
                && !rear
                && !mirror
                && offset.dot(f.dir()) < -3.2
                && offset.dot(f.right()).abs() < 2.35;
            let hidden = blocked || j == index && (mirror || cam == 1 || rear);
            if hidden && b.light.is_none() {
                continue;
            }
            let v = m.p - eye;
            let len = v.length();
            if len > distance || v.dot(viewdir) < -4. {
                continue;
            }
            let ghost = j == vehicles.len();
            if ghost && len < 8. {
                continue;
            }
            let f = t.frame(m.s);
            let ground = Mat4::from_rotation_translation(f.q, f.at(m.x, 0.043));
            let shade = if ghost {
                vec3(0.3, 1.25, 1.5)
            } else if t.tunnel(m.s) {
                Vec3::splat(0.69)
            } else {
                tint * 1.045
            };
            b.hidden = hidden;
            self.car(
                b,
                vp,
                m,
                if !mirror
                    && !blocked
                    && (j == index && len < 33.
                        || len
                            < if fast {
                                11.
                            } else if aspect > 2.5 {
                                16.
                            } else {
                                21.
                            })
                {
                    0
                } else if len < if fast || mirror { 53. } else { 86. } {
                    1
                } else {
                    2
                },
                fog,
                shade,
                ground,
                time,
                j == index,
                t.index == 6 || t.index == 3 || t.tunnel(m.s),
            );
            b.hidden = false;
        }
        if !mirror {
            effects::draw(b, t, vp, eye, viewdir, car, vehicles, time, fast, history);
        }
        b.headlights = None;
        b.light = None;
    }
}
