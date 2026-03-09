#!/bin/bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
AV2_SRC="${AV2_SRC:-$PROJECT_DIR/../av2}"
BUILD_DIR="$SCRIPT_DIR/build"
OUTPUT_DIR="$PROJECT_DIR/web"

if [ ! -d "$AV2_SRC" ]; then
    echo "Error: AV2 source not found at $AV2_SRC"
    echo "Set AV2_SRC environment variable to the AV2 reference source directory."
    exit 1
fi

# Detect CPU count
if command -v nproc &>/dev/null; then
    JOBS=$(nproc)
elif command -v sysctl &>/dev/null; then
    JOBS=$(sysctl -n hw.ncpu)
else
    JOBS=4
fi

echo "=== Building AV2 reference decoder for WASM ==="
echo "    AV2 source: $AV2_SRC"

# Step 1: Build libavm with Emscripten (decoder-only)
if [ ! -f "$BUILD_DIR/libavm.a" ]; then
    echo "--- Configuring AV2 with Emscripten ---"
    mkdir -p "$BUILD_DIR"
    cd "$BUILD_DIR"

    emcmake cmake "$AV2_SRC" \
        -DCMAKE_BUILD_TYPE=Release \
        -DCONFIG_AV2_ENCODER=0 \
        -DCONFIG_AV2_DECODER=1 \
        -DCONFIG_MULTITHREAD=0 \
        -DCONFIG_RUNTIME_CPU_DETECT=0 \
        -DCONFIG_WEBM_IO=0 \
        -DCONFIG_UNIT_TESTS=0 \
        -DENABLE_TESTS=0 \
        -DENABLE_EXAMPLES=0 \
        -DENABLE_TOOLS=0 \
        -DENABLE_DOCS=0 \
        -DENABLE_NASM=0 \
        -DAVM_TARGET_CPU=generic \
        -DCMAKE_C_FLAGS="-O2" \
        -DBUILD_SHARED_LIBS=OFF

    echo "--- Building libavm (using $JOBS threads) ---"
    emmake make -j"$JOBS" avm
else
    echo "--- libavm.a already built, skipping (delete decoder_wasm/build/ to rebuild) ---"
fi

# Step 2: Compile wrapper and link with libavm
echo "--- Compiling avmdec WASM wrapper ---"
emcc -O2 \
    -I"$AV2_SRC" \
    -I"$BUILD_DIR" \
    "$SCRIPT_DIR/avmdec_wasm.c" \
    "$BUILD_DIR/libavm.a" \
    -o "$OUTPUT_DIR/avmdec.js" \
    -s EXPORTED_FUNCTIONS='["_avmdec_decode","_avmdec_get_rgba","_avmdec_get_width","_avmdec_get_height","_avmdec_free","_malloc","_free"]' \
    -s EXPORTED_RUNTIME_METHODS='["ccall","cwrap","HEAPU8"]' \
    -s ALLOW_MEMORY_GROWTH=1 \
    -s INITIAL_MEMORY=67108864 \
    -s MODULARIZE=1 \
    -s EXPORT_NAME='AvmDecoder' \
    -s WASM=1 \
    -s NO_EXIT_RUNTIME=1

echo "=== Done! Output: $OUTPUT_DIR/avmdec.js + $OUTPUT_DIR/avmdec.wasm ==="
