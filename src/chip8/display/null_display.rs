use super::Chip8Display;
pub struct NullDisplay {}
impl NullDisplay {
    pub fn new() -> Self {
        NullDisplay {}
    }
}
impl Chip8Display for NullDisplay {
    fn refresh(&mut self, _framebuffer: &[[bool; 64]; 32]) {}
}