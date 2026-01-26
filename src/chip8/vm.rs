use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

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


const CYCLES_PER_FRAME: isize = 16666; // in microseconds
pub struct Chip8 {
    mem: [u8; 4096],
    v: [u8; 16],
    i: u16,
    pc: usize,
    sp: usize, // point to the next empty slot
    stack: [u16; 16],
    rng: StdRng,
    dt: u8,    // delay timer
    st: u8,    // sound timer
    cycles: isize,
    // display: Box<dyn Display>,
    // input: Box<dyn Input>,
}

impl Chip8 {
    pub fn new() -> Self {
        Chip8 {
            mem: [0; 4096],
            v: [0; 16],
            i: 0,
            pc: 0x200,
            sp: 0,
            stack: [0; 16],
            rng: StdRng::from_entropy(),
            dt: 0,
            st: 0,
            cycles: CYCLES_PER_FRAME,
        }
    }

    #[allow(deprecated)]
    fn sys(&mut self, _addr: u16) {}

    fn cls(&mut self) {
        self.cycles -= 109;
        todo!("CLS unimplemented!");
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
        todo!("DRW unimplemented!")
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
        todo!("LD F,VX unimplemented!");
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
    
    pub fn run_frame(&mut self) {
        self.cycles = CYCLES_PER_FRAME;
        while self.cycles > 0 {
            self.step();
        }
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
}
