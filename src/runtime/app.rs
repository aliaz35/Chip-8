use crate::vm::Chip8VM;
use crate::frontend::{Chip8Adapter, minifb_adapter::MinifbAdapter};
use std::time::{Instant, Duration};

const CPU_HZ: u64 = 400;
const CPU_PERIOD: Duration = Duration::from_nanos(1_000_000_000 / CPU_HZ);
const FRAME_FPS: u64 = 60;
const FRAME_PERIOD: Duration = Duration::from_nanos(1_000_000_000 / FRAME_FPS);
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
    
    pub fn load_rom(&mut self, path: &String) {
        self.vm.load_rom(path);
    }

    pub fn run(&mut self) {
        let mut last = Instant::now();
        let mut cpu_acc = Duration::ZERO;
        let mut frame_acc = Duration::ZERO;

        while !self.adapter.should_quit() {
            let now = Instant::now();
            let dt = now - last;
            last = now;
            cpu_acc += dt;
            frame_acc += dt;

            self.adapter.pump_events();
            self.vm.update_keybuffer(self.adapter.keys_down());

            while cpu_acc >= CPU_PERIOD {
                self.vm.step();
                cpu_acc -= CPU_PERIOD;
            }
            
            self.adapter.refresh(self.vm.framebuffer());
            while frame_acc >= FRAME_PERIOD {
                self.vm.tick_timers();
                self.adapter.set_beep(self.vm.should_beep());
                frame_acc -= FRAME_PERIOD;
            }
        }
    }
        
}