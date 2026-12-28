use game::{race::*, sim::*, track::*};
fn setup(course: usize) -> Race {
    let mut r = Race::new(Setup {
        course,
        mode: 0,
        ..Setup::default()
    });
    r.tick = 0;
    r
}
fn run(r: &mut Race, n: usize, u: Input) {
    for _ in 0..n {
        r.step([u, Input::default()]);
    }
}
#[test]
fn springs() {
    let mut r = setup(1);
    run(&mut r, 180, Input::default());
    let d = &r.drivers[0];
    assert_eq!(d.ground, 4);
    assert!((d.m.p.y - 0.52).abs() < 0.005);
    run(
        &mut r,
        490,
        Input {
            gas: 1.,
            ..Default::default()
        },
    );
    let d = &r.drivers[0];
    println!("full throttle {:?} speed {}", d.m.wheels, d.m.v);
    assert!(d.m.wheels[0] < d.m.wheels[2]);
    run(
        &mut r,
        35,
        Input {
            brake: 1.,
            ..Default::default()
        },
    );
    let d = &r.drivers[0];
    assert!(d.m.wheels[0] > d.m.wheels[2]);
    run(
        &mut r,
        40,
        Input {
            steer: 0.7,
            ..Default::default()
        },
    );
    let d = &r.drivers[0];
    assert!((d.m.wheels[0] - d.m.wheels[1]).abs() > 0.005);
}
#[test]
fn piloted_races() {
    for (i, name) in NAMES.iter().enumerate() {
        let mut r = setup(i);
        r.cfg.laps = 1;
        r.pilot = true;
        let mut hits = 0;
        for _ in 0..60000 {
            r.step([Input::default(); 2]);
            if r.drivers[0].hit > 0. {
                hits += 1
            }
            if r.ended {
                break;
            }
        }
        let c = &r.drivers[0];
        println!(
            "{} {:4.2} sec {:4.2} km, top {:4.1} mph, collision ticks {} splits {:?}",
            name,
            r.time(),
            c.m.s / 1000.,
            c.top,
            hits,
            r.splits[0]
        );
        assert!(r.ended && r.finish[0] > 0.);
        assert!(r.splits[0][0] > 0.);
    }
}
#[test]
fn two_cars() {
    let mut r = Race::new(Setup {
        course: 3,
        mode: 2,
        split: true,
        ..Default::default()
    });
    r.pilot = true;
    run(&mut r, 1500, Input::default());
    assert_eq!(r.motions().len(), 8);
    assert_ne!(r.drivers[0].m.s, r.drivers[1].m.s);
    let mut p = Profile::default();
    p.highlight(&r.tape);
    let b = p.bytes();
    let l = Profile::decode(&b).unwrap();
    assert_eq!(
        l.clips[0].as_ref().unwrap().frame(5.)[0].s,
        r.tape.frames[5][0].s
    );
    assert!(Profile::decode(&b[..5]).is_none());
}

#[test]
fn annual_assignments() {
    let mut profile = Profile::default();
    for course in 0..6 {
        let mut cfg = Setup {
            course,
            mode: 3,
            ..Setup::default()
        };
        cfg.normalize(false);
        let mut r = Race::new(cfg);
        r.tick = 0;
        for _ in 0..60000 {
            let input = r.pilot_input(0);
            r.step([input, Input::default()]);
            if r.ended {
                break;
            }
        }
        println!(
            "{course}: finished {:.2} place {} tickets {} splits {:?} passed {}",
            r.finish[0],
            r.place(0),
            r.police[0].tickets,
            r.splits[0],
            r.passed()
        );
        profile.finish(&r);
    }
    assert_eq!(profile.wins, 63);
}

#[test]
fn time_trial_keeps_fastest_ghost_and_clips() {
    let mut race = setup(1);
    race.cfg.laps = 1;
    race.pilot = true;
    run(&mut race, 15000, Input::default());
    assert!(race.ended && race.finish[0] > 0.);
    let mut profile = Profile {
        setup: race.cfg,
        ..Default::default()
    };
    profile.finish(&race);
    let time = race.finish[0];
    let key = profile.key();
    let first = profile.records[key].ghost[1].p;
    race.finish[0] += 1.;
    race.tape.frames[1][0].p.x += 2.;
    profile.finish(&race);
    for n in 0..4 {
        race.tape.course = n;
        profile.highlight(&race.tape);
    }
    let bytes = profile.bytes();
    let loaded = Profile::decode(&bytes).unwrap();
    assert_eq!(loaded.records[key].time, time);
    assert_eq!(loaded.records[key].ghost[1].p, first);
    assert_eq!(loaded.clips[0].as_ref().unwrap().course, 3);
    assert_eq!(loaded.clips[0].as_ref().unwrap().frames.len(), 600);
    assert!(Profile::decode(&bytes[..bytes.len() / 2]).is_none());
}

#[test]
fn super_retro_is_opt_in_and_preserves_older_saves() {
    let mut p = Profile::default();
    assert!(!p.super_retro);
    p.super_retro = true;
    p.shadows = 2;
    p.far_shadows = 0;
    p.wins = 3;
    let mut bytes = p.bytes();
    assert!(Profile::decode(&bytes).unwrap().super_retro);
    *bytes.last_mut().unwrap() = 2;
    assert!(Profile::decode(&bytes).is_none());
    let extension = postcard::to_allocvec(&(p.access, p.split_clips)).unwrap();
    bytes.truncate(bytes.len() - extension.len());
    bytes[4] = 4;
    let old = Profile::decode(&bytes).unwrap();
    assert!(old.super_retro);
    assert_eq!(old.access, Default::default());
    for v in (1..=3).rev() {
        bytes[4] = v;
        bytes.pop();
        let old = Profile::decode(&bytes).unwrap();
        assert!(!old.super_retro);
        assert_eq!(old.shadows, if v >= 2 { 2 } else { 1 });
        assert_eq!(old.far_shadows, if v >= 3 { 0 } else { 1 });
        assert_eq!(old.wins, 3);
    }
}

#[test]
fn separate_player_inputs_and_manual_gears() {
    let mut r = Race::new(Setup {
        mode: 1,
        split: true,
        course: 1,
        ..Setup::default()
    });
    r.tick = 0;
    let gas = Input {
        gas: 1.,
        ..Default::default()
    };
    run(&mut r, 420, gas);
    assert!(r.drivers[0].m.s > 20. && r.drivers[1].m.s.abs() < 0.01);
    r.cfg.aids.auto = false;
    r.step([Input::default(), Input { shift: 1, ..gas }]);
    assert_eq!(r.drivers[1].gear, 2);
    for _ in 0..300 {
        r.step([Input::default(), gas]);
    }
    assert!(r.drivers[1].m.s > 5.);
    r.step([
        Input {
            reset: true,
            ..Input::default()
        },
        Input::default(),
    ]);
    assert!(r.drivers[0].m.v.abs() < 0.1 && r.drivers[1].m.v > 1.);
}

#[test]
fn patrol_enforcement() {
    let mut r = Race::new(Setup::default());
    r.tick = 0;
    // Put a radar trap at the player's position after getting up to highway speed.
    run(
        &mut r,
        805,
        Input {
            gas: 1.,
            ..Default::default()
        },
    );
    assert!(r.drivers[0].m.v * MPH > 85.);
    r.police[0].next = r.drivers[0].m.s + 10.;
    run(&mut r, 1, Input::default());
    assert!(r.police[0].pursuing);
    run(
        &mut r,
        275,
        Input {
            brake: 1.,
            ..Default::default()
        },
    );
    assert_eq!(r.police[0].tickets, 0);
    assert!(r.police[0].notice.starts_with("WARNING"));
    for i in 1..=2 {
        let p = &mut r.police[0];
        p.pursuing = true;
        p.hold = 0.;
        p.chase = 4.;
        r.others[1].m.s = r.drivers[0].m.s - 4.7;
        run(&mut r, 1, Input::default());
        assert_eq!(r.police[0].tickets, i);
    }
    assert!(r.ended && r.finish[0] < 0.);
}

#[test]
fn spectate_keeps_the_cruiser_on_the_shoulder_and_in_the_mirror() {
    let mut race = Race::new(Setup::default());
    race.tick = 0;
    race.pilot = true;
    let parked = race.cruiser(0).unwrap();
    let mut passed = false;
    for _ in 0..5000 {
        race.step([Input::default(); 2]);
        let driver = race.drivers[0].m;
        assert!(!race.police[0].pursuing);
        passed |= driver.s > parked.s + 60.;
        let unit = race.cruiser(0).unwrap();
        if unit.s != parked.s {
            assert!(passed && driver.p.distance(parked.p) > 590.);
            assert_eq!(unit.s, parked.s + 2000.);
            break;
        }
        assert_eq!(unit.p, parked.p);
    }
    assert_eq!(race.cruiser(0).unwrap().s, parked.s + 2000.);
    for frame in &race.tape.frames {
        if (frame[0].s - parked.s).abs() < 400. {
            assert_eq!(frame[2].p, parked.p);
        }
    }
}

#[test]
fn speeding_driver_clears_the_cruiser_before_it_merges() {
    let mut race = Race::new(Setup::default());
    race.tick = 0;
    let parked = race.cruiser(0).unwrap();
    let mut prior = parked;
    let mut seen_ahead = false;
    let mut merged = false;
    for _ in 0..3600 {
        let input = autopilot(&race.road, &race.drivers[0].m, 0);
        race.step([input, Input::default()]);
        let driver = race.drivers[0].m;
        let unit = race.cruiser(0).unwrap();
        assert!((0.0..0.53).contains(&(unit.s - prior.s)));
        assert!((unit.x - prior.x).abs() <= 4.51 * DT);
        if race.police[0].pursuing {
            if driver.s < parked.s + 5. {
                assert_eq!(unit.p, parked.p);
                seen_ahead |= driver.s < parked.s - 10.;
            }
            merged |= unit.v > 12. && unit.x < 4. && unit.s > parked.s + 10.;
        }
        prior = unit;
    }
    assert!(seen_ahead && merged);
    assert_eq!(race.police[0].tickets, 1);
}

#[test]
fn a_trailing_driver_can_still_see_the_first_post_when_the_leader_rearms() {
    let mut race = Race::new(Setup {
        split: true,
        ..Setup::default()
    });
    race.tick = 0;
    let parked = race.cruiser(0).unwrap();
    for _ in 0..5300 {
        let mut inputs = [race.pilot_input(0), race.pilot_input(1)];
        if race.drivers[1].m.s > 480. {
            inputs[1] = Input {
                brake: 1.,
                ..Input::default()
            };
        }
        race.step(inputs);
    }
    assert!(race.drivers[1].m.p.distance(parked.p) < 300.);
    assert_eq!(race.others[0].m.p, parked.p);
    assert_eq!(race.cruiser(0).unwrap().s, parked.s + 2000.);
    assert_eq!(race.cruiser(1).unwrap().s, parked.s + 40.);
    let mut profile = Profile::default();
    profile.highlight(&race.tape);
    assert!(Profile::decode(&profile.bytes()).is_some());
}

#[test]
fn all_chassis_rebound_and_settle_after_landing() {
    use rapier3d::prelude::PhysicsWorld;
    let track = Track::new(1);
    for id in 0..CARS.len() {
        let mut world = PhysicsWorld::new();
        world.integration_parameters.dt = DT;
        let mut c = physical(&track, 0., 0., id, &mut world);
        c.m.p.y += 0.42;
        world.bodies[c.body].set_position(c.m.pose(), true);
        let mut bottom = 10.0_f32;
        let mut rebound = 0.0_f32;
        for frame in 0..360 {
            c.forces(&track, &mut world, Input::default(), Assists::default());
            if frame == 0 {
                assert_eq!(c.ground, 0);
                assert_eq!(c.m.wheels, [-0.1; 4]);
            }
            world.step();
            c.read(&track, &mut world);
            bottom = bottom.min(c.m.p.y);
            rebound = rebound.max(c.m.p.y - bottom);
        }
        assert!(bottom > 0.2 && bottom < 0.5 && rebound > 0.04);
        assert_eq!(c.ground, 4);
        assert!((c.m.p.y - 0.52).abs() < 0.002);
    }
}

#[test]
fn collision_transfers_momentum_between_dynamic_cars() {
    use rapier3d::prelude::PhysicsWorld;
    let track = Track::new(1);
    let mut world = PhysicsWorld::new();
    world.integration_parameters.dt = DT;
    let mut chaser = physical(&track, 0., 0., 4, &mut world);
    let mut leader = physical(&track, 10., 0., 4, &mut world);
    chaser.m.v = 20.;
    world.bodies[chaser.body].set_linvel(track.frame(0.).dir() * 20., true);
    for _ in 0..50 {
        chaser.forces(&track, &mut world, Input::default(), Assists::default());
        leader.forces(&track, &mut world, Input::default(), Assists::default());
        world.step();
        leader.read(&track, &mut world);
        chaser.read(&track, &mut world);
    }
    assert!(chaser.hit > 0. && leader.hit > 0.);
    assert!(leader.m.v > 8. && chaser.m.v < 12.);
    assert!(leader.m.s - chaser.m.s > 4.);
}

#[test]
fn unlock_and_invalid_combinations() {
    let mut setup = Setup {
        mode: 3,
        split: true,
        course: 6,
        ..Default::default()
    };
    setup.normalize(false);
    assert!(!setup.split);
    assert_eq!(setup.course, 0);
    assert_eq!(class(setup.ids[0]), 0);
    setup.mode = 0;
    setup.course = 6;
    setup.normalize(true);
    assert_eq!(setup.course, 6);
    let profile = Profile {
        wins: 63,
        setup,
        shadows: 2,
        ..Default::default()
    };
    assert_eq!(Profile::decode(&profile.bytes()).unwrap().shadows, 2);
    let invalid = Profile {
        shadows: SHADOW_MODES.len(),
        ..profile
    };
    assert!(Profile::decode(&invalid.bytes()).is_none());
}
