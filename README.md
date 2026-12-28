# Supercar

**1995 Road Test Annual** is an original racing game for Zeus 2. Take eight fictional sports cars through the American West, from a coastal highway to a mountain circuit. Compare them in the showroom, time a standing quarter mile, chase a rival or play on the same screen with a friend.

[Download Supercar.zcart](https://raw.githubusercontent.com/fechols/supercar/master/Supercar.zcart) · [Get Zeus 2](https://github.com/fechols/zeus2#playing) · [Driver’s guide](Supercar-guide.pdf) · [View the Annual](measurements/annual.html) · [Compare Super Retro](measurements/annual.html#retro) · [Performance notes](MEASUREMENTS.md) · [Compare shadows](measurements/shadows.html)

![A Vellaro V12 racing along Pacific Reach](measurements/annual/coast.png)

The complete game, source artwork and audio masters are included. Open the HTML comparisons locally after cloning or downloading the repository.

## First drive

Open **Supercar.zcart** in Zeus 2, or run the following from this directory on Windows.

```powershell
..\zeus2\target\release\zeus2.exe .\Supercar.zcart --fullscreen
```

Press **A** or **Enter** on Drive. Hold RT or Up through the countdown. The default setup pairs the Vellaro V12 with the Stratosfera X8 on Pacific Reach. Brake before the coastal bends. In automatic, release the brake at a stop and press it again for reverse.

Move up or down to pick a row. Move left or right to change it. Use A to select and B or Backspace to return. X opens the showroom. Press A there to select a car or B to keep your original choice. Y or C opens the controls page. For two players, select Head to Head or Single Race, change Players to Split screen and set the second car.

| Action | Controller | Keyboard 1 | Keyboard 2 |
| --- | --- | --- | --- |
| Steer | Left stick | Left / Right | J / L |
| Accelerate / brake | RT / LT or A / B | Up / Down | I / K |
| Handbrake | X | Space | U |
| Manual shift down / up | LB / RB | Z / A | N / M |
| Camera | Y | C | O |
| Look back | Right stick down | V | T |
| Horn | Right stick click | H | Y |
| Recover | Left stick click | R | G |
| Pause | Tap Start | P | P |

### Driver settings

In **Options → Accessibility**, choose Standard, Large or Extra large text. High contrast darkens the instrument backgrounds. Turn on **Cockpit HUD** for a digital speed, gear and shift display alongside the physical gauges. Switch to metric for speed and distance readouts. The modeled gauges, road signs and US test thresholds keep their original markings.

**Reduce motion** steadies the driving camera and stops automatic showroom rotation. **Steady patrol lights** removes the flashing roof lights. Showroom captions are on by default. The **Audio mixer** has separate levels for your engine, traffic and rivals, driving effects, sirens, music and spoken reviews.

Open **Driving controls** or press **Y** on the main menu. Press **X** to switch drivers. On an action, choose Controller or Keyboard with Left / Right, press **A** and enter the new control. Existing bindings swap within the same column. Start cancels button capture and Backspace cancels key capture. Both drivers may share Pause. Menu navigation keeps its original bindings. You can also change steering sensitivity, stick dead zone and auto acceleration for each driver. Braking or using the handbrake overrides auto acceleration.

Both drivers can operate the shared menus and replay. On keyboard two use I / K, J / L, Num Enter and Num 0. If a controller disconnects during a race, reconnect it or choose Continue and confirm the keyboard fallback. A two-second countdown precedes the return to driving. Restart and Quit default to Cancel.

[Accessibility menu](measurements/images/accessibility.png) · [Digital cockpit with metric HUD](measurements/images/xl-cockpit.png) · [Driver controls](measurements/images/xl-controls.png)

### Reading the Annual

Highlight **Course** to see an in-game photograph, elevation trace, route map and personal best or championship objective. Each road has three named stretches. Roadside signs and the label under the clock tell you when you enter one. The three stretches repeat each lap on a circuit.

| Course | Conditions | Driving order |
| --- | --- | --- |
| Pacific Reach | Morning haze | Harbor Cut → Gull Bridge → Beacon Point |
| Breakwater Raceway | Marine layer | Runway Nine → Freight Apron → Dry Dock |
| Copper Canyon | Dry heat | Red Wash → Ore Cut → Last Chance |
| Furnace Creek | Dusk | Service Row → The Needles → Salt Flat |
| Timberline Pass | High overcast | Mill Road → Avalanche Cut → North Saddle |
| Summit Park | Clear | Paddock Rise → Aspen Bowl → Chairlift Bend |
| Midnight Observatory | Moonlight | Lower Relay → Switchback Ridge → Dome Summit |

Press **Y** or **C** while driving to switch from chase to cockpit. The steering wheel, gauge housings, dashboard, pillars, vents and console are modeled in 3D. Five cars have analog dials and three use digital clusters. The amber gear display or digital readout and red shift lamp work in manual mode. The rear-view mirror is available in solo cockpit view. Saved tapes carry road speed and steering. During replay the cluster estimates gear and RPM from speed.

Headlights switch on at dusk, at night and near tunnels. The road and nearby objects pick up light from a cone aligned with the car. Skids leave fading rubber and smoke. Putting wheels on the shoulder kicks up dust. Look for fishing boats on Pacific Reach, windsocks at Breakwater, moving chairs at Summit Park and turning dishes at Midnight Observatory.

### Events and saves

- **Time Trial** records the best run and a ghost for each course and lap count. The HUD measures acceleration, the standing quarter mile and braking distance from 60 mph. Breakwater Raceway has a long, level start.
- **Head to Head** pits you against a chosen rival or a second driver. Public roads include two-way traffic and highway patrol. At a radar trap the limit is 85 mph. Pass within the limit and the cruiser stays on the shoulder. If you speed, watch it pull out behind you in the mirror. Brake below 67 mph in the first three seconds of a chase to earn a warning. Two tickets disqualify you.
- **Single Race** starts eight cars. Up to two are player controlled. Circuit races run for one to five laps.
- **Championship** offers six solo assignments in three car classes. Select a course to see its objective. At Breakwater, cross the quarter mile before you start braking, brake through 60 mph to a stop and finish the lap. Complete all six to put your winning car on the annual’s cover and unlock Midnight Observatory in the other modes.
- **Replay** is available during a pause and after finishing. A plays or pauses, Left / Right seek, LB selects quarter speed, RB restores normal speed and Y cycles the four camera positions. Use Up / Down to follow the other driver in a split-screen recording. At the end, A restarts playback. X saves the final 30 seconds of a live recording, or all of a shorter one. Highlights rotates through three slots and asks before replacing an existing clip. Replays record at 20 Hz for up to 20 minutes.
- Zeus stores settings, progress, best times, ghosts and clips in the active profile’s `annual.sav`. Development and benchmark sessions should use separate data directories. Zeus can prompt before sharing an existing profile between changed builds. Supercar reads versions 1–4 and saves version 5. If a save fails, retry immediately or use Select (V on keyboard one) in a menu. An unreadable profile opens in guest mode with saving disabled to protect the original data. Shelf previews never write saves.

## Rendering and physics

The game defaults to **1280 × 720** and targets [60 FPS on Pi 5](MEASUREMENTS.md#rear-view-mirror). Horizontal split screen uses two 1280 × 360 views in that same picture. The display can scale the finished picture to its output mode. The world atlas uses nearest sampling within each mip level and linear interpolation between mip levels. The native HUD stays on mip zero.

**Options → Super Retro** renders driving and replay scenes at **640 × 360**, including the 3D cockpit and mirror. Fast approximate anti-aliasing (FXAA) softens edges at that resolution. Nearest-neighbor scaling expands each scene pixel to a 2 × 2 block. The game draws the HUD, pause and results screens, and replay controls over that picture at **1280 × 720**. All menus, course photos and showroom views also stay at 720p.

The two 640 × 180 split-screen views have separate sampling limits. Shadow sizes and split-screen detail remain independent settings. Press **B** or **Backspace** to save and return. Existing saves start with Super Retro off. [Compare the road](measurements/annual.html#retro) or [see the HUD and menu changes](measurements/annual.html#hud) in a browser.

To watch a live race, choose Supercar on the Zeus 2 shelf and press **Space** or **Up** to Spectate. The autopilot uses the selected profile’s video settings. Press a button to wake the shelf and select **Play** for the game menu.

**Options → Shadows** selects Simple, **512 × 512 PCF** (default) or **1024 × 1204 PCF**. **Far shadows** selects Off, **256 × 256 PCF** (default) or **512 × 512 PCF**. Hardware percentage-closer filtering blends a 2 × 2 neighborhood of depth comparisons on both maps. [Compare identical frames](measurements/shadows.html) with the slider.

The solo cockpit mirror follows **Shadows** and **Far shadows** in both 720p and Super Retro. It uses the second driver's shadow textures to cover the road behind you. Choose **Simple** for contact shadows in both directions. In split screen, **Full** gives each driver independent shadow maps when enabled. **Reduced** uses contact shadows, shortens visibility, drops smoke and glare, and reduces scenery and rival detail at the same picture resolution.

Each player's near cascade spans 52 metres across the light's view. The far cascade spans 156 metres, centered about 46 metres along the road. The maps are 16-bit depth textures. Their centers snap independently to whole texels. Only the overlap needs both shadow lookups, and the outer edge fades into the distance. Track sections, scenery and vehicles cast shadows. Both shadow cascades use the same geometry for each caster. Nearby rivals can use their complete medium-detail mesh for both depth passes while the player car casts its articulated wheels.

The renderer projects each mesh's bounds into the sun's view and includes it in every map it overlaps. This keeps the sandstone spires shaded as you pass them. In the [Furnace Creek comparison](measurements/shadows.html#desert), use **Next frame** to see where the old 50-metre cutoff took effect.

Player cars are dynamic Rapier 3D bodies stepped at 120 Hz. Four separate suspension contacts measure distance to the road surface and the velocity of each contact patch. Spring, damping, braking, traction and lateral tire forces act at those points. The body pitches and rolls, wheels move with suspension travel and a wheel can lose contact. Road contact uses local planes from the banked track spline. Road edges use a recovery impulse. Other drivers, patrols and traffic use kinematic bodies with collision shapes. The handling targets a gamepad and a 1990s arcade feel.

## License and reuse

- Original game code, shaders, tests and tools are available under the [MIT License](LICENSE).
- Original models, textures, audio, screenshots, guides and documentation are available under [CC BY 4.0](LICENSE-CC-BY-4.0.txt) to the extent rights are held. Commercial reuse is welcome. Credit Fredric Echols (fechols), link the [source](https://github.com/fechols/supercar) and [license](https://creativecommons.org/licenses/by/4.0/), and identify changes.
- Fonts, the Zeus SDK and dependencies keep their own licenses. See the [source asset credits](art/README.md) and [notices included in the cartridge](game/NOTICES.txt).

## Build on Windows

Keep `supercar` and `zeus2` side by side. The tested setup uses Rust 1.100.0 (MSVC), Python 3.11, [WASI SDK 35](https://github.com/WebAssembly/wasi-sdk/releases/tag/wasi-sdk-35), and the [Vulkan SDK](https://vulkan.lunarg.com/) with `glslc` and `spirv-val` on PATH. Install Visual Studio C++ build tools for the native tests. Set `WASI_SDK` to the extracted SDK folder, or install it at `$HOME\opt\wasi-sdk-35.0-x86_64-windows`. The Rust bindings in a Zeus source checkout use Python and WASI SDK to compile the support library.

From the parent directory, get the tested Zeus revision and Supercar.

```powershell
git clone https://github.com/fechols/zeus2.git
git -C zeus2 checkout c153898ad322158bde6780768828aed4fa79f6f4
git -C zeus2 submodule update --init
git clone https://github.com/fechols/supercar.git
```

Follow [Building Zeus 2](https://github.com/fechols/zeus2/blob/c153898ad322158bde6780768828aed4fa79f6f4/README.md#building) to create `zeus2.exe` and `zeus-cart.exe` in `zeus2\target\release`. Then run the following in `supercar`. Pass `-Zeus <directory>` to the PowerShell scripts for a different executable directory. The Rust dependency still resolves to `../zeus2/sdk/rust`.

```powershell
rustup target add wasm32-wasip1-threads
python tools/notices.py --check
.\build.ps1 -Release
python tools/check_release.py
cargo test --release --locked --target x86_64-pc-windows-msvc
.\tools\smoke.ps1 -Scenarios
```

For longer regression runs, use the following after the scripted scenarios. The first command exercises shelf preview and split-screen results, restarts and saving in the native simulation. The second runs the packaged coast and Super Retro split-cockpit scenarios with one second of game time per picture and logs worker memory under `target/soak`. Each test advances two hours per case. Use the Pi tests for real-time performance.

```powershell
cargo test --release --locked --target x86_64-pc-windows-msvc --test qa -- --ignored --nocapture
.\tools\soak.ps1 -ReuseScenarios
```

A regular build uses the included cooked meshes, textures, fonts, audio and pipeline descriptions. It compiles shaders and WebAssembly, packs Supercar.zcart and validates the result. Use `-Record` after changing pipeline or shader definitions. The intermediate recording run creates the pipeline list. The smoke test checks the packaged cartridge for unexpected pipelines, errors and missing frames, and leaves screenshots in `target/smoke`. With `-Scenarios` it compares shadow settings at the same simulation tick, checks both shadow maps inside the cockpit mirror and measures the brightness change on the desert spires across consecutive frames for both drivers and both far-map sizes.

### Art and audio

- The 62 textured GLBs in `art/sources` were generated with the Ludo CLI. Models 00–07 are playable cars, 08–11 are traffic and patrol vehicles, 12–19 are the original scenery and 20–61 are six new models per course. The prompts, target sizes and mesh order live in [models.py](tools/models.py) and [landmarks.py](tools/landmarks.py). The 108 individual placements and cluster rules live in [roadsides.rs](src/roadsides.rs) and [dressing.rs](src/player/scene/dressing.rs). `tools/models.py` is an optional generation script that skips existing meshes. Generating missing models spends Ludo credits.
- `.\build.ps1 -Cook -Record -Photos -Release` runs Blender in the background for three mesh detail levels and eight interiors. [cabin.py](tools/cabin.py) also writes a Blender scene to `target/Cabins.blend`. Python with NumPy, Pillow and trimesh builds the mesh streams and textures. The bundled Arimo, Anton and Inconsolata fonts work without installing fonts on the host. The tested tools are Blender 5.3, NumPy 1.26.4, Pillow 10.3.0 and trimesh 5.2.6. The Rust encoder uses Basis Universal and a native C++ toolchain with libclang. Set `LIBCLANG_PATH` if the library is outside the usual search paths.
- `-Photos` uses the local desktop Zeus player to photograph seven courses and the Vellaro on temporary cartridges. [photos.py](tools/photos.py) lists the camera stations. It rebuilds the magazine texture from those shots. Run `.\tools\gallery.ps1` after a photo build and the scenario tests to refresh the [interactive comparison](measurements/annual.html). Open that file locally in a browser.
- The title theme and eight synthetic spoken reviews were created with Sound. [The masters, conversion settings and credits](art/README.md) are included. Use `python tools/audio.py --check` to compare all nine Opus payloads.
- To regenerate the PDF after a build, run `.\tools\bench.ps1` then `python tools/guide.py` with ReportLab installed (tested with 5.2.0). Pass `--zeus <directory>` to the Python tool if needed. The booklet uses screenshots from the game.

### Spatial audio

Try headphones for the [patrol pass on Pi 5](measurements/pi5/patrol-pass.wav) and the [pursuit on desktop](measurements/patrol-pursuit.wav). Each engine, including traffic and rivals, has its own voice. The tires, impacts, horns and roof sirens have separate positions. Zeus 2 applies HRTF to each source before a linked stereo limiter controls peaks.

The listener follows the driving camera, including look-back. In split screen each car uses its driver's view, with a small left or right bias. Shared sounds use the closer camera. Supercar estimates engine RPM for traffic and uses the source and listener speeds along the line between them for Doppler. The siren sweeps from 535 to 920 Hz before the shift.

### Engine tuning

`src/motor.rs` maps each car's indicated RPM to a lower, V8-inspired exhaust cadence. Three resonant filters model the low thump, midrange and throttle bark. The audible idle ranges from 565 to 730 RPM and the audio redline ranges from 3,120 to 4,000 RPM. Torque, gearing and the tachometer still use the car's original RPM. A linked stereo limiter keeps transients below full scale. The engine mix drops during shifts and pans the two cars apart in split screen.

To audition a standing start and lift-off with the actual drivetrain on Windows, choose a car index from 0 to 7. Index 3 is the Barron 440 and 6 is the Vellaro V12.

```powershell
cargo run --release --target x86_64-pc-windows-msvc --example motor -- 3
ffplay -nodisp -autoexit -f s16le -ar 48000 -ch_layout mono target/motor-3.pcm
```

## Contributing

For bug reports, include your Zeus revision, hardware, course, event, camera, player count and steps to reproduce. Mention whether Super Retro is on. Keep personal saves and local build logs private.

For code changes, run the native tests and relevant scripted scenarios. Include updated cooked assets with art changes. If dependencies change, review their terms and run `python tools/notices.py` before building. Include sources and attribution for new assets. Submit code under MIT and original assets and documentation under CC BY 4.0.

The [CI workflow](.github/workflows/ci.yml) builds the game, checks notices, tests the native simulation and validates the checked-in and rebuilt cartridges. When updating the published game, refresh the first checksum table in [MEASUREMENTS.md](MEASUREMENTS.md) and run `python tools/check_release.py --published`. The check uses the libzstd library from Git for Windows. Set `ZEUS_LIBZSTD` to its full path for a custom installation.

## Pi tests

`.\tools\bench.ps1` packs copies under `target` with an automatic driver selected by `drive.cfg`. The gameplay module and art are unchanged. Copy the selected test carts and `tools/pi-test.sh` beside the Pi executable. Run the following from the Pi desktop.

```sh
sh pi-test.sh coast grid duel dualdash splitpass darkdash
sh pi-test.sh retro-coast retro-grid retro-dash retro-night retro-dualdash retro-light
ROUNDS=1 sh pi-test.sh faroff far256 far512 ridge
```

The runner opens every trial full-screen, assigns a fresh profile per cartridge and writes the original Zeus reports to a new directory. See [measurements](MEASUREMENTS.md) for the scenario list, timing method and results.
