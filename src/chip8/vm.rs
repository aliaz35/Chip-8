use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

const CYCLES_PER_FRAME: isize = 500; // in microseconds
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


pub struct Chip8 {
    mem: [u8; 4096],
    v: [u8; 16],
    i: u16,
    pc: usize,
    sp: usize, // point to the next empty slot
    stack: [u16; 16],
    framebuffer: [[bool; 64]; 32],
    need_refresh: bool,
    rng: StdRng,
    dt: u8,    // delay timer
    st: u8,    // sound timer
    cycles: isize,
    // display: Box<dyn Display>,
    // input: Box<dyn Input>,
}

impl Chip8 {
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
            framebuffer: [[false; 64]; 32],
            need_refresh: false,
            rng: StdRng::from_entropy(),
            dt: 0,
            st: 0,
            cycles: CYCLES_PER_FRAME,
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
    //         cycles: CYCLES_PER_FRAME,
    //         display: display,
    //     }
    // }

    #[allow(deprecated)]
    fn sys(&mut self, _addr: u16) {}

    fn cls(&mut self) {
        self.cycles -= 109;
        self.need_refresh = true;
        self.framebuffer.fill([false; 64]);
    }

    fn ret(&mut self) {
        self.cycles -= 105;
        if self.sp == 0 {
            panic!("stack underflow!");
        }
        self.sp -= 1;
        self.pc = self.stack[self.sp] as usize;
    }

    fn jp(&mut self, addr: usize) {
        self.cycles -= 105;
        self.pc = addr;
    }

    fn jp_v0_addr(&mut self, addr: usize) {
        self.cycles -= 105;
        self.pc = self.v[0x0] as usize + addr
    }

    fn call(&mut self, addr: usize) {
        self.cycles -= 105;

        if self.sp >= self.stack.len() {
            panic!("stack overflow!");
        }
        self.stack[self.sp] = self.pc as u16;
        self.sp += 1;
        self.pc = addr;
    }

    fn se_vx_byte(&mut self, i: usize, imm: u8) {
        self.cycles -= 61;
        if self.v[i] == imm {
            self.pc += 2
        }
    }

    fn se_vx_vy(&mut self, i: usize, j: usize) {
        self.cycles -= 61;
        if self.v[i] == self.v[j] {
            self.pc += 2
        }
    }

    fn sne_vx_byte(&mut self, i: usize, imm: u8) {
        self.cycles -= 61;
        if self.v[i] != imm {
            self.pc += 2
        }
    }

    fn sne_vx_vy(&mut self, i: usize, j: usize) {
        self.cycles -= 61;
        if self.v[i] != self.v[j] {
            self.pc += 2
        }
    }

    fn ld_vx_byte(&mut self, i: usize, imm: u8) {
        self.cycles -= 27;  
        self.v[i] = imm;
    }

    fn ld_vx_vy(&mut self, i: usize, j: usize) {
        self.cycles -= 27;
        self.v[i] = self.v[j]
    }

    fn ld_i_addr(&mut self, addr: u16) {
        self.cycles -= 55;
        self.i = addr
    }

    fn add_vx_byte(&mut self, i: usize, imm: u8) {
        self.cycles -= 45;
        self.v[i] = self.v[i].wrapping_add(imm)
    }

    fn add_vx_vy(&mut self, i: usize, j: usize) {
        self.cycles -= 45;
        let (res,  carry) = self.v[i].overflowing_add(self.v[j]);
        self.v[i] = res;
        self.v[0xF] = carry as u8;
    }

    fn or(&mut self, i: usize, j: usize) {
        self.cycles -= 200;
        self.v[i] |= self.v[j]
    }

    fn and(&mut self, i: usize, j: usize) {
        self.cycles -= 200;
        self.v[i] &= self.v[j]
    }

    fn xor(&mut self, i: usize, j: usize) {
        self.cycles -= 200;
        self.v[i] ^= self.v[j]
    }

    fn sub(&mut self, i: usize, j: usize) {
        self.cycles -= 200;
        let (res, borrow) = self.v[i].overflowing_sub(self.v[j]);
        self.v[0xF] = (!borrow) as u8;
        self.v[i] = res;
    }

    fn subn(&mut self, i: usize, j: usize) {
        self.cycles -= 200;
        let (res, borrow) = self.v[j].overflowing_sub(self.v[i]);
        self.v[0xF] = (!borrow) as u8;
        self.v[i] = res;
    }

    fn shr(&mut self, i: usize) {
        self.cycles -= 200;
        self.v[0xF] = self.v[i] & 1;
        self.v[i] >>= 1;
    }

    fn shl(&mut self, i: usize) {
        self.cycles -= 200;
        self.v[0xF] = self.v[i] >> 7;
        self.v[i] <<= 1;
    }

    fn rnd(&mut self, i: usize, imm: u8) {
        self.cycles -= 164;
        let rnd_byte: u8 = self.rng.gen();
        self.v[i] = rnd_byte & imm;
    }

    fn drw(&mut self, i: usize, j: usize, n: usize) {
        self.cycles -= 450;
        self.need_refresh = true;

        let x = (self.v[i] as usize) % 64;  // X坐标（列）
        let y = (self.v[j] as usize) % 32;  // Y坐标（行）
        
        self.v[0xF] = 0;  // 初始化VF为0
        
        // 读取n字节的精灵数据
        for row in 0..n {
            let sprite_byte = self.mem[self.i as usize + row];
            let screen_y = (y + row) % 32;  // 当前行的Y坐标
            
            // 处理每字节的8个像素（从高位到低位）
            for col in 0..8 {
                let sprite_pixel = (sprite_byte >> (7 - col)) & 1;
                let screen_x = (x + col) % 64;  // 当前列的X坐标
                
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
        self.cycles -= 61;
        todo!("SKP unimplemented!")
    }

    fn sknp(&mut self, i: usize) {
        self.cycles -= 61;
        todo!("SKNP unimplemented!")
    }

    fn ld_vx_dt(&mut self, i: usize) {
        self.cycles -= 45;
        self.v[i] = self.dt;
    }

    fn ld_vx_k(&mut self, i: usize) {
        self.cycles -= 50;
        todo!("LD VX,K unimplemented!");
    }

    fn ld_dt_vx(&mut self, i: usize) {
        self.cycles -= 45;
        self.dt = self.v[i];
    }

    fn ld_st_vx(&mut self, i: usize) {
        self.cycles -= 45;
        self.st = self.v[i];
    }

    fn add_i_vx(&mut self, i: usize) {
        self.cycles -= 86;
        self.i += self.v[i] as u16;
    }

    fn ld_f_vx(&mut self, i: usize) {
        self.cycles -= 91;
        self.i = FONTSET_START as u16 + ((self.v[i] as u16) & 0x0F) * 5;
    }

    fn ld_b_vx(&mut self, i: usize) {
        self.cycles -= 180;
        let value = self.v[i];
        self.mem[self.i as usize] = value / 100;
        self.mem[self.i as usize + 1] = (value % 100) / 10;
        self.mem[self.i as usize + 2] = value % 10;
    }

    fn ld_ii_vx(&mut self, x: usize) {
        self.cycles -= 200 + (x as isize) * 20;
        for offset in 0..=x {
            self.mem[self.i as usize + offset] = self.v[offset];
        }
    }
    
    fn ld_vx_ii(&mut self, x: usize) {
        self.cycles -= 200 + (x as isize) * 20;
        for idx in 0..=x {
            self.v[idx] = self.mem[self.i as usize + idx];
        }
    }

    fn step(&mut self) -> () {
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
    //     self.cycles = CYCLES_PER_FRAME;
    //     while self.cycles > 0 {
    //         self.step();
    //     }
    //     if self.need_refresh {
    //         self.refresh();
    //         self.need_refresh = false;
    //     }
    // }
    
    pub fn load_rom(&mut self, path: &str) {
        let rom = std::fs::read(path).expect("failed to read ROM at {path}");
        
        const ROM_START: usize = 0x200;
        if ROM_START + rom.len() > self.mem.len() {
            panic!("ROM size exceeds memory capacity!");
        }
        self.mem[ROM_START..ROM_START + rom.len()].copy_from_slice(&rom);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_initialization() {
        let c = Chip8::new();
        assert_eq!(c.pc, 0x200);
        assert_eq!(c.sp, 0);
        assert_eq!(c.i, 0);
        assert_eq!(c.dt, 0);
        assert_eq!(c.st, 0);
        for i in 0..16 {
            assert_eq!(c.v[i], 0);
        }
    }

    #[test]
    fn test_ld_vx_byte() {
        let mut c = Chip8::new();
        c.ld_vx_byte(3, 0x42);
        assert_eq!(c.v[3], 0x42);
    }

    #[test]
    fn test_ld_vx_vy() {
        let mut c = Chip8::new();
        c.v[5] = 0x99;
        c.ld_vx_vy(2, 5);
        assert_eq!(c.v[2], 0x99);
    }

    #[test]
    fn test_ld_i_addr() {
        let mut c = Chip8::new();
        c.ld_i_addr(0x300);
        assert_eq!(c.i, 0x300);
    }

    #[test]
    fn test_add_vx_byte() {
        let mut c = Chip8::new();
        c.v[1] = 0x10;
        c.add_vx_byte(1, 0x05);
        assert_eq!(c.v[1], 0x15);
    }

    #[test]
    fn test_add_vx_vy_no_overflow() {
        let mut c = Chip8::new();
        c.v[3] = 0x50;
        c.v[4] = 0x30;
        c.add_vx_vy(3, 4);
        assert_eq!(c.v[3], 0x80);
        assert_eq!(c.v[0xF], 0);
    }

    #[test]
    fn test_add_vx_vy_overflow() {
        let mut c = Chip8::new();
        c.v[5] = 0xFE;
        c.v[6] = 0x10;
        c.add_vx_vy(5, 6);
        assert_eq!(c.v[5], 0x0E);
        assert_eq!(c.v[0xF], 1);
    }

    #[test]
    fn test_or() {
        let mut c = Chip8::new();
        c.v[7] = 0xF0;
        c.v[8] = 0x0F;
        c.or(7, 8);
        assert_eq!(c.v[7], 0xFF);
    }

    #[test]
    fn test_and() {
        let mut c = Chip8::new();
        c.v[9] = 0xF3;
        c.v[10] = 0x0F;
        c.and(9, 10);
        assert_eq!(c.v[9], 0x03);
    }

    #[test]
    fn test_xor() {
        let mut c = Chip8::new();
        c.v[11] = 0xAA;
        c.v[12] = 0x55;
        c.xor(11, 12);
        assert_eq!(c.v[11], 0xFF);
    }

    #[test]
    fn test_sub_no_borrow() {
        let mut c = Chip8::new();
        c.v[1] = 0x20;
        c.v[2] = 0x10;
        c.sub(1, 2);
        assert_eq!(c.v[1], 0x10);
        assert_eq!(c.v[0xF], 1);
    }

    #[test]
    fn test_sub_with_borrow() {
        let mut c = Chip8::new();
        c.v[3] = 0x10;
        c.v[4] = 0x20;
        c.sub(3, 4);
        assert_eq!(c.v[3], 0xF0);
        assert_eq!(c.v[0xF], 0);
    }

    #[test]
    fn test_subn_no_borrow() {
        let mut c = Chip8::new();
        c.v[5] = 0x10;
        c.v[6] = 0x30;
        c.subn(5, 6);
        assert_eq!(c.v[5], 0x20);
        assert_eq!(c.v[0xF], 1);
    }

    #[test]
    fn test_subn_with_borrow() {
        let mut c = Chip8::new();
        c.v[7] = 0x30;
        c.v[8] = 0x10;
        c.subn(7, 8);
        assert_eq!(c.v[7], 0xE0);
        assert_eq!(c.v[0xF], 0);
    }

    #[test]
    fn test_shr() {
        let mut c = Chip8::new();
        c.v[9] = 0b10101010;
        c.shr(9);
        assert_eq!(c.v[9], 0b01010101);
        assert_eq!(c.v[0xF], 0);
    }

    #[test]
    fn test_shr_lsb_set() {
        let mut c = Chip8::new();
        c.v[10] = 0b10101011;
        c.shr(10);
        assert_eq!(c.v[10], 0b01010101);
        assert_eq!(c.v[0xF], 1);
    }

    #[test]
    fn test_shl() {
        let mut c = Chip8::new();
        c.v[11] = 0b01010101;
        c.shl(11);
        assert_eq!(c.v[11], 0b10101010);
        assert_eq!(c.v[0xF], 0);
    }

    #[test]
    fn test_shl_msb_set() {
        let mut c = Chip8::new();
        c.v[12] = 0b10101010;
        c.shl(12);
        assert_eq!(c.v[12], 0b01010100);
        assert_eq!(c.v[0xF], 1);
    }

    #[test]
    fn test_se_vx_byte_equal() {
        let mut c = Chip8::new();
        c.pc = 0x200;
        c.v[1] = 0x42;
        c.se_vx_byte(1, 0x42);
        assert_eq!(c.pc, 0x202);
    }

    #[test]
    fn test_se_vx_byte_not_equal() {
        let mut c = Chip8::new();
        c.pc = 0x200;
        c.v[2] = 0x42;
        c.se_vx_byte(2, 0x43);
        assert_eq!(c.pc, 0x200);
    }

    #[test]
    fn test_sne_vx_byte_equal() {
        let mut c = Chip8::new();
        c.pc = 0x200;
        c.v[3] = 0x42;
        c.sne_vx_byte(3, 0x42);
        assert_eq!(c.pc, 0x200);
    }

    #[test]
    fn test_sne_vx_byte_not_equal() {
        let mut c = Chip8::new();
        c.pc = 0x200;
        c.v[4] = 0x42;
        c.sne_vx_byte(4, 0x43);
        assert_eq!(c.pc, 0x202);
    }

    #[test]
    fn test_se_vx_vy_equal() {
        let mut c = Chip8::new();
        c.pc = 0x200;
        c.v[5] = 0x55;
        c.v[6] = 0x55;
        c.se_vx_vy(5, 6);
        assert_eq!(c.pc, 0x202);
    }

    #[test]
    fn test_sne_vx_vy_not_equal() {
        let mut c = Chip8::new();
        c.pc = 0x200;
        c.v[7] = 0x55;
        c.v[8] = 0x66;
        c.sne_vx_vy(7, 8);
        assert_eq!(c.pc, 0x202);
    }

    #[test]
    fn test_jp() {
        let mut c = Chip8::new();
        c.jp(0x345);
        assert_eq!(c.pc, 0x345);
    }

    #[test]
    fn test_call_and_ret() {
        let mut c = Chip8::new();
        c.pc = 0x300;
        c.call(0x400);
        assert_eq!(c.stack[0], 0x300);
        assert_eq!(c.sp, 1);
        assert_eq!(c.pc, 0x400);
        
        c.ret();
        assert_eq!(c.pc, 0x300);
        assert_eq!(c.sp, 0);
    }

    #[test]
    fn test_ld_b_vx() {
        let mut c = Chip8::new();
        c.v[0] = 123;
        c.i = 0x300;
        c.ld_b_vx(0);
        assert_eq!(c.mem[0x300], 1);
        assert_eq!(c.mem[0x301], 2);
        assert_eq!(c.mem[0x302], 3);
    }

    #[test]
    fn test_ld_ii_vx_and_ld_vx_ii() {
        let mut c = Chip8::new();
        c.i = 0x300;
        
        for idx in 0..=7usize {
            c.v[idx] = (idx * 11) as u8;
        }
        c.ld_ii_vx(7);
        
        for idx in 0..16usize {
            c.v[idx] = 0;
        }
        
        c.ld_vx_ii(7);
        for idx in 0..=7usize {
            assert_eq!(c.v[idx], (idx * 11) as u8);
        }
    }

    #[test]
    fn test_ld_dt_vx_and_ld_vx_dt() {
        let mut c = Chip8::new();
        c.v[0] = 0x42;
        c.ld_dt_vx(0);
        assert_eq!(c.dt, 0x42);
        
        c.v[1] = 0x00;
        c.ld_vx_dt(1);
        assert_eq!(c.v[1], 0x42);
    }

    #[test]
    fn test_ld_st_vx() {
        let mut c = Chip8::new();
        c.v[2] = 0x55;
        c.ld_st_vx(2);
        assert_eq!(c.st, 0x55);
    }

    #[test]
    fn test_add_i_vx() {
        let mut c = Chip8::new();
        c.i = 0x100;
        c.v[3] = 0x50;
        c.add_i_vx(3);
        assert_eq!(c.i, 0x150);
    }

    #[test]
    fn test_jp_v0_addr() {
        let mut c = Chip8::new();
        c.v[0] = 0x10;
        c.jp_v0_addr(0x300);
        assert_eq!(c.pc, 0x310);
    }

    #[test]
    fn test_rnd() {
        let mut c = Chip8::new();
        c.rnd(0, 0xFF);
        // just verify it doesn't panic and sets v[0]
        let _val = c.v[0];
    }

    #[test]
    fn test_rnd_mask() {
        let mut c = Chip8::new();
        c.rnd(1, 0x0F);
        assert!(c.v[1] <= 0x0F);
    }

    #[test]
    fn test_drw_simple_draw() {
        let mut c = Chip8::new();
        c.v[0] = 0;  // X坐标
        c.v[1] = 0;  // Y坐标
        
        // 设置精灵：一行8个像素全亮
        c.i = 0x300;
        c.mem[0x300] = 0xFF;
        
        c.drw(0, 1, 1);
        
        // 第0行的8个像素应该全为true
        for col in 0..8 {
            assert!(c.framebuffer[0][col], "Pixel at [0][{}] should be lit", col);
        }
        // VF应为0（无碰撞）
        assert_eq!(c.v[0xF], 0);
        assert!(c.need_refresh);
    }

    #[test]
    fn test_drw_collision_detection() {
        let mut c = Chip8::new();
        c.v[0] = 0;
        c.v[1] = 0;
        
        // 第一次绘制
        c.i = 0x300;
        c.mem[0x300] = 0x80;  // 10000000
        c.drw(0, 1, 1);
        
        assert_eq!(c.v[0xF], 0, "First draw should have no collision");
        assert!(c.framebuffer[0][0], "Pixel [0][0] should be lit");
        
        // 第二次绘制相同的精灵（XOR会擦除）
        c.drw(0, 1, 1);
        
        assert_eq!(c.v[0xF], 1, "Second draw should detect collision");
        assert!(!c.framebuffer[0][0], "Pixel [0][0] should be erased");
    }

    #[test]
    fn test_drw_multi_row() {
        let mut c = Chip8::new();
        c.v[0] = 0;
        c.v[1] = 0;
        
        // 绘制2行精灵
        c.i = 0x300;
        c.mem[0x300] = 0xFF;  // 行0：11111111
        c.mem[0x301] = 0xF0;  // 行1：11110000
        
        c.drw(0, 1, 2);
        
        // 检查行0
        for col in 0..8 {
            assert!(c.framebuffer[0][col]);
        }
        
        // 检查行1
        for col in 0..4 {
            assert!(c.framebuffer[1][col]);
        }
        for col in 4..8 {
            assert!(!c.framebuffer[1][col]);
        }
        
        assert_eq!(c.v[0xF], 0);
    }

    #[test]
    fn test_drw_bit_pattern() {
        let mut c = Chip8::new();
        c.v[0] = 0;
        c.v[1] = 0;
        
        // 交替模式：10101010
        c.i = 0x300;
        c.mem[0x300] = 0xAA;
        
        c.drw(0, 1, 1);
        
        // 偶数列(0,2,4,6)应该亮，奇数列(1,3,5,7)应该灭
        for col in 0..8 {
            let expected = (col % 2) == 0;
            assert_eq!(c.framebuffer[0][col], expected,
                "Column {} should be {}", col, expected);
        }
    }

    #[test]
    fn test_drw_x_wrap() {
        let mut c = Chip8::new();
        c.v[0] = 62;  // X接近右边界（64-2）
        c.v[1] = 0;
        
        c.i = 0x300;
        c.mem[0x300] = 0xFF;  // 8个像素
        
        c.drw(0, 1, 1);
        
        // X=62,63应该亮，然后环绕到X=0,1应该亮
        assert!(c.framebuffer[0][62]);
        assert!(c.framebuffer[0][63]);
        assert!(c.framebuffer[0][0]);
        assert!(c.framebuffer[0][1]);
    }

    #[test]
    fn test_drw_y_wrap() {
        let mut c = Chip8::new();
        c.v[0] = 0;
        c.v[1] = 31;  // Y在最后一行
        
        c.i = 0x300;
        c.mem[0x300] = 0xFF;  // 第0行
        c.mem[0x301] = 0xFF;  // 第1行
        
        c.drw(0, 1, 2);
        
        // 第一行应该在y=31，第二行应该在y=0（环绕）
        for col in 0..8 {
            assert!(c.framebuffer[31][col]);
            assert!(c.framebuffer[0][col]);
        }
    }

    #[test]
    fn test_drw_offset_position() {
        let mut c = Chip8::new();
        c.v[0] = 10;  // X = 10
        c.v[1] = 5;   // Y = 5
        
        c.i = 0x300;
        c.mem[0x300] = 0x80;  // 10000000 - 只有第一个像素
        
        c.drw(0, 1, 1);
        
        // 只有[5][10]应该亮
        for y in 0..32 {
            for x in 0..64 {
                if y == 5 && x == 10 {
                    assert!(c.framebuffer[y][x]);
                } else {
                    assert!(!c.framebuffer[y][x], "Unexpected pixel at [{}][{}]", y, x);
                }
            }
        }
    }

    #[test]
    fn test_drw_partial_collision() {
        let mut c = Chip8::new();
        c.v[0] = 0;
        c.v[1] = 0;
        
        // 先绘制第一个图案
        c.i = 0x300;
        c.mem[0x300] = 0xF0;  // 11110000
        c.drw(0, 1, 1);
        assert_eq!(c.v[0xF], 0);
        
        // 绘制重叠的图案
        c.mem[0x300] = 0x0F;  // 00001111（与前一个部分重叠）
        c.drw(0, 1, 1);
        
        // VF应该为0（只有不重叠的像素被点亮）
        assert_eq!(c.v[0xF], 0);
        
        // 绘制完全重叠的图案
        c.mem[0x300] = 0xF0;  // 11110000（与第一个相同）
        c.drw(0, 1, 1);
        
        // VF应该为1（前4个像素被擦除）
        assert_eq!(c.v[0xF], 1);
    }
}
