//! A low-register exhaust voice for the 48 kHz Zeus worklet.
//! One cycle covers two crank revolutions. Only the sound is re-pitched.
use crate::sim::RED;
use std::f32::consts::TAU;

pub const RATE: f32 = 48_000.;
// Gain before stereo panning. Keep engine braking present on a throttle lift.
pub fn gain(load: f32, split: bool) -> f32 {
    (0.58 + 0.27 * load) * if split { 0.78 } else { 1. }
}

// Link the two channels. Keep normal exhaust transients linear, then roll
// peaks gently toward 0.98 when loud impacts, horns or two motors coincide.
#[inline]
pub fn limit(mut channels: [f32; 2]) -> [f32; 2] {
    let peak = channels[0].abs().max(channels[1].abs());
    if peak > 0.79 {
        let excess = peak - 0.79;
        let gain = (0.79 + 0.19 * excess / (0.19 + excess)) / peak;
        channels[0] *= gain;
        channels[1] *= gain;
    }
    channels
}
const IDLE: [f32; 8] = [730., 715., 700., 565., 655., 675., 640., 610.];
const LIMIT: [f32; 8] = [4000., 3920., 3820., 3120., 3680., 3780., 3850., 3560.];
const PIPE: [f32; 8] = [1.15, 1.07, 1.03, 0.82, 0.96, 0.93, 1., 0.90];

pub fn exhaust_rpm(id: usize, rpm: f32) -> f32 {
    let fraction = ((rpm - 900.) / (RED[id] as f32 - 900.)).clamp(0., 1.);
    IDLE[id] + (LIMIT[id] - IDLE[id]) * fraction
}

// A pulse excites the air in the exhaust. Its resonance stays in place
// as the interval between pulses changes with engine speed.
#[derive(Clone, Copy, Default)]
struct Pipe {
    x: f32,
    y: f32,
    c: f32,
    s: f32,
}
impl Pipe {
    fn tune(&mut self, hz: f32, decay: f32) {
        let (s, c) = (TAU * hz / RATE).sin_cos();
        let loss = (-1. / (decay * RATE)).exp();
        self.c = c * loss;
        self.s = s * loss;
    }
    #[inline]
    fn ring(&mut self, pressure: f32) -> f32 {
        let x = self.c * self.x - self.s * self.y + pressure;
        self.y = self.c * self.y + self.s * self.x;
        self.x = x;
        self.y
    }
}

pub struct Motor {
    car: usize,
    rpm: f32,
    load: f32,
    pulse: usize,
    phase: f32,
    flutter: f32,
    envelope: f32,
    seed: u32,
    noise: f32,
    bass: Pipe,
    mid: Pipe,
    bark: Pipe,
    body: [f32; 1024],
    muffler: f32,
    dc: f32,
}

impl Motor {
    pub fn new(seed: u32) -> Self {
        // Lower engine orders of the uneven left/right bank pattern.
        let body = std::array::from_fn(|i| {
            let a = i as f32 * TAU / 1024.;
            0.22 * (a * 2.).sin()
                + 0.43 * (a * 3. + 0.45).sin()
                + 0.31 * (a * 4. - 0.3).sin()
                + 0.18 * (a * 5.).sin()
        });
        Self {
            car: usize::MAX,
            rpm: 0.,
            load: 0.,
            pulse: 0,
            phase: 1.,
            flutter: 1.,
            seed: seed.max(1),
            envelope: 0.,
            noise: 0.,
            body,
            bass: Pipe::default(),
            mid: Pipe::default(),
            bark: Pipe::default(),
            muffler: 0.,
            dc: 0.,
        }
    }
    pub fn select(&mut self, id: usize) {
        if id == self.car {
            return;
        }
        self.car = id;
        self.rpm = IDLE[id];
        let length = PIPE[id];
        self.bass.tune(87. * length, 0.012);
        self.mid.tune(167. * length, 0.0065);
        self.bark.tune(362. * length, 0.0038);
    }
    #[inline]
    pub fn sample(&mut self, rpm: f32, throttle: f32) -> f32 {
        self.rpm += (rpm - self.rpm) * 0.00054;
        self.load += (throttle - self.load) * 0.00082;

        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        let noise = self.seed as i32 as f32 * (1. / 2147483648.);
        self.noise += (noise - self.noise) * 0.082;
        self.phase += self.rpm * self.flutter * (8. / (120. * RATE));

        // A cross-plane bank fires at 0, 270, 450 and 540 degrees.
        // The other header is audible through the crossover. Allow small
        // changes in pulse spacing and strength, especially at idle.
        let mut kick = 0.;
        if self.phase >= 1. {
            self.phase -= 1.;
            self.pulse = (self.pulse + 1) & 7;
            let idle = 1. - (self.rpm / 1750.).min(1.);
            self.flutter = 1. + noise * (0.012 + 0.075 * idle);
            let banks = [1., 0.38, 0.45, 0.95, 0.34, 1.06, 0.91, 0.39];
            kick = banks[self.pulse] * (1. + 0.14 * noise);
            self.envelope = kick;
        }
        self.envelope *= 0.994;
        let breath = self.noise * (0.20 + self.envelope);
        let idle = (1. - self.rpm / 2000.).max(0.);
        let thud = (self.bass.ring(kick) * 0.35 + self.mid.ring(kick) * 0.43) * (1. + idle * 1.46);
        let bark = self.bark.ring(kick);
        let wave = self.body[((self.pulse * 128) + (self.phase * 128.) as usize) & 1023];
        let tone = thud
            + wave * (0.51 - idle * 0.42)
            + bark * (0.11 + self.load * 0.19 + idle * 0.14)
            + breath * (0.36 + 1.07 * self.load);
        // Remove pressure offset and roll off the top, opening up under load.
        self.dc += (tone - self.dc) * 0.0052;
        self.muffler += (tone - self.dc - self.muffler) * (0.055 + 0.059 * self.load);
        let x = self.muffler * (0.78 + self.load * 0.57);
        x / (1. + 0.45 * x.abs())
    }
}
