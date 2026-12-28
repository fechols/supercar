# Supercar source assets

Fredric Echols (fechols) created these assets for **Supercar — 1995 Road Test Annual** with original or cleared inputs. The original assets and guides are available under [CC BY 4.0](../LICENSE-CC-BY-4.0.txt) to the extent rights are held. Commercial reuse and adaptations are welcome. Credit the creator, link the source and license, and describe any changes.

> Supercar — 1995 Road Test Annual by Fredric Echols (fechols) · [Source](https://github.com/fechols/supercar) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)

## Models and artwork

The [source directory](sources) contains the 62 textured GLBs, their PNG references and the alternate Vellaro cover image. Ludo generated the images and models from the prompts in [models.py](../tools/models.py) and [landmarks.py](../tools/landmarks.py). The game uses fictional vehicles and locations. Blender scripts build the interiors and mesh detail levels. The remaining artwork comes from procedural textures, the fonts below and photographs rendered by the game.

Use the [art build](../README.md#art-and-audio) to recook the included sources. That process runs locally without a Ludo account. Running the optional model generator for missing sources spends Ludo credits and can produce different artwork.

## Audio

Sound generated the instrumental title music and the eight synthetic spoken reviews. The two stereo masters in [sound](sound) are 48 kHz, 16-bit PCM. The [conversion script](../tools/audio.py) uses FFmpeg with libopus. It keeps the complete 48-second title in stereo at 128 kb/s. Review number `i` (0–7) starts at `10 × i + 0.1` seconds and runs for 8.9 seconds. The review clips use mono at 56 kb/s. Zeus sends both types to the stereo output without positional effects.

Run `python tools/audio.py --check` from the repository root to compare the compressed audio packets with the shipped clips. The reference encoder is FFmpeg 9.1 with libopus. Different encoder versions can produce different bytes. Run `python tools/audio.py` to replace the nine Ogg files after editing a master, then rebuild the game. Engines, horns, tires, impacts and sirens are synthesized by the game.

## Typefaces

The bundled, unmodified fonts retain the SIL Open Font License 1.1. Keep their notices with the font files. The game needs no system fonts.

| Font | Upstream source | Notice |
| --- | --- | --- |
| Arimo Regular and Bold 1.33 | [Arimo 22e482e](https://github.com/googlefonts/arimo/tree/22e482e2ce0ebb2e6f88ba49d029d60f558d5d67/fonts/ttf) | [Arimo OFL](fonts/Arimo-OFL.txt) |
| Anton Regular 2.116 | [Google Fonts d50d12f](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/anton) | [Anton OFL](fonts/Anton-OFL.txt) |
| Inconsolata Bold 3.001 | [Google Fonts d50d12f](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/inconsolata/static) | [Inconsolata OFL](fonts/Inconsolata-OFL.txt) |

The texture cooker checks that glyphs fit the renderer's 64 × 64 cells. The atlas uses Arimo Bold at 45 pixels, Anton at 46 and Inconsolata Bold at 49. The guide embeds subsets of these fonts and Arimo Regular.
