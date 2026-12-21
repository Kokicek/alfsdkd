use core::ptr;

#[repr(C)]
struct LimineFramebufferRequest {
    id: [u64; 4],
    revision: u64,
    response: *mut LimineFramebufferResponse,
}
#[repr(C)]
struct LimineFramebufferResponse {
    revision: u64,
    framebuffer_count: u64,
    framebuffers: *mut *mut LimineFramebuffer,
}
#[repr(C)]
struct LimineFramebuffer {
    address: *mut u8,
    width: u64,
    height: u64,
    pitch: u64,
    bpp: u16,
    memory_model: u8,
    red_mask_size: u8,
    red_mask_shift: u8,
    green_mask_size: u8,
    green_mask_shift: u8,
    blue_mask_size: u8,
    blue_mask_shift: u8,
    unused_mask_size: u8,
    unused_mask_shift: u8,
    edid_size: u64,
    edid: *mut u8,
    mode_count: u64,
    modes: *mut *mut u8,
}

#[used]
static mut FRAMEBUFFER_REQUEST: LimineFramebufferRequest = LimineFramebufferRequest {
    id: [
        0xc7b1dd30df4c8b88, 0x0a82e883a194f07b,
        0x9d5827dcd881dd75, 0xa3148604f6fab11b,
    ],
    revision: 0,
    response: ptr::null_mut(),
};

#[derive(Clone, Copy)]
struct Framebuffer {
    address: *mut u8,
    width: usize,
    height: usize,
    pitch: usize,
    red_size: u8,
    red_shift: u8,
    green_size: u8,
    green_shift: u8,
    blue_size: u8,
    blue_shift: u8,
}
static mut ACTIVE: Option<Framebuffer> = None;

pub fn initialize() -> bool {
    let response = unsafe { ptr::addr_of!(FRAMEBUFFER_REQUEST.response).read() };
    if response.is_null() { return false; }
    unsafe {
        let response = &*response;
        if response.framebuffer_count == 0 || response.framebuffers.is_null() { return false; }
        let first = ptr::read(response.framebuffers);
        if first.is_null() { return false; }
        let fb = &*first;
        if fb.address.is_null() || fb.width < 80 || fb.height < 80
            || fb.bpp != 32 || fb.memory_model != 1 || fb.pitch < fb.width * 4 {
            return false;
        }
        ptr::addr_of_mut!(ACTIVE).write(Some(Framebuffer {
            address: fb.address, width: fb.width as usize, height: fb.height as usize,
            pitch: fb.pitch as usize, red_size: fb.red_mask_size, red_shift: fb.red_mask_shift,
            green_size: fb.green_mask_size, green_shift: fb.green_mask_shift,
            blue_size: fb.blue_mask_size, blue_shift: fb.blue_mask_shift,
        }));
    }
    clear();
    true
}

pub fn dimensions() -> Option<(usize, usize)> {
    unsafe { ptr::addr_of!(ACTIVE).read().map(|fb| (fb.width, fb.height)) }
}

fn channel(value: u8, size: u8, shift: u8) -> u32 {
    if size == 0 { return 0; }
    let max = (1u32 << size) - 1;
    (((value as u32 * max) / 255) & max) << shift
}
fn color(fb: Framebuffer, r: u8, g: u8, b: u8) -> u32 {
    channel(r, fb.red_size, fb.red_shift)
        | channel(g, fb.green_size, fb.green_shift)
        | channel(b, fb.blue_size, fb.blue_shift)
}
fn pixel(fb: Framebuffer, x: usize, y: usize, value: u32) {
    if x >= fb.width || y >= fb.height { return; }
    unsafe { fb.address.add(y * fb.pitch + x * 4).cast::<u32>().write_volatile(value); }
}

pub fn clear() {
    let Some(fb) = (unsafe { ptr::addr_of!(ACTIVE).read() }) else { return; };
    let black = color(fb, 0, 0, 0);
    for y in 0..fb.height {
        for x in 0..fb.width { pixel(fb, x, y, black); }
    }
}

pub fn draw_char(x: usize, y: usize, byte: u8) {
    let Some(fb) = (unsafe { ptr::addr_of!(ACTIVE).read() }) else { return; };
    let fg = color(fb, 205, 215, 225);
    let bg = color(fb, 0, 0, 0);
    draw_glyph(fb, x, y, byte, fg, bg, 2);
}

pub fn scroll_one_line() {
    let Some(fb) = (unsafe { ptr::addr_of!(ACTIVE).read() }) else { return; };
    const LINE_HEIGHT: usize = 16;
    if fb.height <= LINE_HEIGHT { clear(); return; }
    unsafe {
        ptr::copy(
            fb.address.add(LINE_HEIGHT * fb.pitch),
            fb.address,
            (fb.height - LINE_HEIGHT) * fb.pitch,
        );
    }
    let bg = color(fb, 0, 0, 0);
    for y in (fb.height - LINE_HEIGHT)..fb.height {
        for x in 0..fb.width { pixel(fb, x, y, bg); }
    }
}

fn draw_glyph(fb: Framebuffer, x: usize, y: usize, byte: u8, fg: u32, bg: u32, scale: usize) {
    let rows = glyph(byte.to_ascii_uppercase());
    for row in 0..7 {
        for col in 0..5 {
            let value = if (rows[row] & (1 << (4 - col))) != 0 { fg } else { bg };
            for sy in 0..scale {
                for sx in 0..scale {
                    pixel(fb, x + col * scale + sx, y + row * scale + sy, value);
                }
            }
        }
    }
}

/// Display a fatal kernel error. This path does not use the normal terminal or allocator.
pub fn panic_screen(info: &core::panic::PanicInfo<'_>) -> ! {
    use core::fmt::Write;

    let Some(fb) = (unsafe { ptr::addr_of!(ACTIVE).read() }) else {
        loop { core::hint::spin_loop(); }
    };

    let red = color(fb, 110, 0, 0);
    let dark_red = color(fb, 76, 0, 0);
    let white = color(fb, 255, 255, 255);
    for y in 0..fb.height {
        for x in 0..fb.width { pixel(fb, x, y, red); }
    }

    struct PanicWriter { fb: Framebuffer, x: usize, y: usize, fg: u32, bg: u32 }
    impl core::fmt::Write for PanicWriter {
        fn write_str(&mut self, text: &str) -> core::fmt::Result {
            for byte in text.bytes() {
                if byte == b'\n' {
                    self.x = 24;
                    self.y += 20;
                    continue;
                }
                if self.x + 12 > self.fb.width {
                    self.x = 24;
                    self.y += 20;
                }
                if self.y + 16 > self.fb.height { break; }
                draw_glyph(self.fb, self.x, self.y, byte, self.fg, self.bg, 2);
                self.x += 12;
            }
            Ok(())
        }
    }

    let mut writer = PanicWriter { fb, x: 24, y: 24, fg: white, bg: dark_red };
    let _ = writer.write_str("VOIDX VNU - KERNEL PANIC");
    writer.y += 28;
    writer.x = 24;
    let _ = writer.write_str("PANIC CODE: VNU-0001");
    writer.y += 24;
    writer.x = 24;
    let _ = writer.write_str("THE KERNEL HAS HALTED.");
    writer.y += 32;
    writer.x = 24;
    let _ = writer.write_str("DIAGNOSTIC INFORMATION:");
    writer.y += 20;
    writer.x = 24;
    let _ = write!(&mut writer, "{}", info);

    loop { core::hint::spin_loop(); }
}

fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'A' => [14,17,17,31,17,17,17], b'B' => [30,17,17,30,17,17,30],
        b'C' => [14,17,16,16,16,17,14], b'D' => [30,17,17,17,17,17,30],
        b'E' => [31,16,16,30,16,16,31], b'F' => [31,16,16,30,16,16,16],
        b'G' => [14,17,16,23,17,17,15], b'H' => [17,17,17,31,17,17,17],
        b'I' => [14,4,4,4,4,4,14], b'J' => [7,2,2,2,18,18,12],
        b'K' => [17,18,20,24,20,18,17], b'L' => [16,16,16,16,16,16,31],
        b'M' => [17,27,21,21,17,17,17], b'N' => [17,25,21,19,17,17,17],
        b'O' => [14,17,17,17,17,17,14], b'P' => [30,17,17,30,16,16,16],
        b'Q' => [14,17,17,17,21,18,13], b'R' => [30,17,17,30,20,18,17],
        b'S' => [15,16,16,14,1,1,30], b'T' => [31,4,4,4,4,4,4],
        b'U' => [17,17,17,17,17,17,14], b'V' => [17,17,17,17,17,10,4],
        b'W' => [17,17,17,21,21,21,10], b'X' => [17,17,10,4,10,17,17],
        b'Y' => [17,17,10,4,4,4,4], b'Z' => [31,1,2,4,8,16,31],
        b'0' => [14,17,19,21,25,17,14], b'1' => [4,12,4,4,4,4,14],
        b'2' => [14,17,1,2,4,8,31], b'3' => [30,1,1,14,1,1,30],
        b'4' => [2,6,10,18,31,2,2], b'5' => [31,16,16,30,1,1,30],
        b'6' => [14,16,16,30,17,17,14], b'7' => [31,1,2,4,8,8,8],
        b'8' => [14,17,17,14,17,17,14], b'9' => [14,17,17,15,1,1,14],
        b':' => [0,4,4,0,4,4,0], b'.' => [0,0,0,0,0,12,12],
        b',' => [0,0,0,0,4,4,8], b'-' => [0,0,0,31,0,0,0],
        b'_' => [0,0,0,0,0,0,31], b'/' => [1,2,2,4,8,8,16],
        92 => [16,8,8,4,2,2,1], b'>' => [16,8,4,2,4,8,16],
        b'<' => [1,2,4,8,4,2,1], b'=' => [0,31,0,31,0,0,0],
        b'+' => [0,4,4,31,4,4,0], b'!' => [4,4,4,4,4,0,4],
        b'?' => [14,17,1,2,4,0,4], b'(' => [2,4,8,8,8,4,2],
        b')' => [8,4,2,2,2,4,8], b'[' => [14,8,8,8,8,8,14],
        b']' => [14,2,2,2,2,2,14], b'#' => [10,31,10,10,31,10,0],
        b'%' => [17,2,4,8,16,17,0], b'*' => [0,21,14,31,14,21,0],
        b' ' => [0; 7], _ => [31,17,5,9,4,0,4],
    }
}