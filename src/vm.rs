use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

const FONTSET_START: usize = 0x000;
const FONTSET: [u8; 0x50] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

struct Parser {
    opcode: u16,
}

impl Parser {
    fn new(opcode: u16) -> Self {
        Parser { opcode }
    }

    #[inline(always)]
    fn nnn(&self) -> u16 {
        (self.opcode & 0xFFF) as u16
    }

    #[inline(always)]
    fn xkk(&self) -> (usize, u8) {
        (
            ((self.opcode >> 8) & 0xF) as usize,
            (self.opcode & 0xFF) as u8,
        )
    }

    #[inline(always)]
    fn xy(&self) -> (usize, usize) {
        (
            ((self.opcode >> 8) & 0xF) as usize,
            ((self.opcode >> 4) & 0xF) as usize,
        )
    }

    #[inline(always)]
    fn xyn(&self) -> (usize, usize, usize) {
        (
            ((self.opcode >> 8) & 0xF) as usize,
            ((self.opcode >> 4) & 0xF) as usize,
            (self.opcode & 0xF) as usize,
        )
    }

    #[inline(always)]
    fn x(&self) -> usize {
        ((self.opcode >> 8) & 0xF) as usize
    }
}

pub struct Chip8VM {
    mem: [u8; 4096],
    v: [u8; 16],
    i: u16,
    pc: usize,
    sp: usize, // point to the next empty slot
    stack: [u16; 16],
    rng: StdRng,
    dt: u8, // delay timer
    st: u8, // sound timer
    
    // VM state
    framebuffer: [[bool; 64]; 32],
    keybuffer: [bool; 16],
}

impl Chip8VM {
    pub fn new() -> Self {
        let mut mem = [0; 4096];
        mem[FONTSET_START..FONTSET_START + FONTSET.len()].copy_from_slice(&FONTSET);
        Self {
            mem: mem,
            v: [0; 16],
            i: 0,
            pc: 0x200,
            sp: 0,
            stack: [0; 16],
            rng: StdRng::from_entropy(),
            dt: 0,
            st: 0,
            framebuffer: [[false; 64]; 32],
            keybuffer: [false; 16],
        }
    }

    // pub fn with_display(display: Box<dyn Chip8Display>) -> Self {
    //     let mut mem = [0; 4096];
    //     mem[FONTSET_START..FONTSET_START + FONTSET.len()].copy_from_slice(&FONTSET);
    //     Self {
    //         mem: mem,
    //         v: [0; 16],
    //         i: 0,
    //         pc: 0x200,
    //         sp: 0,
    //         stack: [0; 16],
    //         framebuffer: [[false; 64]; 32],
    //         need_refresh: false,
    //         rng: StdRng::from_entropy(),
    //         dt: 0,
    //         st: 0,
    //         display: display,
    //     }
    // }

    #[allow(deprecated)]
    fn sys(&mut self, _addr: u16) {}

    fn cls(&mut self) {
        self.framebuffer.fill([false; 64]);
    }

    fn ret(&mut self) {
        if self.sp == 0 {
            panic!("stack underflow!");
        }
        self.sp -= 1;
        self.pc = self.stack[self.sp] as usize;
    }

    fn jp(&mut self, addr: usize) {
        self.pc = addr;
    }

    fn jp_v0_addr(&mut self, addr: usize) {
        self.pc = self.v[0x0] as usize + addr
    }

    fn call(&mut self, addr: usize) {
        if self.sp >= self.stack.len() {
            panic!("stack overflow!");
        }
        self.stack[self.sp] = self.pc as u16;
        self.sp += 1;
        self.pc = addr;
    }

    fn se_vx_byte(&mut self, i: usize, imm: u8) {
        if self.v[i] == imm {
            self.pc += 2
        }
    }

    fn se_vx_vy(&mut self, i: usize, j: usize) {
        if self.v[i] == self.v[j] {
            self.pc += 2
        }
    }

    fn sne_vx_byte(&mut self, i: usize, imm: u8) {
        if self.v[i] != imm {
            self.pc += 2
        }
    }

    fn sne_vx_vy(&mut self, i: usize, j: usize) {
        if self.v[i] != self.v[j] {
            self.pc += 2
        }
    }

    fn ld_vx_byte(&mut self, i: usize, imm: u8) {
        self.v[i] = imm;
    }

    fn ld_vx_vy(&mut self, i: usize, j: usize) {
        self.v[i] = self.v[j]
    }

    fn ld_i_addr(&mut self, addr: u16) {
        self.i = addr
    }

    fn add_vx_byte(&mut self, i: usize, imm: u8) {
        self.v[i] = self.v[i].wrapping_add(imm)
    }

    fn add_vx_vy(&mut self, i: usize, j: usize) {
        let (res, carry) = self.v[i].overflowing_add(self.v[j]);
        self.v[i] = res;
        self.v[0xF] = carry as u8;
    }

    fn or(&mut self, i: usize, j: usize) {
        self.v[i] |= self.v[j]
    }

    fn and(&mut self, i: usize, j: usize) {
        self.v[i] &= self.v[j]
    }

    fn xor(&mut self, i: usize, j: usize) {
        self.v[i] ^= self.v[j]
    }

    fn sub(&mut self, i: usize, j: usize) {
        let (res, borrow) = self.v[i].overflowing_sub(self.v[j]);
        self.v[0xF] = (!borrow) as u8;
        self.v[i] = res;
    }

    fn subn(&mut self, i: usize, j: usize) {
        let (res, borrow) = self.v[j].overflowing_sub(self.v[i]);
        self.v[0xF] = (!borrow) as u8;
        self.v[i] = res;
    }

    fn shr(&mut self, i: usize) {
        self.v[0xF] = self.v[i] & 1;
        self.v[i] >>= 1;
    }

    fn shl(&mut self, i: usize) {
        self.v[0xF] = self.v[i] >> 7;
        self.v[i] <<= 1;
    }

    fn rnd(&mut self, i: usize, imm: u8) {
        let rnd_byte: u8 = self.rng.gen();
        self.v[i] = rnd_byte & imm;
    }

    fn drw(&mut self, i: usize, j: usize, n: usize) {

        let x = (self.v[i] as usize) % 64; // X坐标（列）
        let y = (self.v[j] as usize) % 32; // Y坐标（行）

        self.v[0xF] = 0; // 初始化VF为0

        // 读取n字节的精灵数据
        for row in 0..n {
            let sprite_byte = self.mem[self.i as usize + row];
            let screen_y = (y + row) % 32; // 当前行的Y坐标

            // 处理每字节的8个像素（从高位到低位）
            for col in 0..8 {
                let sprite_pixel = (sprite_byte >> (7 - col)) & 1;
                let screen_x = (x + col) % 64; // 当前列的X坐标

                // 只在精灵像素为1时处理
                if sprite_pixel == 1 {
                    // 检查碰撞：如果屏幕上已有像素，XOR会擦除它
                    if self.framebuffer[screen_y][screen_x] {
                        self.v[0xF] = 1;
                    }
                    // XOR操作：翻转像素
                    self.framebuffer[screen_y][screen_x] ^= true;
                }
            }
        }
    }

    fn skp(&mut self, i: usize) {
        if self.v[i] < 16 &&self.keybuffer[self.v[i] as usize] {
            self.pc += 2
        }
    }

    fn sknp(&mut self, i: usize) {
        if self.v[i] >= 16 || !self.keybuffer[self.v[i] as usize] {
            self.pc += 2
        }
    }

    fn ld_vx_dt(&mut self, i: usize) {
        self.v[i] = self.dt;
    }

    fn ld_vx_k(&mut self, x: usize) {
        for (i, &is_pressed) in self.keybuffer.iter().enumerate() {
            if is_pressed {
                self.v[x] = i as u8;
                return;
            }
        }
        self.pc -= 2;
    }

    fn ld_dt_vx(&mut self, i: usize) {
        self.dt = self.v[i];
    }

    fn ld_st_vx(&mut self, i: usize) {
        self.st = self.v[i];
    }

    fn add_i_vx(&mut self, i: usize) {
        self.i += self.v[i] as u16;
    }

    fn ld_f_vx(&mut self, i: usize) {
        self.i = FONTSET_START as u16 + ((self.v[i] as u16) & 0x0F) * 5;
    }

    fn ld_b_vx(&mut self, i: usize) {
        let value = self.v[i];
        self.mem[self.i as usize] = value / 100;
        self.mem[self.i as usize + 1] = (value % 100) / 10;
        self.mem[self.i as usize + 2] = value % 10;
    }

    fn ld_ii_vx(&mut self, x: usize) {
        for offset in 0..=x {
            self.mem[self.i as usize + offset] = self.v[offset];
        }
    }

    fn ld_vx_ii(&mut self, x: usize) {
        for idx in 0..=x {
            self.v[idx] = self.mem[self.i as usize + idx];
        }
    }

    pub fn framebuffer(&self) -> &[[bool; 64]; 32] {
        &self.framebuffer
    }

    pub fn step(&mut self) -> () {
        let opcode = (self.mem[self.pc] as u16) << 8 | self.mem[self.pc + 1] as u16; // read u16 word
        self.pc += 2;

        let parser = Parser::new(opcode);
        match (opcode >> 12) & 0xF {
            0x0 => match opcode & 0xFFF {
                0x0E0 => self.cls(),
                0x0EE => self.ret(),
                _ => self.sys(parser.nnn()),
            },
            0x1 => self.jp(parser.nnn() as usize),
            0x2 => self.call(parser.nnn() as usize),
            0x3 => {
                let (x, kk) = parser.xkk();
                self.se_vx_byte(x, kk)
            }
            0x4 => {
                let (x, kk) = parser.xkk();
                self.sne_vx_byte(x, kk)
            }
            0x5 => {
                if opcode & 0xF != 0 {
                    panic!("unspecified opcode {opcode}");
                }
                let (x, y) = parser.xy();
                self.se_vx_vy(x, y)
            }
            0x6 => {
                let (x, kk) = parser.xkk();
                self.ld_vx_byte(x, kk)
            }
            0x7 => {
                let (x, kk) = parser.xkk();
                self.add_vx_byte(x, kk)
            }
            0x8 => {
                let (x, y) = parser.xy();
                match opcode & 0xF {
                    0x0 => self.ld_vx_vy(x, y),
                    0x1 => self.or(x, y),
                    0x2 => self.and(x, y),
                    0x3 => self.xor(x, y),
                    0x4 => self.add_vx_vy(x, y),
                    0x5 => self.sub(x, y),
                    0x6 => self.shr(x),
                    0x7 => self.subn(x, y),
                    0xE => self.shl(x),
                    _ => panic!("unspecified opcode {opcode}!"),
                }
            }
            0x9 => {
                if opcode & 0xF == 0 {
                    panic!("unspecified opcode {opcode}!");
                }
                let (x, y) = parser.xy();
                self.sne_vx_vy(x, y)
            }

            0xA => self.ld_i_addr(parser.nnn()),
            0xB => self.jp_v0_addr(parser.nnn() as usize),
            0xC => {
                let (x, kk) = parser.xkk();
                self.rnd(x, kk)
            }
            0xD => {
                let (x, y, n) = parser.xyn();
                self.drw(x, y, n)
            }
            0xE => {
                let x = parser.x();
                match opcode & 0xFF {
                    0x9E => self.skp(x),
                    0xA1 => self.sknp(x),
                    _ => panic!("unspecified opcode {opcode}!"),
                }
            }
            0xF => {
                let x = parser.x();
                match opcode & 0xFF {
                    0x07 => self.ld_vx_dt(x),
                    0x0A => self.ld_vx_k(x),
                    0x15 => self.ld_dt_vx(x),
                    0x18 => self.ld_st_vx(x),
                    0x1E => self.add_i_vx(x),
                    0x29 => self.ld_f_vx(x),
                    0x33 => self.ld_b_vx(x),
                    0x55 => self.ld_ii_vx(x),
                    0x65 => self.ld_vx_ii(x),
                    _ => panic!("unspecified opcode {opcode}!"),
                }
            }

            _ => panic!("unspecified opcode {opcode}!"),
        }
    }

    // fn refresh(&mut self) {
    //     self.display.refresh(&self.framebuffer);
    // }

    // pub fn run_frame(&mut self) {
    //         self.step();
    //     }
    //     if self.need_refresh {
    //         self.refresh();
    //         self.need_refresh = false;
    //     }
    // }

    pub fn load_rom(&mut self, path: &str) {
        let rom = std::fs::read(path)
            .unwrap_or_else(|e| panic!("failed to read ROM at {}: {}", path, e));

        const ROM_START: usize = 0x200;
        if ROM_START + rom.len() > self.mem.len() {
            panic!("ROM size exceeds memory capacity!");
        }
        self.mem[ROM_START..ROM_START + rom.len()].copy_from_slice(&rom);
    }

    pub fn update_keybuffer(&mut self, keys_down: [bool; 16]) {
        self.keybuffer = keys_down;
    }

    pub fn tick_timers(&mut self) {
        if self.dt > 0 {
            self.dt -= 1;
        }
        if self.st > 0 {
            self.st -= 1;
        }
    }

    pub fn should_beep(&self) -> bool {
        self.st > 0
    }
}