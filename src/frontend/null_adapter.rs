use super::Chip8Adapter;
pub struct NullAdapter {}
impl NullAdapter {
    pub fn new() -> Self {
        NullAdapter {}
    }
}
impl Chip8Adapter for NullAdapter {
    fn refresh(&mut self, _framebuffer: &[[bool; 64]; 32]) {}
    fn should_quit(&self) -> bool {
        false
    }
    fn get_keys_pressed(&self) -> Vec<u8> {
        Vec::new()
    }
    fn pump_events(&mut self) {}
}