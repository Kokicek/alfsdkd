
use core::ptr;

const MEMMAP_USABLE: u64 = 0;
const MEMMAP_RESERVED: u64 = 1;
const MEMMAP_ACPI_RECLAIMABLE: u64 = 2;
const MEMMAP_ACPI_NVS: u64 = 3;
const MEMMAP_BAD_MEMORY: u64 = 4;
const MEMMAP_BOOTLOADER_RECLAIMABLE: u64 = 5;
const MEMMAP_EXECUTABLE_AND_MODULES: u64 = 6;
const MEMMAP_FRAMEBUFFER: u64 = 7;
const MEMMAP_RESERVED_MAPPED: u64 = 8;

#[repr(C)]
struct LimineMemmapRequest {
    id: [u64; 4],
    revision: u64,
    response: *mut LimineMemmapResponse,
}

#[repr(C)]
struct LimineMemmapResponse {
    revision: u64,
    entry_count: u64,
    entries: *mut *mut LimineMemmapEntry,
}

#[repr(C)]
struct LimineMemmapEntry {
    base: u64,
    length: u64,
    kind: u64,
}

#[used]
static mut LIMINE_MEMMAP_REQUEST: LimineMemmapRequest =
    LimineMemmapRequest {
        id: [
            0xc7b1dd30df4c8b88,
            0x0a82e883a194f07b,
            0x67cf3d9d378a806f,
            0xe304acdfc50c3c62,
        ],
        revision: 0,
        response: ptr::null_mut(),
    };

fn memory_type_name(kind: u64) -> &'static str {
    match kind {
        MEMMAP_USABLE => "USABLE",
        MEMMAP_RESERVED => "RESERVED",
        MEMMAP_ACPI_RECLAIMABLE => "ACPI_RECLAIM",
        MEMMAP_ACPI_NVS => "ACPI_NVS",
        MEMMAP_BAD_MEMORY => "BAD_MEMORY",
        MEMMAP_BOOTLOADER_RECLAIMABLE => "BOOT_RECLAIM",
        MEMMAP_EXECUTABLE_AND_MODULES => "KERNEL_MODULES",
        MEMMAP_FRAMEBUFFER => "FRAMEBUFFER",
        MEMMAP_RESERVED_MAPPED => "RESERVED_MAPPED",
        _ => "UNKNOWN",
    }
}

pub fn inspect_memory_map() {
    crate::serial_write_str("\r\n=== VNU MEMORY MAP ===\r\n");

    let response = unsafe {
        ptr::addr_of!(LIMINE_MEMMAP_REQUEST.response).read()
    };

    if response.is_null() {
        crate::serial_write_str("ERROR: Memory Map response missing.\r\n");
        return;
    }

    unsafe {
        let map = &*response;

        if map.entries.is_null() || map.entry_count == 0 {
            crate::serial_write_str("ERROR: Invalid Memory Map entries.\r\n");
            return;
        }

        if map.entry_count > 4096 {
            crate::serial_write_str("ERROR: Too many Memory Map entries.\r\n");
            return;
        }

        crate::serial_write_str("Entries: ");
        crate::serial_write_dec(map.entry_count);
        crate::serial_write_str("\r\n");

        let mut errors = 0u64;
        let mut usable_total = 0u64;

        // Pass 1: validate individual regions.
        for i in 0..map.entry_count {
            let entry_ptr = ptr::read(map.entries.add(i as usize));

            if entry_ptr.is_null() {
                crate::serial_write_str("ERROR: Null entry pointer at index ");
                crate::serial_write_dec(i);
                crate::serial_write_str("\r\n");
                errors += 1;
                continue;
            }

            let entry = &*entry_ptr;

            if entry.length == 0 {
                crate::serial_write_str("ERROR: Zero-length region at index ");
                crate::serial_write_dec(i);
                crate::serial_write_str("\r\n");
                errors += 1;
            }

            if entry.base.checked_add(entry.length).is_none() {
                crate::serial_write_str("ERROR: Address overflow at index ");
                crate::serial_write_dec(i);
                crate::serial_write_str("\r\n");
                errors += 1;
            }

            if entry.kind == MEMMAP_USABLE {
                match usable_total.checked_add(entry.length) {
                    Some(total) => usable_total = total,
                    None => {
                        crate::serial_write_str(
                            "ERROR: Usable memory sum overflow.\r\n",
                        );
                        errors += 1;
                    }
                }
            }
        }

        // Pass 2: detect overlapping regions.
        for i in 0..map.entry_count {
            let a_ptr = ptr::read(map.entries.add(i as usize));

            if a_ptr.is_null() {
                continue;
            }

            let a = &*a_ptr;

            if a.length == 0 {
                continue;
            }

            let Some(a_end) = a.base.checked_add(a.length) else {
                continue;
            };

            for j in (i + 1)..map.entry_count {
                let b_ptr = ptr::read(map.entries.add(j as usize));

                if b_ptr.is_null() {
                    continue;
                }

                let b = &*b_ptr;

                if b.length == 0 {
                    continue;
                }

                let Some(b_end) = b.base.checked_add(b.length) else {
                    continue;
                };

                if a.base < b_end && b.base < a_end {
                    crate::serial_write_str("ERROR: Regions overlap: ");
                    crate::serial_write_dec(i);
                    crate::serial_write_str(" and ");
                    crate::serial_write_dec(j);
                    crate::serial_write_str("\r\n");

                    errors += 1;
                }
            }
        }

        // Pass 3: print the map.
        for i in 0..map.entry_count {
            let entry_ptr = ptr::read(map.entries.add(i as usize));

            if entry_ptr.is_null() {
                continue;
            }

            let entry = &*entry_ptr;

            crate::serial_write_str("[");
            crate::serial_write_dec(i);
            crate::serial_write_str("] BASE=");
            crate::serial_write_hex(entry.base);
            crate::serial_write_str(" LENGTH=");
            crate::serial_write_dec(entry.length);
            crate::serial_write_str(" TYPE=");
            crate::serial_write_str(memory_type_name(entry.kind));
            crate::serial_write_str("\r\n");
        }

        crate::serial_write_str("\r\nUsable memory: ");
        crate::serial_write_dec(usable_total);
        crate::serial_write_str(" bytes (");
        crate::serial_write_dec(usable_total / (1024 * 1024));
        crate::serial_write_str(" MiB)\r\n");

        crate::serial_write_str("Validation errors: ");
        crate::serial_write_dec(errors);
        crate::serial_write_str("\r\n");

        if errors == 0 {
            crate::serial_write_str("Memory Map validation: PASS\r\n");
        } else {
            crate::serial_write_str("Memory Map validation: FAIL\r\n");
        }

        crate::serial_write_str("=== MEMORY MAP COMPLETE ===\r\n");
    }

}

pub fn for_each_usable_region(
    mut callback: impl FnMut(u64, u64),
) -> bool {
    let response = unsafe {
        core::ptr::addr_of!(LIMINE_MEMMAP_REQUEST.response).read()
    };

    if response.is_null() {
        return false;
    }

    unsafe {
        let map = &*response;

        if map.entries.is_null()
            || map.entry_count == 0
            || map.entry_count > 4096
        {
            return false;
        }

        for index in 0..map.entry_count {
            let entry_ptr =
                core::ptr::read(map.entries.add(index as usize));

            if entry_ptr.is_null() {
                return false;
            }

            let entry = &*entry_ptr;

            if entry.length == 0
                || entry.base.checked_add(entry.length).is_none()
            {
                return false;
            }

            if entry.kind == MEMMAP_USABLE {
                callback(entry.base, entry.length);
            }
        }
    }

    true
}

