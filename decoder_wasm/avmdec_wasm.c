#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <emscripten/emscripten.h>

#include "avm/avm_decoder.h"
#include "avm/avmdx.h"
#include "avm/avm_image.h"

static uint8_t *g_output_rgba = NULL;
static int g_output_width = 0;
static int g_output_height = 0;

static void yuv_to_rgba(const avm_image_t *img) {
    int w = img->d_w;
    int h = img->d_h;
    int highbd = img->fmt & AVM_IMG_FMT_HIGHBITDEPTH;
    int bit_depth = img->bit_depth;
    double max_val = (1 << bit_depth) - 1;
    double chroma_mid = 1 << (bit_depth - 1);

    free(g_output_rgba);
    g_output_rgba = (uint8_t *)malloc(w * h * 4);
    g_output_width = w;
    g_output_height = h;

    for (int row = 0; row < h; row++) {
        for (int col = 0; col < w; col++) {
            double y_val, cb, cr;

            if (highbd) {
                uint16_t *y_row = (uint16_t *)(img->planes[0] + row * img->stride[0]);
                uint16_t *u_row = (uint16_t *)(img->planes[1] + (row / 2) * img->stride[1]);
                uint16_t *v_row = (uint16_t *)(img->planes[2] + (row / 2) * img->stride[2]);
                y_val = y_row[col] * 255.0 / max_val;
                cb = (u_row[col / 2] - chroma_mid) * 255.0 / max_val;
                cr = (v_row[col / 2] - chroma_mid) * 255.0 / max_val;
            } else {
                uint8_t *y_row = img->planes[0] + row * img->stride[0];
                uint8_t *u_row = img->planes[1] + (row / 2) * img->stride[1];
                uint8_t *v_row = img->planes[2] + (row / 2) * img->stride[2];
                y_val = y_row[col];
                cb = u_row[col / 2] - 128.0;
                cr = v_row[col / 2] - 128.0;
            }

            double r = y_val + 1.5748 * cr;
            double g = y_val - 0.1873 * cb - 0.4681 * cr;
            double b = y_val + 1.8556 * cb;

            if (r < 0) r = 0; if (r > 255) r = 255;
            if (g < 0) g = 0; if (g > 255) g = 255;
            if (b < 0) b = 0; if (b > 255) b = 255;

            int idx = (row * w + col) * 4;
            g_output_rgba[idx]     = (uint8_t)(r + 0.5);
            g_output_rgba[idx + 1] = (uint8_t)(g + 0.5);
            g_output_rgba[idx + 2] = (uint8_t)(b + 0.5);
            g_output_rgba[idx + 3] = 255;
        }
    }
}

EMSCRIPTEN_KEEPALIVE
int avmdec_decode(const uint8_t *data, int size) {
    avm_codec_ctx_t codec;
    avm_codec_dec_cfg_t cfg = { .threads = 1, .w = 0, .h = 0 };

    avm_codec_err_t err = avm_codec_dec_init(&codec, avm_codec_av2_dx(), &cfg, 0);
    if (err != AVM_CODEC_OK) return -1;

    err = avm_codec_decode(&codec, data, size, NULL);
    if (err != AVM_CODEC_OK) {
        avm_codec_destroy(&codec);
        return -2;
    }

    avm_codec_iter_t iter = NULL;
    avm_image_t *img = avm_codec_get_frame(&codec, &iter);
    if (!img) {
        avm_codec_destroy(&codec);
        return -3;
    }

    yuv_to_rgba(img);
    avm_codec_destroy(&codec);
    return 0;
}

EMSCRIPTEN_KEEPALIVE
uint8_t *avmdec_get_rgba(void) { return g_output_rgba; }

EMSCRIPTEN_KEEPALIVE
int avmdec_get_width(void) { return g_output_width; }

EMSCRIPTEN_KEEPALIVE
int avmdec_get_height(void) { return g_output_height; }

EMSCRIPTEN_KEEPALIVE
void avmdec_free(void) {
    free(g_output_rgba);
    g_output_rgba = NULL;
    g_output_width = 0;
    g_output_height = 0;
}
