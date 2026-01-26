mod chip8;
use chip8::vm::Chip8;

fn main() {
    let mut vm = Chip8::new();
    vm.load_rom("games/PONG");
    loop {
        // vm.run_frame();
    };
    
}
