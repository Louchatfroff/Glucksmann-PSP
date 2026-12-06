#![no_std]
#![no_main]

mod eadk;

use core::ptr::addr_of_mut;
use numchess_engine::ui::{Game, Gfx, Key, Sys};


#[used]
#[link_section = ".rodata.eadk_app_name"]
pub static EADK_APP_NAME: [u8; 9] = *b"NumChess\0";

#[used]
#[link_section = ".rodata.eadk_api_level"]
pub static EADK_APP_API_LEVEL: u32 = 0;

const ICON: &[u8] = include_bytes!("../icon.nwi");

#[used]
#[link_section = ".rodata.eadk_app_icon"]
pub static EADK_APP_ICON: [u8; ICON.len()] = *include_bytes!("../icon.nwi");


static mut GAME: Game = Game::new();


struct Display;

impl Gfx for Display {
    fn fill(&mut self, x: u16, y: u16, w: u16, h: u16, c: u16) {
        eadk::push_rect_uniform(eadk::Rect { x, y, width: w, height: h }, c);
    }

    fn blit(&mut self, x: u16, y: u16, w: u16, h: u16, px: &[u16]) {
        eadk::push_rect(eadk::Rect { x, y, width: w, height: h }, px);
    }

    fn text(&mut self, x: u16, y: u16, s: &[u8], fg: u16, bg: u16, large: bool) {
        eadk::draw_string(s, x, y, large, fg, bg);
    }
}


struct Input {
    prev: u64,
    repeat_key: Key,
    repeat_at: u64,
}

const WATCHED: [(u8, Key); 7] = [
    (eadk::KEY_OK, Key::Ok),
    (eadk::KEY_EXE, Key::Exe),
    (eadk::KEY_BACK, Key::Back),
    (eadk::KEY_LEFT, Key::Left),
    (eadk::KEY_RIGHT, Key::Right),
    (eadk::KEY_UP, Key::Up),
    (eadk::KEY_DOWN, Key::Down),
];

fn bit_of(k: Key) -> u8 {
    match k {
        Key::Left => eadk::KEY_LEFT,
        Key::Right => eadk::KEY_RIGHT,
        Key::Up => eadk::KEY_UP,
        Key::Down => eadk::KEY_DOWN,
        Key::Ok => eadk::KEY_OK,
        Key::Back => eadk::KEY_BACK,
        _ => eadk::KEY_EXE,
    }
}

fn arrow(k: Key) -> bool {
    matches!(k, Key::Left | Key::Right | Key::Up | Key::Down)
}

impl Sys for Input {
    fn millis(&mut self) -> u64 {
        eadk::millis()
    }

    fn random(&mut self) -> u32 {
        eadk::random()
    }

    fn key(&mut self, timeout_ms: u32) -> Key {
        let start = eadk::millis();
        loop {
            let st = eadk::keyboard_scan();
            let fresh = st & !self.prev;
            self.prev = st;
            for (bit, key) in WATCHED {
                if eadk::key_down(fresh, bit) {
                    self.repeat_key = key;
                    self.repeat_at = eadk::millis() + 380;
                    return key;
                }
            }
            if arrow(self.repeat_key) && eadk::key_down(st, bit_of(self.repeat_key)) {
                let now = eadk::millis();
                if now >= self.repeat_at {
                    self.repeat_at = now + 90;
                    return self.repeat_key;
                }
            } else {
                self.repeat_key = Key::None;
            }
            if eadk::millis().wrapping_sub(start) >= timeout_ms as u64 {
                return Key::None;
            }
            eadk::msleep(8);
        }
    }
}


fn clock() -> u64 {
    if eadk::key_down(eadk::keyboard_scan(), eadk::KEY_BACK) {
        u64::MAX
    } else {
        eadk::millis()
    }
}


#[no_mangle]
pub extern "C" fn main() {
    let game = unsafe { &mut *addr_of_mut!(GAME) };
    game.init(eadk::random() ^ (eadk::millis() as u32));
    game.s.set_clock(clock);
    let mut gfx = Display;
    let mut input = Input { prev: u64::MAX, repeat_key: Key::None, repeat_at: 0 };
    while game.step(&mut gfx, &mut input) {}
}


#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        eadk::msleep(100);
    }
}
