mod cabin;
mod gpu;
mod ink;
mod input;
mod scene;
mod sound;
mod ui;
use crate::{controls::*, session::*};
use crate::{race::*, sim::*, track::*};
use gpu::*;
use input::Devices;
use scene::Scene;
use sound::Sound;
use zeus::sys as z;

struct Game {
    renderer: Renderer,
    b: Batch,
    scene: Scene,
    src: usize,
    session: Session,
    sound: Option<Sound>,
    devices: Devices,
    plate: Option<f32>,
    rumble: [f32; 2],
    _listeners: [zeus::Subscription; 2],
}
impl Game {
    fn checkpoint(&mut self, closing: bool) {
        let Some(bytes) = self.session.snapshot(closing) else {
            return;
        };
        let Ok(buffer) = zeus::Buffer::copy(&bytes) else {
            zeus::log("Save failed allocating the profile buffer");
            self.session.saved(false);
            return;
        };
        let write = zeus::save("annual.sav", &buffer);
        zeus::spawn_local(async move {
            let result = write.await;
            drop(buffer);
            if let Err(e) = result {
                zeus::log(&format!("Save failed {e:?}"));
            }
            R.with_borrow_mut(|game| {
                if let Some(game) = game {
                    game.session.saved(result.is_ok());
                }
            });
        });
    }
    fn update(&mut self) {
        let s = &mut self.session;
        if s.demo && !zeus::is_attract_mode() {
            s.takeover();
        }
        for _ in 0..120 {
            if !zeus::read_input(&mut self.devices.tick) {
                break;
            }
            let cmd = self.devices.sample(&s.profile.access);
            s.step(cmd);
            if s.page == Page::Race && !s.r.pilot && s.resume == 0 {
                for (i, d) in s.r.drivers.iter().enumerate() {
                    if cmd[i].connected && d.hit > 0.3 && s.elapsed > self.rumble[i] {
                        self.rumble[i] = s.elapsed + 0.42;
                        let effect = z::GamepadEffectParameters {
                            duration: 180.,
                            strongMagnitude: 0.67,
                            weakMagnitude: 0.27,
                            ..Default::default()
                        };
                        unsafe {
                            z::webPromiseRelease(z::gamepadPlayEffect(
                                i as i32,
                                z::GAMEPAD_EFFECT_DUAL_RUMBLE,
                                &effect,
                            ));
                        }
                    }
                }
            }
        }
        if self.src != s.r.road.index && matches!(s.page, Page::Race | Page::Replay) {
            if self.scene.build(&s.r.road, &mut self.renderer).is_ok() {
                self.src = s.r.road.index;
            } else {
                zeus::log("Cannot allocate course geometry");
                s.goto(Page::Home);
                s.message("Unable to load course. Try another route.");
            }
        }
        let music = match s.page {
            Page::Garage if s.profile.voice => s.garage_id,
            Page::Race | Page::Pause | Page::Replay => 99,
            _ if s.profile.music => 8,
            _ => 99,
        };
        if let Some(sound) = &mut self.sound {
            sound.update(
                music,
                (s.page == Page::Race && s.resume == 0).then_some(&s.r),
                s.profile.camera,
                s.elapsed,
                s.profile.access.mix,
                s.profile.access.motion,
            );
        }
        self.b.layouts = self.devices.layouts;
        self.b.access = s.profile.access;
        self.b.keyboard = self.devices.keys.keyboard_prompts();
        self.b.second = self.devices.keys.second;
        s.paint(&mut self.b, &self.scene, self.plate);
        if s.test && s.r.tick == 429 {
            self.b.report();
        }
        self.renderer.submit(&self.b);
        self.checkpoint(false);
    }
}
async fn load() -> zeus::Result<()> {
    let mut benchmark_nearest = false;
    let mut plate = None;
    let mut guest = false;
    let mut profile = match zeus::read_file("annual.sav").await {
        Ok(v) => Profile::decode(&v.to_vec()).unwrap_or_else(|| {
            guest = true;
            Profile::default()
        }),
        Err(e) if e.0 == z::WEB_NOT_FOUND => Profile::default(),
        Err(e) => {
            zeus::log(&format!("Save unavailable {e:?}"));
            guest = true;
            Profile::default()
        }
    };
    let demo = zeus::is_attract_mode();
    let data = zeus::fetch("drive.cfg").await?.to_vec();
    let test = std::str::from_utf8(&data).unwrap().trim();
    let testing = !test.is_empty() && test != "normal";
    if testing {
        let retro = test.strip_suffix(" retro");
        profile.super_retro = retro.is_some();
        let args: Vec<usize> = retro
            .unwrap_or(test)
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        profile.setup = Setup {
            course: args[0],
            mode: args[1],
            split: args[2] == 1,
            ..Setup::default()
        };
        if let Some(&id) = args.get(8) {
            profile.setup.ids = [id, (id + 1) % 8];
        }
        // Only used by desktop scenario cartridges. The normal cartridge
        // never crosses a locked start line or changes the player's profile.
        plate = args.get(9).map(|&station| station as f32);
        profile.camera = [args[3]; 2];
        profile.fast = args[4] == 1;
        profile.shadows = args.get(5).copied().unwrap_or(profile.shadows);
        benchmark_nearest = args.get(6) == Some(&1);
        profile.far_shadows = args.get(7).copied().unwrap_or(profile.far_shadows);
    }

    let mut renderer = Renderer::new(benchmark_nearest).await.inspect_err(|e| {
        zeus::log(&format!(
            "Cannot initialize 720p graphics {e:?}. Check GPU and cartridge."
        ))
    })?;
    let mut scene = Scene::new(
        &zeus::fetch("garage.bin").await?.to_vec(),
        &zeus::fetch("cabins.bin").await?.to_vec(),
    );
    let mut session = Session::new(profile, demo, testing);
    let src = session.r.road.index;
    scene
        .build(&session.r.road, &mut renderer)
        .inspect_err(|_| zeus::log("Cannot allocate initial course geometry"))?;
    let sound = Sound::new()
        .await
        .map_err(|e| zeus::log(&format!("Audio unavailable {e:?}")))
        .ok();
    session.audio_offline = sound.is_none();
    session.saves.blocked = guest;
    if guest && !demo && !testing {
        session.dialog = Some(Dialog::Guest);
    }
    let listener = zeus::listen(z::EVENT_PAGEHIDE, |_| {
        R.with_borrow_mut(|cell| {
            if let Some(g) = cell {
                g.checkpoint(true);
            }
        });
    });
    let visibility = zeus::listen(z::EVENT_VISIBILITYCHANGE, |_| {
        if unsafe { z::documentHidden() } {
            R.with_borrow_mut(|cell| {
                if let Some(g) = cell {
                    g.session.suspend();
                }
            });
        }
    });
    let game = Game {
        renderer,
        b: Batch::default(),
        scene,
        src,
        session,
        sound,
        devices: Devices::default(),
        plate,
        rumble: [0.; 2],
        _listeners: [listener, visibility],
    };
    R.with_borrow_mut(|cell| *cell = Some(game));
    Ok(())
}
thread_local! {static R:std::cell::RefCell<Option<Game>>=const{std::cell::RefCell::new(None)};}
extern "C" fn frame(_: f64) {
    R.with(|cell| cell.borrow_mut().as_mut().unwrap().update());
    zeus::request_frame(frame);
}
fn play() {
    zeus::request_frame(frame);
}
zeus::game!(load, play);
