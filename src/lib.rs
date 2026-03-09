use wasm_bindgen::prelude::*;

use av2codec::Encoder;

#[wasm_bindgen(start)]
pub fn init_panic_hook() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub struct EncodeResult {
    bitstream: Vec<u8>,
    width: u32,
    height: u32,
    bit_depth: u32,
}

#[wasm_bindgen]
impl EncodeResult {
    #[wasm_bindgen(getter)]
    pub fn bitstream(&self) -> Vec<u8> {
        self.bitstream.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn width(&self) -> u32 {
        self.width
    }

    #[wasm_bindgen(getter)]
    pub fn height(&self) -> u32 {
        self.height
    }

    #[wasm_bindgen(getter)]
    pub fn bit_depth(&self) -> u32 {
        self.bit_depth
    }

    #[wasm_bindgen(getter)]
    pub fn bitstream_size(&self) -> usize {
        self.bitstream.len()
    }
}

fn rgb_to_yuv420(rgba: &[u8], width: u32, height: u32, bit_depth: u32) -> (Vec<u16>, Vec<u16>, Vec<u16>) {
    let w = width as usize;
    let h = height as usize;
    let shift = if bit_depth == 10 { 2 } else { 0 };

    let mut y_plane = vec![0u16; w * h];
    let mut u_plane = vec![0u16; (w / 2) * (h / 2)];
    let mut v_plane = vec![0u16; (w / 2) * (h / 2)];

    for row in 0..h {
        for col in 0..w {
            let idx = (row * w + col) * 4;
            let r = rgba[idx] as f64;
            let g = rgba[idx + 1] as f64;
            let b = rgba[idx + 2] as f64;

            let y = (0.2126 * r + 0.7152 * g + 0.0722 * b).round().clamp(0.0, 255.0) as u16;
            y_plane[row * w + col] = y << shift;
        }
    }

    for row in (0..h).step_by(2) {
        for col in (0..w).step_by(2) {
            let mut r_sum = 0u32;
            let mut g_sum = 0u32;
            let mut b_sum = 0u32;

            for dy in 0..2 {
                for dx in 0..2 {
                    let idx = ((row + dy) * w + (col + dx)) * 4;
                    r_sum += rgba[idx] as u32;
                    g_sum += rgba[idx + 1] as u32;
                    b_sum += rgba[idx + 2] as u32;
                }
            }

            let r = (r_sum / 4) as f64;
            let g = (g_sum / 4) as f64;
            let b = (b_sum / 4) as f64;

            let cb = (-0.1146 * r - 0.3854 * g + 0.5000 * b + 128.0).round().clamp(0.0, 255.0) as u16;
            let cr = (0.5000 * r - 0.4542 * g - 0.0458 * b + 128.0).round().clamp(0.0, 255.0) as u16;

            let chroma_col = col / 2;
            let chroma_row = row / 2;
            let chroma_w = w / 2;
            u_plane[chroma_row * chroma_w + chroma_col] = cb << shift;
            v_plane[chroma_row * chroma_w + chroma_col] = cr << shift;
        }
    }

    (y_plane, u_plane, v_plane)
}

#[wasm_bindgen]
pub fn encode_image(rgba_data: &[u8], width: u32, height: u32, qindex: u8, bit_depth: u32) -> Result<EncodeResult, JsError> {
    let w = width & !1;
    let h = height & !1;

    let (y, u, v) = rgb_to_yuv420(rgba_data, w, h, bit_depth);

    let mut encoder = Encoder::new(w, h, qindex, bit_depth)
        .map_err(|e| JsError::new(&format!("{e:?}")))?;

    let mut bitstream = encoder.headers();
    encoder
        .send_frame(&y, &u, &v)
        .map_err(|e| JsError::new(&format!("{e:?}")))?;
    encoder.flush();

    if let Some(pkt) = encoder.receive_packet() {
        bitstream.extend_from_slice(&pkt.data);
    }

    Ok(EncodeResult {
        bitstream,
        width: w,
        height: h,
        bit_depth,
    })
}
