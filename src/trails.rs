//! Short, bounded wheel histories. Sample once per simulation tick across views.
use crate::{race::Race, roadsides::noise, sim::BASE, track::HALF};
use glam::Vec3;
use std::collections::VecDeque;

pub struct Trace {
    pub a: Vec3,
    pub b: Vec3,
    pub half: Vec3,
    pub born: f32,
}
pub struct Puff {
    pub pos: Vec3,
    pub drift: Vec3,
    pub born: f32,
    pub dust: bool,
}
#[derive(Default)]
pub struct Trails {
    pub rubber: VecDeque<Trace>,
    pub clouds: VecDeque<Puff>,
    previous: [Option<Vec3>; 4],
}
impl Trails {
    pub fn tick(&mut self, r: &Race) {
        let now = r.time();
        while self.rubber.front().is_some_and(|a| now - a.born > 18.) {
            self.rubber.pop_front();
        }
        while self.clouds.front().is_some_and(|a| now - a.born > 1.15) {
            self.clouds.pop_front();
        }
        if r.tick < 0 || r.tick % 3 != 0 {
            return;
        }
        for (i, car) in r.drivers.iter().enumerate() {
            let m = car.m;
            for j in 0..2 {
                let offset = if j == 0 { -0.77 } else { 0.77 };
                // Match the spring mount in Car::forces, including yaw
                // when sliding sideways. Project onto the banked pavement.
                let local = Vec3::new(offset, m.wheels[j + 2] - 0.52, -BASE[m.id] * 0.5);
                let patch = m.p + m.q * local;
                let s = r.road.locate(patch, m.s - BASE[m.id] * 0.5);
                let f = r.road.frame(s);
                let x = (patch - f.p).dot(f.right());
                let here = f.at(x, 0.037);
                let prev = &mut self.previous[i * 2 + j];
                let dust = x.abs() > HALF + 0.55 && !r.road.tunnel(s) && !r.road.bridge(s);
                if car.ground == 0
                    || m.v.abs() < 4.
                    || m.wheels[j + 2] <= -0.097
                    || !dust && car.slip < 0.39 && !car.last_input.hand
                {
                    *prev = None;
                    continue;
                }
                if !dust {
                    if let Some(a) = *prev {
                        if a.distance_squared(here) < 10. {
                            if self.rubber.len() >= 420 {
                                self.rubber.pop_front();
                            }
                            self.rubber.push_back(Trace {
                                a,
                                b: here,
                                half: f.right() * 0.106,
                                born: now,
                            });
                        }
                    }
                    *prev = Some(here);
                } else {
                    *prev = None;
                }
                if r.tick % 6 == 0 {
                    let seed = (2 * i + j) as i32 * 31249;
                    if self.clouds.len() >= 64 {
                        self.clouds.pop_front();
                    }
                    self.clouds.push_back(Puff {
                        pos: here + Vec3::Y * 0.115,
                        drift: f.right() * (noise(r.tick, seed) - 0.5) * 2.
                            + Vec3::Y * (1.21 + noise(r.tick, seed + 5))
                            + f.dir() * m.v * 0.15,
                        born: now,
                        dust,
                    });
                }
            }
        }
    }
}
