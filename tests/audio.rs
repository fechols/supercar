use game::{
    motor::{Motor, RATE, exhaust_rpm, gain, limit},
    race::{Race, Setup},
    sim::{CARS, Motion, RED},
    siren::Siren,
    spatial::{ENGINES, HORN, IMPACT, PLANES, QUANTUM, SIREN, Synth, TIRES, emitters},
};

#[test]
fn engine_pitch_tracks_the_tachometer_in_a_lower_register() {
    for (id, redline) in RED.into_iter().enumerate() {
        let idle = exhaust_rpm(id, 900.);
        let middle = exhaust_rpm(id, redline as f32 * 0.5);
        let full = exhaust_rpm(id, redline as f32);
        assert!((500.0..=750.0).contains(&idle));
        assert!(idle < middle && middle < full && full <= 4000.);
        assert_eq!(exhaust_rpm(id, 0.), idle);
        assert_eq!(exhaust_rpm(id, 12000.), full);
    }
}

#[test]
fn all_eight_motors_have_audible_idle_and_headroom_under_load() {
    for (id, name) in CARS.iter().enumerate() {
        let mut synth = Motor::new(0xc0521);
        synth.select(id);
        for throttle in [0., 1.] {
            let rpm = exhaust_rpm(
                id,
                if throttle == 0. {
                    900.
                } else {
                    RED[id] as f32 * 0.82
                },
            );
            let mut power = 0.;
            let mut derivative = 0.;
            let mut last = 0.;
            let n = RATE as usize;
            for i in 0..2 * n {
                let v = synth.sample(rpm, throttle) * gain(throttle, false);
                let x = limit([v, v])[0];
                assert!(x.abs() < 0.98);
                if i >= n {
                    power += x * x;
                    derivative += (x - last) * (x - last);
                }
                last = x;
            }
            let rms = (power / RATE).sqrt();
            if throttle == 0. {
                assert!((0.045..0.17).contains(&rms), "{name} idle RMS {rms}");
            } else {
                assert!((0.18..0.42).contains(&rms), "{name} loaded RMS {rms}");
                // A bright, sustained high-frequency tone raises first-difference energy.
                assert!(derivative / power < 0.008, "{name} high-frequency content");
            }
        }
    }
}

#[test]
fn limiter_leaves_normal_peaks_alone_and_keeps_stereo_balance() {
    assert_eq!(limit([0.75, -0.5]), [0.75, -0.5]);
    for i in 0..500 {
        let x = i as f32 / 100.;
        let [l, r] = limit([x, -0.5 * x]);
        assert!(l <= 0.98);
        assert!((l + 2. * r).abs() < 1e-6);
    }
}

#[test]
fn patrol_wail_sweeps_continuously_and_releases() {
    let mut siren = Siren::default();
    let mut last = 0.;
    let mut hz = Vec::new();
    for _ in 0..42 {
        let mut power = 0.;
        let mut crossings = 0;
        for _ in 0..4800 {
            let sample = siren.sample(0.23, 1.);
            assert!((sample - last).abs() < 0.08);
            if sample > 0. && last <= 0. {
                crossings += 1;
            }
            last = sample;
            power += sample * sample;
        }
        hz.push(crossings * 10);
        assert!((0.07..0.17).contains(&(power / 4800.).sqrt()));
    }
    assert!((530..=550).contains(&hz[37]), "{hz:?}");
    assert!((910..=930).contains(&hz[15]), "{hz:?}");
    assert!(hz.iter().all(|f| (520..=940).contains(f)), "{hz:?}");
    for _ in 0..48000 {
        last = siren.sample(0., 0.);
    }
    assert_eq!(last, 0.);
}

#[test]
fn look_back_rotates_the_siren_without_reversing_doppler() {
    let mut r = Race::new(Setup::default());
    r.drivers[0].m = Motion::at(&r.road, 100., 0., 6, 35.);
    r.others[1].m = Motion::at(&r.road, 130., 6.8, 10, 0.);
    let ahead = emitters(&r, [1, 0])[SIREN];
    assert!(ahead.position.x > 0. && ahead.position.z < 0.);
    assert!(ahead.sound.pitch > 1.09 && ahead.sound.level > 0.1);
    r.drivers[0].last_input.rear = true;
    let turned = emitters(&r, [1, 0])[SIREN];
    assert!(turned.position.x < 0. && turned.position.z > 0.);
    assert!((turned.sound.pitch - ahead.sound.pitch).abs() < 0.001);
    r.drivers[0].m = Motion::at(&r.road, 160., 0., 6, 35.);
    let receding = emitters(&r, [1, 0])[SIREN];
    assert!(receding.position.z < 0. && receding.sound.pitch < 0.91);
    r.drivers[0].m = Motion::at(&r.road, 300., 0., 6, 35.);
    assert_eq!(emitters(&r, [0, 0])[SIREN].sound.level, 0.);
    r.police[0].pursuing = true;
    assert!(emitters(&r, [0, 0])[SIREN].sound.level > 0.);
}

#[test]
fn passing_traffic_gets_its_own_doppler_and_distance_falloff() {
    let mut r = Race::new(Setup::default());
    r.drivers[0].m = Motion::at(&r.road, 100., 0., 6, 35.);
    r.others[0].m = Motion::at(&r.road, 109., 3., 7, 31.);
    r.others[2].m = Motion::at(&r.road, 130., -4.55, 9, -24.);
    let approaching = emitters(&r, [1, 0]);
    assert!(approaching[1].sound.level > 0.);
    assert!(approaching[3].position.x < 0. && approaching[3].sound.level > 0.);
    r.others[2].m = Motion::at(&r.road, 70., -4.55, 9, -24.);
    let receding = emitters(&r, [1, 0]);
    assert!(approaching[3].sound.pitch > receding[3].sound.pitch * 1.35);
    assert_eq!(approaching[0].sound.pitch, receding[0].sound.pitch);
    r.others[2].m = Motion::at(&r.road, 5., -4.55, 9, -24.);
    assert_eq!(emitters(&r, [1, 0])[3].sound.level, 0.);
}

#[test]
fn split_mix_keeps_all_engines_and_driver_effects_on_separate_planes() {
    let mut r = Race::new(Setup {
        split: true,
        ..Default::default()
    });
    for (i, d) in r.drivers.iter_mut().enumerate() {
        d.m = Motion::at(&r.road, 660. + i as f32 * 40., 0., 6 + i, 30.);
        d.hit = 0.4;
        d.slip = 0.5;
        d.last_input.horn = true;
    }
    for m in &mut r.others[2..] {
        m.m = Motion::at(&r.road, 683., m.m.x, m.m.id, m.m.v);
    }
    let e = emitters(&r, [0, 1]);
    assert_eq!(ENGINES, r.motions().len());
    assert!(e[0].position.x < 0. && e[1].position.x > 0.);
    assert_ne!(e[HORN].position, e[TIRES].position);
    assert_ne!(e[IMPACT].position, e[SIREN].position);
    let mut synth = Synth::default();
    let mut block = [[0.; QUANTUM]; PLANES];
    for _ in 0..20 {
        synth.render(&e.map(|v| v.sound), &mut block);
    }
    for (i, plane) in block.iter().enumerate() {
        assert!(plane.iter().all(|v| v.is_finite()));
        assert!(plane.iter().any(|v| v.abs() > 0.0001), "silent plane {i}");
    }
}
