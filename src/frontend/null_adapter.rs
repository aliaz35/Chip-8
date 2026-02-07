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
    fn keys_down(&self) -> [bool; 16] {
        [false; 16]
    }
    fn pump_events(&mut self) {}
    fn set_beep(&mut self, _should_beep: bool) {}
}