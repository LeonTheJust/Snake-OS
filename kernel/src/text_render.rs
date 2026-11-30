use bootloader_api::info::FrameBuffer;
use font8x8::{BASIC_FONTS, UnicodeFonts};
const SCALE: usize = 3;
pub const CELL_SIZE: usize = 8 * SCALE;

pub fn draw_character(frame_buffer: &mut FrameBuffer, y: usize, x: usize, c: char) {
    let character_font = BASIC_FONTS.get(c);
    let info = frame_buffer.info();
    let bytes_per_pixel = info.bytes_per_pixel;
    let buffer = frame_buffer.buffer_mut();
    if let Some(character) = character_font {
        for row in 0..8 {
            for col in 0..8 {
                if (character[row] & (1u8 << col)) != 0 {
                    let pixel_x = x + col * SCALE;
                    let pixel_y = y + row * SCALE;
                    for dy in 0..SCALE {
                        for dx in 0..SCALE {
                            let screen_x = pixel_x + dx;
                            let screen_y = pixel_y + dy;
                            if screen_x < info.width && screen_y < info.height {
                                let offset = (screen_y * info.stride + screen_x) * bytes_per_pixel;
                                if bytes_per_pixel >= 3 {
                                    buffer[offset + 1] = 255;
                                } else {
                                    buffer[offset] = 255;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn delete_character(frame_buffer: &mut FrameBuffer, y: usize, x: usize) {
    let info = frame_buffer.info();
    let bytes_per_pixel = info.bytes_per_pixel;
    let buffer = frame_buffer.buffer_mut();
    let size = CELL_SIZE;
    for dy in 0..size {
        for dx in 0..size {
            let screen_x = x + dx;
            let screen_y = y + dy;
            if screen_x < info.width && screen_y < info.height {
                let offset = (screen_y * info.stride + screen_x) * bytes_per_pixel;
                for byte in 0..bytes_per_pixel {
                    buffer[offset + byte] = 0;
                }
            }
        }
    }
}
