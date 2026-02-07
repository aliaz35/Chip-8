use std::env;
use chip8::runtime::Chip8App;
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() <= 1 {
        eprintln!("Usage: {} <rom_path>", args[0]);
        return;
    }
    
    let mut app = Chip8App::with_minifb(10);
    app.load_rom(&args[1]);
    app.run();

}
