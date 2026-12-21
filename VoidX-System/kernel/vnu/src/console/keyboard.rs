use core::arch::asm;

const STATUS_PORT: u16 = 0x64;
const DATA_PORT: u16 = 0x60;

unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    unsafe {
        asm!("in al, dx", in("dx") port, out("al") value,
             options(nomem, nostack, preserves_flags));
    }
    value
}

fn read_scancode() -> u8 {
    loop {
        if unsafe { inb(STATUS_PORT) } & 1 != 0 {
            return unsafe { inb(DATA_PORT) };
        }
        core::hint::spin_loop();
    }
}

fn translate(code: u8, shift: bool) -> Option<u8> {
    let plain = match code {
        0x02 => b'1', 0x03 => b'2', 0x04 => b'3', 0x05 => b'4',
        0x06 => b'5', 0x07 => b'6', 0x08 => b'7', 0x09 => b'8',
        0x0A => b'9', 0x0B => b'0', 0x0C => b'-', 0x0D => b'=',
        0x0E => 8, 0x10 => b'q', 0x11 => b'w', 0x12 => b'e',
        0x13 => b'r', 0x14 => b't', 0x15 => b'y', 0x16 => b'u',
        0x17 => b'i', 0x18 => b'o', 0x19 => b'p', 0x1A => b'[',
        0x1B => b']', 0x1C => b'\n',
        0x1E => b'a', 0x1F => b's', 0x20 => b'd', 0x21 => b'f',
        0x22 => b'g', 0x23 => b'h', 0x24 => b'j', 0x25 => b'k',
        0x26 => b'l', 0x27 => b';', 0x28 => 39, 0x29 => b'`',
        0x2B => 92,
        0x2C => b'z', 0x2D => b'x', 0x2E => b'c', 0x2F => b'v',
        0x30 => b'b', 0x31 => b'n', 0x32 => b'm', 0x33 => b',',
        0x34 => b'.', 0x35 => b'/', 0x39 => b' ',
        _ => return None,
    };
    if !shift { return Some(plain); }
    Some(match plain {
        b'a'..=b'z' => plain - 32,
        b'1' => b'!', b'2' => b'@', b'3' => b'#', b'4' => b'$',
        b'5' => b'%', b'6' => b'^', b'7' => b'&', b'8' => b'*',
        b'9' => b'(', b'0' => b')', b'-' => b'_', b'=' => b'+',
        b'[' => b'{', b']' => b'}', b';' => b':', 39 => 34,
        96 => b'~', 92 => b'|', b',' => b'<', b'.' => b'>',
        b'/' => b'?', other => other,
    })
}

pub fn read_char() -> u8 {
    let mut shift = false;
    loop {
        let code = read_scancode();
        match code {
            0x2A | 0x36 => { shift = true; continue; }
            0xAA | 0xB6 => { shift = false; continue; }
            0xE0 => continue,
            value if value & 0x80 != 0 => continue,
            _ => {}
        }
        if let Some(character) = translate(code, shift) { return character; }
    }
}