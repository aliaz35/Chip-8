use crate::vm::Chip8VM;
use crate::frontend::{Chip8Adapter, minifb_adapter::MinifbAdapter};
use std::time::{Instant, Duration};

const CPU_HZ: u64 = 600;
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
    
    pub fn load_rom(&mut self, path: &str) {
        self.vm.load_rom(path);
    }

    pub fn run(&mut self) {
        let mut last = Instant::now();
        let mut cpu_compensate = Duration::ZERO;
        let mut frame_compensate = Duration::ZERO;

        while !self.adapter.should_quit() {
            let now = Instant::now();
            let compensate = now - last;
            last = now;
            cpu_compensate += compensate;
            frame_compensate += compensate;

            self.adapter.pump_events();
            self.vm.update_keybuffer(self.adapter.get_keys_pressed());

            while cpu_compensate >= CPU_PERIOD {
                self.vm.step();
                cpu_compensate -= CPU_PERIOD;
            }
            
            while frame_compensate >= FRAME_PERIOD {
                self.adapter.refresh(self.vm.framebuffer());
                frame_compensate -= FRAME_PERIOD;
            }
        }
    }
    // cpu_start = instant::now();
    // while cpu_compensate > INST_PERIOD {
    //   vm.step();
    //   cpu_compensate -= cpu_start.elapsed();
    // }
    // v_start = instant::now();
    // v_compensate += cpu_start.elapsed();
    // while v_compensate > V_PERIOD {
    //  adapter.refresh(vm.framebuffer());
    //  v_compensate -= v_start.elapsed();
    //  vm.tick_dt();
    //  vm.tick_st();
    //}
    // cpu_compensate += v_start.elapsed();
        
}