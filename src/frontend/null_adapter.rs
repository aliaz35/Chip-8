use super::Chip8Adapter;
pub struct NullDisplay {}
impl NullDisplay {
    pub fn new() -> Self {
        NullDisplay {}
    }
}
impl Chip8Adapter for NullDisplay {
    fn refresh(&mut self, _framebuffer: &[[bool; 64]; 32]) {}
}