use crate::controls::Access;
use crate::{sim::*, track::*};
use rapier3d::prelude::{PhysicsWorld, RigidBodyHandle};
use serde::{Deserialize, Serialize};
pub const SHADOW_MODES: [&str; 3] = ["Simple", "512 x 512   PCF", "1024 x 1204   PCF"];
pub const MODES: [&str; 4] = ["Time Trial", "Head to Head", "Single Race", "Championship"];
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Setup {
    pub course: usize,
    pub mode: usize,
    pub ids: [usize; 2],
    pub split: bool,
    pub laps: usize,
    pub level: usize,
    pub aids: Assists,
}
impl Default for Setup {
    fn default() -> Self {
        Self {
            course: 0,
            mode: 1,
            ids: [6, 7],
            split: false,
            laps: 3,
            level: 1,
            aids: Assists::default(),
        }
    }
}
impl Setup {
    pub fn event(self) -> usize {
        if self.mode == 3 {
            [1, 0, 1, 2, 0, 2][self.course]
        } else {
            self.mode
        }
    }
    pub fn players(self) -> usize {
        if self.split { 2 } else { 1 }
    }
    pub fn laps(self) -> usize {
        if self.course % 2 == 0 {
            1
        } else if self.mode == 3 {
            if self.course == 1 { 1 } else { 3 }
        } else {
            self.laps
        }
    }
    pub fn field(self) -> usize {
        [1, 2, 8][self.event()]
    }
    pub fn normalize(&mut self, open: bool) {
        self.course %= if open && self.mode != 3 { 7 } else { 6 };
        if self.mode == 3 {
            let c = self.course / 2;
            if class(self.ids[0]) != c {
                self.ids[0] = c * 3;
            }
        }
        if self.mode == 0 || self.mode == 3 {
            self.split = false;
        }
    }
}
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Tape {
    pub course: usize,
    pub frames: Vec<Vec<Motion>>,
}
impl Tape {
    pub fn frame(&self, t: f32) -> Vec<Motion> {
        if self.frames.is_empty() {
            return vec![];
        }
        let end = self.frames.len() - 1;
        let i = (t as usize).min(end);
        let a = &self.frames[i];
        let b = &self.frames[(i + 1).min(end)];
        a.iter()
            .zip(b)
            .map(|(a, b)| a.blend(*b, t.fract()))
            .collect()
    }
}
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Record {
    pub time: f32,
    pub top: f32,
    pub lap: f32,
    pub ghost: Vec<Motion>,
}
#[derive(Serialize, Deserialize)]
pub struct Profile {
    pub setup: Setup,
    pub wins: u8,
    pub cover: usize,
    pub records: Vec<Record>,
    pub clips: [Option<Tape>; 3],
    pub cursor: usize,
    pub music: bool,
    pub voice: bool,
    pub camera: [usize; 2],
    pub fast: bool,
    pub shadows: usize,
    pub far_shadows: usize,
    pub super_retro: bool,
    pub access: Access,
    pub split_clips: [bool; 3],
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            setup: Setup::default(),
            wins: 0,
            cover: 6,
            records: vec![Record::default(); 7 * 5],
            clips: Default::default(),
            cursor: 0,
            music: true,
            voice: true,
            camera: [0, 0],
            fast: false,
            shadows: 1,
            far_shadows: 1,
            super_retro: false,
            access: Access::default(),
            split_clips: [false; 3],
        }
    }
}
impl Profile {
    pub fn key(&self) -> usize {
        self.setup.course * 5 + self.setup.laps() - 1
    }
    pub fn highlight(&mut self, t: &Tape) {
        let start = t.frames.len().saturating_sub(600);
        self.split_clips[self.cursor] =
            self.setup.split && t.frames.first().is_some_and(|f| f.len() > 1 && f[1].id < 8);
        self.clips[self.cursor] = Some(Tape {
            course: t.course,
            frames: t.frames[start..].to_vec(),
        });
        self.cursor = (self.cursor + 1) % 3;
    }
    pub fn finish(&mut self, r: &Race) {
        let c = &r.drivers[0];
        if r.cfg.mode == 3 && r.passed() {
            self.wins |= 1 << r.cfg.course;
            self.cover = c.m.id;
        }
        if r.cfg.mode == 0 && r.finish[0] > 0. {
            let k = r.cfg.course * 5 + r.cfg.laps() - 1;
            let best = &mut self.records[k];
            best.top = best.top.max(c.top);
            if best.lap == 0. || r.best_lap[0] < best.lap {
                best.lap = r.best_lap[0];
            }
            if best.time == 0. || r.finish[0] < best.time {
                best.time = r.finish[0];
                best.ghost = r.tape.frames.iter().map(|v| v[0]).collect();
            }
        }
    }
    pub fn bytes(&self) -> Vec<u8> {
        let mut data = b"SC95\x05".to_vec();
        data.extend(postcard::to_allocvec(self).unwrap());
        data
    }
    pub fn decode(b: &[u8]) -> Option<Self> {
        // Versions 2, 3 and 4 appended near shadows, far shadows and Super Retro.
        let (&version, payload) = b.strip_prefix(b"SC95")?.split_first()?;
        let legacy;
        let data = match version {
            5 => payload,
            1..=4 => {
                let defaults = [1u8, 1, 0];
                let extension = postcard::to_allocvec(&(Access::default(), [false; 3])).ok()?;
                legacy = [payload, &defaults[version as usize - 1..], &extension].concat();
                &legacy
            }
            _ => return None,
        };
        let (mut p, tail): (Self, _) = postcard::take_from_bytes(data).ok()?;
        if version < 5 {
            // Older recordings have no second-driver flag. Only road duels
            // with two separate patrols are unambiguous.
            for (i, t) in p.clips.iter().enumerate() {
                p.split_clips[i] = t
                    .as_ref()
                    .and_then(|t| t.frames.first())
                    .is_some_and(|v| matches!(v.len(), 20 | 21) && v[1].id < 8);
            }
        }
        let valid = |m: &Motion| {
            m.id < 12
                && m.p.is_finite()
                && m.p.abs().max_element() < 1e6
                && m.q.is_finite()
                && m.q.is_normalized()
                && [m.s, m.x, m.v, m.steer, m.spin]
                    .iter()
                    .chain(&m.wheels)
                    .all(|x| x.is_finite() && x.abs() < 1e8)
        };
        (tail.is_empty()
            && p.access.valid()
            && (p.setup.course != 6 || p.wins == 63)
            && p.shadows < SHADOW_MODES.len()
            && p.far_shadows <= 2
            && p.wins <= 63
            && p.records.len() == 35
            && p.clips.iter().enumerate().all(|(slot, t)| {
                let Some(t) = t else {
                    return !p.split_clips[slot];
                };
                let Some(first) = t.frames.first() else {
                    return false;
                };
                let drivers = 1 + p.split_clips[slot] as usize;
                first.len() >= drivers
                    && first.len() <= 26
                    && first[..drivers].iter().all(|m| m.id < 8)
                    && t.course < 7
                    && !t.frames.is_empty()
                    && t.frames.len() <= 600
                    && t.frames.iter().all(|v| {
                        v.len() == first.len()
                            && v.iter().zip(first).all(|(m, a)| m.id == a.id && valid(m))
                    })
            })
            && p.records.iter().all(|r| {
                [r.time, r.top, r.lap]
                    .iter()
                    .all(|n| n.is_finite() && *n >= 0.)
                    && r.ghost.len() <= 24000
                    && r.ghost.iter().all(|m| m.id < 8 && valid(m))
            })
            && (!p.setup.split || matches!(p.setup.mode, 1 | 2))
            && (p.setup.mode != 3
                || p.setup.course < 6 && class(p.setup.ids[0]) == p.setup.course / 2)
            && p.cursor < 3
            && p.cover < 8
            && p.setup.ids.iter().all(|&x| x < 8)
            && p.setup.mode < 4
            && p.setup.level < 3
            && (1..=5).contains(&p.setup.laps)
            && p.setup.course < 7
            && p.camera.iter().all(|&x| x < 3))
        .then_some(p)
    }
}
// A radar reading schedules the next trap independently of the cruiser
// in the world. The latter must stay in the mirror and on the replay tape.
const SHOULDER: f32 = 6.8;
const FOLLOW: f32 = 5.3;
const OUT_OF_VIEW: f32 = 600.; // 530 m far plane plus camera offsets and car length

#[derive(Default, Clone, Copy)]
pub struct Patrol {
    pub tickets: u8,
    pub pursuing: bool,
    pub notice: &'static str,
    pub timer: f32,
    pub next: f32,
    pub chase: f32,
    pub near: f32,
    pub hold: f32,
    unit: usize,
    retired: bool,
}
impl Patrol {
    // A parked unit waits for the driver to clear its nose. Limit steering
    // with road speed so a stopped car can't slide sideways or reverse.
    fn drive(o: &mut Motion, driver: Motion, chasing: bool) {
        let room = (driver.s - o.s - FOLLOW).max(0.);
        let target = if chasing {
            driver.x.clamp(-5.5, 5.5)
        } else {
            SHOULDER
        };
        let speed = if chasing {
            (o.v + DT * 9.7).min(62.)
        } else {
            (o.v - DT * 9.).max(0.)
        };
        let ds = (speed * DT).min(room);
        o.brake = o.v > ds / DT + 0.025;
        o.v = ds / DT;
        o.s += ds;
        let step = (ds * 0.26).min(4.5 * DT);
        let dx = ((target - o.x) * 2.4 * DT).clamp(-step, step);
        o.x += dx;
        o.steer += (dx.atan2(ds.max(0.02)) - o.steer) * (DT * 7.);
    }

    fn update(&mut self, m: Motion, o: &mut Motion) {
        self.timer = (self.timer - DT).max(0.);
        self.hold = (self.hold - DT).max(0.);
        if self.retired && !self.pursuing {
            Self::drive(o, m, false);
            return;
        }
        if !self.pursuing {
            self.near = self.next - m.s;
            if self.near < 22. && m.v * MPH > 85. {
                self.pursuing = true;
                self.chase = 0.;
                self.notice = "PATROL  /  BRAKE OR RUN";
                self.timer = 2.5;
            } else if self.near < 0. {
                self.retire(self.next + 2000.);
            }
            return;
        }

        self.chase += DT;
        Self::drive(o, m, true);
        self.near = m.s - o.s;
        let yield_now = self.chase < 3. && m.brake && m.v < 30.;
        let caught = self.chase > 3. && self.near >= 0. && self.near <= FOLLOW + 0.35;
        if caught || yield_now || self.near > 205. || self.chase > 23. {
            self.timer = 3.;
            self.notice = if yield_now {
                self.hold = 0.7;
                "WARNING  /  SLOW DOWN"
            } else if caught {
                self.tickets += 1;
                self.hold = 2.;
                if self.tickets == 2 {
                    "DISQUALIFIED"
                } else {
                    "TICKET  1 / 2"
                }
            } else {
                "PATROL LOST"
            };
            self.retire(m.s + 1800.);
        }
    }
    fn retire(&mut self, next: f32) {
        self.pursuing = false;
        self.retired = true;
        self.near = f32::INFINITY;
        self.next = next;
    }
}
pub struct Rival {
    pub m: Motion,
    body: RigidBodyHandle,
    skill: f32,
    lane: f32,
}
pub struct Race {
    pub cfg: Setup,
    pub road: Track,
    pub drivers: Vec<Car>,
    pub others: Vec<Rival>,
    pub police: [Patrol; 2],
    spare_patrol: Option<usize>,
    pub tick: i32,
    pub finish: [f32; 8],
    pub splits: [[f32; 5]; 2],
    pub best_lap: [f32; 2],
    pub tape: Tape,
    pub ended: bool,
    world: PhysicsWorld,
    pub pilot: bool,
}
impl Race {
    pub fn new(cfg: Setup) -> Self {
        let road = Track::new(cfg.course);
        let mut world = PhysicsWorld::new();
        world.integration_parameters.dt = DT;
        let mut drivers = vec![];
        let mut others = vec![];
        let mut spare_patrol = None;
        let field = cfg.field();
        let count = cfg.players();
        let mut add = |m: Motion, skill: f32, w: &mut PhysicsWorld| {
            others.push(Rival {
                body: proxy(m, w),
                lane: m.x,
                m,
                skill,
            })
        };
        for i in 0..field {
            let row = if field == 8 {
                if i < count { 7 - i } else { i - count }
            } else {
                i
            };
            let s = if field == 8 { -(row as f32) * 6. } else { 0. };
            let x = if field == 1 {
                0.
            } else if row % 2 == 0 {
                2.25
            } else {
                -2.25
            };
            let id = if i < count {
                cfg.ids[i]
            } else if cfg.mode == 3 {
                let base = (cfg.course / 2) * 3;
                base + (i + cfg.ids[0] - base) % if base == 6 { 2 } else { 3 }
            } else if field == 2 {
                cfg.ids[1]
            } else {
                (i + cfg.ids[0]) % 8
            };
            if i < count {
                drivers.push(physical(&road, s, x, id, &mut world));
            } else {
                add(
                    Motion::at(&road, s, x, id, 0.),
                    [0.60, 0.747, 0.91][cfg.level] - (row as f32) * 0.016,
                    &mut world,
                );
            }
        }
        if cfg.event() == 1 && !road.circuit {
            for i in 0..count {
                add(
                    Motion::at(&road, 680. + i as f32 * 40., SHOULDER, 10, 0.),
                    0.,
                    &mut world,
                );
            }
            for i in 0..count * 8 {
                let forward = i % 3 != 1;
                let lane = if forward { 4.55 } else { -4.55 };
                add(
                    Motion::at(
                        &road,
                        160. + i as f32 * 124.,
                        lane,
                        [8, 9, 11][i % 3],
                        if forward { 19. + (i % 4) as f32 } else { -24. },
                    ),
                    0.,
                    &mut world,
                );
            }
            // Keep one spare out of sight for widely separated split views.
            // Stable motion indices let replays interpolate both cruisers.
            if cfg.split {
                add(Motion::at(&road, -1000., SHOULDER, 10, 0.), 0., &mut world);
                spare_patrol = Some(others.len() - 1);
            }
        }
        Self {
            cfg,
            road,
            drivers,
            others,
            world,
            spare_patrol,
            police: std::array::from_fn(|i| Patrol {
                unit: field - count + i,
                next: 680. + i as f32 * 40.,
                near: 999.,
                ..Default::default()
            }),
            tick: -360,
            finish: [0.; 8],
            splits: [[0.; 5]; 2],
            best_lap: [0.; 2],
            tape: Tape {
                course: cfg.course,
                frames: vec![],
            },
            ended: false,
            pilot: false,
        }
    }
    pub fn time(&self) -> f32 {
        self.tick.max(0) as f32 * DT
    }
    pub fn total(&self) -> f32 {
        self.road.len * self.cfg.laps() as f32
    }
    pub fn motions(&self) -> Vec<Motion> {
        self.drivers
            .iter()
            .map(|c| c.m)
            .chain(self.others.iter().map(|o| o.m))
            .collect()
    }
    pub fn place(&self, i: usize) -> usize {
        let ms = self.motions();
        (0..self.cfg.field())
            .filter(|&j| {
                if self.finish[i] > 0. {
                    self.finish[j] > 0. && self.finish[j] < self.finish[i]
                } else {
                    self.finish[j] > 0. || self.finish[j] == 0. && ms[j].s > ms[i].s
                }
            })
            .count()
            + 1
    }
    pub fn outcome(&self) -> &'static str {
        let [a, b, ..] = self.finish;
        match (a > 0., b > 0.) {
            (true, true) if a == b => "DEAD HEAT",
            (true, true) if b < a => "PLAYER TWO WINS",
            (true, _) => "PLAYER ONE WINS",
            (_, true) => "PLAYER TWO WINS",
            _ => "NO FINISHERS",
        }
    }
    pub fn passed(&self) -> bool {
        if self.finish[0] <= 0. {
            return false;
        }
        match self.cfg.course {
            0 => self.place(0) == 1,
            1 => self.drivers[0].quarter_stop,
            2 => self.place(0) == 1 && self.police[0].tickets == 0,
            3 => self.place(0) <= 3,
            4 => {
                self.splits[0][..3]
                    .iter()
                    .filter(|&&v| v > 0. && v < 115.)
                    .count()
                    >= 2
            }
            5 => self.place(0) == 1,
            _ => false,
        }
    }
    pub fn cruiser(&self, i: usize) -> Option<Motion> {
        let unit = self.police[i].unit;
        self.others.get(unit).filter(|o| o.m.id == 10).map(|o| o.m)
    }
    fn update_patrols(&mut self) {
        let clear = |a: Motion, b: Motion| a.p.distance_squared(b.p) > OUT_OF_VIEW * OUT_OF_VIEW;
        for (i, car) in self.drivers.iter().enumerate() {
            let p = &mut self.police[i];
            let unit = &mut self.others[p.unit].m;
            p.update(car.m, unit);
            if !p.retired || !clear(car.m, *unit) || p.next > self.road.len {
                continue;
            }

            let post = Motion::at(&self.road, p.next, SHOULDER, 10, 0.);
            if self.drivers.iter().any(|d| !clear(d.m, post)) {
                // A second driver can be watching the next shoulder. If the
                // first driver catches up before it clears, skip that post.
                if !clear(car.m, post) {
                    p.next += 2000.;
                }
                continue;
            }
            if self.drivers.iter().any(|d| !clear(d.m, *unit)) {
                // Leave the original car with the trailing driver.
                let Some(spare) = &mut self.spare_patrol else {
                    continue;
                };
                if self
                    .drivers
                    .iter()
                    .any(|d| !clear(d.m, self.others[*spare].m))
                {
                    continue;
                }
                std::mem::swap(&mut p.unit, spare);
            }
            self.others[p.unit].m = post;
            p.retired = false;
            p.chase = 0.;
            p.near = post.s - car.m.s;
        }
    }
    pub fn pilot_input(&self, i: usize) -> Input {
        let c = &self.drivers[i];
        let m = &c.m;
        let mut u = autopilot(&self.road, m, i);
        let radar = self.police[i];
        if self.cfg.event() == 1 && !self.road.circuit && !radar.pursuing && radar.near < 206. {
            let limit = 81. / MPH;
            u.gas = u.gas.min(((limit - m.v) * 0.8).clamp(0., 1.));
            u.brake = u.brake.max(((m.v - limit) * 0.45).clamp(0., 1.));
        }
        if self.cfg.mode == 3 && self.cfg.course == 1 && c.quarter > 0. && !c.quarter_stop {
            u.brake = 1.;
            u.gas = 0.;
        }
        u
    }
    pub fn step(&mut self, mut controls: [Input; 2]) {
        if self.ended {
            return;
        }
        self.tick += 1;
        let count = self.drivers.len();
        let field = self.cfg.field();
        let total = self.total();
        if self.tick < 0 {
            return;
        }
        for i in 0..count {
            if self.pilot {
                controls[i] = self.pilot_input(i);
            }
            if self.police[i].hold > 0. || self.finish[i] != 0. {
                controls[i] = Input {
                    brake: 1.,
                    ..Default::default()
                };
            }
            self.drivers[i].forces(
                &self.road,
                &mut self.world,
                controls[i],
                if self.pilot {
                    Assists::default()
                } else {
                    self.cfg.aids
                },
            );
        }
        if self.cfg.event() == 1 && !self.road.circuit {
            self.update_patrols();
        }
        let t = &self.road;
        let mut cars = [Motion::default(); 26];
        for (i, c) in self.drivers.iter().enumerate() {
            cars[i] = c.m;
        }
        for (i, c) in self.others.iter().enumerate() {
            cars[i + count] = c.m;
        }
        let now = self.time();
        let live = count + self.others.len();
        for (k, o) in self.others.iter_mut().enumerate() {
            let i = k + count;
            let m = &mut o.m;
            if m.retired() {
                continue;
            }
            if i < field && self.finish[i] > 0. {
                // Coast off the racing line. Keep the same tape index until
                // neither driver's camera (including look-back) can see it.
                if cars[..count]
                    .iter()
                    .all(|d| d.p.distance_squared(m.p) > OUT_OF_VIEW.powi(2))
                {
                    m.p.y = -1000.;
                    m.v = 0.;
                    continue;
                }
                m.brake = true;
                m.v = (m.v - 5. * DT).max(0.);
                m.x += (m.x.signum() * SHOULDER - m.x).clamp(-2. * DT, 2. * DT);
                m.s += m.v * DT;
            } else if i < field {
                let mut target = corner_speed(t, m.s, m.v, TOP[m.id] as f32 / MPH) * o.skill;
                let mut lane = o.lane + 0.5 * (m.s * 0.019).sin();
                if self.cfg.event() == 1 && !t.circuit {
                    let radar = self.police[0].next - m.s;
                    if radar > 0. && radar < 190. {
                        target = target.min(82. / MPH);
                    }
                }
                for (j, a) in cars[..live].iter().enumerate() {
                    if i == j || a.id == 10 || self.finish.get(j).is_some_and(|&time| time != 0.) {
                        continue;
                    }
                    let ds = t.delta(a.s, m.s);
                    if ds > 0. && ds < 45. && (a.x - m.x).abs() < 2.25 {
                        lane = if a.x > 0. { -2.8 } else { 2.8 };
                        if ds < 10. {
                            target = target.min(a.v.max(8.));
                        }
                    }
                }
                let acc = (HP[m.id] as f32 * 630. / MASS[m.id] / m.v.max(18.)).min(6.4) * o.skill;
                m.brake = m.v > target + 1.;
                m.v += (target - m.v).clamp(-8. * DT, acc * DT);
                m.x += (lane - m.x).clamp(-3. * DT, 3. * DT);
                m.s += m.v * DT;
                if m.s >= total && self.finish[i] == 0. {
                    self.finish[i] = now;
                    for &collider in self.world.bodies[o.body].colliders() {
                        self.world.colliders[collider].set_enabled(false);
                    }
                }
            } else if m.id != 10 {
                m.s += m.v * DT;
                let anchor = cars[(k - field) % count].s;
                // A second player can be a kilometre behind the one this
                // vehicle follows. Only recycle outside *both* views. Choose
                // another clear station if the usual one is occupied.
                if m.s < anchor - 620. || m.s > anchor + 1900. {
                    let clear = |p| {
                        cars[..count]
                            .iter()
                            .all(|d| d.p.distance_squared(p) > OUT_OF_VIEW.powi(2))
                    };
                    if clear(m.p) {
                        for distance in [960., 780., 1160., 1450., 1720.] {
                            let s = anchor + distance + (k % 5) as f32 * 17.;
                            let p = t.frame(s).at(m.x, 0.52);
                            if clear(p)
                                && cars[..live].iter().enumerate().all(|(j, other)| {
                                    j == i || other.p.distance_squared(p) > 12. * 12.
                                })
                            {
                                m.s = s;
                                break;
                            }
                        }
                    }
                }
            }
            let f = t.frame(m.s);
            m.p = f.at(m.x, 0.52);
            m.q = if m.id == 10 && m.steer != 0. {
                f.q * glam::Quat::from_rotation_y(m.steer)
            } else if m.v < 0. {
                f.q * glam::Quat::from_rotation_y(std::f32::consts::PI)
            } else {
                f.q
            };
            m.spin += m.v.abs() * DT / 0.326;
            if i >= field {
                cars[i] = *m;
            }
            let b = &mut self.world.bodies[o.body];
            if b.translation().distance_squared(m.p) > 25. {
                b.set_position(m.pose(), true);
            }
            b.set_next_kinematic_position(m.pose());
        }
        self.world.step();
        for i in 0..count {
            let c = &mut self.drivers[i];
            c.read(t, &mut self.world);
            let parts = if t.circuit { self.cfg.laps() } else { 3 };
            for j in 0..parts {
                if c.m.s >= total * (j + 1) as f32 / parts as f32 && self.splits[i][j] == 0. {
                    let duration = now - self.splits[i][..j].iter().sum::<f32>();
                    self.splits[i][j] = duration;
                    if self.best_lap[i] == 0. || duration < self.best_lap[i] {
                        self.best_lap[i] = duration;
                    }
                }
            }
            if self.finish[i] == 0. {
                if self.police[i].tickets >= 2 {
                    self.finish[i] = -1.;
                } else if c.m.s >= total {
                    self.finish[i] = now;
                }
            }
        }
        if self.tick % 6 == 0 && self.tape.frames.len() < 24000 {
            self.tape.frames.push(self.motions());
        }
        self.ended = self.finish[..count].iter().all(|&x| x != 0.)
            || count == 2 && self.finish[..2].iter().any(|x| *x > 0. && now - x > 20.);
    }
}
pub fn corner_speed(t: &Track, s: f32, v: f32, top: f32) -> f32 {
    let mut target = top;
    for k in 0..6 {
        let d = k as f32 * (v * 0.59 + 6.);
        let curve = t.frame(s + d).curve.abs();
        target = target.min((10.3 / curve.max(0.0001) + d * 12.).sqrt());
    }
    target
}
pub fn autopilot(t: &Track, m: &Motion, i: usize) -> Input {
    let ahead = 8. + m.v.max(0.) * if t.circuit { 0.47 } else { 0.5 };
    let f = t.frame(m.s + ahead);
    let aim = f.at(
        if i == 0 {
            if t.circuit { 1.4 } else { 0.15 }
        } else {
            -1.4
        },
        0.52,
    );
    let local = m.q.inverse() * (aim - m.p);
    let limit = (0.53 / (1. + m.v * m.v * 0.0049)).max(0.034);
    let steer = (local.x * 5.3 / (ahead * ahead)
        + f.curve * (1.35 + if t.circuit { 0. } else { m.v * m.v * 0.0023 }))
        / limit;
    let goal = corner_speed(t, m.s, m.v, 78.)
        * if i == 0 {
            if t.circuit { 0.90 } else { 0.84 }
        } else {
            0.80
        };
    Input {
        gas: ((goal - m.v) * 0.65).clamp(0., 1.),
        brake: ((m.v - goal) * 0.28).clamp(0., 1.),
        steer: steer.clamp(-1., 1.),
        ..Default::default()
    }
}
