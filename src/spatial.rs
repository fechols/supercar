//! Mono emitters. Zeus spatializes each output separately before the stereo limiter.
use crate::{
    camera::view,
    motor::{Motor, RATE, exhaust_rpm, gain},
    race::Race,
    sim::{GEAR_SPEEDS, MPH, Motion, RED, TOP},
    siren::Siren,
};
use glam::{Vec3, vec3};
use std::f32::consts::{SQRT_2, TAU};

pub const QUANTUM: usize = 128;
// Stable indices match Race::motions, including the spare split-screen patrol.
// The last eight planes are two independent sets of driver effects.
pub const ENGINES: usize = 2 + 16 + 3;
pub const TIRES: usize = ENGINES;
pub const IMPACT: usize = TIRES + 2;
pub const HORN: usize = IMPACT + 2;
pub const SIREN: usize = HORN + 2;
pub const PLANES: usize = SIREN + 2;
pub type Block = [[f32; QUANTUM]; PLANES];

#[derive(Default, Clone, Copy)]
pub struct Controls {
    pub level: f32,
    pub pitch: f32,
    pub load: f32,
    pub voice: usize,
}

#[derive(Default, Clone, Copy)]
pub struct Emitter {
    /// Web Audio listener space. Positive X goes right, negative Z goes forward.
    pub position: Vec3,
    pub sound: Controls,
}

#[derive(Clone, Copy)]
struct Listener {
    eye: Vec3,
    right: Vec3,
    up: Vec3,
    ahead: Vec3,
    velocity: Vec3,
    bias: f32,
}
impl Listener {
    fn new(r: &Race, i: usize, cam: usize, steady: bool) -> Self {
        let d = &r.drivers[i];
        let (eye, aim) = view(
            &r.road,
            r.road.frame(d.m.s),
            d.m,
            cam,
            d.last_input.rear,
            r.cfg.split,
            steady,
        );
        let ahead = (aim - eye).normalize();
        let right = Vec3::Y.cross(ahead).normalize();
        Self {
            eye,
            right,
            up: ahead.cross(right),
            ahead,
            velocity: d.m.q * Vec3::Z * d.m.v,
            bias: if !r.cfg.split {
                0.
            } else if i == 0 {
                -0.38
            } else {
                0.38
            },
        }
    }
    fn place(self, p: Vec3, sound: Controls) -> Emitter {
        let v = p - self.eye;
        let position = vec3(
            v.dot(self.right) + self.bias * v.length(),
            v.dot(self.up),
            -v.dot(self.ahead),
        );
        Emitter { position, sound }
    }
    fn doppler(self, m: Motion) -> f32 {
        // Oncoming traffic has already been turned around in its road frame.
        let ray = (m.p - self.eye).normalize_or_zero();
        let source = m.q * Vec3::Z * m.v.abs();
        ((343. + self.velocity.dot(ray)) / (343. + source.dot(ray))).clamp(0.76, 1.26)
    }
}

fn engine_pos(m: Motion) -> Vec3 {
    let z = if matches!(m.id, 4 | 6 | 7) {
        -1.18
    } else {
        1.1
    };
    m.p + m.q * vec3(0., -0.08, z)
}

// Kinematic cars have road speed and braking rather than a transmission.
// Estimate the gear from the same speed fractions as the driver gearbox.
fn passing_engine(m: Motion, distance: f32, doppler: f32) -> Controls {
    let voice = match m.id {
        8 => 1,
        9 | 10 => 3,
        11 => 5,
        id => id,
    };
    let speed = m.v.abs();
    let fraction = speed * MPH / TOP[voice] as f32;
    let gear = GEAR_SPEEDS
        .into_iter()
        .find(|ratio| fraction < ratio * 0.947)
        .unwrap_or(GEAR_SPEEDS[5]);
    let rpm = (fraction / gear * RED[voice] as f32).max(900.);
    let power = if m.id < 8 || m.id == 10 { 0.32 } else { 0.235 };
    let load = if m.brake {
        0.
    } else {
        (speed * 0.03).min(if m.id < 8 || m.id == 10 { 0.82 } else { 0.5 })
    };
    let near = (1. - distance / 88.).max(0.) / (1. + distance * 0.063);
    Controls {
        level: power * near,
        pitch: exhaust_rpm(voice, rpm) * doppler,
        voice,
        load,
    }
}

pub fn emitters(r: &Race, cameras: [usize; 2]) -> [Emitter; PLANES] {
    emitters_for_view(r, cameras, false)
}
pub fn emitters_for_view(r: &Race, cameras: [usize; 2], steady: bool) -> [Emitter; PLANES] {
    let mut out = [Emitter::default(); PLANES];
    let first = Listener::new(r, 0, cameras[0], steady);
    let second = r.cfg.split.then(|| Listener::new(r, 1, cameras[1], steady));
    let closest = |p: Vec3| {
        second
            .filter(|b| p.distance_squared(b.eye) < p.distance_squared(first.eye))
            .unwrap_or(first)
    };
    let volume = if r.cfg.split { 0.78 } else { 1. };
    for (i, d) in r.drivers.iter().enumerate() {
        let listener = if i == 0 { first } else { second.unwrap() };
        let m = d.m;
        let load = d.engine_load();
        out[i] = listener.place(
            engine_pos(m),
            Controls {
                level: gain(load, r.cfg.split),
                pitch: exhaust_rpm(m.id, d.rpm),
                voice: m.id,
                load,
            },
        );
        let fx = |local, level, load| {
            listener.place(
                m.p + m.q * local,
                Controls {
                    level: volume * level,
                    load: volume * load,
                    ..Default::default()
                },
            )
        };
        out[TIRES + i] = fx(vec3(0., -0.48, -0.92), 0.0013 * m.v.abs(), d.slip);
        let side = if m.x.abs() > 6. { m.x.signum() } else { 0. };
        out[IMPACT + i] = fx(
            vec3(side, 0., if side == 0. { 1.95 } else { 0. }),
            d.hit * 1.44,
            0.,
        );
        out[HORN + i] = fx(
            vec3(0., 0.04, 1.9),
            if d.last_input.horn { 0.32 } else { 0. },
            0.,
        );
        if let Some(unit) = r.cruiser(i) {
            let patrol = r.police[i];
            let roof = unit.p + unit.q * Vec3::Y * 1.12;
            let ear = closest(roof);
            let distance = roof.distance(ear.eye);
            let level = if patrol.pursuing {
                0.255 * (1. - distance / 235.).max(0.)
            } else if patrol.chase > 0. {
                0.
            } else {
                0.215 * (1. - distance / 94.).max(0.) * (ear.velocity.length() / 10.).min(1.)
            };
            out[SIREN + i] = ear.place(
                roof,
                Controls {
                    level: volume * level,
                    pitch: ear.doppler(unit),
                    ..Default::default()
                },
            );
        }
    }
    for (index, rival) in r.others.iter().enumerate() {
        let m = rival.m;
        let pos = engine_pos(m);
        let ear = closest(pos);
        let distance = pos.distance(ear.eye);
        if distance < 88. {
            out[index + r.drivers.len()] =
                ear.place(pos, passing_engine(m, distance, ear.doppler(m)));
        }
    }
    out
}

pub fn apply_mix(inputs: &mut [Emitter; PLANES], players: usize, mix: [u8; 6]) {
    for (index, source) in inputs.iter_mut().enumerate() {
        let bus = if index < players {
            0
        } else if index < TIRES {
            1
        } else if index < SIREN {
            2
        } else {
            3
        };
        let level = mix[bus] as f32 / 10.;
        source.sound.level *= level;
        // The tyre hiss and the skid sound have independent envelopes.
        if (TIRES..IMPACT).contains(&index) {
            source.sound.load *= level;
        }
    }
}

pub struct Synth {
    engines: Vec<Motor>,
    levels: [f32; PLANES],
    slip: [f32; 2],
    sirens: [Siren; 2],
    horn: [f32; 2048],
    phase: [f32; 2],
    noise: [u32; 2],
    low: [f32; 2],
    tire_band: [f32; 2],
}

impl Default for Synth {
    fn default() -> Self {
        Self {
            engines: (0..ENGINES)
                .map(|i| {
                    Motor::new(match i {
                        0 => 0xc0521,
                        1 => 0x9a364,
                        _ => 0x58301 + i as u32 * 179,
                    })
                })
                .collect(),
            levels: [0.; PLANES],
            slip: [0.; 2],
            sirens: Default::default(),
            horn: std::array::from_fn(|i| {
                let a = i as f32 * TAU / 2048.;
                a.sin() + (a * 2.).sin() * 0.18
            }),
            phase: [0.; 2],
            noise: [23498752, 51783694],
            low: [0.; 2],
            tire_band: [0.; 2],
        }
    }
}
#[inline]
fn smooth(x: &mut f32, target: f32) -> f32 {
    *x += (target - *x) * 0.0018;
    if target == 0. && *x < 1e-6 {
        *x = 0.;
    }
    *x
}

impl Synth {
    // The SDK clears each output block before invoking the worklet. A
    // silent voice costs no oscillator or filter work. Centered mono
    // through the Zeus HRTF loses 3 dB per ear, restored before limiting.
    pub fn render(&mut self, values: &[Controls; PLANES], out: &mut Block) {
        for (j, motor) in self.engines.iter_mut().enumerate() {
            let value = values[j];
            let level = &mut self.levels[j];
            if value.level == 0. && *level < 0.0002 {
                *level = 0.;
                continue;
            }
            if value.level > 0. {
                motor.select(value.voice);
            }
            for sample in &mut out[j] {
                *sample =
                    SQRT_2 * motor.sample(value.pitch, value.load) * smooth(level, value.level);
            }
        }
        for j in 0..2 {
            let tire = values[TIRES + j];
            let crash = values[IMPACT + j];
            let horn = values[HORN + j];
            let siren = values[SIREN + j];
            for i in 0..QUANTUM {
                let noise = &mut self.noise[j];
                *noise ^= *noise << 13;
                *noise ^= *noise >> 17;
                *noise ^= *noise << 5;
                let n = *noise as i32 as f32 / 2147483648.;
                self.low[j] += (n - self.low[j]) * 0.16;
                let low = self.low[j];
                self.tire_band[j] += (low - self.tire_band[j]) * 0.055;
                let slip = smooth(&mut self.slip[j], tire.load);
                let wheel = low * smooth(&mut self.levels[TIRES + j], tire.level)
                    + (n * 0.032 + (low - self.tire_band[j]) * 0.30) * slip;
                out[TIRES + j][i] = SQRT_2 * wheel;
                out[IMPACT + j][i] =
                    SQRT_2 * low * smooth(&mut self.levels[IMPACT + j], crash.level);
                let phase = &mut self.phase[j];
                *phase += 350. * 2048. / RATE;
                if *phase >= 2048. {
                    *phase -= 2048.;
                }
                out[HORN + j][i] = SQRT_2
                    * self.horn[*phase as usize]
                    * smooth(&mut self.levels[HORN + j], horn.level);
                out[SIREN + j][i] = SQRT_2 * self.sirens[j].sample(siren.level, siren.pitch);
            }
        }
    }
}
