pub trait Chip8Display {
    fn refresh(&mut self, framebuffer: &[[bool; 64]; 32]);
}

pub mod null_display;
pub mod minifb_display;