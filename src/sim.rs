//! Four sprung ray contacts and tire friction on Rapier chassis, SI units, +Z forward.
use crate::track::*;
use glam::{Quat, Vec3, vec3};
use rapier3d::prelude::{ColliderBuilder, PhysicsWorld, Pose, RigidBodyBuilder, RigidBodyHandle};
use serde::{Deserialize, Serialize};
pub const HZ: i32 = 120;
pub const DT: f32 = 1. / 120.;
pub const MPH: f32 = 2.236936;
pub const GEAR_SPEEDS: [f32; 6] = [0.25, 0.413, 0.592, 0.762, 0.916, 1.07];
pub const CARS: [&str; 8] = [
    "Kestrel RS",
    "Manta T4",
    "Sora GT",
    "Barron 440",
    "Meridian Six",
    "Tempest TT",
    "Vellaro V12",
    "Stratosfera X8",
];
pub const ENGINE: [&str; 8] = [
    "1.8L  I4  /  RWD",
    "2.0L  TURBO  /  RWD",
    "2.3L  TURBO  /  AWD",
    "7.2L  V8  /  RWD",
    "3.6L  FLAT 6  /  RWD",
    "3.0L  TWIN TURBO  /  RWD",
    "5.4L  V12  /  RWD",
    "4.0L  TWIN TURBO  /  AWD",
];
pub const MASS: [f32; 8] = [935., 1260., 1420., 1650., 1310., 1550., 1490., 1580.];
pub const HP: [u32; 8] = [171, 235, 271, 375, 324, 395, 511, 552];
pub const RED: [u32; 8] = [7300, 7200, 7000, 5800, 7400, 7000, 8300, 7800];
pub const TOP: [u32; 8] = [139, 153, 156, 171, 177, 181, 204, 211];
pub const BASE: [f32; 8] = [2.28, 2.48, 2.58, 2.69, 2.34, 2.61, 2.56, 2.66];
pub const CLASS: [&str; 3] = ["SPORT", "GRAND TOURING", "EXOTIC"];
pub fn class(id: usize) -> usize {
    if id < 3 {
        0
    } else if id < 6 {
        1
    } else {
        2
    }
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Input {
    pub gas: f32,
    pub brake: f32,
    pub steer: f32,
    pub shift: i32,
    pub hand: bool,
    pub reset: bool,
    pub horn: bool,
    pub rear: bool,
}
#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct Assists {
    pub auto: bool,
    pub abs: bool,
    pub tc: bool,
}
impl Default for Assists {
    fn default() -> Self {
        Self {
            auto: true,
            abs: true,
            tc: true,
        }
    }
}
#[derive(Default, Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Motion {
    pub p: Vec3,
    pub q: Quat,
    pub s: f32,
    pub x: f32,
    pub v: f32,
    pub steer: f32,
    pub wheels: [f32; 4],
    pub spin: f32,
    pub id: usize,
    pub brake: bool,
}
impl Motion {
    pub fn at(t: &Track, s: f32, x: f32, id: usize, v: f32) -> Self {
        let f = t.frame(s);
        Self {
            p: f.at(x, 0.52),
            q: if v < 0. {
                f.q * Quat::from_rotation_y(std::f32::consts::PI)
            } else {
                f.q
            },
            s,
            x,
            v,
            id,
            ..Default::default()
        }
    }
    // Retired racers keep their recording slot, clear of the road and cameras.
    pub fn retired(self) -> bool {
        self.p.y < -900.
    }
    pub fn pose(self) -> Pose {
        Pose::from_parts(self.p, self.q)
    }
    pub fn blend(self, b: Self, w: f32) -> Self {
        if self.p.distance_squared(b.p) > 225. {
            return self;
        }
        Self {
            p: self.p.lerp(b.p, w),
            q: self.q.lerp(b.q, w),
            s: self.s + (b.s - self.s) * w,
            spin: self.spin + (b.spin - self.spin) * w,
            wheels: std::array::from_fn(|i| self.wheels[i] + (b.wheels[i] - self.wheels[i]) * w),
            ..self
        }
    }
}
pub struct Car {
    pub m: Motion,
    pub body: RigidBodyHandle,
    pub gear: i32,
    pub rpm: f32,
    pub slip: f32,
    pub hit: f32,
    pub ground: u8,
    pub last_input: Input,
    pub time: f32,
    pub top: f32,
    pub quarter: f32,
    pub sprint: f32,
    pub century: f32,
    pub stop: f32,
    pub quarter_stop: bool,
    brake_start: f32,
    stopping: Option<f32>,
    shift_delay: f32,
    stranded: f32,
}
pub fn physical(t: &Track, s: f32, x: f32, id: usize, w: &mut PhysicsWorld) -> Car {
    let m = Motion::at(t, s, x, id, 0.);
    let body = w.bodies.insert(
        RigidBodyBuilder::dynamic()
            .pose(m.pose())
            .angular_damping(0.8)
            .can_sleep(false),
    );
    w.colliders.insert_with_parent(
        ColliderBuilder::cuboid(0.92, 0.36, 2.07)
            .mass(MASS[id])
            .restitution(0.12)
            .friction(0.25),
        body,
        &mut w.bodies,
    );
    Car {
        m,
        body,
        gear: 1,
        rpm: 950.,
        slip: 0.,
        hit: 0.,
        ground: 0,
        last_input: Input::default(),
        time: 0.,
        top: 0.,
        quarter: 0.,
        sprint: 0.,
        century: 0.,
        stop: 0.,
        quarter_stop: false,
        brake_start: 0.,
        stopping: None,
        shift_delay: 0.,
        stranded: 0.,
    }
}
pub fn proxy(m: Motion, w: &mut PhysicsWorld) -> RigidBodyHandle {
    let h = w
        .bodies
        .insert(RigidBodyBuilder::kinematic_position_based().pose(m.pose()));
    w.colliders.insert_with_parent(
        ColliderBuilder::cuboid(0.94, 0.42, 2.17)
            .friction(0.18)
            .restitution(0.08),
        h,
        &mut w.bodies,
    );
    h
}
impl Car {
    pub fn engine_load(&self) -> f32 {
        if self.shift_delay > 0. {
            0.
        } else if self.gear < 0 {
            self.last_input.gas.max(self.last_input.brake)
        } else {
            self.last_input.gas
        }
    }
    pub fn reset(&mut self, t: &Track, w: &mut PhysicsWorld) {
        let m = Motion::at(
            t,
            self.m.s.max(-45.),
            self.m.x.clamp(-3., 3.),
            self.m.id,
            0.,
        );
        let b = &mut w.bodies[self.body];
        b.set_position(m.pose(), true);
        b.set_linvel(Vec3::ZERO, true);
        b.set_angvel(Vec3::ZERO, true);
        self.m = m;
        self.gear = 1;
        self.stranded = 0.;
        self.stopping = None;
    }
    pub fn forces(&mut self, t: &Track, w: &mut PhysicsWorld, u: Input, opt: Assists) {
        if u.reset || self.stranded > 1.6 {
            self.reset(t, w)
        }
        let m = &mut self.m;
        let id = m.id;
        let mass = MASS[id];
        let b = &mut w.bodies[self.body];
        b.reset_forces(false);
        b.reset_torques(false);
        let f = t.frame(m.s);
        let up = m.q * Vec3::Y;
        let fw = m.q * Vec3::Z;
        let v = b.linvel().dot(fw);
        let speed = v.abs();
        let max = TOP[id] as f32 / MPH;
        let red = RED[id] as f32;
        self.shift_delay = (self.shift_delay - DT).max(0.);
        if opt.auto {
            if v < 0.6
                && u.brake > 0.5
                && u.gas < 0.1
                && self.time > 0.
                && m.v.abs() < 0.55
                && self.last_input.brake < 0.1
            {
                self.gear = -1;
            }
            if self.gear == -1 && u.gas > 0.1 {
                self.gear = 1
            }
            if self.gear > 0 && self.shift_delay == 0. {
                let r = speed / (max * GEAR_SPEEDS[(self.gear - 1) as usize]);
                if r > 0.947 && self.gear < 6 {
                    self.gear += 1;
                    self.shift_delay = 0.15;
                } else if r < 0.53 && self.gear > 1 {
                    self.gear -= 1;
                    self.shift_delay = 0.1;
                }
            }
        } else if u.shift != 0 {
            self.gear = (self.gear + u.shift).clamp(-1, 6);
            self.shift_delay = 0.13;
        }
        let rev = self.gear < 0;
        let gas = if rev && opt.auto { u.brake } else { u.gas };
        let braking = if rev && opt.auto { u.gas } else { u.brake };
        let range = if rev {
            16.
        } else {
            max * GEAR_SPEEDS[(self.gear.max(1) - 1) as usize]
        };
        let r = if self.gear == 0 { gas } else { speed / range };
        self.rpm += ((r * red).clamp(900. + gas * 1250., red) - self.rpm) * 0.18;
        let thrust = if self.gear == 0 || r > 1. || self.shift_delay > 0. {
            0.
        } else {
            let peak = HP[id] as f32 * 642.;
            gas * (peak / (range * 0.68)).min(mass * 10.5)
                * (0.69 + 0.31 * (r * 2.5).min(1.))
                * (if rev { -0.5 } else { 1. })
        };
        let limit = (0.53 / (1. + speed * speed * 0.0049)).max(0.034);
        let target = u.steer * limit;
        m.steer += (target - m.steer)
            * (if target.abs() > m.steer.abs() {
                0.063
            } else {
                0.13
            });
        if !m.brake && braking > 0.1 {
            self.brake_start = m.s;
        }
        m.brake = braking > 0.1 || u.hand;
        self.last_input = u;
        self.ground = 0;
        self.slip *= 0.93;
        self.hit = (self.hit - DT).max(0.);
        // Spring equilibrium sag is 10 cm. Velocity at the contact includes pitch and roll.
        for k in 0..4 {
            let front = k < 2;
            let offset = vec3(
                if k % 2 == 0 { -0.77 } else { 0.77 },
                0.,
                BASE[id] * if front { 0.5 } else { -0.5 },
            );
            let mount = m.p + m.q * offset;
            let g = t.frame(m.s + offset.z * fw.dot(f.dir()));
            let normal = g.up();
            let lateral = (mount - g.p).dot(g.right());
            let rumble = if lateral.abs() > HALF && lateral.abs() < HALF + 0.55 {
                0.035 * (0.7 + 0.3 * (m.s * 1.8).sin())
            } else {
                0.
            };
            let length = ((mount - g.p).dot(normal) - rumble) / up.dot(normal).max(0.3);
            let travel = (0.52 - length).clamp(-0.10, 0.13);
            m.wheels[k] = travel;
            if length >= 0.62 || up.dot(normal) < 0.48 {
                continue;
            }
            let patch = mount - up * length;
            let vel = b.velocity_at_point(patch);
            let spring = mass
                * 0.25
                * (98.1 * (0.1 + travel) - 11.8 * vel.dot(normal) + 300. * (0.39 - length).max(0.));
            let load = spring.clamp(0., mass * 11.);
            if load <= 0. {
                continue;
            }
            self.ground += 1;
            let rolling = if front {
                m.q * Quat::from_rotation_y(m.steer) * Vec3::Z
            } else {
                fw
            };
            let right = normal.cross(rolling).normalize_or_zero();
            let along = right.cross(normal);
            let grip = load
                * ([1.11, 1.13, 1.12, 1.07, 1.18, 1.14, 1.23, 1.24][id])
                * if lateral.abs() > HALF + 0.55 {
                    0.48
                } else {
                    1.
                };
            let factor = if id == 2 || id == 7 {
                0.25
            } else if front {
                0.
            } else {
                0.5
            };
            let drive = thrust * factor;
            let brake = mass * braking * if front { 3.9 } else { 2.15 };
            let lock = u.hand && !front;
            let slip = vel.dot(right) / speed.max(4.5);
            let mut side = -slip * (if front { 10.4 } else { 12.8 }) * grip;
            if lock || (!opt.abs && brake > grip * 1.1) || (!opt.tc && drive > grip * 1.12) {
                side *= 0.18;
                self.slip = 1.;
            }
            let mut long = drive - (if lock { grip } else { brake }) * (v * 3.).clamp(-1., 1.);
            if opt.abs && !lock {
                long = long.max(-0.94 * grip);
            }
            if opt.tc {
                long = long.min(0.96 * grip);
            }
            self.slip = self.slip.max((slip.abs() * 6. - 0.45).clamp(0., 1.));
            let scale = (grip / (long * long + side * side + 0.001).sqrt()).min(1.);
            b.add_force_at_point(
                normal * load + (right * side + along * long) * scale,
                patch,
                true,
            );
        }
        let drag = HP[id] as f32 * 642. / (max * max * max);
        let roll = if m.x.abs() > HALF + 0.5 {
            0.099
        } else {
            0.0045
        };
        b.add_force(-b.linvel() * (drag * speed + roll * mass), true);
        // Soft stability control damps excess yaw without forcing cars onto the racing line.
        if self.ground >= 2 {
            let yaw = b.angvel().dot(up);
            let yaw_target = (v * m.steer / BASE[id]).clamp(-1.4, 1.4);
            b.add_torque(
                up * (yaw_target - yaw) * mass * if u.hand { 0.4 } else { 2.35 },
                true,
            );
        }
    }
    pub fn read(&mut self, t: &Track, w: &mut PhysicsWorld) {
        let m = &mut self.m;
        let b = &mut w.bodies[self.body];
        let old = m.v;
        m.p = b.translation();
        m.q = *b.rotation();
        m.s = t.locate(m.p, m.s);
        let f = t.frame(m.s);
        m.x = (m.p - f.p).dot(f.right());
        m.v = b.linvel().dot(m.q * Vec3::Z);
        if (old - m.v).abs() > 3. {
            self.hit = 0.42;
            self.stopping = None;
        }
        if m.x.abs() > HALF + 1.45 {
            let side = f.right() * m.x.signum();
            let inward = b.linvel().dot(side).max(0.);
            if inward > 1.0 {
                self.hit = 0.36;
            }
            m.p -= side * (m.x.abs() - HALF - 1.44);
            b.set_translation(m.p, true);
            b.set_linvel(
                b.linvel() * (1. - (inward * 0.008).min(0.24)) - side * inward * 1.12,
                true,
            );
            let correction = (0.045 + inward * 0.022).min(0.62);
            b.set_rotation(m.q.lerp(f.q, correction), true);
        }
        if m.s < -48.
            || m.q.mul_vec3(Vec3::Y).dot(f.up()) < 0.55
            || (m.p - f.p).dot(f.up()) < 0.
            || fw_dot(m, f) < -0.15
        {
            self.stranded += DT;
        } else {
            self.stranded = 0.;
        }
        m.spin += m.v * DT / 0.326;
        self.top = self.top.max(m.v * MPH);
        self.time += DT;
        if self.sprint == 0. && m.v * MPH >= 60. {
            self.sprint = self.time;
        }
        if self.century == 0. && m.v * MPH >= 100. {
            self.century = self.time;
        }
        if self.quarter == 0. && m.s >= 402.336 {
            self.quarter = self.time;
        }
        if old * MPH >= 60. && m.v * MPH < 60. && m.brake {
            self.stopping = Some(m.s);
        }
        if !m.brake || self.hit > 0. || self.last_input.hand {
            self.stopping = None;
        }
        if let Some(s) = self.stopping {
            if m.v.abs() < 0.4 {
                self.stop = (m.s - s).max(0.);
                self.quarter_stop |=
                    self.quarter > 0. && self.brake_start >= 402.336 && self.stop > 0.;
                self.stopping = None;
            }
        }
    }
}
fn fw_dot(m: &Motion, f: Frame) -> f32 {
    (m.q * Vec3::Z).dot(f.dir())
}
