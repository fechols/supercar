# License sources

The [cartridge notices](../game/NOTICES.txt) include the game's license, asset credits and third-party terms. Generate them with `python tools/notices.py` from the project root. This reads local Cargo packages and the Zeus SDK checkout. The dependency list includes build dependencies for the WebAssembly target. The Zeus player and optional artwork tools are distributed separately.

- [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0.txt) covers the listed Apache components, including packages whose published archives omit the workspace license file.
- The Rust standard library uses [MIT](https://github.com/rust-lang/rust/blob/1.100.0/LICENSE-MIT) or Apache 2.0. The toolchain carries additional notices in `share/doc/rust/COPYRIGHT-library.html`.
- The WASI notices come from [wasi-libc as pinned by WASI SDK 35](https://github.com/WebAssembly/wasi-libc/tree/1b72a152edb329d7b8400d03d5db85ede3dd13ac). The emmalloc notice pairs its source copyright with the MIT text.
- [Font sources and credits](../art/README.md#typefaces) accompany the original TTF files.
