
use super::memory_map;

pub const PAGE_SIZE: u64 = 4096;

// Temporary prototype limit: 4 GiB of physical address space.
const MAX_PHYSICAL_MEMORY: u64 = 4 * 1024 * 1024 * 1024;
const MAX_PAGES: usize = (MAX_PHYSICAL_MEMORY / PAGE_SIZE) as usize;
const BITMAP_WORDS: usize = MAX_PAGES / 64;

// ALLOCATED: 1 = occupied, 0 = free.
// MANAGED:   1 = managed by PMM, 0 = outside PMM control.
static mut ALLOCATED: [u64; BITMAP_WORDS] = [u64::MAX; BITMAP_WORDS];
static mut MANAGED: [u64; BITMAP_WORDS] = [0; BITMAP_WORDS];

static mut FREE_PAGES: u64 = 0;
static mut INITIALIZED: bool = false;

unsafe fn read_bitmap(
    bitmap: *mut u64,
    index: usize,
) -> u64 {
    unsafe {
        bitmap.add(index).read()
    }
}

unsafe fn write_bitmap(
    bitmap: *mut u64,
    index: usize,
    value: u64,
) {
    unsafe {
        bitmap.add(index).write(value);
    }
}

unsafe fn add_usable_region(base: u64, length: u64) {
    let Some(region_end) = base.checked_add(length) else {
        return;
    };

    let Some(aligned_start) = base.checked_add(PAGE_SIZE - 1) else {
        return;
    };

    // Only fully contained 4 KiB pages are usable.
    let first_page = aligned_start / PAGE_SIZE;
    let last_page = region_end / PAGE_SIZE;

    let first_page = first_page as usize;
    let last_page = core::cmp::min(last_page, MAX_PAGES as u64) as usize;

    if first_page >= last_page || first_page >= MAX_PAGES {
        return;
    }

    let allocated_ptr =
        core::ptr::addr_of_mut!(ALLOCATED).cast::<u64>();

    let managed_ptr =
        core::ptr::addr_of_mut!(MANAGED).cast::<u64>();

    for page in first_page..last_page {
        let word_index = page / 64;
        let bit_mask = 1u64 << (page % 64);

        unsafe {
            let managed_word = read_bitmap(managed_ptr, word_index);

            // Avoid counting the same page twice.
            if managed_word & bit_mask != 0 {
                continue;
            }

            write_bitmap(
                managed_ptr,
                word_index,
                managed_word | bit_mask,
            );

            let allocated_word =
                read_bitmap(allocated_ptr, word_index);

            write_bitmap(
                allocated_ptr,
                word_index,
                allocated_word & !bit_mask,
            );

            let free_pages_ptr =
                core::ptr::addr_of_mut!(FREE_PAGES);

            free_pages_ptr.write(free_pages_ptr.read() + 1);
        }
    }
}

pub fn initialize() -> bool {
    unsafe {
        let allocated_ptr =
            core::ptr::addr_of_mut!(ALLOCATED).cast::<u8>();

        let managed_ptr =
            core::ptr::addr_of_mut!(MANAGED).cast::<u8>();

        // Initially, every page is occupied.
        core::ptr::write_bytes(
            allocated_ptr,
            0xFF,
            BITMAP_WORDS * core::mem::size_of::<u64>(),
        );

        // No pages are managed yet.
        core::ptr::write_bytes(
            managed_ptr,
            0,
            BITMAP_WORDS * core::mem::size_of::<u64>(),
        );

        core::ptr::addr_of_mut!(FREE_PAGES).write(0);
        core::ptr::addr_of_mut!(INITIALIZED).write(false);
    }

    if !memory_map::for_each_usable_region(
        |base, length| unsafe {
            add_usable_region(base, length);
        },
    ) {
        return false;
    }

    unsafe {
        core::ptr::addr_of_mut!(INITIALIZED).write(true);
    }

    true
}

pub fn free_pages() -> u64 {
    unsafe {
        if !core::ptr::addr_of!(INITIALIZED).read() {
            return 0;
        }

        core::ptr::addr_of!(FREE_PAGES).read()
    }
}

pub fn allocate_page() -> Option<u64> {
    unsafe {
        if !core::ptr::addr_of!(INITIALIZED).read() {
            return None;
        }

        let allocated_ptr =
            core::ptr::addr_of_mut!(ALLOCATED).cast::<u64>();

        for word_index in 0..BITMAP_WORDS {
            let word = read_bitmap(allocated_ptr, word_index);

            if word == u64::MAX {
                continue;
            }

            // Find the first zero bit.
            let bit_index = (!word).trailing_zeros() as usize;
            let bit_mask = 1u64 << bit_index;

            write_bitmap(
                allocated_ptr,
                word_index,
                word | bit_mask,
            );

            let free_pages_ptr =
                core::ptr::addr_of_mut!(FREE_PAGES);

            free_pages_ptr.write(free_pages_ptr.read() - 1);

            let page_index = word_index * 64 + bit_index;

            return Some(page_index as u64 * PAGE_SIZE);
        }
    }

    None
}

pub fn free_page(address: u64) -> bool {
    if address % PAGE_SIZE != 0 {
        return false;
    }

    let page_index = (address / PAGE_SIZE) as usize;

    if page_index >= MAX_PAGES {
        return false;
    }

    let word_index = page_index / 64;
    let bit_mask = 1u64 << (page_index % 64);

    unsafe {
        if !core::ptr::addr_of!(INITIALIZED).read() {
            return false;
        }

        let managed_ptr =
            core::ptr::addr_of_mut!(MANAGED).cast::<u64>();

        let allocated_ptr =
            core::ptr::addr_of_mut!(ALLOCATED).cast::<u64>();

        let managed_word = read_bitmap(managed_ptr, word_index);
        let allocated_word = read_bitmap(allocated_ptr, word_index);

        // Reject pages outside PMM control.
        if managed_word & bit_mask == 0 {
            return false;
        }

        // Reject double-free and already-free pages.
        if allocated_word & bit_mask == 0 {
            return false;
        }

        write_bitmap(
            allocated_ptr,
            word_index,
            allocated_word & !bit_mask,
        );

        let free_pages_ptr =
            core::ptr::addr_of_mut!(FREE_PAGES);

        free_pages_ptr.write(free_pages_ptr.read() + 1);
    }

    true
}

pub fn managed_pages() -> u64 {
    unsafe {
        if !core::ptr::addr_of!(INITIALIZED).read() {
            return 0;
        }
        let managed_ptr = core::ptr::addr_of!(MANAGED).cast::<u64>();
        let mut total = 0u64;
        for index in 0..BITMAP_WORDS {
            total += read_bitmap(managed_ptr as *mut u64, index).count_ones() as u64;
        }
        total
    }
}
