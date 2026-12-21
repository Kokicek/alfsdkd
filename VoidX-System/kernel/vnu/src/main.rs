
#![no_std]
#![no_main]

mod console;
mod mm;
mod system_info;

pub(crate) use console::serial::{
    write_str as serial_write_str,
    write_hex as serial_write_hex,
    write_dec as serial_write_dec,
};

use core::panic::PanicInfo;

// Limine base revision request.
#[used]
static mut LIMINE_BASE_REVISION: [u64; 3] = [
    0xf9562b2d5c95a6c8,
    0x6a7b384944536bdc,
    3,
];

// Limine stack size request.
#[repr(C)]
struct LimineStackSizeRequest {
    id: [u64; 4],
    revision: u64,
    response: *mut LimineStackSizeResponse,
    stack_size: u64,
}

#[repr(C)]
struct LimineStackSizeResponse {
    revision: u64,
}

#[used]
static mut LIMINE_STACK_SIZE_REQUEST: LimineStackSizeRequest =
    LimineStackSizeRequest {
        id: [
            0xc7b1dd30df4c8b88,
            0x0a82e883a194f07b,
            0x224ef0460a8e8926,
            0xe1cb0fc25f46ea3d,
        ],
        revision: 0,
        response: core::ptr::null_mut(),
        stack_size: 64 * 1024,
    };

// PMM stress tests.
pub fn run_pmm_tests() {
    console::terminal::write_str("\r\n=== VNU PMM STRESS TEST ===\r\n");

    const TEST_COUNT: usize = 16;
    let mut pages = [0u64; TEST_COUNT];
    let mut allocated = 0usize;
    let initial_free = mm::pmm::free_pages();

    // Test 1: allocate 16 pages.
    console::terminal::write_str("[1] Allocating 16 pages... ");

    while allocated < TEST_COUNT {
        match mm::pmm::allocate_page() {
            Some(address) => {
                pages[allocated] = address;
                allocated += 1;
            }
            None => break,
        }
    }

    if allocated != TEST_COUNT {
        console::terminal::write_str("FAIL\r\n");
        console::terminal::write_str("Allocation stopped at: ");
        console::terminal::write_u64(allocated as u64);
        console::terminal::write_str("\r\n");

        for address in pages.iter().take(allocated) {
            mm::pmm::free_page(*address);
        }

        return;
    }

    console::terminal::write_str("PASS\r\n");

    // Test 2: verify unique addresses.
    console::terminal::write_str("[2] Checking unique addresses... ");

    let mut unique = true;

    for i in 0..TEST_COUNT {
        for j in (i + 1)..TEST_COUNT {
            if pages[i] == pages[j] {
                unique = false;
            }
        }
    }

    console::terminal::write_str(if unique { "PASS\r\n" } else { "FAIL\r\n" });

    // Test 3: release all pages.
    console::terminal::write_str("[3] Releasing 16 pages... ");

    let mut released = true;

    for address in pages {
        if !mm::pmm::free_page(address) {
            released = false;
        }
    }

    console::terminal::write_str(if released { "PASS\r\n" } else { "FAIL\r\n" });

    // Test 4: reject double-free.
    console::terminal::write_str("[4] Double-free protection... ");

    let double_free_rejected = !mm::pmm::free_page(pages[0]);

    console::terminal::write_str(
        if double_free_rejected { "PASS\r\n" } else { "FAIL\r\n" }
    );

    // Test 5: reject address zero.
    console::terminal::write_str("[5] Reserved address protection... ");

    let zero_rejected = !mm::pmm::free_page(0);

    console::terminal::write_str(
        if zero_rejected { "PASS\r\n" } else { "FAIL\r\n" }
    );

    // Test 6: reject bootloader-reclaimable memory.
    console::terminal::write_str("[6] Unmanaged memory protection... ");

    let unmanaged_rejected = !mm::pmm::free_page(0x1000);

    console::terminal::write_str(
        if unmanaged_rejected { "PASS\r\n" } else { "FAIL\r\n" }
    );

    // Test 7: reject unaligned addresses.
    console::terminal::write_str("[7] Unaligned address protection... ");

    let unaligned_rejected = !mm::pmm::free_page(pages[1] + 1);

    console::terminal::write_str(
        if unaligned_rejected { "PASS\r\n" } else { "FAIL\r\n" }
    );

    // Final accounting.
    let final_free = mm::pmm::free_pages();

    console::terminal::write_str("Initial free pages: ");
    console::terminal::write_u64(initial_free);
    console::terminal::write_str("\r\nFinal free pages: ");
    console::terminal::write_u64(final_free);
    console::terminal::write_str("\r\n");

    console::terminal::write_str(
        if initial_free == final_free {
            "Memory accounting: PASS\r\n"
        } else {
            "Memory accounting: FAIL\r\n"
        }
    );

    console::terminal::write_str("=== PMM STRESS TEST COMPLETE ===\r\n");
}

// VNU kernel entry point.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    console::serial::initialize();
    let framebuffer_ready = console::framebuffer::initialize();
    console::terminal::initialize();

    serial_write_str("\r\nVoidX VNU v0.1\r\n");
    serial_write_str("Think Outside the Box\r\n");
    serial_write_str(if framebuffer_ready {
        "Framebuffer initialization: PASS\r\n"
    } else {
        "Framebuffer unavailable; serial console remains active\r\n"
    });
    serial_write_str("Kernel entry reached.\r\n");

    let stack_response = unsafe {
        core::ptr::addr_of!(LIMINE_STACK_SIZE_REQUEST.response).read()
    };

    if stack_response.is_null() {
        serial_write_str("WARNING: Limine stack response missing.\r\n");
    } else {
        serial_write_str("Limine stack response received.\r\n");
    }

    // Memory Map subsystem.
    mm::memory_map::inspect_memory_map();

    // Physical Memory Manager.
    serial_write_str("\r\n=== VNU PMM ===\r\n");

    if mm::pmm::initialize() {
        serial_write_str("PMM initialization: PASS\r\n");
        serial_write_str("Free pages: ");
        serial_write_dec(mm::pmm::free_pages());
        serial_write_str("\r\n");

        run_pmm_tests();
    } else {
        serial_write_str("PMM initialization: FAIL\r\n");
    }

    serial_write_str("=== VNU PMM COMPLETE ===\r\n");

    serial_write_str("\r\nVNU initialization finished.\r\n");

    // Present detected hardware information before entering the shell.
    console::terminal::initialize();
    system_info::print_dashboard();
    console::terminal::write_line("");
    console::terminal::write_line("Press ENTER to open the VNU terminal...");

    loop {
        if console::terminal::read_char() == b'\n' {
            break;
        }
    }

    // The boot dashboard is a separate full-screen stage.
    // Clear it only after the user confirms with ENTER.
    console::terminal::clear();
    console::shell::run();
}

// Kernel panic handler.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial_write_str("\r\nVNU KERNEL PANIC - CODE VNU-0001\r\n");
    console::framebuffer::panic_screen(info);
}
