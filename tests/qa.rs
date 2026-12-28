use game::{controls::*, race::*, session::*, sim::*};

fn tap(s: &mut Session, player: usize, bits: u32) {
    let mut cmd = [Command::default(); 2];
    cmd[player] = Command {
        press: bits,
        held: bits,
        pause: bits == START,
        camera: bits == Y,
        ..Default::default()
    };
    s.step(cmd);
}
fn new_session() -> Session {
    Session::new(Profile::default(), false, false)
}
fn race_session(split: bool) -> Session {
    let mut s = new_session();
    s.profile.setup.split = split;
    tap(&mut s, 0, OK);
    s.snapshot(false).unwrap();
    s.saved(true);
    for _ in 0..400 {
        s.step(Default::default());
    }
    s
}
#[test]
fn split_traffic_never_recycles_through_either_camera() {
    let mut r = Race::new(Setup {
        split: true,
        ..Default::default()
    });
    let mut recycled = 0;
    for _ in 0..17200 {
        let mut cmd = [r.pilot_input(0), r.pilot_input(1)];
        if r.tick < 750 {
            cmd[1] = Input::default();
        }
        if (11080..11207).contains(&r.tick) {
            cmd[0].steer = -1.;
        }
        let before = r.motions();
        r.step(cmd);
        for (j, m) in r.motions().into_iter().enumerate().skip(2) {
            if m.id == 10 || (before[j].s - m.s).abs() < 500. {
                continue;
            }
            recycled += 1;
            for p in &before[..2] {
                assert!(
                    p.p.distance(before[j].p) > 599. && p.p.distance(m.p) > 599.,
                    "jump on tick {}",
                    r.tick
                );
            }
        }
    }
    assert!(recycled > 5);
}
#[test]
fn finished_cars_cannot_ram_a_stationary_player() {
    let mut r = Race::new(Setup {
        course: 5,
        mode: 2,
        laps: 1,
        ..Default::default()
    });
    for _ in 0..20000 {
        let u = if r.tick < 1500 {
            Input {
                gas: 1.,
                ..Default::default()
            }
        } else {
            Input {
                brake: 1.,
                ..Default::default()
            }
        };
        r.step([u, Input::default()]);
        if r.finish[1..].iter().any(|&v| v > 0.) {
            assert!(r.drivers[0].m.v.abs() < 1.);
        }
    }
    assert!(r.finish[1..].iter().any(|&v| v > 0.));
}
#[test]
fn brake_before_the_quarter_is_not_an_assignment_pass() {
    let mut r = Race::new(Setup {
        course: 1,
        mode: 3,
        ids: [0, 1],
        ..Default::default()
    });
    let mut braking = false;
    for _ in 0..30000 {
        let c = &r.drivers[0];
        let mut u = autopilot(&r.road, &c.m, 0);
        if c.m.v * MPH > 62. {
            braking = true;
        }
        if braking && c.stop == 0. {
            u = Input {
                brake: 1.,
                ..Default::default()
            };
        }
        r.step([u, Input::default()]);
        if r.ended {
            break;
        }
    }
    assert!(r.ended && r.drivers[0].stop > 0. && r.drivers[0].quarter > 0.);
    assert!(!r.passed());
}
#[test]
fn every_driver_can_exit_replay_and_resume_requires_a_device() {
    for lost in 0..2 {
        let other = 1 - lost;
        let mut s = race_session(true);
        let mut c = [Command::default(); 2];
        c[lost].lost = true;
        s.step(c);
        let tick = s.r.tick;
        assert_eq!(s.page, Page::Pause);
        tap(&mut s, other, DOWN);
        tap(&mut s, other, OK);
        assert_eq!(s.page, Page::Replay);
        tap(&mut s, other, DOWN);
        assert_eq!(s.subject, 1);
        s.frame = (s.tape().frames.len() - 1) as f32;
        s.speed = 0.;
        tap(&mut s, other, OK);
        assert!(s.frame < 1. && s.speed == 1.);
        tap(&mut s, other, BACK);
        assert_eq!(s.page, Page::Pause);
        tap(&mut s, other, BACK);
        assert_eq!(s.dialog, Some(Dialog::Keyboard));
        tap(&mut s, other, OK);
        assert_eq!(s.page, Page::Pause);
        if lost == 0 {
            c[lost] = Command {
                connected: true,
                ..Default::default()
            };
            s.step(c);
            tap(&mut s, other, BACK);
        } else {
            tap(&mut s, other, BACK);
            tap(&mut s, other, RIGHT);
            tap(&mut s, other, OK);
        }
        assert_eq!(s.page, Page::Race);
        for _ in 0..240 {
            s.step(Default::default());
        }
        assert_eq!(s.r.tick, tick);
        s.step(Default::default());
        assert_eq!(s.r.tick, tick + 1);
    }
}
#[test]
fn pause_destructive_actions_default_to_cancel() {
    let mut s = race_session(false);
    tap(&mut s, 0, START);
    let tick = s.r.tick;
    for (row, d) in [(2, Dialog::Restart), (3, Dialog::Quit)] {
        s.row = row;
        tap(&mut s, 0, OK);
        assert_eq!(s.dialog, Some(d));
        tap(&mut s, 0, OK);
        assert_eq!(s.page, Page::Pause);
        assert_eq!(s.r.tick, tick);
        tap(&mut s, 0, OK);
        tap(&mut s, 0, RIGHT);
        tap(&mut s, 0, OK);
        if row == 2 {
            assert_eq!(s.r.tick, -360);
            s = race_session(false);
            tap(&mut s, 0, START);
        } else {
            assert_eq!(s.page, Page::Home);
        }
    }
}
#[test]
fn save_failure_retry_close_and_duplicate_highlights() {
    let mut s = race_session(true);
    tap(&mut s, 0, START);
    tap(&mut s, 0, DOWN);
    tap(&mut s, 0, OK);
    tap(&mut s, 0, X);
    let bytes = s.snapshot(false).unwrap();
    assert!(s.notify.is_empty());
    tap(&mut s, 1, X);
    assert_eq!(s.profile.cursor, 1);
    s.saved(false);
    assert!(s.saves.failed && s.dialog == Some(Dialog::Retry));
    tap(&mut s, 0, OK);
    assert_eq!(s.snapshot(false).unwrap(), bytes);
    s.saved(true);
    assert!(!s.saves.failed);
    assert_eq!(s.notify, "Highlight saved");
    let loaded = Profile::decode(&bytes).unwrap();
    assert!(loaded.split_clips[0]);
    tap(&mut s, 0, X);
    assert_eq!(s.profile.cursor, 1);
    s.profile.cursor = 0;
    s.last_clip = None;
    tap(&mut s, 0, X);
    assert_eq!(s.dialog, Some(Dialog::Replace));
    tap(&mut s, 0, OK);
    assert_eq!(s.profile.cursor, 0);
    tap(&mut s, 0, X);
    tap(&mut s, 0, LEFT);
    tap(&mut s, 0, OK);
    assert_eq!(s.profile.cursor, 1);
    s.snapshot(false).unwrap();
    s.goto(Page::Access);
    tap(&mut s, 0, RIGHT);
    assert!(s.snapshot(false).is_none());
    let close = s.snapshot(true).unwrap();
    assert_eq!(Profile::decode(&close).unwrap().access.text, 1);
    s.saves.blocked = true;
    s.saves.dirty = true;
    assert!(s.snapshot(true).is_none());
}
#[test]
fn malformed_motion_or_locked_course_is_rejected() {
    let mut r = race_session(false);
    r.profile.highlight(&r.r.tape);
    let p = &mut r.profile;
    let check = |p: &Profile| Profile::decode(&p.bytes()).is_some();
    assert!(check(p));
    let valid = p.clips[0].clone();
    for kind in 0..5 {
        p.clips[0] = valid.clone();
        let frames = &mut p.clips[0].as_mut().unwrap().frames;
        match kind {
            0 => {
                for f in frames {
                    f[0].id = 10;
                }
            }
            1 => frames[0][0].spin = f32::NAN,
            2 => frames[1].clear(),
            3 => frames[0][0].q.w = 42.,
            _ => frames[1][1].id = 2,
        }
        assert!(!check(p));
    }
    p.clips[0] = valid;
    p.setup.course = 6;
    assert!(!check(p));
    p.wins = 63;
    assert!(check(p));
    p.access.text = 3;
    assert!(!check(p));
}
#[test]
fn multiplayer_standings_respect_ties_and_disqualifications() {
    let mut r = Race::new(Setup {
        split: true,
        ..Default::default()
    });
    for (a, b, title) in [
        (80., 80., "DEAD HEAT"),
        (-1., 83., "PLAYER TWO WINS"),
        (0., 80., "PLAYER TWO WINS"),
        (91., -1., "PLAYER ONE WINS"),
        (-1., -1., "NO FINISHERS"),
    ] {
        r.finish[0] = a;
        r.finish[1] = b;
        assert_eq!(r.outcome(), title);
    }
}
#[test]
fn solo_selection_showroom_cancel_and_unavailable_settings() {
    let mut s = new_session();
    tap(&mut s, 0, X);
    tap(&mut s, 0, RIGHT);
    tap(&mut s, 0, BACK);
    assert_eq!(s.profile.setup.ids[0], 6);
    tap(&mut s, 0, X);
    tap(&mut s, 0, LEFT);
    tap(&mut s, 0, OK);
    assert_eq!(s.profile.setup.ids[0], 5);
    s.profile.setup.mode = 3;
    s.row = 4;
    tap(&mut s, 0, RIGHT);
    assert_eq!(s.profile.setup.mode, 3);
    assert!(!s.profile.setup.split);
    s.goto(Page::Options);
    s.profile.shadows = 0;
    s.row = 10;
    tap(&mut s, 0, RIGHT);
    assert_eq!(s.profile.far_shadows, 1);
}
#[test]
fn remapping_and_mixer_are_independent_and_persist() {
    use game::spatial::{self, Emitter, PLANES, SIREN, TIRES};
    let mut s = new_session();
    tap(&mut s, 0, Y);
    tap(&mut s, 0, X);
    s.row = 2;
    tap(&mut s, 0, OK);
    let mut keys = Keys::default();
    let mut pads = [Pad::default(); 2];
    pads[1].connected = true;
    pads[1].buttons = X;
    s.step(keys.sample(&[false; 256], None, pads, &s.profile.access));
    assert!(s.profile.access.drivers[1].valid());
    let c = keys.sample(&[false; 256], None, pads, &s.profile.access);
    assert_eq!(c[1].drive.gas, 1.);
    assert!(!c[1].drive.hand);
    assert_eq!(c[0].drive.gas, 0.);
    let a = &mut s.profile.access;
    a.drivers[0].cruise = true;
    a.drivers[0].dead_zone = 4;
    pads[0].axes[0] = 0.18;
    assert_eq!(keys.sample(&[false; 256], None, pads, a)[0].drive.gas, 1.);
    pads[0].buttons = BACK;
    let c = keys.sample(&[false; 256], None, pads, a);
    assert_eq!(c[0].drive.steer, 0.);
    assert_eq!(c[0].drive.gas, 0.);
    a.mix = [5, 0, 2, 7, 1, 8];
    a.text = 2;
    a.contrast = true;
    a.metric = true;
    let mut channels = [Emitter::default(); PLANES];
    for e in &mut channels {
        e.sound.load = 1.;
        e.sound.level = 1.;
    }
    spatial::apply_mix(&mut channels, 2, a.mix);
    assert_eq!(channels[0].sound.level, 0.5);
    assert_eq!(channels[2].sound.level, 0.);
    assert_eq!(channels[TIRES].sound.load, 0.2);
    assert_eq!(channels[SIREN].sound.level, 0.7);
    assert_eq!(
        Profile::decode(&s.profile.bytes()).unwrap().access,
        s.profile.access
    );
}
#[test]
fn rebinding_cannot_steal_the_other_drivers_pause_or_pedals() {
    let mut s = new_session();
    let mut keys = Keys::default();
    let mut press = |s: &mut Session, code| {
        // Keydown and keyup can be delivered in the same 120 Hz tick.
        let sample = keys.sample(
            &[false; 256],
            Some(code),
            [Pad::default(); 2],
            &s.profile.access,
        );
        s.step(sample);
        s.step(keys.sample(&[false; 256], None, [Pad::default(); 2], &s.profile.access));
    };
    press(&mut s, 6); // C opens Controls in keyboard mode.
    assert_eq!(s.page, Page::Controls);
    assert!(s.edit_keys);
    let old = s.profile.access;
    for (row, key) in [(2, 19), (11, 12)] {
        s.row = row;
        press(&mut s, 40);
        press(&mut s, key);
        assert!(s.capture);
        assert_eq!(old, s.profile.access);
        press(&mut s, 42);
    }
    s.row = 11;
    press(&mut s, 40);
    press(&mut s, 5);
    assert!(!s.capture);
    assert_eq!(s.profile.access.drivers[0].keyboard[11], 5);
    assert!(s.profile.access.valid());
    s.profile.access.drivers[1].keyboard[11] = 82;
    assert!(Profile::decode(&s.profile.bytes()).is_none());
}
#[test]
fn preview_takeover_and_system_resume_keep_progress_and_time() {
    let mut p = Profile::default();
    p.wins = 5;
    p.setup.course = 4;
    let original = p.bytes();
    let mut s = Session::new(p, true, false);
    for _ in 0..1200 {
        s.step(Default::default());
    }
    assert_eq!(s.profile.bytes(), original);
    assert!(s.snapshot(true).is_none());
    s.takeover();
    assert_eq!(s.page, Page::Home);
    assert_eq!(s.profile.bytes(), original);
    tap(&mut s, 0, OK);
    assert!(!s.r.pilot);
    assert_eq!(s.r.road.index, 4);
    for _ in 0..400 {
        s.step(Default::default());
    }
    let tick = s.r.tick;
    s.suspend();
    for _ in 0..240 {
        s.step(Default::default());
    }
    assert_eq!(s.r.tick, tick);
    s.step(Default::default());
    assert_eq!(s.r.tick, tick + 1);
}
#[test]
fn keyboard_and_controller_guides_follow_the_active_device() {
    let mut keys = Keys::default();
    let mut keyboard = [false; 256];
    let mut pads = [Pad::default(); 2];
    let a = Access::default();
    keyboard[12] = true;
    let commands = keys.sample(&keyboard, Some(12), pads, &a);
    assert!(keys.keyboard && keys.second && commands[1].drive.gas == 1.);
    pads[0].connected = true;
    pads[0].buttons = Y;
    let commands = keys.sample(&keyboard, None, pads, &a);
    assert!(!keys.keyboard && !keys.second && commands[0].camera);
    assert_eq!(Layout::from_name("Nintendo Switch Pro").prompt("A"), "B");
    assert_eq!(Layout::from_name("Sony DualSense").prompt("X"), "Square");
    assert_eq!(Layout::from_name("Xbox").prompt("LB/RB"), "LB/RB");
}

#[test]
fn split_highlight_survives_a_solo_profile_and_archive_is_read_only() {
    let mut s = race_session(true);
    s.profile.highlight(&s.r.tape);
    s.profile.setup = Setup {
        mode: 0,
        course: 3,
        ..Default::default()
    };
    let bytes = s.profile.bytes();
    let mut s = Session::new(Profile::decode(&bytes).unwrap(), false, false);
    tap(&mut s, 1, UP);
    tap(&mut s, 1, UP);
    tap(&mut s, 1, OK);
    tap(&mut s, 1, OK);
    assert_eq!(s.page, Page::Replay);
    assert_eq!(s.r.road.index, 0);
    tap(&mut s, 1, DOWN);
    assert_eq!(s.subject, 1);
    let second = s.tape().frame(s.frame)[s.subject];
    assert_eq!(second.id, 7);
    s.suspend();
    assert_eq!(s.speed, 0.);
    tap(&mut s, 1, X);
    assert!(s.snapshot(false).is_none());
    assert_eq!(s.profile.bytes(), bytes);
    tap(&mut s, 1, BACK);
    assert_eq!(s.page, Page::Clips);
    tap(&mut s, 1, BACK);
    s.row = 0;
    tap(&mut s, 1, OK);
    assert_eq!(s.r.road.index, 3);
    assert_eq!(s.r.drivers.len(), 1);
}

#[test]
fn guest_progress_never_replaces_the_unreadable_profile() {
    let mut s = Session::new(Profile::default(), true, false);
    s.saves.blocked = true;
    s.takeover();
    assert_eq!(s.dialog, Some(Dialog::Guest));
    tap(&mut s, 0, OK);
    tap(&mut s, 0, OK);
    for _ in 0..450 {
        s.step(Default::default());
    }
    tap(&mut s, 0, START);
    tap(&mut s, 0, DOWN);
    tap(&mut s, 0, OK);
    assert_eq!(s.page, Page::Replay);
    tap(&mut s, 0, X);
    assert_eq!(s.dialog, Some(Dialog::Guest));
    assert_eq!(s.profile.cursor, 0);
    assert!(s.snapshot(true).is_none());
}

#[test]
fn completed_time_trial_reports_the_new_record_only_once() {
    let mut s = new_session();
    s.profile.setup = Setup {
        mode: 0,
        course: 1,
        laps: 1,
        ..Default::default()
    };
    for first in [true, false] {
        tap(&mut s, 0, OK);
        for _ in 0..(300 * HZ) {
            let mut cmd = [Command::default(); 2];
            cmd[0].drive = s.r.pilot_input(0);
            s.step(cmd);
            if s.page == Page::Results {
                break;
            }
        }
        assert_eq!(s.page, Page::Results);
        assert_eq!(s.new_best, first);
        let profile = Profile::decode(&s.snapshot(false).unwrap()).unwrap();
        s.saved(true);
        assert!(profile.records[profile.key()].time > 0.);
        assert!(!profile.records[profile.key()].ghost.is_empty());
        tap(&mut s, 0, OK);
        assert_eq!(s.page, Page::Home);
        s.snapshot(false).unwrap();
        s.saved(true);
    }
}

#[test]
#[ignore = "Four hours of simulation, run with --ignored --nocapture"]
fn two_hour_spectate_and_split_sessions() {
    for demo in [true, false] {
        let mut profile = Profile::default();
        if !demo {
            profile.setup = Setup {
                course: 3,
                mode: 2,
                split: true,
                ..Setup::default()
            };
        }
        let mut s = Session::new(profile, demo, false);
        let mut restarts = 0;
        let mut max_frames = 0;
        if !demo {
            tap(&mut s, 0, OK);
        }
        for tick in 0..(7200 * HZ) {
            let mut cmd = [Command::default(); 2];
            if !demo {
                for (i, c) in cmd.iter_mut().enumerate() {
                    c.drive = s.r.pilot_input(i);
                }
            }
            let old_tick = s.r.tick;
            s.step(cmd);
            max_frames = max_frames.max(s.r.tape.frames.len());
            if s.page == Page::Results {
                s.row = 2;
                tap(&mut s, 0, OK);
            }
            if old_tick > s.r.tick {
                restarts += 1;
            }
            if tick % 120 == 0 {
                assert!(
                    s.r.drivers
                        .iter()
                        .all(|d| d.m.p.is_finite() && d.m.q.is_normalized())
                );
                assert!(s.trails.clouds.len() <= 64 && s.trails.rubber.len() <= 3000);
                if let Some(b) = s.snapshot(false) {
                    assert!(!demo);
                    assert!(Profile::decode(&b).is_some());
                    s.saved(true);
                }
            }
        }
        println!(
            "Demo {demo} completed {restarts} races in 864000 ticks. Longest tape {max_frames} frames"
        );
        assert!(restarts > 10 && max_frames <= 24000);
    }
}
