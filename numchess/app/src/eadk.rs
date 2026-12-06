use core::ffi::c_char;


#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}


#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point {
    pub x: u16,
    pub y: u16,
}


extern "C" {
    fn eadk_display_push_rect(rect: Rect, pixels: *const u16);
    fn eadk_display_push_rect_uniform(rect: Rect, color: u16);
    fn eadk_display_draw_string(text: *const c_char, point: Point, large_font: bool, text_color: u16, background_color: u16);
    fn eadk_keyboard_scan() -> u64;
    fn eadk_timing_millis() -> u64;
    fn eadk_timing_msleep(ms: u32);
    fn eadk_random() -> u32;
}


pub const KEY_LEFT: u8 = 0;
pub const KEY_UP: u8 = 1;
pub const KEY_DOWN: u8 = 2;
pub const KEY_RIGHT: u8 = 3;
pub const KEY_OK: u8 = 4;
pub const KEY_BACK: u8 = 5;
pub const KEY_EXE: u8 = 52;


pub fn push_rect(rect: Rect, pixels: &[u16]) {
    if pixels.len() >= rect.width as usize * rect.height as usize {
        unsafe { eadk_display_push_rect(rect, pixels.as_ptr()) }
    }
}

pub fn push_rect_uniform(rect: Rect, color: u16) {
    unsafe { eadk_display_push_rect_uniform(rect, color) }
}

pub fn draw_string(text: &[u8], x: u16, y: u16, large: bool, fg: u16, bg: u16) {
    let mut buf = [0u8; 48];
    let n = text.len().min(47);
    buf[..n].copy_from_slice(&text[..n]);
    unsafe { eadk_display_draw_string(buf.as_ptr() as *const c_char, Point { x, y }, large, fg, bg) }
}

pub fn keyboard_scan() -> u64 {
    unsafe { eadk_keyboard_scan() }
}

pub fn millis() -> u64 {
    unsafe { eadk_timing_millis() }
}

pub fn msleep(ms: u32) {
    unsafe { eadk_timing_msleep(ms) }
}

pub fn random() -> u32 {
    unsafe { eadk_random() }
}


pub fn key_down(state: u64, key: u8) -> bool {
    (state >> key) & 1 != 0
}
