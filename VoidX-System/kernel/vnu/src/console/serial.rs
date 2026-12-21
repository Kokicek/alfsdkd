
use core::arch::asm;

// COM1 serial port.
const COM1: u16 = 0x3F8;
const COM1_INTERRUPT_ENABLE: u16 = COM1 + 1;
const COM1_LINE_CONTROL: u16 = COM1 + 3;
const COM1_FIFO_CONTROL: u16 = COM1 + 2;
const COM1_MODEM_CONTROL: u16 = COM1 + 4;
const COM1_LINE_STATUS: u16 = COM1 + 5;

unsafe fn outb(port: u16, value: u8) {
    unsafe {
        asm!(
            "out dx, al",
            in("dx") port,
            in("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }
}

unsafe fn inb(port: u16) -> u8 {
    let value: u8;

    unsafe {
        asm!(
            "in al, dx",
            in("dx") port,
            out("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }

    value
}

/// Initialize the COM1 serial port.
pub fn initialize() {
    unsafe {
        outb(COM1_INTERRUPT_ENABLE, 0x00);
        outb(COM1_LINE_CONTROL, 0x80);
        outb(COM1, 0x01);
        outb(COM1_INTERRUPT_ENABLE, 0x00);
        outb(COM1_LINE_CONTROL, 0x03);
        outb(COM1_FIFO_CONTROL, 0xC7);
        outb(COM1_MODEM_CONTROL, 0x0B);
    }
}

/// Write one byte to COM1.
pub fn write_byte(byte: u8) {
    unsafe {
        let mut timeout = 1_000_000;

        while inb(COM1_LINE_STATUS) & 0x20 == 0 {
            if timeout == 0 {
                return;
            }

            timeout -= 1;
        }

        outb(COM1, byte);
    }
}

/// Write a string to COM1.
pub fn write_str(text: &str) {
    for byte in text.bytes() {
        write_byte(byte);
    }
}

/// Write a hexadecimal value.
pub fn write_hex(value: u64) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";

    write_str("0x");

    for shift in (0..16).rev() {
        let digit = ((value >> (shift * 4)) & 0xF) as usize;
        write_byte(HEX[digit]);
    }
}

/// Write a decimal value.
pub fn write_dec(mut value: u64) {
    let mut buffer = [0u8; 20];
    let mut position = buffer.len();

    if value == 0 {
        write_byte(b'0');
        return;
    }

    while value > 0 {
        position -= 1;
        buffer[position] = b'0' + (value % 10) as u8;
        value /= 10;
    }

    for byte in &buffer[position..] {
        write_byte(*byte);
    }
}
