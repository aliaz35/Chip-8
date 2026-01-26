use super::display::Chip8Display;
struct MinifbDisplay {

}

impl Chip8Display for MinifbDisplay {
    fn refresh(&self, framebuffer: &[[bool; 64]; 32]) {
        // Implementation for refreshing the display using minifb
    }
}