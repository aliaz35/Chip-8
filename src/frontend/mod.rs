pub trait Chip8Adapter {
    fn refresh(&mut self, framebuffer: &[[bool; 64]; 32]);
}

pub mod null_adapter;
pub mod minifb_adapter;