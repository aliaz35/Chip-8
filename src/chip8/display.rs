pub trait Chip8Display {
    fn refresh(&self, framebuffer: &[[bool; 64]; 32]);
}

pub struct NullDisplay;
impl Chip8Display for NullDisplay {
    fn refresh(&self, _framebuffer: &[[bool; 64]; 32]) {}
}