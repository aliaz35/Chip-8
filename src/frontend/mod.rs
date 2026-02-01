pub trait Chip8Adapter {
    fn refresh(&mut self, framebuffer: &[[bool; 64]; 32]);
    fn should_quit(&self) -> bool;
    fn get_keys_pressed(&self) -> Vec<u8>;
}

pub mod null_adapter;
pub mod minifb_adapter;