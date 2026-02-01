pub trait Chip8Adapter {
    fn refresh(&mut self, framebuffer: &[[bool; 64]; 32]);
    fn should_quit(&self) -> bool;
}

pub mod null_adapter;
pub mod minifb_adapter;