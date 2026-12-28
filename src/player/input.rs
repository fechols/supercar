use crate::controls::*;
use zeus::sys as z;

pub struct Devices {
    state: [bool; 256],
    pub keys: Keys,
    pub layouts: [Layout; 2],
    names: [[u8; 64]; 2],
    pub tick: Box<z::InputTick>,
}
impl Default for Devices {
    fn default() -> Self {
        Self {
            state: [false; 256],
            keys: Keys::default(),
            layouts: [Layout::Standard; 2],
            names: [[0; 64]; 2],
            tick: Box::default(),
        }
    }
}
impl Devices {
    pub fn sample(&mut self, settings: &Access) -> [Command; 2] {
        let mut pressed = None;
        for event in &self.tick.events[..self.tick.eventCount as usize] {
            if matches!(event.type_, z::EVENT_KEYDOWN | z::EVENT_KEYUP) {
                let key = unsafe { event.__bindgen_anon_1.keyboard.code } as usize;
                if key < 256 {
                    let down = event.type_ == z::EVENT_KEYDOWN;
                    if down && !self.state[key] {
                        pressed = Some(key as u8);
                    }
                    self.state[key] = down;
                }
            }
        }
        let pads = std::array::from_fn(|i| {
            let g = &self.tick.gamepads[i];
            if !g.connected {
                return Pad::default();
            }
            let name = g.id.map(|c| c as u8);
            if self.names[i] != name {
                self.names[i] = name;
                self.layouts[i] = Layout::from_name(std::str::from_utf8(&name).unwrap_or_default());
            }
            Pad {
                connected: true,
                buttons: g.buttons[..16]
                    .iter()
                    .enumerate()
                    .fold(0, |bits, (j, b)| bits | ((b.pressed as u32) << j)),
                axes: std::array::from_fn(|j| g.axes[j] as f32),
                triggers: [g.buttons[6].value as f32, g.buttons[7].value as f32],
            }
        });
        self.keys.sample(&self.state, pressed, pads, settings)
    }
}
