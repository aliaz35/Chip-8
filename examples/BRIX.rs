use chip8::runtime::Chip8App;

fn main() {
    let mut app = Chip8App::with_minifb(10);
    app.load_rom(&"games/BRIX".to_string());
    app.run();
}
