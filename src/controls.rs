//! Portable driving controls. Keyboard values are the USB usages in Zeus InputTick.
use crate::sim::{Input, MPH};
use serde::{Deserialize, Serialize};

pub const OK: u32 = 1;
pub const BACK: u32 = 2;
pub const X: u32 = 4;
pub const Y: u32 = 8;
pub const LB: u32 = 16;
pub const RB: u32 = 32;
pub const SELECT: u32 = 256;
pub const START: u32 = 512;
pub const UP: u32 = 4096;
pub const DOWN: u32 = 8192;
pub const LEFT: u32 = 16384;
pub const RIGHT: u32 = 32768;

pub const ACTIONS: [&str; 12] = [
    "Steer left",
    "Steer right",
    "Accelerate",
    "Brake / reverse",
    "Handbrake",
    "Shift down",
    "Shift up",
    "Camera",
    "Look back",
    "Horn",
    "Recover",
    "Pause",
];
pub const PAD: [&str; 16] = [
    "A", "B", "X", "Y", "LB", "RB", "LT", "RT", "Select", "Start", "LS click", "RS click", "Up",
    "Down", "Left", "Right",
];
pub const MIX: [&str; 6] = [
    "Your engine",
    "Traffic & rivals",
    "Driving effects",
    "Siren",
    "Menu music",
    "Commentary",
];
pub const DEFAULT_PAD: [u8; 12] = [14, 15, 7, 6, 2, 4, 5, 3, 8, 11, 10, 9];
const DEFAULT_KEYS: [[u8; 12]; 2] = [
    [80, 79, 82, 81, 44, 29, 4, 6, 25, 11, 21, 19],
    [13, 15, 12, 14, 24, 17, 16, 18, 23, 28, 10, 19],
];
pub fn key_name(key: u8) -> Option<String> {
    Some(match key {
        4..=29 => ((b'A' + key - 4) as char).to_string(),
        30..=39 => ((key - 29) % 10).to_string(),
        44 => "Space".into(),
        45..=49 => ["-", "=", "[", "]", "Backslash"][key as usize - 45].into(),
        51..=56 => ["Semicolon", "Quote", "Grave", ",", ".", "/"][key as usize - 51].into(),
        73..=82 => [
            "Insert", "Home", "PgUp", "Delete", "End", "PgDown", "Right", "Left", "Down", "Up",
        ][key as usize - 73]
            .into(),
        89..=97 => format!("Num {}", key - 88),
        225 => "L Shift".into(),
        229 => "R Shift".into(),
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Driver {
    pub keyboard: [u8; 12],
    pub pad: [u8; 12],
    pub sensitivity: u8,
    pub dead_zone: u8,
    pub cruise: bool,
}
impl Driver {
    pub fn new(i: usize) -> Self {
        Self {
            keyboard: DEFAULT_KEYS[i],
            pad: DEFAULT_PAD,
            sensitivity: 10,
            dead_zone: 0,
            cruise: false,
        }
    }
    pub fn bind(&mut self, keyboard: bool, action: usize, code: u8) -> bool {
        if action >= ACTIONS.len()
            || if keyboard {
                key_name(code).is_none()
            } else {
                code >= 16
            }
        {
            return false;
        }
        let values = if keyboard {
            &mut self.keyboard
        } else {
            &mut self.pad
        };
        if let Some(other) = values.iter().position(|&c| c == code) {
            values.swap(action, other);
        } else {
            values[action] = code;
        }
        true
    }
    pub fn valid(&self) -> bool {
        (5..=15).contains(&self.sensitivity)
            && self.dead_zone <= 6
            && self
                .pad
                .iter()
                .enumerate()
                .all(|(i, &k)| k < 16 && !self.pad[..i].contains(&k))
            && self
                .keyboard
                .iter()
                .enumerate()
                .all(|(i, &k)| key_name(k).is_some() && !self.keyboard[..i].contains(&k))
    }
    pub fn steering(&self, v: f32) -> f32 {
        let zone = self.dead_zone as f32 * 0.05;
        let axis = v.signum() * ((v.abs() - zone).max(0.) / (1. - zone));
        (axis * (0.45 + 0.55 * axis.abs()) * (self.sensitivity as f32 / 10.)).clamp(-1., 1.)
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Access {
    pub text: usize,
    pub contrast: bool,
    pub digital: bool,
    pub motion: bool,
    pub steady: bool,
    pub captions: bool,
    pub metric: bool,
    pub mix: [u8; 6],
    pub drivers: [Driver; 2],
}
impl Default for Access {
    fn default() -> Self {
        Self {
            text: 0,
            contrast: false,
            digital: false,
            motion: false,
            steady: false,
            captions: true,
            metric: false,
            mix: [10; 6],
            drivers: [Driver::new(0), Driver::new(1)],
        }
    }
}
impl Access {
    pub fn valid(&self) -> bool {
        self.text <= 2
            && self.mix.iter().all(|&v| v <= 10)
            && self.drivers.iter().all(Driver::valid)
            // Only pause may be shared, and only when both drivers use it to pause.
            && self.drivers[0].keyboard.iter().enumerate().all(|(i, &key)| {
                match self.drivers[1].keyboard.iter().position(|&k| k == key) {
                    Some(j) => i == 11 && j == 11,
                    None => true,
                }
            })
    }
    pub fn unit(&self) -> &'static str {
        if self.metric { "KM/H" } else { "MPH" }
    }
    pub fn speed(&self, mph: f32) -> f32 {
        if self.metric { mph * 1.609344 } else { mph }
    }
    pub fn distance(&self, m: f32) -> String {
        if self.metric {
            format!("{:.1} KM", m / 1000.)
        } else {
            format!("{:.1} MI", m / 1609.344)
        }
    }
    pub fn velocity(&self, mps: f32) -> i32 {
        self.speed(mps.abs() * MPH).round() as i32
    }
}

#[derive(Copy, Clone, Default)]
pub struct Command {
    pub held: u32,
    pub press: u32,
    pub drive: Input,
    pub camera: bool,
    pub pause: bool,
    pub lost: bool,
    pub connected: bool,
    pub button: Option<u8>,
    pub key: Option<u8>,
}
impl Command {
    pub fn tap(self, mask: u32) -> bool {
        self.press & mask != 0
    }
    pub fn dir(self, a: u32, b: u32) -> i32 {
        self.tap(b) as i32 - self.tap(a) as i32
    }
}
#[derive(Clone, Copy, Default)]
pub struct Pad {
    pub connected: bool,
    pub buttons: u32,
    pub axes: [f32; 4],
    pub triggers: [f32; 2],
}
#[derive(Default)]
pub struct Keys {
    old: [u32; 2],
    old_pad: [u32; 2],
    actions: [u32; 2],
    connected: [bool; 2],
    pub keyboard: bool,
    pub second: bool,
}
impl Keys {
    pub fn keyboard_prompts(&self) -> bool {
        self.keyboard || !self.connected.iter().any(|&p| p)
    }
    pub fn sample(
        &mut self,
        state: &[bool; 256],
        pressed: Option<u8>,
        pads: [Pad; 2],
        settings: &Access,
    ) -> [Command; 2] {
        // These bindings remain stable in menus even if the driving controls change.
        const NAV: [[u8; 16]; 2] = [
            [40, 42, 27, 6, 29, 4, 0, 0, 25, 19, 21, 0, 82, 81, 80, 79],
            [88, 98, 24, 18, 17, 16, 0, 0, 23, 19, 10, 0, 12, 14, 13, 15],
        ];
        if let Some(code) = pressed {
            self.keyboard = true;
            self.second = NAV[1].contains(&code) && !NAV[0].contains(&code);
        }
        let held = |k: u8| state[k as usize] || pressed == Some(k);
        std::array::from_fn(|i| {
            let g = pads[i];
            let cfg = &settings.drivers[i];
            let buttons = g.buttons;
            let edges = buttons & !self.old_pad[i];
            self.old_pad[i] = buttons;
            let mut mask = buttons;
            for (j, &k) in NAV[i].iter().enumerate() {
                if k != 0 && held(k) {
                    mask |= 1 << j;
                }
            }
            let [axis, y, _, back] = g.axes;
            if axis.abs() > 0.62 {
                mask |= if axis > 0. { RIGHT } else { LEFT }
            }
            if y.abs() > 0.62 {
                mask |= if y > 0. { DOWN } else { UP }
            }
            let press = mask & !self.old[i];
            self.old[i] = mask;
            if edges != 0
                || (press != 0 && pressed.is_none() && (axis.abs() > 0.62 || y.abs() > 0.62))
            {
                self.keyboard = false;
                self.second = i == 1;
            }
            let lost = self.connected[i] && !g.connected;
            self.connected[i] = g.connected;
            let button = |n: usize| (buttons >> n & 1) as f32;
            let mut act = [0.; 12];
            for (j, v) in act.iter_mut().enumerate() {
                let b = cfg.pad[j] as usize;
                *v = if held(cfg.keyboard[j]) {
                    1.
                } else if matches!(b, 6 | 7) {
                    g.triggers[b - 6]
                } else {
                    button(b)
                };
            }
            // Preserve alternate face-button pedals until rebound to another action.
            for (b, a) in [(0, 2), (1, 3), (12, 2), (13, 3)] {
                if !cfg.pad.contains(&b) && cfg.pad[a] == DEFAULT_PAD[a] {
                    act[a] = act[a].max(button(b as usize));
                }
            }
            let down = act
                .iter()
                .enumerate()
                .fold(0, |m, (j, &v)| m | (((v > 0.5) as u32) << j));
            let taps = down & !self.actions[i];
            self.actions[i] = down;
            let tap = |j: u32| taps & (1u32 << j) != 0;
            let digital = act[1] - act[0];
            Command {
                held: mask,
                press,
                lost,
                connected: g.connected,
                button: (edges != 0).then(|| edges.trailing_zeros() as u8),
                key: pressed,
                pause: tap(11),
                camera: tap(7),
                drive: Input {
                    gas: if cfg.cruise && act[3] <= 0.05 && act[4] <= 0.05 {
                        1.
                    } else {
                        act[2]
                    },
                    brake: act[3],
                    hand: act[4] > 0.5,
                    shift: tap(6) as i32 - tap(5) as i32,
                    horn: act[9] > 0.5,
                    rear: act[8] > 0.5 || back > 0.6,
                    reset: tap(10),
                    steer: if digital != 0. {
                        digital
                    } else {
                        cfg.steering(axis)
                    },
                },
            }
        })
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Layout {
    #[default]
    Standard,
    Playstation,
    Nintendo,
}
impl Layout {
    pub fn from_name(id: &str) -> Self {
        let id = id.to_ascii_lowercase();
        if [
            "dualsense",
            "dualshock",
            "playstation",
            "ps3",
            "ps4",
            "ps5",
            "sony",
        ]
        .iter()
        .any(|s| id.contains(s))
        {
            Self::Playstation
        } else if ["nintendo", "switch", "joy-con"]
            .iter()
            .any(|s| id.contains(s))
        {
            Self::Nintendo
        } else {
            Self::Standard
        }
    }
    pub fn button(&self, slot: usize) -> &'static str {
        match self {
            Self::Standard => PAD[slot],
            Self::Playstation => [
                "Cross", "Circle", "Square", "Triangle", "L1", "R1", "L2", "R2", "Share",
                "Options", "L3", "R3", "Up", "Down", "Left", "Right",
            ][slot],
            Self::Nintendo => [
                "B", "A", "Y", "X", "L", "R", "ZL", "ZR", "Minus", "Plus", "LS click", "RS click",
                "Up", "Down", "Left", "Right",
            ][slot],
        }
    }
    pub fn prompt<'a>(&self, word: &'a str) -> &'a str {
        match word {
            "A" => self.button(0),
            "B" => self.button(1),
            "X" => self.button(2),
            "Y" => self.button(3),
            "SelectBtn" => self.button(8),
            "Start" => self.button(9),
            "LB/RB" => match self {
                Self::Playstation => "L1/R1",
                Self::Nintendo => "L/R",
                _ => "LB/RB",
            },
            _ => word,
        }
    }
}
