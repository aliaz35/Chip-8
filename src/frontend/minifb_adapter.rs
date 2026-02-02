use super::Chip8Adapter;
use minifb::{Window, WindowOptions, Key};

const KEY_MAP: [Key; 16] = [
    Key::X, Key::Key1, Key::Key2, Key::Key3,
    Key::Q, Key::W, Key::E, Key::A,
    Key::S, Key::D, Key::Z, Key::C,
    Key::Key4, Key::R, Key::F, Key::V,
];
pub struct MinifbAdapter {
    window: Window,
    scale: usize,
    fb: Vec<u32>,
    width: usize,
    height: usize,
}

const WHITE: u32 = 0xFFFFFFFF; // White
const BLACK: u32 = 0x00000000; // Black


impl MinifbAdapter {
    pub fn new(scale: usize) -> Self {
        let width = 64 * scale;
        let height = 32 * scale;
        let mut window = Window::new(
            "CHIP-8",
            width,
            height,
            WindowOptions {
                scale: minifb::Scale::X1,
                ..WindowOptions::default()
            },
        ).expect("failed to create window with minifb frontend");

        window.set_target_fps(60);

        Self {
            window,
            scale,
            fb: vec![0; width * height],
            width,
            height,
        }
    }
    
    fn scale_from_fb(&mut self, framebuffer: &[[bool; 64]; 32]) {
        for y in 0..32usize {
            for x in 0..64usize {
                for dx in 0..self.scale {
                    for dy in 0..self.scale {
                        let py = y * self.scale + dy;
                        let px = x * self.scale + dx;
                        self.fb[py * self.width + px] = if framebuffer[y][x] { WHITE } else { BLACK };
                    }
                }
            }
        }
    }
    
    pub fn present(&mut self) {
        self.window
            .update_with_buffer(&self.fb, self.width, self.height)
            .expect("failed to present window with minifb frontend");
        self.window.update();
    }
    
}

impl Chip8Adapter for MinifbAdapter {
    fn refresh(&mut self, framebuffer: &[[bool; 64]; 32]) {
        self.scale_from_fb(framebuffer);
        self.present();
    }
    
    fn should_quit(&self) -> bool {
        !self.window.is_open() || self.window.is_key_down(Key::Escape)
    }
    
    fn get_keys_pressed(&self) -> Vec<u8> {
        self.window.get_keys_pressed(minifb::KeyRepeat::No)
            .iter()
            .filter_map(|&key| {
                for i in 0..KEY_MAP.len() {
                    if KEY_MAP[i] == key {
                        return Some(i as u8);
                    }
                }
                None
            })
            .collect()
    }
    
    fn pump_events(&mut self) {
        self.window.update();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 创建用于测试的MinifbDisplay实例
    /// 如果窗口创建失败，会跳过测试
    fn try_create_test_display(scale: usize) -> Option<MinifbAdapter> {
        let width = 64 * scale;
        let height = 32 * scale;
        
        let window = Window::new(
            "CHIP-8-TEST",
            width,
            height,
            WindowOptions {
                scale: minifb::Scale::X1,
                ..WindowOptions::default()
            },
        ).ok()?;
        
        Some(MinifbAdapter {
            window,
            scale,
            fb: vec![0; width * height],
            width,
            height,
        })
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_scale_from_fb_all_black() {
        if let Some(mut display) = try_create_test_display(1) {
            let framebuffer = [[false; 64]; 32];
            display.scale_from_fb(&framebuffer);

            for pixel in &display.fb {
                assert_eq!(*pixel, BLACK, "All pixels should be BLACK when framebuffer is all false");
            }
        }
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_scale_from_fb_all_white() {
        if let Some(mut display) = try_create_test_display(1) {
            let framebuffer = [[true; 64]; 32];
            display.scale_from_fb(&framebuffer);

            for pixel in &display.fb {
                assert_eq!(*pixel, WHITE, "All pixels should be WHITE when framebuffer is all true");
            }
        }
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_scale_from_fb_single_pixel_scale_1() {
        if let Some(mut display) = try_create_test_display(1) {
            let mut framebuffer = [[false; 64]; 32];
            framebuffer[10][20] = true;

            display.scale_from_fb(&framebuffer);

            let pixel_index = 10 * 64 + 20;
            assert_eq!(display.fb[pixel_index], WHITE, "Pixel at (20,10) should be WHITE");
        }
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_scale_from_fb_single_pixel_scale_2() {
        if let Some(mut display) = try_create_test_display(2) {
            let mut framebuffer = [[false; 64]; 32];
            framebuffer[5][10] = true;

            display.scale_from_fb(&framebuffer);

            // With scale 2, pixel (10, 5) in original framebuffer should map to a 2x2 block
            // starting at (20, 10) in the scaled framebuffer
            for dy in 0..2 {
                for dx in 0..2 {
                    let scaled_x = 10 * 2 + dx;
                    let scaled_y = 5 * 2 + dy;
                    let pixel_index = scaled_y * 128 + scaled_x;
                    assert_eq!(display.fb[pixel_index], WHITE, 
                        "Pixel at ({},{}) should be WHITE after scaling", scaled_x, scaled_y);
                }
            }
        }
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_scale_from_fb_checkerboard_pattern() {
        if let Some(mut display) = try_create_test_display(1) {
            let mut framebuffer = [[false; 64]; 32];

            // Create a checkerboard pattern
            for y in 0..32 {
                for x in 0..64 {
                    framebuffer[y][x] = (x + y) % 2 == 0;
                }
            }

            display.scale_from_fb(&framebuffer);

            // Verify the checkerboard pattern is preserved
            for y in 0..32 {
                for x in 0..64 {
                    let pixel_index = y * 64 + x;
                    let expected_color = if (x + y) % 2 == 0 { WHITE } else { BLACK };
                    assert_eq!(display.fb[pixel_index], expected_color,
                        "Checkerboard pattern mismatch at ({},{})", x, y);
                }
            }
        }
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_scale_from_fb_scale_3() {
        if let Some(mut display) = try_create_test_display(3) {
            let mut framebuffer = [[false; 64]; 32];
            framebuffer[0][0] = true;

            display.scale_from_fb(&framebuffer);

            // With scale 3, pixel (0, 0) should map to a 3x3 block
            for dy in 0..3 {
                for dx in 0..3 {
                    let pixel_index = dy * 192 + dx;
                    assert_eq!(display.fb[pixel_index], WHITE, 
                        "Pixel at ({},{}) should be WHITE after scaling by 3", dx, dy);
                }
            }

            // Verify that other pixels are still black
            assert_eq!(display.fb[3], BLACK, "Pixel at (3,0) should be BLACK");
            assert_eq!(display.fb[192], BLACK, "Pixel at (0,1) should be BLACK");
        }
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_scale_from_fb_multiple_pixels_scale_2() {
        if let Some(mut display) = try_create_test_display(2) {
            let mut framebuffer = [[false; 64]; 32];
            framebuffer[0][0] = true;
            framebuffer[0][1] = true;
            framebuffer[1][0] = true;

            display.scale_from_fb(&framebuffer);

            let width = 128;

            // Check (0,0) - should be WHITE
            for dy in 0..2 {
                for dx in 0..2 {
                    assert_eq!(display.fb[dy * width + dx], WHITE);
                }
            }

            // Check (2,0) - should be WHITE
            for dy in 0..2 {
                for dx in 0..2 {
                    assert_eq!(display.fb[dy * width + 2 + dx], WHITE);
                }
            }

            // Check (0,2) - should be WHITE
            for dy in 0..2 {
                for dx in 0..2 {
                    assert_eq!(display.fb[(2 + dy) * width + dx], WHITE);
                }
            }

            // Check (2,2) - should be BLACK
            assert_eq!(display.fb[2 * width + 2], BLACK);
        }
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_scale_from_fb_framebuffer_size() {
        if let Some(mut display) = try_create_test_display(2) {
            let framebuffer = [[false; 64]; 32];

            display.scale_from_fb(&framebuffer);

            assert_eq!(display.fb.len(), 128 * 64, "Framebuffer size should be 128*64 = 8192 for scale 2");
        }
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_scale_from_fb_large_scale() {
        if let Some(mut display) = try_create_test_display(8) {
            let mut framebuffer = [[false; 64]; 32];
            framebuffer[15][32] = true;

            display.scale_from_fb(&framebuffer);

            let width = 64 * 8;
            
            // Pixel (32, 15) should map to an 8x8 block
            for dy in 0..8 {
                for dx in 0..8 {
                    let scaled_x = 32 * 8 + dx;
                    let scaled_y = 15 * 8 + dy;
                    let pixel_index = scaled_y * width + scaled_x;
                    assert_eq!(display.fb[pixel_index], WHITE);
                }
            }
        }
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_scale_from_fb_edge_case_last_pixel() {
        if let Some(mut display) = try_create_test_display(1) {
            let mut framebuffer = [[false; 64]; 32];
            framebuffer[31][63] = true;

            display.scale_from_fb(&framebuffer);

            let pixel_index = 31 * 64 + 63;
            assert_eq!(display.fb[pixel_index], WHITE, "Last pixel should be WHITE");
        }
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_minifb_display_new() {
        if let Ok(display) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            MinifbAdapter::new(2)
        })) {
            assert_eq!(display.scale, 2);
            assert_eq!(display.width, 128);
            assert_eq!(display.height, 64);
            assert_eq!(display.fb.len(), 128 * 64);
        }
    }

    #[test]
    #[ignore] // 需要图形显示环境
    fn test_scale_from_fb_preserves_window() {
        if let Some(mut display) = try_create_test_display(1) {
            let framebuffer = [[false; 64]; 32];
            display.scale_from_fb(&framebuffer);
            
            // Verify that window is still accessible after scale_from_fb
            // (This is an implicit test - if window was corrupted, the above would fail)
            assert_eq!(display.scale, 1);
        }
    }
}