# Supercar performance and validation

Supercar targets 60 FPS in solo and split screen on Pi 5. Both native 720p and Super Retro output 1280 × 720.

[Compare Super Retro](measurements/annual.html#retro) or [compare the releases](measurements/annual.html) using matched desktop pictures.

## Rear-view mirror

The 28 December 2026 release uses the player's near and far shadow settings in the solo cockpit mirror. The 12,450,043-byte cartridge passed Zeus validation.

| File | SHA-256 |
| --- | --- |
| Supercar.zcart | `64bc0b80d05ea262d216884ee2bb069b3bdb4c91925b4e4e4f4823acc0c4d82b` |
| game/main.wasm | `89b51d8bf2bb373ee7ce2eb5ff9e2be0166b1196e41f82124e202e912238b37f` |

On a Raspberry Pi 5 with 2 GB RAM, V3D set to 1,150 MHz and Mesa 26.2.8, Zeus ran fullscreen at 1920 × 1080 and 59.96 Hz. The comparisons used the same driving script with the original mirror and a prototype of the mapped mirror. Each launch lasted 33 seconds, with about 29.5 seconds measured after startup and warmup.

| Solo cockpit | Original FPS | Mapped FPS | Increase in median picture completion time |
| --- | ---: | ---: | ---: |
| Timberline Pass, 720p | 60.00 | 60.00 | 0.56 ms |
| Timberline Pass, Super Retro | 59.96 | 60.00 | 0.66 ms |
| Furnace Creek, eight cars, 720p | 59.99 | 60.00 | 0.42 ms |
| Furnace Creek, eight cars, largest maps, 720p | 60.00 | 59.99 | 0.95 ms |

The last column uses Zeus's `readback_p50_us`, which includes queued GPU work and polling. The first mapped run on Timberline Pass counted one audio underrun. A repeat at 720p averaged 59.99 FPS in both versions with no underruns. The eight-car split-screen race with the largest maps averaged 59.98 FPS in both 720p and Super Retro.

We rebuilt the release after timing the prototype. On both Pi 5 and Windows, the release matched the prototype pixel for pixel at frame 420 of a Pacific Reach cockpit drive. A separate Pi check compared three settings at the same simulation tick. Switching from Simple to near shadows changed 986 pixels inside the mirror. Enabling the far map changed 1,134 pixels there.

## Initial public cartridge · 28 December 2026

The 12,450,152-byte cartridge passed Zeus validation. A full art build regenerated the meshes, interiors, font atlas, signs, cover, pipeline list and course photography. All nine Opus payloads matched encodings of the included WAV masters. All seven pages of the guide use embedded open fonts.

| File | SHA-256 |
| --- | --- |
| Supercar.zcart | `e56fc793438ccc35633be67aee5ce4d7431380aa02bc6f8d4b25d41eeb01254a` |
| game/main.wasm | `5763c1df5062e09511e45ed3d940db19f71c5694ca7301b3ce95b84e4c2140c9` |

- **Desktop** — Windows, GeForce RTX 5080, driver 621.47, Rust 1.100.0 and [Zeus 2 c153898](https://github.com/fechols/zeus2/commit/c153898ad322158bde6780768828aed4fa79f6f4). The [90 scripted tests](measurements/qa.csv) presented all 16,919 requested pictures. Zeus reported zero errors, zero undeclared pipelines and a peak audio level of 0.926 of full scale. The desert shadow tests measured changes of 0.21 and 1.70 on a 255-point scale for both far shadow settings.
- **Rebuild** — A separate checkout with the pinned SDK matched the final images in all 40 playable-cartridge tests. All 30 other packed files matched byte for byte. Moving the sibling Rust SDK changed Cargo's build identifiers, the WebAssembly and the cartridge checksum. Neither module contained local user or checkout paths. Use the hashes above to identify the download.
- **Endurance** — 44 standard native tests and the separate two-hour simulation test passed. The automated driver completed 21 races in Spectate and 30 in split screen. Each packaged endurance case presented 7,201 frames over 864,001 ticks. In the second half, [worker memory](measurements/qa-memory.csv) ranged from 499.79 to 529.95 MiB on the coast and 490.44 to 501.50 MiB in the Super Retro split cockpit. These accelerated runs overlapped other tests and cannot measure real-time performance.
- **Hardware** — See the [Pi 5 results](#rear-view-mirror) and [remaining hardware checks](#hardware-checks-still-open).

## Earlier driver settings and QA pass

On 27 December 2026 the 12,429,874-byte cartridge passed Zeus validation, 44 regular Rust tests and the separate endurance test. The [90 scripted desktop checks](measurements/qa-2026-12-27.csv) presented all 16,919 requested 1280 × 720 pictures. Zeus reported zero errors, zero undeclared pipelines and an audio peak of 0.934 of full scale.

- The desktop tests used the released cartridge for 40 cases and autopilot cartridges for 50 cases. They exercised saving on exit, canceling a showroom selection, the three-slot archive, Super Retro persistence, the native HUD and the 2 × 2 upscale. The Furnace Creek shadow checks measured a change of 0.21 / 255 for player one and 1.70 / 255 for player two with either far map.
- The large-type checks include [driver settings](measurements/images/accessibility.png), [controls](measurements/images/xl-controls.png), [captioned reviews](measurements/images/xl-showroom.png), the [metric cockpit HUD](measurements/images/xl-cockpit.png) and [following player two](measurements/images/xl-driver2.png). A second build from an isolated checkout of the working tree, including pending assets, passed validation and matched all 40 release-cartridge image hashes. The WebAssembly and package hashes differed across checkout paths. Every other packed file matched byte for byte.
- Native regression tests cover the per-driver input and disconnect paths, simulated save failures and retry, invalid profiles, migrations from versions 1–4, pause and resume, shelf takeover, replay selection, championship braking and the behavior of traffic and retired racers. The endurance test advanced two simulated hours each in shelf preview and two-driver racing. It completed 21 and 30 races, respectively. The longest recordings held 6,631 and 4,702 frames, within the 24,000-frame limit.
- Two additional packaged runs on Windows advanced one second of simulation per picture. Each presented 7,201 frames and consumed 864,001 input ticks, including the initial tick, without errors or undeclared pipelines. [Private memory samples](measurements/qa-memory-2026-12-27.csv) cover the Zeus worker, including the graphics and runtime overhead. In the second half, Pacific Reach used 524.57–528.29 MiB and the Super Retro split cockpit at Furnace Creek used 496.89–503.94 MiB. Neither trace showed sustained growth. The sampling rate and desktop GPU make these runs unsuitable for measuring Pi frame rate or real-time audio.

| File | SHA-256 |
| --- | --- |
| Supercar.zcart | `b551e621d88d2be681899a6ff2d7273d42791f10251c2d78852ca6b0374d7f0a` |
| game/main.wasm | `7f3568966266517ab674717c2bde7f9e00514f032dd1785e4420b27acbe08dd9` |

### Hardware checks still open

- Run an extended race on Pi 5 with audio and check frame pacing and underruns throughout.
- Unplug each physical controller during driving and replay. Check prompts, keyboard fallback, reconnection, rumble, console suspend and return.
- Check audio balance, steady patrol lights, large type and HUD readability on a TV at normal viewing distance. Exercise recovery from a failed write using a disposable profile.

## Earlier highway patrol and spatial audio release

On 27 December 2026 the cartridge passed all 28 Rust tests and Zeus validation. The Pi copy matched the local 12,401,682-byte cartridge. The new tests cover an 81 mph pass, a speeding driver, the trailing player's view, replay continuity, the siren sweep, Doppler, look-back and separate source channels.

- On Pacific Reach the parked cruiser used to disappear between simulation ticks 2089 and 2091. The Super Retro desktop checks captured both ticks, the [approach at tick 2125](measurements/images/patrol-pass.png), [the cockpit mirror at tick 2205](measurements/images/patrol-mirror.png) and both drivers at tick 2119. All five runs completed with zero errors and no undeclared pipelines.
- The main menu, showroom, race, cockpit, pause, replay and split-screen pictures matched the preceding release in seven additional desktop checks. The regular cartridge also ran for 31 seconds on desktop with scripted throttle input and received a ticket.
- The [Pi recording](measurements/pi5/patrol-pass.wav) comes from the full-screen Spectate drive. The [desktop recording](measurements/patrol-pursuit.wav) follows the speeding driver. Both are stereo excerpts from the output, with short fades at the cuts. At about 81 mph the siren's main tone fell to approximately 480 Hz on the Pi, measured in 100 ms windows. It reached roughly 370 Hz on the earlier 415 Hz setting. The updated siren sweeps from 535 to 920 Hz at rest.
- The game projects the two vehicle velocities onto the direction from camera to source. It uses a sound speed of 343 m/s and limits frequency ratios to 0.76–1.26. The model uses each car's forward speed and the current geometry. It omits lateral sliding velocity and sound travel time. Zeus applies HRTF to each mono source and the cartridge limits the combined stereo output.

| File | SHA-256 |
| --- | --- |
| Supercar.zcart | `551248ecd38350a280306bb6575f05c35b50d5de661180fa95d0086c7d29e7b1` |
| game/main.wasm | `615d75b5b062f64a7e4c16b18f93a7b81c191826e083a60a131e482e01dd13a4` |

## Earlier visual pass and Super Retro on desktop

Before the spatial audio update, the visual release passed all 21 Rust tests and [76 scripted desktop checks](measurements/desktop.csv). Zeus presented all 15,409 requested frames at 1280 × 720. It reported zero errors and zero undeclared pipelines. The highest audio peak was 0.893 of full scale.

- The main menu, course page, Annual, showroom and controls matched their native 720p pictures exactly with Super Retro enabled. The [HUD comparison](measurements/annual.html#hud) uses the previous cartridge for the 360p references.
- Opaque player and position panels matched the native frame in six solo and split-screen scenarios. The pause heading and replay clock also matched. In each driving view and the replay, the tests checked rows clear of the HUD for exact 2 × 2 pixel doubling. They also checked the mirror and split-screen divider.
- One desktop worker timed out during shutdown after presenting the expected menu frame. The same case passed on retry with the same profile. The CSV includes the successful run.
- On Furnace Creek the change in mean rock-face brightness was **0.21 / 255** for player one at frames 2967–2968 and **1.70 / 255** for player two at frames 2744–2745. The 256 and 512 far maps gave the same readings. The test fails above 10 / 255.

The table shows one headless Windows run per case on a GeForce RTX 5080 with driver 621.47. Zeus reported frame times over 215 pictures at a fixed 16.667 ms simulation step. Draw calls and submitted triangles are a snapshot at simulation tick 429, including both views, mirrors, overlays and shadow passes where active. Desktop timings cannot predict Pi 5 frame rates.

| Test case | Camera | Median (ms) | P95 (ms) | Draw calls | Triangles |
| --- | --- | ---: | ---: | ---: | ---: |
| coast | Pacific Reach, solo chase | 1.827 | 2.216 | 86 | 48,656 |
| retro-coast | Pacific Reach, solo chase | 1.891 | 2.259 | 88 | 48,658 |
| dash | Timberline Pass, solo cockpit | 1.838 | 2.255 | 65 | 51,306 |
| retro-dash | Timberline Pass, solo cockpit | 1.705 | 2.098 | 67 | 51,308 |
| night | Midnight Observatory, solo chase | 1.839 | 2.248 | 92 | 63,926 |
| retro-night | Midnight Observatory, solo chase | 1.837 | 2.212 | 94 | 63,928 |
| grid | Furnace Creek, split chase | 2.319 | 2.766 | 245 | 128,116 |
| retro-grid | Furnace Creek, split chase | 2.265 | 2.741 | 247 | 128,118 |
| dualdash | Furnace Creek, split cockpit | 2.170 | 2.646 | 244 | 131,697 |
| retro-dualdash | Furnace Creek, split cockpit | 2.242 | 2.682 | 246 | 131,699 |
| light | Furnace Creek, reduced split chase | 2.010 | 2.391 | 120 | 48,181 |
| retro-light | Furnace Creek, reduced split chase | 2.049 | 2.440 | 122 | 48,183 |
| darkdash | Midnight Observatory, solo cockpit | 2.100 | 2.472 | 89 | 68,661 |
| splitpass | Timberline Pass, split cockpit | 2.296 | 2.785 | 155 | 99,712 |
| ridge | Summit Park, split chase | 2.445 | 2.890 | 251 | 170,013 |

The `retro-` cases add two full-screen draws. The first filters a 640 × 360 scene into a second 640 × 360 texture with FXAA. The second doubles that texture using a nearest sampler. The HUD draws at native resolution in that final pass. Menus skip both passes. The shadow passes submit identical geometry in each pair.

Rebuilding with `.\build.ps1 -Record -Release` reproduced the same 12,394,369-byte cartridge, module and pipeline list. The Pi copy matched the local cartridge. Run `.\tools\smoke.ps1 -Scenarios` to capture fresh reports in `target/smoke`. The [CSV](measurements/desktop.csv) includes the cartridge and final picture hashes for each case. Its last four columns count triangles per pass.

| File | SHA-256 |
| --- | --- |
| Supercar.zcart | `e80ea7543444569e5564526b1c234665522313c1e934a1fb6228bab392f47c3a` |
| game/main.wasm | `da4bf084f1b6e94b5a1b75ed9c5d1ecba35e10e216b0d28e2517234168830582` |

## Original release on Raspberry Pi 5

On 27 December 2026, the Pi 5 rendered **1280 × 720** in full screen on a **1920 × 1080** display. The display reported 59.96 Hz. Split screen uses two 1280 × 360 views in one picture. The default is a 512 × 512 near map and a 256 × 256 far map per view, both using hardware PCF.

### Furnace Creek shadow transition

[Step through the old and corrected frames](measurements/shadows.html#desert). Move the divider across the spire on the left of the road. Press **Next frame** to see what happened when its base crossed the old cutoff. The screenshots use the same camera, car positions and time in both builds.

The near map used to skip scenery whose base was more than 50 metres from the camera. The shader could already be sampling that map for visible parts of the mesh. The renderer now projects the full bounding box into both light views, includes the mesh in each overlapping map and keeps the same sandstone mesh detail through the blend. The bounding box includes every detail level.

The desktop test drives both players past the spire at the 1,780-metre mark. It measures the absolute change in mean RGB value (0–255) inside the same rock face over 1/60 second. These readings include camera motion. A change over 10 fails the check.

| Driver | Frames at 60 Hz | Old 256 far | Fixed 256 far | Fixed 512 far |
| --- | --- | ---: | ---: | ---: |
| Player 1 | 2967 → 2968 | 25.25 | 1.58 | 1.58 |
| Player 2 | 2744 → 2745 | 22.56 | 1.06 | 1.06 |

### Full-screen measurements

Each link opens a raw Zeus report. All trials below use the same release module, textures, shaders and recorded pipelines. The test cartridges change the drive configuration and use faster packaging compression. The Pi was shared with other development work. Separate tables identify the launches that overlapped another benchmark or compilation. Background load varied during the session, so small FPS differences between runs are inconclusive.

#### Course tests

| Run | FPS | P95 (ms) | Repeats | Input misses | Audio underruns |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Pacific Reach · solo](measurements/pi5/validation-fix-coast-1.json) | 59.938 | 16.767 | 1 | 6 | 1 |
| [Summit Park · split](measurements/pi5/validation-fix-ridge-1.json) | 59.634 | 16.766 | 20 | 12 | 1 |

#### Concurrent workload

Another Zeus benchmark ran during these Furnace Creek tests. The split-screen Pacific Reach test overlapped a Rust build and test run. The reports below include that load. The fixed build still needs an isolated timing run on these two courses. The interrupted 512 far repeat is excluded.

| Run | FPS | P95 (ms) | Repeats | Input misses | Audio underruns |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Pacific Reach · split](measurements/pi5/validation-fix-duel-1.json) | 55.583 | 32.397 | 265 | 39 | 1 |
| [Furnace Creek · 256 far](measurements/pi5/validation-fix-far256-1.json) | 51.439 | 35.860 | 516 | 136 | 2 |
| [Furnace Creek · 256 far (repeat)](measurements/pi5/retest-fix-far256-1.json) | 57.433 | 21.854 | 153 | 40 | 1 |
| [Furnace Creek · 512 far](measurements/pi5/validation-fix-far512-1.json) | 58.864 | 18.348 | 66 | 23 | 1 |

The five scenarios cover the first minute of each race. They cannot establish a minimum frame rate for every corner, collision or camera. The automatic drivers use normal inputs and the same suspension and collision code as human players. Their runs start directly on the grid, skipping the countdown. Each launch uses a fresh profile for 63 seconds. Zeus excludes two seconds of warmup after the first picture and measures about 60.5 seconds.

- FPS is the number of new pictures presented divided by measured seconds. Zeus estimates repeated pictures from the refresh rate, duration and picture count.
- P95 is the 95th percentile of the interval between new pictures. Input misses count skipped 120 Hz sampling intervals. Audio underruns count occasions when the device ran out of queued audio. Both counters include startup.
- The machine was a Raspberry Pi 5 Model B Rev 1.1 with V3D 7.1.10.2 and V3DV Mesa 26.2.8. Zeus 2 used triple buffering. The release tests reported zero errors and zero undeclared pipelines.
- The [raw report directory](measurements/pi5/) also includes earlier experiments. The `result-cas` runs predate the spire fix. The `trial-filter` runs predate the far cascade. In those single-map tests, the split-screen grid averaged [59.98 FPS with 512 PCF](measurements/pi5/trial-filter-pcf-1.json) and [60.00 FPS with nearest comparisons](measurements/pi5/trial-filter-small-1.json), both with zero estimated repeats. Earlier sound and rendering trials use the prefixes `release-sc95`, `final-mix` and `check-gold`.

### Reproduction

The Pi measurements above predate this public release. To repeat the same scenarios on the public build, run these commands from the project directory on Windows. The [desktop tests](tools/smoke.ps1) pack the automatic driving cases and check both drivers at the shadow transition.

```powershell
cargo test --release --target x86_64-pc-windows-msvc
.\build.ps1 -Record -Release
.\tools\smoke.ps1 -Scenarios
```

Copy the five test cartridges from `target` and [pi-test.sh](tools/pi-test.sh) to the directory containing the Pi player. From the Pi desktop, run the following there.

```sh
ROUNDS=1 sh pi-test.sh far256 far512 coast ridge duel
```

| Case | Route and settings |
| --- | --- |
| far256, far512 | Furnace Creek, two players and six rivals, 512 near with a 256 or 512 far map |
| coast, duel | Pacific Reach with traffic and patrols, solo or split screen |
| ridge | Summit Park, two players and six rivals in the forest |
| grid, pcf, faroff | Default Furnace Creek grid, explicit 512 PCF near, or near only |
| small, big | Nearest comparisons on 512 × 512 or 1024 × 1204 near maps |
| flat, light | Simple car shadows or reduced split-screen detail |
| pcfhi, tall, pine | Larger near maps on the desert, coast or mountain circuit |
| dash, harbor, canyon, night | Timberline cockpit, Breakwater grid, Copper Canyon duel, Midnight Observatory |

### Engine recordings

The engine uses a cross-plane pulse sequence, three resonators and filtered exhaust noise. The revised engine level is about 13 dB higher under load than the first low-pitched prototype. The linked stereo limiter starts at 0.79 full scale. These recordings sampled Zeus’s digital output on the Pi after the gain change. They include road noise and game effects. Recording was off during the timing tests.

| Recording | RMS | Peak |
| --- | ---: | ---: |
| [Solo acceleration](measurements/pi5/engine-solo.wav) | -12.8 dBFS | -3.7 dBFS |
| [Eight-car split screen](measurements/pi5/engine-split.wav) | -13.6 dBFS | -2.8 dBFS |

### Original release checks

- All 16 Rust tests passed. They cover cascade overlap, suspension, load transfer, collisions, shifting, independent controls, patrol outcomes, saves, ghosts, replays and engine audio. Automatic drivers finished all seven tracks and passed the six championship assignments.
- The desktop Zeus player presented all 9,338 requested pictures across 43 scripted checks. No errors or undeclared pipelines appeared in the packaged builds. For the eight desert transition checks the runner batches input ticks to reach the precise test times in 251 pictures each.
- The cartridge validated. Rebuilding with pipeline recording produced identical hashes for the cartridge, WebAssembly module and all five Pi test packs. The Pi copy matched the local release.

| File | SHA-256 |
| --- | --- |
| Supercar.zcart | `8cb6bb9342e6526ede50fa419259891183932f3cadf7cf1ca13a94224ebb3b1f` |
| game/main.wasm | `889c962b2d9cc352d11a8ddbf755052f9eee5695d1f52f389a46971fa53d68bb` |
| Pi zeus2 | `cf9273f4ca025ee9b0904102ba02411f2843211034ee499e49afddfea0145190` |
