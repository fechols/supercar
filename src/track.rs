//! Arc length tables shared by terrain, wheels, navigation and timing.
use glam::{Mat3, Quat, Vec3, vec3};
pub const NAMES: [&str; 7] = [
    "Pacific Reach",
    "Breakwater Raceway",
    "Copper Canyon",
    "Furnace Creek",
    "Timberline Pass",
    "Summit Park",
    "Midnight Observatory",
];
pub const TASKS: [&str; 7] = [
    "Beat your rival through traffic",
    "Run a quarter mile, then brake from 60 mph to rest",
    "Win the duel without a ticket",
    "Start eighth and finish in the top three",
    "Beat 2 sector targets  /  115 seconds each",
    "Win a three-lap race",
    "Bonus road  /  the night shift",
];
pub const REGIONS: [&str; 7] = [
    "PACIFIC COAST",
    "PORT AIRFIELD",
    "RED ROCK COUNTRY",
    "MOJAVE DESERT",
    "HIGH SIERRA",
    "HIGH SIERRA",
    "NIGHT RUN",
];
pub const HALF: f32 = 6.4;
#[derive(Clone, Copy, Default)]
pub struct Frame {
    pub p: Vec3,
    pub q: Quat,
    pub curve: f32,
}
impl Frame {
    pub fn right(self) -> Vec3 {
        self.q * Vec3::X
    }
    pub fn up(self) -> Vec3 {
        self.q * Vec3::Y
    }
    pub fn dir(self) -> Vec3 {
        self.q * Vec3::Z
    }
    pub fn at(self, x: f32, h: f32) -> Vec3 {
        self.p + self.right() * x + self.up() * h
    }
}
pub struct Track {
    pub index: usize,
    pub circuit: bool,
    pub len: f32,
    pub step: f32,
    pub samples: Vec<Frame>,
}
impl Track {
    pub fn new(index: usize) -> Self {
        let circuit = index % 2 == 1;
        // Cubic control polygons in metres. Leave a long, level runway at Breakwater.
        let points: &[(i32, i32)] = match index {
            1 => &[
                (0, 0),
                (0, 440),
                (0, 860),
                (90, 1020),
                (320, 1060),
                (530, 990),
                (560, 820),
                (320, 630),
                (300, 420),
                (570, 180),
                (560, -20),
                (410, -200),
                (120, -260),
                (0, -180),
            ],
            3 => &[
                (0, 0),
                (0, 560),
                (90, 790),
                (340, 930),
                (610, 910),
                (770, 690),
                (755, 410),
                (640, 170),
                (510, -130),
                (240, -260),
                (60, -205),
            ],
            5 => &[
                (0, 0),
                (-90, 330),
                (60, 500),
                (250, 550),
                (440, 770),
                (650, 690),
                (615, 480),
                (450, 420),
                (305, 220),
                (420, 100),
                (730, 180),
                (820, 20),
                (650, -190),
                (360, -265),
                (100, -185),
            ],
            _ => &[],
        };
        let n = points.len();
        let mut raw = Vec::new();
        if circuit {
            for i in 0..n {
                let at = |j: usize| {
                    let (x, z) = points[j % n];
                    vec3(x as f32, 0., z as f32)
                };
                let (a, b, c, d) = (at(i + n - 1), at(i), at(i + 1), at(i + 2));
                for j in 0..160 {
                    let t = j as f32 / 160.;
                    let mut p = b + 0.5
                        * t
                        * (c - a + t * (2. * a - 5. * b + 4. * c - d + t * (3. * (b - c) + d - a)));
                    if index != 1 {
                        p.y = (p.x * 0.01).sin() * if index == 3 { 4. } else { 15. } + p.z * 0.023;
                    }
                    raw.push(p);
                }
            }
            raw.push(raw[0]);
        } else {
            // Vary the radii and rhythm in each third of the route.
            let length = [12400, 0, 13200, 0, 10500, 0, 11200][index];
            let mut p = Vec3::ZERO;
            for i in 0..=length {
                let s = i as f32;
                let t = s / length as f32;
                let ease = ((s - 185.) / 220.).clamp(0., 1.);
                let (heading, grade) = match index {
                    0 => (
                        0.56 * (s * 0.0045).sin()
                            + 0.32 * (s * 0.011).sin()
                            + 0.14 * (s * 0.021).sin(),
                        0.052 * (s * 0.007).sin() + 0.025 * (s * 0.017).sin(),
                    ),
                    2 => (
                        0.85 * (s * 0.003).sin()
                            + 0.52 * (s * 0.009).sin()
                            + 0.24 * (s * 0.018).cos(),
                        0.066 * (s * 0.006).sin() - 0.019 * (s * 0.017).sin(),
                    ),
                    4 => (
                        1.16 * (s * 0.007).sin()
                            + 0.34 * (s * 0.015).cos()
                            + 0.2 * (s * 0.025).sin(),
                        0.04 + 0.08 * (s * 0.008).sin(),
                    ),
                    _ => (
                        1.1 * (s * 0.005).sin()
                            + 0.45 * (s * 0.013).sin()
                            + 0.18 * (s * 0.025).sin(),
                        0.055 + 0.06 * (s * 0.012).sin(),
                    ),
                };
                let h = heading * ease * (0.8 + 0.35 * t);
                raw.push(p);
                p += vec3(h.sin(), grade * ease, h.cos()).normalize();
            }
        }
        let mut arc = vec![0.];
        for w in raw.windows(2) {
            arc.push(arc.last().unwrap() + w[0].distance(w[1]));
        }
        let len = *arc.last().unwrap();
        let count = (len / 5.).round() as usize;
        let step = len / count as f32;
        let mut path = Vec::new();
        let mut j = 0;
        for i in 0..=count {
            let s = i as f32 * step;
            while j + 2 < arc.len() && arc[j + 1] < s {
                j += 1
            }
            path.push(raw[j].lerp(raw[j + 1], (s - arc[j]) / (arc[j + 1] - arc[j])));
        }
        let at = |i: i32| {
            path[if circuit {
                i.rem_euclid(count as i32)
            } else {
                i.clamp(0, count as i32)
            } as usize]
        };
        let dir = |i: i32| {
            let k = if circuit { i } else { i.clamp(0, count as i32) };
            (at(k + 1) - at(k - 1)).normalize()
        };
        let samples = (0..=count as i32)
            .map(|i| {
                let z = dir(i);
                let x = Vec3::Y.cross(z).normalize();
                let y = z.cross(x);
                let curve = (dir(i + 2) - dir(i - 2)).dot(x) / (4. * step);
                let bank = -(curve * 8.).clamp(-0.105, 0.105);
                Frame {
                    p: at(i),
                    q: Quat::from_mat3(&Mat3::from_cols(x, y, z)) * Quat::from_rotation_z(bank),
                    curve,
                }
            })
            .collect();
        Self {
            index,
            circuit,
            len,
            step,
            samples,
        }
    }
    pub fn frame(&self, s: f32) -> Frame {
        let u = if self.circuit {
            s.rem_euclid(self.len)
        } else {
            s.clamp(0., self.len)
        };
        let f = u / self.step;
        let i = (f as usize).min(self.samples.len() - 2);
        let t = f - i as f32;
        let (a, b) = (self.samples[i], self.samples[i + 1]);
        Frame {
            p: a.p.lerp(b.p, t) + a.dir() * (if self.circuit { 0. } else { s - u }),
            q: a.q.lerp(b.q, t),
            curve: a.curve + (b.curve - a.curve) * t,
        }
    }
    pub fn delta(&self, a: f32, b: f32) -> f32 {
        if self.circuit {
            (a - b + self.len * 0.5).rem_euclid(self.len) - self.len * 0.5
        } else {
            a - b
        }
    }
    pub fn locate(&self, p: Vec3, guess: f32) -> f32 {
        let mut s = guess;
        for _ in 0..2 {
            let f = self.frame(s);
            s += (p - f.p).dot(f.dir());
        }
        s
    }
    pub fn tunnel(&self, s: f32) -> bool {
        match self.index {
            0 => (2380.0..2630.0).contains(&s) || (9400.0..9730.0).contains(&s),
            4 | 6 => (1370.0..1660.0).contains(&s.rem_euclid(3500.)),
            _ => false,
        }
    }
    pub fn bridge(&self, s: f32) -> bool {
        self.index == 0 && ((670.0..1120.0).contains(&s) || (6800.0..7450.0).contains(&s))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joins() {
        for i in 0..7 {
            let r = Track::new(i);
            for j in 1..120 {
                let s = r.len * j as f32 / 120.;
                let f = r.frame(s);
                assert!((r.locate(f.at(3., 0.), s - 0.5) - s).abs() < 0.03);
                assert!((f.dir().length() - 1.).abs() < 0.001);
            }
            if r.circuit {
                assert!(r.frame(0.).p.distance(r.frame(r.len).p) < 0.01)
            }
        }
    }
}
