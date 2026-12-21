use super::{framebuffer, keyboard, serial};

static mut CURSOR_X: usize = 0;
static mut CURSOR_Y: usize = 0;

fn newline() {
    unsafe { CURSOR_X = 0; CURSOR_Y += 8; }
    if let Some((_, height)) = framebuffer::dimensions() {
        if unsafe { CURSOR_Y + 8 > height } {
            framebuffer::scroll_one_line();
            unsafe { CURSOR_Y = height.saturating_sub(8); }
        }
    }
}

fn put(byte: u8) {
    match byte {
        b'\r' => unsafe { CURSOR_X = 0; },
        b'\n' => newline(),
        8 => {
            let x = unsafe { CURSOR_X };
            if x >= 8 {
                unsafe { CURSOR_X = x - 8; }
                framebuffer::draw_char(x - 8, unsafe { CURSOR_Y }, b' ');
            }
        }
        _ => {
            if let Some((width, _)) = framebuffer::dimensions() {
                if unsafe { CURSOR_X + 8 > width } { newline(); }
                framebuffer::draw_char(unsafe { CURSOR_X }, unsafe { CURSOR_Y }, byte);
                unsafe { CURSOR_X += 8; }
            }
        }
    }
}

pub fn initialize() {
    unsafe { CURSOR_X = 0; CURSOR_Y = 0; }
    framebuffer::clear();
}

pub fn write_str(value: &str) {
    serial::write_str(value);
    for byte in value.bytes() { put(byte); }
}
pub fn write_line(value: &str) { write_str(value); write_str("\r\n"); }
pub fn write_u64(mut value: u64) {
    let mut buffer = [0u8; 20];
    let mut position = buffer.len();
    if value == 0 {
        write_str("0");
        return;
    }
    while value > 0 {
        position -= 1;
        buffer[position] = b'0' + (value % 10) as u8;
        value /= 10;
    }
    if let Ok(text) = core::str::from_utf8(&buffer[position..]) {
        write_str(text);
    }
}
pub fn write_str_u32(value: u32) { write_u64(value as u64); }

pub fn clear() {
    framebuffer::clear();
    unsafe { CURSOR_X = 0; CURSOR_Y = 0; }
    serial::write_str("\r\n[VNU terminal cleared]\r\n");
}

pub fn read_line(buffer: &mut [u8]) -> usize {
    let mut length = 0usize;
    loop {
        let character = keyboard::read_char();
        match character {
            b'\n' => { write_str("\r\n"); return length; }
            8 => if length > 0 {
                length -= 1;
                write_str("\x08 \x08");
            },
            b'\t' => {},
            byte if (32..=126).contains(&byte) => if length < buffer.len() {
                buffer[length] = byte;
                length += 1;
                let one = [byte];
                if let Ok(text) = core::str::from_utf8(&one) { write_str(text); }
            },
            _ => {},
        }
    }
}

pub fn read_char() -> u8 { keyboard::read_char() }