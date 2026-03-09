# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Browser-based demo of **av2codec**, a pure-Rust AV2 video codec encoder. The demo encodes images using the Rust encoder (compiled to WASM) and decodes them using the official AVM reference decoder (C, compiled to WASM via Emscripten). Both run entirely in the browser.

## Build Commands

### Rust encoder (WASM)
```bash
wasm-pack build --target web --out-dir web/pkg --release
```
Requires: `rustup target add wasm32-unknown-unknown` and `wasm-pack` installed.

### C reference decoder (WASM)
```bash
cd decoder_wasm && bash build.sh
```
Requires: Emscripten SDK (`emcc`, `emcmake`, `emmake`) and CMake 3.16+. The AVM source defaults to `../av2/` (override with `AV2_SRC` env var). The `libavm.a` build is cached in `decoder_wasm/build/`; delete that directory to force a full rebuild.

### Serve locally
```bash
cd web && python3 -m http.server 8080
```

## Architecture

Two independent WASM modules loaded by a single-page HTML app:

- **Rust encoder** (`src/lib.rs` -> `web/pkg/`): Uses `wasm-bindgen` to expose `encode_image()` which converts RGBA to YUV 4:2:0 and encodes via `av2codec::Encoder` from the sibling `../wav2c` crate.
- **C decoder** (`decoder_wasm/avmdec_wasm.c` -> `web/avmdec.js` + `web/avmdec.wasm`): Thin wrapper around the AVM reference decoder API, compiled with Emscripten. Exports `avmdec_decode()`, `avmdec_get_rgba()`, etc.
- **Web UI** (`web/index.html`): Single-file HTML+CSS+JS. Loads both WASM modules, handles image input, calls encode then decode, renders side-by-side canvases.

### Sibling dependencies (expected directory layout)

```
parent/
  av2/            # AVM reference codec source (gitlab.com/AOMediaCodec/avm)
  wav2c/          # av2codec Rust encoder library (path dependency in Cargo.toml)
  av2codec_demo/  # This project
```

## Key Details

- Rust edition 2024, crate type `cdylib` + `rlib`
- Release profile: `opt-level = "s"`, LTO enabled
- Image dimensions are forced to even values (width & height rounded down with `& !1`) for YUV 4:2:0 subsampling
- Max upload: 2 MB file size, 1024px max dimension (downscaled if larger)
- Sample images from the GB82 Image Set are in `web/samples/`
- Generated artifacts (`.gitignore`d): `web/pkg/`, `web/avmdec.js`, `web/avmdec.wasm`, `decoder_wasm/build/`, `target/`
