//! One mono highway patrol wail per cruiser for the 48 kHz Zeus worklet.
use crate::motor::RATE;
use std::f32::consts::TAU;

pub struct Siren {
    wave: [f32; 2048],
    elapsed: u32,
    phase: f32,
    level: f32,
    pitch: f32,
}

impl Default for Siren {
    fn default() -> Self {
        // Two cycles of the main voice per table, with a low octave and
        // overtones from the compressed horn speaker.
        let wave = std::array::from_fn(|i| {
            let a = TAU * i as f32 / 2048.;
            let horn = (2. * a).sin()
                + 0.34 * (a + 0.15).sin()
                + 0.32 * (4. * a + 0.4).sin()
                + 0.21 * (6. * a - 0.17).sin()
                + 0.08 * (8. * a).sin();
            horn / (1. + 0.40 * horn.abs())
        });
        Self {
            wave,
            elapsed: 0,
            phase: 0.,
            level: 0.,
            pitch: 1.,
        }
    }
}

impl Siren {
    #[inline]
    pub fn sample(&mut self, level: f32, pitch: f32) -> f32 {
        if self.level == 0. {
            if level == 0. {
                return 0.;
            }
            self.elapsed = 0;
            self.phase = 0.;
            self.pitch = pitch;
        }
        let slew = if level > self.level { 0.001 } else { 0.00028 };
        self.level += (level - self.level) * slew;
        if level > 0. {
            self.pitch += (pitch - self.pitch) * 0.0007;
        } else if self.level < 0.00005 {
            self.level = 0.;
            return 0.;
        }

        // Wind up faster than the horn winds down. Ease through both ends
        // without resetting the oscillator when the wail repeats.
        const UP: u32 = (1.55 * RATE) as u32;
        const DOWN: u32 = (2.20 * RATE) as u32;
        let t = if self.elapsed < UP {
            self.elapsed as f32 / UP as f32
        } else {
            (UP + DOWN - self.elapsed) as f32 / DOWN as f32
        };
        self.elapsed += 1;
        if self.elapsed == UP + DOWN {
            self.elapsed = 0;
        }
        const LOW: f32 = 535.;
        const HIGH: f32 = 920.;
        let hz = LOW + (HIGH - LOW) * t * t * (3. - 2. * t);
        self.phase += hz * self.pitch * (1024. / RATE);
        if self.phase >= 2048. {
            self.phase -= 2048.;
        }
        let i = self.phase as usize;
        let a = self.wave[i];
        let wave = a + (self.wave[(i + 1) & 2047] - a) * (self.phase - i as f32);
        self.level * wave
    }
}
