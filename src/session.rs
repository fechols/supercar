//! The same menu, replay and save state machine runs on Zeus and in native tests.
use crate::{controls::*, race::*, sim::*, track::*, trails::Trails};
#[derive(PartialEq, Copy, Clone, Debug)]
pub enum Page {
    Home,
    Garage,
    Options,
    Access,
    Audio,
    Controls,
    Race,
    Pause,
    Results,
    Replay,
    Clips,
    Cover,
}
#[derive(PartialEq, Copy, Clone, Debug)]
pub enum Dialog {
    Restart,
    Quit,
    Replace,
    Keyboard,
    Retry,
    Guest,
}
#[derive(Default)]
pub struct Saves {
    pub dirty: bool,
    pub requested: bool,
    pub pending: bool,
    pub failed: bool,
    pub blocked: bool,
    highlight: bool,
    saving_highlight: bool,
}
pub struct Session {
    pub trails: Trails,
    pub r: Race,
    pub profile: Profile,
    pub page: Page,
    pub row: usize,
    pub back: Page,
    pub spin: f32,
    pub elapsed: f32,
    pub clock: f32,
    pub demo: bool,
    pub test: bool,
    pub frame: f32,
    pub speed: f32,
    pub replay_cam: usize,
    pub subject: usize,
    pub slot: Option<usize>,
    pub compare: usize,
    pub garage_id: usize,
    pub notify: &'static str,
    expiry: f32,
    pub preview: Track,
    pub dialog: Option<Dialog>,
    pub yes: bool,
    pub missing: u8,
    pub resume: u16,
    pub controls_from: Page,
    pub editing: usize,
    pub capture: bool,
    pub edit_keys: bool,
    pub saves: Saves,
    pub new_best: bool,
    pub new_win: bool,
    pub last_clip: Option<usize>,
    pub audio_offline: bool,
}
fn shift(k: usize, d: i32, n: usize) -> usize {
    (k as i32 + d).rem_euclid(n as i32) as usize
}
impl Session {
    pub fn new(profile: Profile, demo: bool, test: bool) -> Self {
        let cfg = if demo {
            Setup::default()
        } else {
            profile.setup
        };
        let mut r = Race::new(cfg);
        r.pilot = demo || test;
        if r.pilot {
            r.tick = 0;
        }
        Self {
            page: if r.pilot { Page::Race } else { Page::Home },
            preview: Track::new(profile.setup.course),
            profile,
            r,
            trails: Trails::default(),
            row: 0,
            back: Page::Home,
            spin: 0.95,
            elapsed: 0.,
            clock: 0.,
            demo,
            test,
            frame: 0.,
            speed: 1.,
            replay_cam: 0,
            subject: 0,
            slot: None,
            compare: 0,
            garage_id: 0,
            notify: "",
            expiry: 0.,
            dialog: None,
            yes: false,
            missing: 0,
            resume: 0,
            controls_from: Page::Home,
            editing: 0,
            capture: false,
            edit_keys: false,
            saves: Default::default(),
            new_best: false,
            new_win: false,
            last_clip: None,
            audio_offline: false,
        }
    }
    pub fn takeover(&mut self) {
        if self.demo {
            self.demo = false;
            self.goto(Page::Home);
            if self.saves.blocked {
                self.ask(Dialog::Guest);
            }
        }
    }
    pub fn suspend(&mut self) {
        if self.test || self.demo {
            return;
        }
        if self.page == Page::Race && self.r.tick >= 0 {
            self.resume = 240;
        }
        if self.page == Page::Replay {
            self.speed = 0.;
        }
    }
    pub fn goto(&mut self, p: Page) {
        self.page = p;
        self.row = 0;
        self.notify = "";
        self.clock = 0.;
        self.capture = false;
    }
    pub(crate) fn message(&mut self, msg: &'static str) {
        self.notify = msg;
        self.expiry = self.elapsed + 3.;
    }
    fn ask(&mut self, dialog: Dialog) {
        self.dialog = Some(dialog);
        self.yes = false;
    }
    fn save(&mut self) {
        if !self.test && !self.demo && !self.saves.blocked {
            self.saves.dirty = true;
            self.saves.requested = true;
        }
    }
    // Submit at most one write at a time. An orderly close can submit one
    // final snapshot after an in-flight write (Zeus commits in FIFO order).
    pub fn snapshot(&mut self, closing: bool) -> Option<Vec<u8>> {
        let s = &mut self.saves;
        if self.demo
            || self.test
            || s.blocked
            || !s.dirty
            || (!closing && (s.pending || !s.requested))
        {
            return None;
        }
        s.pending = true;
        s.dirty = false;
        s.requested = false;
        s.saving_highlight = std::mem::take(&mut s.highlight);
        Some(self.profile.bytes())
    }
    pub fn saved(&mut self, ok: bool) {
        let s = &mut self.saves;
        s.pending = false;
        let clip = std::mem::take(&mut s.saving_highlight);
        let retried = s.failed;
        s.failed = !ok;
        if !ok {
            s.dirty = true;
            s.requested = false;
            s.highlight |= clip;
            if self.page == Page::Race {
                self.goto(Page::Pause);
            }
            self.capture = false;
            self.ask(Dialog::Retry);
        } else if clip {
            self.message("Highlight saved");
        } else if retried {
            self.message("Profile saved");
        }
    }
    fn home(&mut self) {
        self.goto(Page::Home);
        self.missing = 0;
        self.resume = 0;
        self.save();
    }
    fn begin(&mut self) {
        self.r = Race::new(self.profile.setup);
        self.trails = Trails::default();
        self.r.pilot = self.demo || self.test;
        if self.r.pilot {
            self.r.tick = 0;
        }
        self.slot = None;
        self.last_clip = None;
        self.resume = 0;
        self.new_best = false;
        self.new_win = false;
        self.goto(Page::Race);
        self.save();
    }
    fn garage(&mut self) {
        self.garage_id = self.profile.setup.ids[0];
        self.compare = (self.garage_id + 1) % 8;
        self.goto(Page::Garage);
    }
    pub fn tape(&self) -> &Tape {
        self.slot
            .and_then(|i| self.profile.clips[i].as_ref())
            .unwrap_or(&self.r.tape)
    }
    pub fn two_subjects(&self) -> bool {
        self.slot
            .map_or(self.r.cfg.split, |i| self.profile.split_clips[i])
    }
    fn replay(&mut self, slot: Option<usize>) {
        self.slot = slot;
        let tape = self.tape();
        let (n, course) = (tape.frames.len(), tape.course);
        if n == 0 {
            self.message("Drive further to record a replay");
            return;
        }
        if self.r.road.index != course {
            self.r = Race::new(Setup {
                course,
                ..Default::default()
            });
        }
        self.frame = if slot.is_some() {
            0.
        } else {
            n.saturating_sub(240) as f32
        };
        self.speed = 1.;
        self.subject = 0;
        self.replay_cam = 0;
        self.back = self.page;
        self.goto(Page::Replay);
    }
    fn highlight(&mut self) {
        self.profile.highlight(&self.r.tape);
        self.last_clip = Some(self.r.tape.frames.len());
        self.saves.highlight = true;
        self.save();
    }
    fn show_controls(&mut self, keyboard: bool) {
        self.edit_keys = keyboard;
        self.controls_from = self.page;
        self.goto(Page::Controls);
    }
    fn leave_controls(&mut self) {
        self.goto(self.controls_from);
        if self.page == Page::Access {
            self.row = 7;
        }
        self.save();
    }
    fn unpause(&mut self) {
        if self.missing > 0 {
            self.ask(Dialog::Keyboard);
            return;
        }
        self.goto(Page::Race);
        self.resume = if self.r.tick < 0 { 0 } else { 240 };
    }
    fn answer(&mut self, d: Dialog, ok: bool, cancel: bool, change: bool) {
        if change {
            self.yes = !self.yes;
        }
        if !ok && !cancel {
            return;
        }
        self.dialog = None;
        if cancel {
            return;
        }
        if d == Dialog::Retry {
            self.save();
            return;
        }
        if !self.yes {
            return;
        }
        match d {
            Dialog::Restart => self.begin(),
            Dialog::Quit => self.home(),
            Dialog::Replace => self.highlight(),
            Dialog::Keyboard => {
                self.missing = 0;
                self.unpause();
            }
            _ => {}
        }
    }
    pub fn step(&mut self, cmd: [Command; 2]) {
        self.elapsed += DT;
        self.clock += DT;
        if self.elapsed > self.expiry {
            self.notify = "";
        }
        if self.demo || self.test {
            self.advance(cmd);
            return;
        }
        if matches!(self.page, Page::Race | Page::Pause)
            || (self.page == Page::Replay && self.back == Page::Pause)
        {
            for (i, c) in cmd.iter().take(self.r.cfg.players()).enumerate() {
                if c.connected {
                    self.missing &= !(1 << i);
                }
                if c.lost {
                    self.missing |= 1 << i;
                }
            }
            if self.missing > 0 && self.page == Page::Race {
                self.goto(Page::Pause);
                return;
            }
            if self.missing == 0 && self.dialog == Some(Dialog::Keyboard) {
                self.dialog = None;
            }
        }
        let p = if cmd[0].press == 0 && (cmd[1].press != 0 || cmd[0].held == 0) {
            cmd[1]
        } else {
            cmd[0]
        };
        let ud = p.dir(UP, DOWN);
        let lr = p.dir(LEFT, RIGHT);
        let ok = p.tap(OK | START);
        let cancel = p.tap(BACK);
        if let Some(d) = self.dialog {
            self.answer(d, ok, cancel, ud != 0 || lr != 0);
            return;
        }
        if self.saves.failed && p.tap(SELECT) && self.page != Page::Race {
            self.ask(Dialog::Retry);
            return;
        }
        let delta = if ok { 1 } else { lr };
        match self.page {
            Page::Home => {
                if !self.profile.access.motion {
                    self.spin += DT * 0.24;
                }
                if p.tap(X) {
                    self.garage();
                    return;
                }
                if p.tap(Y) {
                    self.show_controls(p.key.is_some());
                    return;
                }
                self.row = shift(self.row, ud, 9);
                if ok {
                    match self.row {
                        0 => {
                            self.begin();
                            return;
                        }
                        2 => {
                            self.garage();
                            return;
                        }
                        6 => {
                            self.goto(Page::Options);
                            return;
                        }
                        7 => {
                            self.goto(Page::Clips);
                            return;
                        }
                        8 => {
                            self.goto(Page::Cover);
                            return;
                        }
                        _ => {}
                    }
                }
                let cfg = &mut self.profile.setup;
                if delta != 0 {
                    match self.row {
                        1 => cfg.mode = shift(cfg.mode, delta, 4),
                        2 => cycle(cfg, delta),
                        3 => {
                            cfg.course = shift(
                                cfg.course,
                                delta,
                                if cfg.mode == 3 || self.profile.wins != 63 {
                                    6
                                } else {
                                    7
                                },
                            )
                        }
                        4 if matches!(cfg.mode, 0 | 3) => {
                            self.message("Solo event. Select Head to Head or Single Race.");
                            return;
                        }
                        4 => cfg.split = !cfg.split,
                        5 if cfg.split || cfg.mode == 1 => cfg.ids[1] = shift(cfg.ids[1], delta, 8),
                        5 if cfg.course % 2 == 1 && cfg.mode != 3 => {
                            cfg.laps = shift(cfg.laps - 1, delta, 5) + 1
                        }
                        5 if cfg.event() == 0 => {
                            self.message("Timed event. Difficulty affects rival drivers.");
                            return;
                        }
                        5 => cfg.level = shift(cfg.level, delta, 3),
                        _ => return,
                    }
                    cfg.normalize(self.profile.wins == 63);
                    if cfg.course != self.preview.index {
                        self.preview = Track::new(cfg.course);
                    }
                    self.spin = 0.89;
                    self.saves.dirty = true;
                }
            }
            Page::Garage => {
                if cancel || ok {
                    if ok && !cancel {
                        self.profile.setup.ids[0] = self.garage_id;
                    }
                    self.home();
                    self.row = 2;
                    return;
                }
                if !self.profile.access.motion {
                    self.spin += DT * 0.38;
                }
                self.spin +=
                    DT * 1.8 * ((p.held & RB != 0) as i32 - (p.held & LB != 0) as i32) as f32;
                if lr != 0 {
                    let mut cfg = self.profile.setup;
                    cfg.ids[0] = self.garage_id;
                    cycle(&mut cfg, lr);
                    if self.compare == cfg.ids[0] {
                        self.compare = self.garage_id;
                    }
                    self.garage_id = cfg.ids[0];
                    self.spin = 0.89;
                }
                if ud != 0 {
                    self.compare = shift(self.compare, ud, 8);
                    if self.compare == self.garage_id {
                        self.compare = shift(self.compare, ud, 8);
                    }
                }
            }
            Page::Cover => {
                if ok || cancel {
                    self.home();
                    self.row = 8;
                }
            }
            Page::Clips => {
                self.row = shift(self.row, ud, 3);
                if cancel {
                    self.home();
                    self.row = 7;
                    return;
                }
                if ok {
                    if self.profile.clips[self.row].is_some() {
                        self.replay(Some(self.row))
                    } else {
                        self.message("Save a highlight from a race replay");
                    }
                }
            }
            Page::Options => {
                if cancel {
                    self.home();
                    self.row = 6;
                    return;
                }
                self.row = shift(self.row, ud, 13);
                if delta != 0 {
                    let o = &mut self.profile;
                    let cfg = &mut o.setup;
                    match self.row {
                        0 => cfg.level = shift(cfg.level, delta, 3),
                        1 => cfg.laps = shift(cfg.laps - 1, delta, 5) + 1,
                        2 => cfg.aids.auto = !cfg.aids.auto,
                        3 => cfg.aids.abs = !cfg.aids.abs,
                        4 => cfg.aids.tc = !cfg.aids.tc,
                        5 => o.music = !o.music,
                        6 => o.voice = !o.voice,
                        7 => o.fast = !o.fast,
                        8 => o.super_retro = !o.super_retro,
                        9 => o.shadows = shift(o.shadows, delta, SHADOW_MODES.len()),
                        10 if o.shadows == 0 => {
                            self.message("Choose PCF shadows to enable far shadows.");
                            return;
                        }
                        10 => o.far_shadows = shift(o.far_shadows, delta, 3),
                        11 => {
                            self.goto(Page::Access);
                            return;
                        }
                        _ => {
                            if ok {
                                self.home();
                                self.row = 6;
                            }
                            return;
                        }
                    }
                    self.saves.dirty = true;
                }
            }
            Page::Access => {
                self.row = shift(self.row, ud, 10);
                if cancel || (ok && self.row == 9) {
                    self.goto(Page::Options);
                    self.row = 11;
                    self.save();
                    return;
                }
                if delta != 0 {
                    let a = &mut self.profile.access;
                    match self.row {
                        0 => a.text = shift(a.text, delta, 3),
                        1 => a.contrast = !a.contrast,
                        2 => a.digital = !a.digital,
                        3 => a.metric = !a.metric,
                        4 => a.motion = !a.motion,
                        5 => a.steady = !a.steady,
                        6 => a.captions = !a.captions,
                        7 => {
                            self.show_controls(p.key.is_some());
                            return;
                        }
                        8 => {
                            self.goto(Page::Audio);
                            return;
                        }
                        _ => return,
                    }
                    self.saves.dirty = true;
                }
            }
            Page::Audio => {
                self.row = shift(self.row, ud, 7);
                if cancel || (ok && self.row == 6) {
                    self.goto(Page::Access);
                    self.row = 8;
                    self.save();
                    return;
                }
                if self.row < 6 && delta != 0 {
                    let v = &mut self.profile.access.mix[self.row];
                    *v = if ok && *v == 10 {
                        0
                    } else {
                        (*v as i32 + delta).clamp(0, 10) as u8
                    };
                    self.saves.dirty = true;
                }
            }
            Page::Controls => {
                let i = self.editing;
                if self.capture {
                    if cmd[0].key == Some(42)
                        || cmd[1 - i].tap(BACK)
                        || (self.edit_keys && cancel)
                        || (!self.edit_keys && cmd[i].tap(START))
                    {
                        self.capture = false;
                        return;
                    }
                    if let Some(code) = if self.edit_keys {
                        cmd[0].key
                    } else {
                        cmd[i].button
                    } {
                        let mut a = self.profile.access;
                        if !a.drivers[i].bind(self.edit_keys, self.row, code) {
                            self.message("Reserved input. Choose another.");
                        } else if !a.valid() {
                            self.message("Key used by the other driver");
                        } else {
                            self.profile.access = a;
                            self.saves.dirty = true;
                            self.capture = false;
                            self.notify = "";
                        }
                    }
                    return;
                }
                if cancel {
                    self.leave_controls();
                    return;
                }
                self.row = shift(self.row, ud, 17);
                if p.tap(X) {
                    self.editing = 1 - i;
                    return;
                }
                let cfg = &mut self.profile.access.drivers[i];
                match self.row {
                    0..=11 => {
                        if lr != 0 {
                            self.edit_keys = !self.edit_keys;
                        }
                        if ok {
                            self.capture = true;
                        }
                        return;
                    }
                    12 => cfg.sensitivity = (cfg.sensitivity as i32 + delta).clamp(5, 15) as u8,
                    13 => cfg.dead_zone = (cfg.dead_zone as i32 + delta).clamp(0, 6) as u8,
                    14 if delta != 0 => cfg.cruise = !cfg.cruise,
                    15 if ok => {
                        let mut a = self.profile.access;
                        a.drivers[i] = Driver::new(i);
                        if !a.valid() {
                            self.message("Another driver uses a default key. Reassign it first.");
                            return;
                        }
                        self.profile.access = a;
                    }
                    16 if ok => {
                        self.leave_controls();
                        return;
                    }
                    _ => return,
                }
                if delta != 0 {
                    self.saves.dirty = true;
                }
            }
            Page::Race => {
                for (i, c) in cmd.iter().enumerate().take(self.r.cfg.players()) {
                    if c.pause {
                        self.goto(Page::Pause);
                        return;
                    }
                    if c.camera {
                        self.profile.camera[i] = (self.profile.camera[i] + 1) % 3;
                        self.saves.dirty = true;
                    }
                }
                if self.resume > 0 {
                    self.resume -= 1;
                    return;
                }
                self.advance(cmd);
            }
            Page::Pause | Page::Results => {
                let paused = self.page == Page::Pause;
                self.row = shift(self.row, ud, if paused { 4 } else { 3 });
                if cancel {
                    if paused {
                        self.unpause();
                    } else {
                        self.home();
                    }
                } else if ok {
                    match self.row {
                        0 if paused => self.unpause(),
                        0 if self.r.cfg.mode == 3 && self.profile.wins == 63 && self.r.passed() => {
                            self.goto(Page::Cover)
                        }
                        0 => self.home(),
                        1 => self.replay(None),
                        2 if paused => self.ask(Dialog::Restart),
                        2 => self.begin(),
                        _ => self.ask(Dialog::Quit),
                    }
                }
            }
            Page::Replay => {
                if cancel {
                    self.goto(self.back);
                    self.row = self.slot.unwrap_or(1);
                    return;
                }
                let end = self.tape().frames.len().saturating_sub(1) as f32;
                if ok {
                    self.speed = if self.speed > 0. { 0. } else { 1. };
                }
                if p.tap(Y) {
                    self.replay_cam = (self.replay_cam + 1) % 4;
                }
                if p.tap(LB) {
                    self.speed = 0.25;
                }
                if p.tap(RB) {
                    self.speed = 1.;
                }
                if self.frame >= end && self.speed > 0. && p.tap(OK | START | LB | RB) {
                    self.frame = 0.;
                }
                if ud != 0 && self.two_subjects() {
                    self.subject = 1 - self.subject;
                }
                if p.tap(X) && self.slot.is_none() {
                    if self.saves.blocked {
                        self.ask(Dialog::Guest);
                        return;
                    }
                    if self.saves.failed {
                        self.ask(Dialog::Retry);
                        return;
                    }
                    if self.last_clip == Some(self.r.tape.frames.len())
                        || self.saves.highlight
                        || self.saves.saving_highlight
                    {
                        self.message("Highlight already selected");
                        return;
                    }
                    if self.profile.clips[self.profile.cursor].is_some() {
                        self.ask(Dialog::Replace);
                        return;
                    }
                    self.highlight();
                }
                let scrub = (p.held & RIGHT != 0) as i32 - (p.held & LEFT != 0) as i32;
                self.frame += (self.speed + scrub as f32 * 10.) / 6.;
                if self.frame > end || self.frame < 0. {
                    self.frame = self.frame.clamp(0., end);
                    self.speed = 0.;
                }
            }
        }
    }
    fn advance(&mut self, cmd: [Command; 2]) {
        self.r.step([cmd[0].drive, cmd[1].drive]);
        self.trails.tick(&self.r);
        if !self.r.ended {
            return;
        }
        if self.r.pilot {
            if self.demo {
                self.r = Race::new(Setup::default());
                self.r.tick = 0;
                self.r.pilot = true;
                self.trails = Trails::default();
            } else {
                self.begin();
            }
            return;
        }
        let old = self.profile.records[self.profile.key()].time;
        let wins = self.profile.wins;
        self.profile.finish(&self.r);
        self.new_win = wins != self.profile.wins;
        self.new_best = old != self.profile.records[self.profile.key()].time;
        self.save();
        self.goto(Page::Results);
    }
}
fn cycle(s: &mut Setup, d: i32) {
    let mut id = s.ids[0];
    loop {
        id = shift(id, d, 8);
        if s.mode != 3 || class(id) == s.course / 2 {
            break;
        }
    }
    s.ids[0] = id;
}
