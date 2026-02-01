use chip8::runtime::runner::Chip8App;

fn main() {
    let mut app = Chip8App::with_minifb(10);
    app.load_rom("games/MAZE");
    app.run();
}
