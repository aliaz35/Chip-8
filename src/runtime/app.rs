use crate::vm::Chip8VM;
use crate::frontend::{Chip8Adapter, minifb_adapter::MinifbAdapter};

const CYCLES_PER_FRAME: usize = 10;
pub struct Chip8App {
    vm: Chip8VM,
    adapter: Box<dyn Chip8Adapter>,
}

impl Chip8App {
    pub fn with_minifb(scale: usize) -> Self {
        Chip8App {
            vm: Chip8VM::new(),
            adapter: Box::new(MinifbAdapter::new(scale)),
        }
    }
    
    pub fn load_rom(&mut self, path: &str) {
        self.vm.load_rom(path);
    }

    pub fn run(&mut self) {
        while !self.adapter.should_quit() {
            self.vm.update_keybuffer(self.adapter.get_keys_pressed());
            for _ in 0..CYCLES_PER_FRAME {
                self.vm.step();
            }
            self.adapter.refresh(self.vm.framebuffer());
        }
    }
        
}