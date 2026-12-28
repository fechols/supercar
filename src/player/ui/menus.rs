//! Annual spreads and fixed-resolution overlay pages.
use super::*;

const CAPTIONS: [[&str; 2]; 8] = [
    [
        "The Kestrel feels like a go-kart in a dinner jacket.",
        "Keep the revs up and you'll embarrass bigger cars.",
    ],
    [
        "Wait for the Manta's turbo to wake up.",
        "Get on the power just before the apex, and hang on.",
    ],
    [
        "You can throw the Sora into a bend, almost sideways.",
        "Four driven wheels pull it straight back out.",
    ],
    [
        "The Barron has enough torque to light up the rear tires in second.",
        "Ease into the throttle.",
    ],
    [
        "The Meridian carries its weight behind you.",
        "Brake in a straight line and keep a little power on through the turn.",
    ],
    [
        "The Tempest is a continent crusher.",
        "The twin turbos barely break a sweat at a hundred miles an hour.",
    ],
    [
        "The Vellaro's twelve cylinders sit right behind your shoulders.",
        "Wind them out on the coast road. You'll understand.",
    ],
    [
        "The Stratosfera launches like a slingshot. On the mountain, watch your speed.",
        "The brakes still have to work for a living.",
    ],
];

pub(super) fn objective(course: usize, metric: bool) -> &'static str {
    if course == 1 && metric {
        "Run 402 m, then brake from 97 km/h to rest"
    } else {
        TASKS[course]
    }
}
pub(super) fn measure(value: f32, unit: &str) -> String {
    if value <= 0. {
        "--".into()
    } else if unit == "m" {
        format!("{value:.1} m")
    } else {
        format!("{value:.2} {unit}")
    }
}
pub(super) fn fit_size(face: usize, size: f32, s: &str, max: f32) -> f32 {
    size * (max / width(face, size, s).max(1.)).min(1.)
}
impl Batch {
    pub(super) fn body(&self) -> f32 {
        [19., 23., 28.][self.access.text]
    }
    pub(super) fn fit(
        &mut self,
        x: f32,
        y: f32,
        max: f32,
        face: usize,
        size: f32,
        color: u32,
        s: &str,
    ) {
        self.text(x, y, face, fit_size(face, size, s, max), color, s);
    }
    fn prompt(&self, guide: &str) -> String {
        guide
            .split(' ')
            .map(|word| match (self.keyboard, self.second, word) {
                (true, false, "A") => "Enter",
                (true, false, "B") => "Backspace",
                (true, false, "Y") => "C",
                (true, false, "LB/RB") => "Z/A",
                (true, false, "D-PAD") => "Arrows",
                (true, false, "SelectBtn") => "V",
                (true, true, "A") => "Num Enter",
                (true, true, "B") => "Num 0",
                (true, true, "Y") => "O",
                (true, true, "X") => "U",
                (true, true, "LB/RB") => "N/M",
                (true, true, "D-PAD") => "IJKL",
                (true, true, "SelectBtn") => "T",
                (true, true, "Up/Down") => "I/K",
                (true, true, "Left/Right") => "J/L",
                (false, _, word) => self.layouts[self.second as usize].prompt(word),
                _ => word,
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
    fn footer(&mut self, guide: &str) {
        self.rect(0., 658., 1280., 62., INK);
        self.rect(36., 658., 1208., 2., 0x465259);
        let label = self.prompt(guide);
        let size = fit_size(BOLD, self.body(), &label, 1196.);
        self.text(42., 687. - size / 2., BOLD, size, PAPER, &label);
    }
    fn header(&mut self, heading: &str) {
        self.rect(0., 0., 1280., 720., INK);
        self.rect(0., 0., 1280., 108., 0xeee8d9);
        self.rect(0., 0., 1280., 7., RED);
        self.logo(41., 22., 367., INK);
        self.text(426., 44., MONO, 19., 0x9d291b, "1995  /  ROAD TEST ANNUAL");
        self.right(
            1237.,
            36.,
            DISPLAY,
            fit_size(DISPLAY, 31., heading, 503.),
            INK,
            heading,
        );
        self.rect(0., 103., 1280., 5., RED);
    }
    fn pick(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        name: &str,
        value: &str,
        hot: bool,
        locked: bool,
    ) {
        let (fg, accent) = if hot {
            self.slash(x - 8., y, w, h - 3., 12., GOLD);
            self.slash(x + w - 2., y, 7., h - 3., 12., RED);
            (INK, INK)
        } else {
            self.rect(x - 2., y + h - 2., w - 10., 1., 0x4c8394a6);
            (
                if locked { MIST } else { PAPER },
                if locked {
                    MIST
                } else if self.access.contrast {
                    PAPER
                } else {
                    ICE
                },
            )
        };
        let face = if value.is_empty() { DISPLAY } else { BOLD };
        let base = self.body() + if value.is_empty() { 4. } else { 0. };
        let size = base
            .min((w - 46.) * base / (width(face, base, name) + width(BOLD, base, value)).max(1.));
        let yy = y + (h - size) / 2. - 3.;
        self.text(x + 10., yy, face, size, fg, name);
        self.right(x + w - 24., yy, BOLD, size, accent, value);
    }
    fn notes(&mut self, heading: &str, lines: &[&str]) {
        self.fit(787., 350., 438., DISPLAY, 32., GOLD, heading);
        let size = self.body();
        let mut y = 400.;
        for s in lines {
            let mut line = String::new();
            for w in s.split_whitespace() {
                let next = if line.is_empty() {
                    w.to_string()
                } else {
                    format!("{line} {w}")
                };
                if width(BOLD, size, &next) > 430. {
                    self.text(788., y, BOLD, size, PAPER, &line);
                    y += size + 6.;
                    line = w.to_string();
                } else {
                    line = next;
                }
            }
            self.text(788., y, BOLD, size, PAPER, &line);
            y += size + 15.;
        }
    }
}

fn yn(value: bool) -> &'static str {
    if value { "On" } else { "Off" }
}
impl Session {
    pub(super) fn menu(&self, b: &mut Batch, scene: &Scene) {
        let mut begin = 0;
        let p = &self.profile;
        let cfg = p.setup;
        let a = p.access;
        let size = b.body();
        let id = if self.page == Page::Garage {
            self.garage_id
        } else {
            cfg.ids[0]
        };
        match self.page {
            Page::Home | Page::Cover => {
                let cover = self.page == Page::Cover;
                annual::spread(
                    self,
                    b,
                    scene,
                    &mut begin,
                    cover,
                    if cover { p.cover } else { id },
                );
                if cover {
                    b.text(
                        51.,
                        229.,
                        DISPLAY,
                        37.,
                        GOLD,
                        if p.wins == 63 {
                            "COVER CAR"
                        } else {
                            "THE ASSIGNMENTS"
                        },
                    );
                    for (i, title) in NAMES[..6].iter().enumerate() {
                        let done = p.wins & (1 << i) != 0;
                        b.fit(
                            56.,
                            298. + i as f32 * 45.,
                            389.,
                            BOLD,
                            size,
                            if done { GOLD } else { PAPER },
                            &format!("{}   {title}", if done { "[X]" } else { "[ ]" }),
                        );
                    }
                    b.fit(
                        54.,
                        585.,
                        388.,
                        BOLD,
                        size,
                        ICE,
                        if p.wins == 63 {
                            "Midnight Observatory unlocked"
                        } else {
                            "Win all six to unlock the night run"
                        },
                    );
                    b.footer("A / B   Return to the annual");
                } else {
                    let solo = matches!(cfg.mode, 0 | 3);
                    let laps = if cfg.laps == 1 {
                        "1 lap".to_string()
                    } else {
                        format!("{} laps", cfg.laps)
                    };
                    let last = if cfg.split {
                        ("Player two", CARS[cfg.ids[1]])
                    } else if cfg.mode == 1 {
                        ("Rival", CARS[cfg.ids[1]])
                    } else if self.preview.circuit && cfg.mode != 3 {
                        ("Distance", &*laps)
                    } else if cfg.event() == 0 {
                        ("Difficulty", "Timed test")
                    } else {
                        ("Difficulty", LEVEL[cfg.level])
                    };
                    let entries = [
                        ("DRIVE    >>", ""),
                        ("Event", MODES[cfg.mode]),
                        ("Car", CARS[id]),
                        ("Course", NAMES[cfg.course]),
                        (
                            "Players",
                            if solo {
                                "Solo only"
                            } else if cfg.split {
                                "Split screen"
                            } else {
                                "Solo"
                            },
                        ),
                        last,
                        ("OPTIONS", ""),
                        ("HIGHLIGHTS", ""),
                        ("ANNUAL", ""),
                    ];
                    for (i, (name, value)) in entries.iter().enumerate() {
                        b.pick(
                            54.,
                            212. + i as f32 * 46.,
                            391.,
                            46.,
                            name,
                            value,
                            self.row == i,
                            (i == 4 && solo) || (i == 5 && last.1 == "Timed test"),
                        );
                    }
                    b.right(
                        420.,
                        589.,
                        MONO,
                        size,
                        if self.row == 8 { INK } else { GOLD },
                        &format!("{}/6", p.wins.count_ones()),
                    );
                    b.footer(
                        "D-PAD   Choose / Change      A   Open      X   Showroom      Y   Controls",
                    );
                }
            }
            Page::Garage => {
                b.header("SHOWROOM   /   ROAD TEST");
                b.text(
                    48.,
                    135.,
                    MONO,
                    size,
                    GOLD,
                    &format!("0{} / 08    {}", id + 1, CLASS[class(id)]),
                );
                b.fit(
                    48.,
                    177.,
                    478.,
                    DISPLAY,
                    52.,
                    PAPER,
                    &CARS[id].to_uppercase(),
                );
                b.fit(
                    48.,
                    253.,
                    470.,
                    BOLD,
                    size,
                    if a.contrast { PAPER } else { ACCENT[id] },
                    ENGINE[id],
                );
                b.text(48., 319., MONO, size.min(23.), MIST, "COMPARE");
                b.fit(192., 319., 157., BOLD, size, GOLD, CARS[id]);
                b.fit(359., 319., 164., BOLD, size, ICE, CARS[self.compare]);
                for (i, (name, values)) in [
                    ("POWER", HP),
                    (
                        if a.metric { "TOP KM/H" } else { "TOP MPH" },
                        TOP.map(|v| a.speed(v as f32).round() as u32),
                    ),
                    ("REDLINE", crate::sim::RED),
                    ("MASS KG", MASS.map(|v| v as u32)),
                ]
                .into_iter()
                .enumerate()
                {
                    let y = 366. + i as f32 * 46.;
                    b.rect(48., y - 8., 465., 1., 0x5c758a);
                    b.fit(48., y, 135., MONO, size, MIST, name);
                    for (x, j) in [(192., id), (359., self.compare)] {
                        b.text(x, y, BOLD, size, PAPER, &values[j].to_string());
                    }
                }
                annual::showroom(b, &mut begin, id);
                scene.studio(b, id, self.spin, [545, 148, 686, 394]);
                begin = b.ui.len();
                b.rect(49., 564., 7., 71., RED);
                if a.captions || self.audio_offline {
                    for (j, s) in CAPTIONS[id].iter().enumerate() {
                        b.fit(75., 564. + j as f32 * 36., 1152., BOLD, size, PAPER, s);
                    }
                } else {
                    b.text(75., 581., DISPLAY, 31., GOLD, "ROAD TEST    /    1995");
                }
                b.footer("Left/Right  Car    Up/Down  Compare    LB/RB  Rotate    A  Choose    B  Cancel");
            }
            Page::Options | Page::Access | Page::Audio => self.options(b, &mut begin),
            Page::Controls => self.controls(b),
            Page::Clips => {
                b.header("HIGHLIGHTS   /   VIDEO ARCHIVE");
                for (i, t) in p.clips.iter().enumerate() {
                    let y = 154. + i as f32 * 133.;
                    b.rect(87., y, 247., 114., 0x334045);
                    b.center(210., y + 40., MONO, size, MIST, "NO SIGNAL");
                    let mut name = format!("TAPE  0{}", i + 1);
                    let mut info = "Empty".to_string();
                    if let Some(t) = t {
                        annual::photo(b, &mut begin, t.course, [91., y + 5., 239., 104.]);
                        name += &format!("    /    {}", CARS[t.frames[0][0].id]);
                        info = format!(
                            "{}    {:.1} s",
                            NAMES[t.course],
                            t.frames.len() as f32 / 20.
                        );
                    }
                    b.pick(366., y + 22., 825., 62., &name, &info, self.row == i, false);
                    if p.cursor == i {
                        b.text(374., y + 87., MONO, 19., GOLD, "NEXT SAVE SLOT");
                    }
                }
                b.center(
                    640.,
                    576.,
                    BOLD,
                    size,
                    MIST,
                    "Save the final 30 seconds from a race replay.",
                );
                b.footer("Up/Down   Choose tape      A   Play      B   Return");
            }
            _ => {}
        }
        b.overlay(begin);
    }
    fn options(&self, b: &mut Batch, begin: &mut usize) {
        let p = &self.profile;
        let a = p.access;
        let cfg = p.setup;
        let laps = cfg.laps.to_string();
        let volumes = a.mix.map(|v| format!("{}%", v * 10));
        let mut items = vec![];
        let mut section = "PIT NOTES";
        let help = match self.page {
            Page::Options => {
                b.header("OPTIONS   /   DRIVER SETTINGS");
                items.extend([
                    ("Difficulty", LEVEL[cfg.level]),
                    ("Circuit laps", laps.as_str()),
                    (
                        "Transmission",
                        if cfg.aids.auto { "Automatic" } else { "Manual" },
                    ),
                    ("ABS", yn(cfg.aids.abs)),
                    ("Traction control", yn(cfg.aids.tc)),
                    ("Menu music", yn(p.music)),
                    ("Commentary", yn(p.voice)),
                    (
                        "Split-screen detail",
                        if p.fast { "Reduced" } else { "Full" },
                    ),
                    (
                        "Super Retro",
                        if p.super_retro {
                            "On  /  360p + FXAA"
                        } else {
                            "Off  /  720p"
                        },
                    ),
                    ("Shadows", SHADOW_MODES[p.shadows]),
                    (
                        "Far shadows",
                        if p.shadows == 0 {
                            "Unavailable"
                        } else {
                            ["Off", "256 x 256  PCF", "512 x 512  PCF"][p.far_shadows]
                        },
                    ),
                    ("ACCESSIBILITY", ""),
                    ("RETURN", ""),
                ]);
                match self.row {
                    0 => "Difficulty changes rival pace. Timed events have no rivals.",
                    1 => "Applies to circuits. Championship distances are fixed.",
                    2 => "In automatic, release the brake at rest and tap it again to reverse.",
                    3 => "Anti-lock brakes preserve steering during hard stops.",
                    4 => "Traction control limits wheelspin as you accelerate.",
                    5 | 6 => "Adjust individual sound levels in Accessibility under Audio mixer.",
                    7 => "Reduced detail uses simple shadows and a shorter view for two drivers.",
                    8 => {
                        section = "SUPER RETRO";
                        "FXAA softens edges at 640 x 360. Pixels double in size. Menus and HUD stay sharp at 720p."
                    }
                    9 => "PCF softens cast shadows. Simple mode uses contact shadows.",
                    10 if p.shadows == 0 => {
                        "Choose a PCF shadow map first. Your previous distance setting is preserved."
                    }
                    10 => "A second shadow map extends the range of cast shadows.",
                    11 => {
                        "Text size, contrast, cockpit HUD, units, controls, captions and sound levels."
                    }
                    _ => "Save your preferences for this profile.",
                }
            }
            Page::Access => {
                b.header("ACCESSIBILITY");
                items.extend([
                    ("Text size", ["Standard", "Large", "Extra large"][a.text]),
                    ("High contrast", yn(a.contrast)),
                    ("Cockpit HUD", yn(a.digital)),
                    ("Units", if a.metric { "Metric" } else { "US" }),
                    ("Reduce motion", yn(a.motion)),
                    ("Steady patrol lights", yn(a.steady)),
                    ("Showroom captions", yn(a.captions)),
                    ("DRIVING CONTROLS", ""),
                    ("AUDIO MIXER", ""),
                    ("RETURN", ""),
                ]);
                section = "DRIVER COMFORT";
                [
                    "Change menu text and HUD labels. Long lists scroll with your selection.",
                    "Opaque instrument panels and brighter text improve visibility.",
                    "Add large speed, gear and shift indicators over the dashboard.",
                    "Change HUD speed and distance units. Physical gauges and US signs stay original.",
                    "Steady the driving camera and stop automatic showroom rotation.",
                    "Replace the flashing red and blue roof lights with steady lights.",
                    "Read the entire spoken review while comparing cars.",
                    "Remap keys or buttons. Adjust steering or automatic throttle per driver.",
                    "Balance six groups of sounds separately.",
                    "Save changes and return to Options.",
                ][self.row]
            }
            _ => {
                b.header("AUDIO MIXER");
                for i in 0..6 {
                    items.push((MIX[i], volumes[i].as_str()));
                }
                items.push(("RETURN", ""));
                section = "SOUND LEVELS";
                if self.audio_offline {
                    "Audio unavailable. Captions remain visible."
                } else if self.row == 4 && !p.music {
                    "Menu music is off in Options."
                } else if self.row == 5 && !p.voice {
                    "Commentary is off in Options."
                } else {
                    "Adjust in 10% steps. Zero mutes this group. Both drivers share these levels."
                }
            }
        };
        let h = [40., 47., 55.][a.text];
        let visible = (524. / h) as usize;
        let start = (self.row + 1).saturating_sub(visible);
        for (j, &(name, value)) in items.iter().enumerate().skip(start).take(visible) {
            b.pick(
                60.,
                121. + (j - start) as f32 * h,
                670.,
                h,
                name,
                value,
                self.row == j,
                self.page == Page::Options && j == 10 && p.shadows == 0,
            );
        }
        annual::photo(b, begin, 7, [779., 133., 450., 198.]);
        b.notes(section, &[help]);
        b.right(
            1220.,
            613.,
            MONO,
            20.,
            GOLD,
            &format!("{:02} / {:02}", self.row + 1, items.len()),
        );
        b.footer("D-PAD   Choose / Change      A   Select      B   Save and return");
    }
    fn controls(&self, b: &mut Batch) {
        let cfg = self.profile.access.drivers[self.editing];
        let size = b.body();
        b.header(&format!("CONTROLS   /   PLAYER {}", self.editing + 1));
        let h = [39., 44., 51.][b.access.text];
        let visible = (423. / h) as usize;
        let start = self.row.saturating_sub(visible / 2).min(17 - visible);
        for (title, x, active) in [
            ("ACTION", 69., false),
            ("CONTROLLER", 505., !self.edit_keys),
            ("KEYBOARD", 914., self.edit_keys),
        ] {
            b.text(x, 121., MONO, size, if active { GOLD } else { MIST }, title);
        }
        for i in start..start + visible {
            let y = 164. + (i - start) as f32 * h;
            let hot = self.row == i;
            if hot {
                b.slash(57., y, 1148., h - 3., 10., GOLD);
            } else {
                b.rect(63., y + h - 1., 1139., 1., 0x405059);
            }
            let text = if hot { INK } else { PAPER };
            let yy = y + (h - size) / 2. - 2.;
            if i < 12 {
                b.text(76., yy, BOLD, size, text, ACTIONS[i]);
                let layout = b.layouts[self.editing];
                let mut pad = layout.button(cfg.pad[i] as usize).to_string();
                if cfg.pad[i] == DEFAULT_PAD[i] {
                    match i {
                        0 | 1 => pad += " / Left stick",
                        2 if !cfg.pad.contains(&0) => pad += &format!(" / {}", layout.button(0)),
                        3 if !cfg.pad.contains(&1) => pad += &format!(" / {}", layout.button(1)),
                        8 => pad += " / RS down",
                        _ => {}
                    }
                }
                for (key, x, val) in [
                    (false, 505., pad),
                    (true, 915., key_name(cfg.keyboard[i]).unwrap_or_default()),
                ] {
                    let active = hot && key == self.edit_keys;
                    if active {
                        b.rect(x - 11., y + 1., if key { 277. } else { 385. }, h - 5., INK);
                    }
                    b.fit(
                        x,
                        yy,
                        if key { 256. } else { 347. },
                        BOLD,
                        size,
                        if active { GOLD } else { text },
                        &val,
                    );
                }
            } else {
                let (name, value) = match i {
                    12 => ("Steering sensitivity", format!("{}%", cfg.sensitivity * 10)),
                    13 => ("Stick dead zone", format!("{}%", cfg.dead_zone * 5)),
                    14 => ("Auto acceleration", yn(cfg.cruise).into()),
                    15 => ("Reset driver controls", String::new()),
                    _ => ("Save and return", String::new()),
                };
                b.text(76., yy, BOLD, size, text, name);
                b.right(1178., yy, BOLD, size, text, &value);
            }
        }
        b.text(
            70.,
            602.,
            MONO,
            size.min(23.),
            GOLD,
            &format!("{:02} / 17", self.row + 1),
        );
        let cancel = format!(
            "Press a button on this driver's pad. {} cancels.",
            b.layouts[self.editing].button(9)
        );
        let note = if self.capture {
            if self.edit_keys {
                "Press a new key. Backspace cancels."
            } else {
                &cancel
            }
        } else if self.row == 14 {
            "Brake or handbrake overrides auto acceleration."
        } else {
            "Left/Right changes column or value. Existing bindings swap."
        };
        b.fit(242., 601., 964., BOLD, size, PAPER, note);
        b.footer("Up/Down   Choose      X   Switch player      A   Edit      B   Save and return");
    }
    pub(super) fn playback(&self, b: &mut Batch) {
        let size = b.body();
        b.rect(0., 633., 1280., 87., INK);
        b.rect(33., 601., 260., 32., INK);
        b.disk(49., 617., 7., 7., RED);
        b.fit(
            68.,
            604.,
            216.,
            MONO,
            size.min(23.),
            PAPER,
            &format!("VCR  /  {}", stamp(self.frame / 20.)),
        );
        b.rect(33., 643., 1214., 4., 0x587485);
        b.rect(
            33.,
            643.,
            1214. * self.frame / self.tape().frames.len().saturating_sub(1).max(1) as f32,
            4.,
            GOLD,
        );
        let subject = if self.two_subjects() {
            format!("P{}   /   ", self.subject + 1)
        } else {
            "".into()
        };
        b.fit(
            34.,
            658.,
            431.,
            DISPLAY,
            size + 5.,
            GOLD,
            &format!(
                "{}{}   {:.2}x",
                subject,
                CAM[self.replay_cam].to_uppercase(),
                self.speed
            ),
        );
        let mut first = String::from("Left/Right  Seek    A  Play / Pause    LB/RB  Rate");
        if self.two_subjects() {
            first += "    Up/Down  Driver";
        }
        let mut second = String::from("Y  Camera");
        if self.slot.is_none()
            && self.last_clip != Some(self.r.tape.frames.len())
            && !self.saves.blocked
        {
            second += "    X  Save highlight";
        }
        second += "    B  Back";
        for (i, s) in [first, second].iter().enumerate() {
            let label = b.prompt(s);
            b.right(
                1243.,
                653. + i as f32 * 30.,
                BOLD,
                fit_size(BOLD, size.min(25.), &label, 773.),
                PAPER,
                &label,
            );
        }
    }

    pub(super) fn standings(&self, b: &mut Batch) {
        let r = &self.r;
        let a = b.access;
        let size = b.body();
        let pause = self.page == Page::Pause;
        let c = &r.drivers[0];
        b.rect(0., 0., 1280., 720., 0x9a040912);
        b.rect(
            121.,
            86.,
            1038.,
            540.,
            if a.contrast { INK } else { 0xf511191e },
        );
        b.rect(121., 86., 1038., 7., RED);
        b.rect(121., 93., 1038., 20., 0xeee8d9);
        b.text(
            142.,
            95.,
            MONO,
            16.,
            INK,
            "SUPERCAR   /   ROAD TEST ANNUAL   1995",
        );
        b.right(
            1138.,
            95.,
            MONO,
            16.,
            INK,
            if pause {
                "LIVE TIMING"
            } else {
                "OFFICIAL RESULTS"
            },
        );
        let title = if pause {
            "PAUSED".into()
        } else if r.cfg.split {
            r.outcome().into()
        } else if r.finish[0] < 0. {
            "DISQUALIFIED".into()
        } else if r.cfg.mode == 3 {
            if r.passed() {
                "ASSIGNMENT COMPLETE"
            } else {
                "TRY AGAIN"
            }
            .into()
        } else if self.new_best {
            "PERSONAL BEST".into()
        } else if r.cfg.mode == 0 {
            "TIME TRIAL".into()
        } else {
            format!("FINISH   /   {} OF {}", r.place(0), r.cfg.field())
        };
        b.fit(162., 126., 590., DISPLAY, 42., GOLD, &title);
        b.text(165., 184., BOLD, size, PAPER, NAMES[r.cfg.course]);
        let note = if r.cfg.mode == 3 {
            objective(r.cfg.course, a.metric)
        } else if r.cfg.split {
            MODES[r.cfg.mode]
        } else {
            CARS[c.m.id]
        };
        b.fit(165., 226., 566., BOLD, size, ICE, note);
        if pause {
            map(
                b,
                &r.road,
                765.,
                141.,
                322.,
                89.,
                &r.motions()[..r.cfg.field()],
                r.cfg.split,
            );
        } else {
            let best = r.finish[..r.cfg.players()]
                .iter()
                .copied()
                .filter(|&x| x > 0.)
                .reduce(f32::min);
            b.right(
                1104.,
                128.,
                DISPLAY,
                49.,
                PAPER,
                &best.map_or("--".into(), stamp),
            );
            let detail = if r.cfg.mode == 3 {
                format!(
                    "{}   /   {} OF 6",
                    if self.new_win { "NEW PASS" } else { "ANNUAL" },
                    self.profile.wins.count_ones()
                )
            } else if r.cfg.mode == 0 {
                format!(
                    "BEST   {}",
                    stamp(self.profile.records[self.profile.key()].time)
                )
            } else {
                format!(
                    "{}   /   {} CAR{}",
                    MODES[r.cfg.mode].to_uppercase(),
                    r.cfg.field(),
                    if r.cfg.field() > 1 { "S" } else { "" }
                )
            };
            b.right(
                1104.,
                207.,
                MONO,
                fit_size(MONO, size, &detail, 350.),
                ICE,
                &detail,
            );
        }
        b.rect(165., 273., 940., 2., 0x6a7470);
        b.rect(165., 551., 940., 2., 0x6a7470);
        let first = if pause {
            "CONTINUE"
        } else if self.profile.wins == 63 && r.cfg.mode == 3 && r.passed() {
            "VIEW COVER"
        } else {
            "BACK TO MENU"
        };
        for (i, label) in [first, "REPLAY", "RESTART", "QUIT TO MENU"]
            .iter()
            .take(if pause { 4 } else { 3 })
            .enumerate()
        {
            b.pick(
                175.,
                302. + i as f32 * 58.,
                322.,
                51.,
                label,
                "",
                self.row == i,
                false,
            );
        }
        let result = |value: f32| {
            if value > 0. {
                stamp(value)
            } else {
                "--".into()
            }
        };
        let top = |v: f32| format!("{:.1} {}", a.speed(v), a.unit());
        if r.cfg.split {
            for i in 0..2 {
                let y = 299. + i as f32 * 120.;
                let status = if r.finish[i] < 0. {
                    "DQ".into()
                } else if !pause && r.finish[i] == 0. {
                    "DNF".into()
                } else {
                    format!("{} / {}", r.place(i), r.cfg.field())
                };
                b.text(
                    554.,
                    y,
                    BOLD,
                    size,
                    if i == 0 { GOLD } else { ICE },
                    &format!("P{}   {}", i + 1, CARS[r.drivers[i].m.id]),
                );
                b.right(1101., y, MONO, size, PAPER, &status);
                b.text(554., y + 42., MONO, size, PAPER, &result(r.finish[i]));
                b.right(1101., y + 42., MONO, size, PAPER, &top(r.drivers[i].top));
                b.rect(554., y + 84., 548., 1., 0x485356);
            }
        } else {
            let mut data = vec![("TOP SPEED", top(c.top))];
            if r.cfg.mode == 3 && r.cfg.course == 4 {
                for (j, label) in ["SECTOR 1", "SECTOR 2", "SECTOR 3"].into_iter().enumerate() {
                    data.push((label, result(r.splits[0][j])));
                }
            } else {
                data.extend([
                    (
                        if a.metric { "0-97 KM/H" } else { "0-60 MPH" },
                        measure(c.sprint, "s"),
                    ),
                    (
                        if a.metric { "0-161 KM/H" } else { "0-100 MPH" },
                        measure(c.century, "s"),
                    ),
                    (
                        if a.metric { "402 METRES" } else { "1/4 MILE" },
                        measure(c.quarter, "s"),
                    ),
                    (
                        if a.metric { "97-0 KM/H" } else { "60-0 MPH" },
                        measure(
                            if r.cfg.mode == 3 && r.cfg.course == 1 && !c.quarter_stop {
                                0.
                            } else {
                                c.stop
                            },
                            "m",
                        ),
                    ),
                ]);
            }
            if r.road.circuit {
                data.push(("BEST LAP", result(r.best_lap[0])))
            }
            for (i, (name, value)) in data.iter().enumerate() {
                let y = 288. + i as f32 * 43.;
                b.text(558., y, MONO, size, MIST, name);
                b.right(1100., y, BOLD, size, PAPER, value);
                b.rect(558., y + 36., 542., 1., 0x485356);
            }
        }
        let hint = b.prompt("Up/Down   Choose      A   Select      B   Back");
        b.fit(166., 570., 935., BOLD, size, PAPER, &hint);
    }
    pub(super) fn overlays(&self, b: &mut Batch) {
        let size = b.body();
        let missing = match self.missing {
            1 => "P1",
            2 => "P2",
            _ => "P1 + P2",
        };
        let info = if self.missing != 0 && matches!(self.page, Page::Pause | Page::Replay) {
            format!("{missing} disconnected. Reconnect or choose Continue for keyboard.")
        } else if !self.notify.is_empty() {
            self.notify.into()
        } else if self.saves.failed && self.page != Page::Race {
            b.prompt("Unsaved progress   /   SelectBtn   Retry save")
        } else if self.saves.blocked
            && matches!(
                self.page,
                Page::Home | Page::Pause | Page::Clips | Page::Results
            )
        {
            "Guest drive   /   Saving disabled".into()
        } else if self.saves.pending && self.page != Page::Race {
            "Saving ...".into()
        } else if self.audio_offline && self.page == Page::Home {
            "Audio unavailable   /   Captions enabled".into()
        } else {
            String::new()
        };
        if !info.is_empty() {
            let y = match self.page {
                Page::Pause => 560.,
                Page::Options
                | Page::Access
                | Page::Controls
                | Page::Garage
                | Page::Audio
                | Page::Clips => 26.,
                _ => 548.,
            };
            let w = (width(BOLD, size, &info) + 58.).min(962.);
            b.rect(640. - w / 2., y, w, 53., INK);
            b.rect(640. - w / 2., y, 5., 53., RED);
            b.center(
                640.,
                y + (49. - size) / 2.,
                BOLD,
                fit_size(BOLD, size, &info, w - 35.),
                GOLD,
                &info,
            );
        }
        let Some(d) = self.dialog else { return };
        let title = match d {
            Dialog::Quit => "QUIT TO MENU?".to_string(),
            Dialog::Restart => "RESTART RACE?".into(),
            Dialog::Replace => format!("REPLACE TAPE 0{}?", self.profile.cursor + 1),
            Dialog::Keyboard => format!("USE KEYBOARD FOR {missing}?"),
            Dialog::Retry => "SAVE FAILED".into(),
            Dialog::Guest => "PROFILE UNAVAILABLE".into(),
        };
        let lines = match d {
            Dialog::Replace => [
                "The previous highlight will be replaced.",
                "Save the last 30 seconds of the recording?",
            ],
            Dialog::Keyboard => [
                "The controller is disconnected.",
                "Reconnect it or continue using the driver's keys.",
            ],
            Dialog::Retry => [
                "Progress is still in memory. Check storage.",
                "Retry before exiting to keep your changes.",
            ],
            Dialog::Guest => [
                "Existing saves are protected. Play as a guest.",
                "Use Zeus game details to restore a backup.",
            ],
            _ => [
                "This race and any unsaved replay will be lost.",
                "Your previous records will be kept.",
            ],
        };
        b.rect(0., 0., 1280., 720., 0xbd030609);
        b.rect(173., 193., 934., 334., INK);
        b.rect(173., 193., 934., 8., RED);
        b.text(219., 225., DISPLAY, 43., GOLD, &title);
        for (i, line) in lines.iter().enumerate() {
            b.fit(220., 300. + 44. * i as f32, 846., BOLD, size, PAPER, line);
        }
        if matches!(d, Dialog::Retry | Dialog::Guest) {
            let label = b.prompt(if d == Dialog::Retry {
                "A   Retry save      B   Later"
            } else {
                "A   Continue as guest"
            });
            b.text(220., 431., BOLD, size, GOLD, &label);
        } else {
            b.pick(222., 403., 362., 48., "CANCEL", "", !self.yes, false);
            b.pick(664., 403., 362., 48., "CONFIRM", "", self.yes, false);
            b.fit(
                221.,
                468.,
                822.,
                BOLD,
                size,
                PAPER,
                &b.prompt("Left/Right   Choose      A   Select      B   Cancel"),
            );
        }
    }
}
