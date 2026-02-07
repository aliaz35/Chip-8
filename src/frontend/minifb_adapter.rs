use super::Chip8Adapter;
use minifb::{Window, WindowOptions, Key};
use rodio::{OutputStream, OutputStreamBuilder, Sink, Source, source::SineWave};

const KEY_MAP: [Key; 16] = [
    Key::X, Key::Key1, Key::Key2, Key::Key3,
    Key::Q, Key::W, Key::E, Key::A,
    Key::S, Key::D, Key::Z, Key::C,
    Key::Key4, Key::R, Key::F, Key::V,
];
pub struct MinifbAdapter {
    // graphic members (minifb native)
    window: Window,
    scale: usize,
    fb: Vec<u32>,
    width: usize,
    height: usize,
    
    // audio members (rodio)
    _stream_handle: OutputStream,
    sink: Sink,
    is_beeping: bool,
}

const WHITE: u32 = 0xFFFFFFFF; // White
const BLACK: u32 = 0x00000000; // Black


impl MinifbAdapter {
    pub fn new(scale: usize) -> Self {
        // minifb setup
        let width = 64 * scale;
        let height = 32 * scale;
        let mut window = Window::new(
            "CHIP-8",
            width,
            height,
            WindowOptions {
                scale: minifb::Scale::X1,
                ..WindowOptions::default()
            },
        ).expect("failed to create window with minifb frontend");

        window.set_target_fps(60);

        // rodio setup
        
        // let (_stream, handle) = OutputStream::try_default()
        //     .expect("failed to open audio device");

        // let sink = Sink::try_new(&handle)
        //     .expect("failed to create audio sink");
        // let source = SineWave::new(440.)
        //     .amplify(0.2)
        //     .repeat_infinite();
        let stream_handle = OutputStreamBuilder::open_default_stream()
            .expect("failed to op default audio stream");
        let sink = Sink::connect_new(&stream_handle.mixer());
        let source = SineWave::new(440.)
            .amplify(0.2)
            .repeat_infinite();
        sink.append(source);
        sink.pause();


        Self {
            window: window,
            scale: scale,
            fb: vec![0; width * height],
            width: width,
            height: height,
            _stream_handle: stream_handle,
            sink: sink,
            is_beeping: false,
        }
    }
    
    pub fn is_open(&self) -> bool {
        self.window.is_open()
    }
    
    fn scale_from_fb(&mut self, framebuffer: &[[bool; 64]; 32]) {
        for y in 0..32usize {
            for x in 0..64usize {
                for dx in 0..self.scale {
                    for dy in 0..self.scale {
                        let py = y * self.scale + dy;
                        let px = x * self.scale + dx;
                        self.fb[py * self.width + px] = if framebuffer[y][x] { WHITE } else { BLACK };
                    }
                }
            }
        }
    }
    
    pub fn present(&mut self) {
        self.window
            .update_with_buffer(&self.fb, self.width, self.height)
            .expect("failed to present window with minifb frontend");
    }
    
}

impl Chip8Adapter for MinifbAdapter {
    fn refresh(&mut self, framebuffer: &[[bool; 64]; 32]) {
        self.scale_from_fb(framebuffer);
        self.present();
    }
    
    fn should_quit(&self) -> bool {
        !self.window.is_open() || self.window.is_key_down(Key::Escape)
    }
    
    fn keys_down(&self) -> [bool; 16] {
        let mut ret = [false; 16];
        for (i, &key) in KEY_MAP.iter().enumerate() {
            if self.window.is_key_down(key) {
                ret[i] = true;
            }
        }
        
        ret
    }
    
    fn pump_events(&mut self) {
        self.window.update();
    }
    
    fn set_beep(&mut self, should_beep: bool) {
        if !self.is_beeping && should_beep {
            self.sink.play();
            self.is_beeping = true;
        } else if self.is_beeping && !should_beep {
            self.sink.pause();
            self.is_beeping = false;
        }
    }
}