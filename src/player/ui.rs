mod annual;
mod menus;
use super::*;
use ink::RED;
use ink::*;
use menus::*;
const ACCENT: [u32; 8] = [
    0xffce3b, 0x58c2ff, 0xbbdaf1, 0xb686ff, 0xf4ad55, 0x50ffc0, 0xff593b, 0xff941d,
];
const LEVEL: [&str; 3] = ["Rookie", "Club", "Expert"];
const CAM: [&str; 4] = ["Chase", "Cockpit", "High", "Trackside"];
fn stamp(s: f32) -> String {
    let t = (s * 100.).round() as i32;
    format!("{:02}:{:02}.{:02}", t / 6000, t / 100 % 60, t % 100)
}
fn map(b: &mut Batch, t: &Track, x: f32, y: f32, w: f32, h: f32, motions: &[Motion], split: bool) {
    let mut lo = glam::Vec3::splat(1e10);
    let mut hi = -lo;
    for f in t.samples.iter().step_by(8) {
        lo = lo.min(f.p);
        hi = hi.max(f.p);
    }
    let d = hi - lo;
    let a = if d.z > d.x * 2. { 1 } else { 0 };
    let scale = if a == 1 {
        (w / d.z).min(h / d.x)
    } else {
        (w / d.x).min(h / d.z)
    };
    let pt = |p: glam::Vec3| {
        let v = (p - (lo + hi) * 0.5) * scale;
        if a == 1 {
            (x + w * 0.5 + v.z, y + h * 0.5 + v.x)
        } else {
            (x + w * 0.5 + v.x, y + h * 0.5 - v.z)
        }
    };
    let mut p = pt(t.samples[0].p);
    for f in t
        .samples
        .iter()
        .step_by((t.samples.len() / 100).max(1))
        .skip(1)
        .chain(t.samples.last())
    {
        let q = pt(f.p);
        b.line(p.0, p.1, q.0, q.1, 3.5, 0xe4edf2);
        p = q;
    }
    for i in 0..=3 {
        if t.circuit && i != 0 {
            continue;
        }
        let (a, b1) = pt(t.frame(t.len * i as f32 / 3.).p);
        b.disk(a, b1, 4., 4., if i == 0 { GOLD } else { RED });
    }
    for (i, m) in motions.iter().enumerate().rev() {
        if m.retired() {
            continue;
        }
        let (x, y) = pt(m.p);
        if i == 0 {
            b.disk(x, y, 9., 9., INK);
            b.quad(
                [[x, y - 8.], [x + 7., y], [x, y + 8.], [x - 7., y]],
                GOLD,
                GOLD,
            );
        } else if i == 1 && split {
            b.rect(x - 7., y - 7., 14., 14., INK);
            b.rect(x - 5., y - 5., 10., 10., ICE);
        } else {
            b.disk(x, y, 6., 6., INK);
            b.disk(x, y, 4., 4., PAPER);
        }
    }
}
fn redline(id: usize) -> f32 {
    crate::sim::RED[id] as f32
}
fn hud(b: &mut Batch, r: &Race, i: usize, camera: usize, clock: f32) {
    let c = &r.drivers[i];
    let m = c.m;
    let split = r.cfg.split;

    let h = if split { 360. } else { 720. };
    let start = i as f32 * h;

    // Paint in screen coordinates, including the two 1280 by 360 subviews.

    let y = start;
    let bottom = y + h;
    let primary = if i == 0 { GOLD } else { ICE };
    let field = r.cfg.field();
    let inside = camera == 1 && !c.last_input.rear;
    let trim = if split { 10. } else { 19. };
    let top = y + trim;
    let a = b.access;
    let panel = if a.contrast { 0x070b0e } else { 0xe710171c };
    let size = [18., 22., 26.][a.text];
    let lead = if r.road.circuit {
        format!(
            "LAP {} / {}",
            ((m.s.max(0.) / r.road.len) as usize + 1).min(r.cfg.laps()),
            r.cfg.laps()
        )
    } else {
        format!("{} LEFT", a.distance((r.total() - m.s).max(0.)))
    };
    let rank = if field == 1 {
        "TT".to_string()
    } else {
        format!("{}/{}", r.place(i), field)
    };
    b.rect(22., top, 232., 42., panel);
    b.rect(22., top, 49., 42., primary);
    b.center(
        47.,
        top + 8.,
        DISPLAY,
        24.,
        INK,
        if split {
            if i == 0 { "P1" } else { "P2" }
        } else {
            "SC"
        },
    );
    b.text(84., top + 6., MONO, 28., PAPER, &stamp(r.time()));

    let span = [148., 191., 223.][a.text];
    b.rect(1190. - span, top, span, 42., panel);
    b.fit(
        1200. - span,
        top + (41. - size) * 0.5,
        span - 16.,
        BOLD,
        size,
        PAPER,
        &lead,
    );
    b.rect(1190., top, 68., 42., primary);
    b.center(1224., top + 7., DISPLAY, 25., INK, &rank);
    let (segment, meters) = crate::roadsides::stretch(&r.road, m.s);
    if m.s >= 0. && meters < 140. {
        let w = [244., 302., 354.][a.text];
        b.rect(22., top + 44., w, size + 9., panel);
        b.fit(
            32.,
            top + 48.,
            w - 18.,
            BOLD,
            size,
            PAPER,
            &format!(
                "0{}   /   {}",
                segment % 3 + 1,
                crate::roadsides::name(segment).to_uppercase()
            ),
        );
    }
    if !inside || a.digital {
        let gear = match c.gear {
            -1 => "R".into(),
            0 => "N".into(),
            n => n.to_string(),
        };
        let rpm = c.rpm / redline(m.id);
        let y = bottom - trim - 67.;
        b.rect(1012., y, 246., 67., panel);
        b.rect(
            1196.,
            y,
            62.,
            67.,
            if rpm > 0.91 { 0x901b12 } else { primary },
        );
        b.center(
            1227.,
            y + 12.,
            DISPLAY,
            42.,
            if rpm > 0.91 { PAPER } else { INK },
            &gear,
        );
        b.text(
            1019.,
            y + 10.,
            DISPLAY,
            48.,
            PAPER,
            &format!("{:03}", a.velocity(m.v)),
        );
        b.fit(1127., y + 32., 62., BOLD, size.min(22.), PAPER, a.unit());
        b.rect(1012., y - 15., 246., 14., panel);
        for k in 0..24 {
            b.rect(
                1016. + 10. * k as f32,
                y - 12.,
                8.,
                9.,
                if k as f32 >= rpm * 24. {
                    if k > 20 { 0x793725 } else { 0x485359 }
                } else if k > 20 {
                    0xff4623
                } else {
                    primary
                },
            );
        }
        if rpm > 0.91 {
            b.text(1126., y + 8., DISPLAY, 20., GOLD, "SHIFT");
        }
        if !split && !inside {
            b.rect(22., bottom - 144., 232., 125., panel);
            map(
                b,
                &r.road,
                39.,
                bottom - 130.,
                196.,
                64.,
                &r.motions()[..field],
                false,
            );
            b.rect(32., bottom - 58., 212., 1., 0x546066);
            b.text(
                35.,
                bottom - 51.,
                DISPLAY,
                20.,
                PAPER,
                &CARS[m.id].to_uppercase(),
            );
        }
    }
    if !split && (r.cfg.mode == 0 || r.cfg.mode == 3 && r.cfg.course == 1) {
        let y = bottom - trim - 3. * (size + 5.) - 10.;
        let x = if inside { 22. } else { 268. };
        let w = size * 10.5;
        b.rect(x, y, w, 3. * (size + 5.) + 10., panel);
        for (j, (name, value)) in [
            (
                if a.metric { "0-97" } else { "0-60" },
                measure(c.sprint, "s"),
            ),
            (
                if a.metric { "402 M" } else { "1/4 MI" },
                measure(c.quarter, "s"),
            ),
            (
                if a.metric { "97-0" } else { "60-0" },
                measure(
                    if r.cfg.mode == 3 && !c.quarter_stop {
                        0.
                    } else {
                        c.stop
                    },
                    "m",
                ),
            ),
        ]
        .iter()
        .enumerate()
        {
            let row = y + 7. + j as f32 * (size + 5.);
            b.text(x + 11., row, MONO, size, MIST, name);
            b.right(x + w - 10., row, MONO, size, PAPER, value);
        }
    }
    let patrol = r.police[i];
    let event = if r.tick < 0 {
        format!("{}", (-r.tick - 1) / 120 + 1)
    } else if r.tick < 85 {
        "GO!".into()
    } else if r.finish[i] < 0. {
        "DISQUALIFIED".into()
    } else if r.finish[i] > 0. {
        "FINISHED".into()
    } else if patrol.timer > 0. {
        patrol.notice.into()
    } else if patrol.pursuing {
        "PURSUIT".into()
    } else if patrol.near < 210. {
        if a.metric {
            "RADAR   /   137 KM/H".into()
        } else {
            "RADAR   /   85 MPH".into()
        }
    } else if r.cfg.mode == 3 && r.cfg.course == 1 {
        if c.quarter == 0. {
            if a.metric {
                "STANDING 402 METRES".into()
            } else {
                "STANDING QUARTER MILE".into()
            }
        } else if c.quarter_stop {
            "TEST COMPLETE  /  FINISH THE LAP".into()
        } else {
            if a.metric {
                "BRAKE FROM 97 KM/H TO REST".into()
            } else {
                "BRAKE FROM 60 MPH TO REST".into()
            }
        }
    } else if r.cfg.mode == 3 && clock < 10. {
        objective(r.cfg.course, a.metric).to_uppercase()
    } else {
        let mut t = 0.;
        let mut text = String::new();
        for (n, s) in r.splits[i].iter().enumerate() {
            if *s > 0. {
                t += s;
                if r.time() - t < 3. {
                    text = format!("SPLIT  {}    {}", n + 1, stamp(*s));
                }
            }
        }
        text
    };
    if !event.is_empty() {
        let size = if event.len() < 4 {
            52.
        } else {
            fit_size(DISPLAY, size + 5., &event, 630.)
        };
        let w = width(DISPLAY, size, &event) + 48.;
        let yy = y + if inside && !split { 119. } else { trim };
        b.slash(
            638. - w / 2.,
            yy,
            w,
            size + 12.,
            9.,
            if patrol.pursuing { 0x921e0c } else { panel },
        );
        b.center(
            640.,
            yy + 5.,
            DISPLAY,
            size,
            if patrol.pursuing || a.contrast {
                PAPER
            } else {
                primary
            },
            &event,
        );
    }
}
impl Session {
    pub fn paint(&self, b: &mut Batch, scene: &Scene, plate: Option<f32>) {
        b.reset();
        b.far_level = self.profile.far_shadows;
        if let Some(s) = plate {
            let t = &self.r.road;
            let car = Motion::at(t, s, 0., self.r.cfg.ids[0], 0.);
            let cam = self.profile.camera[0];
            scene.road(
                b,
                t,
                &[car],
                0,
                cam,
                false,
                false,
                self.profile.shadows,
                2.2,
                None,
                None,
            );
            if cam == 1 {
                scene.cabins[car.id].draw(b, scene.lamp, car, None, t.index == 6 || t.tunnel(s));
            }
            return;
        }
        if matches!(
            self.page,
            Page::Race | Page::Pause | Page::Results | Page::Replay
        ) {
            let replay = self.page == Page::Replay;
            let v = if replay {
                self.tape().frame(self.frame)
            } else {
                self.r.motions()
            };
            let shadows = self.profile.shadows;
            let r = &self.r;
            let count = if replay { 1 } else { r.cfg.players() };
            b.split = count == 2;
            for i in 0..count {
                let view = if count == 1 {
                    FULL
                } else {
                    [0, i as u32 * 360, 1280, 360]
                };
                b.view = view;
                let cam = if replay {
                    self.replay_cam
                } else {
                    self.profile.camera[i]
                };
                let i = if replay { self.subject } else { i };
                let t = &r.road;
                let rear = !replay && r.drivers[i].last_input.rear;
                let best = &self.profile.records[self.profile.key()];
                let ghost = if !replay && r.cfg.mode == 0 {
                    let j = r.tick.max(0) as usize / 6;
                    best.ghost.get(j).map(|a| {
                        a.blend(
                            *best.ghost.get(j + 1).unwrap_or(a),
                            r.tick.rem_euclid(6) as f32 / 6.,
                        )
                    })
                } else {
                    None
                };
                scene.road(
                    b,
                    t,
                    &v,
                    i,
                    cam,
                    rear,
                    count == 2 && self.profile.fast,
                    shadows,
                    if replay { self.frame / 20. } else { r.time() },
                    ghost,
                    (!replay).then_some(&self.trails),
                );
                if count == 1 && cam == 1 && !rear && !replay {
                    let k = b.ui.len();
                    b.rect(451., 7., 378., 101., 0x111822);
                    b.overlay(k);
                    b.view = [457, 13, 366, 89];
                    b.mirror = true;
                    scene.road(b, t, &v, i, cam, true, true, shadows, r.time(), None, None);
                    b.mirror = false;
                    b.view = view;
                }
                if cam == 1 && !rear {
                    scene.cabins[v[i].id].draw(
                        b,
                        scene.lamp,
                        v[i],
                        if replay { None } else { Some(&r.drivers[i]) },
                        t.index == 6 || t.tunnel(v[i].s),
                    );
                }
            }
            // Finish the road, mirror and modeled cockpit for both views
            // before compositing any 720p text or instruments.
            if self.profile.super_retro {
                b.upscale_scene();
            }
        } else {
            self.menu(b, scene);
        }
        b.view = FULL;
        let k = b.ui.len();
        if matches!(self.page, Page::Race | Page::Pause | Page::Results) {
            for i in 0..self.r.cfg.players() {
                hud(b, &self.r, i, self.profile.camera[i], self.clock);
            }
            if b.split {
                b.rect(0., 358., 1280., 4., INK);
            }
        } else if self.page == Page::Replay {
            self.playback(b);
        }
        if matches!(self.page, Page::Pause | Page::Results) {
            self.standings(b);
        }
        if self.resume > 0 && self.page == Page::Race {
            b.rect(491., 294., 298., 123., INK);
            b.center(640., 310., BOLD, 21., PAPER, "GET READY");
            b.center(
                640.,
                338.,
                DISPLAY,
                64.,
                GOLD,
                &self.resume.div_ceil(120).to_string(),
            );
        }
        self.overlays(b);
        b.overlay(k);
    }
}
