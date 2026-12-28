//! Render a standing start and a throttle lift without the console.
//! Use the native Rust target. Output is mono 48 kHz signed little-endian PCM.
use game::{
    motor::{Motor, exhaust_rpm},
    race::{Race, Setup},
    sim::{HZ, Input},
};
use std::io::{BufWriter, Write};

fn main() -> std::io::Result<()> {
    let id: usize = std::env::args()
        .nth(1)
        .and_then(|i| i.parse().ok())
        .unwrap_or(6);
    assert!(id < 8);
    let mut file = BufWriter::new(std::fs::File::create(format!("target/motor-{id}.pcm"))?);
    let mut car = Race::new(Setup {
        mode: 0,
        course: 1,
        ids: [id, 0],
        ..Setup::default()
    });
    car.tick = 0;
    let mut motor = Motor::new(0xC0521);
    motor.select(id);
    for tick in 0..HZ * 14 {
        let gas = if (HZ * 2..HZ * 11).contains(&tick) {
            1.
        } else {
            0.
        };
        car.step([
            Input {
                gas,
                ..Input::default()
            },
            Input::default(),
        ]);
        let driver = &car.drivers[0];
        let load = driver.engine_load();
        for _ in 0..48000 / HZ {
            let s =
                motor.sample(exhaust_rpm(id, driver.rpm), load) * game::motor::gain(load, false);
            let s = game::motor::limit([s, s])[0];
            file.write_all(&((s * 32767.) as i16).to_le_bytes())?;
        }
    }
    file.flush()
}
