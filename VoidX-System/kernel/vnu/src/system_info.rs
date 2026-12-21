use core::arch::x86_64::__cpuid;

pub fn cpu_brand(buffer: &mut [u8; 48]) -> bool {
    if unsafe { __cpuid(0x8000_0000) }.eax < 0x8000_0004 { return false; }
    for index in 0..3 {
        let result = unsafe { __cpuid(0x8000_0002 + index) };
        let values = [result.eax, result.ebx, result.ecx, result.edx];
        for (register_index, value) in values.iter().enumerate() {
            let offset = index as usize * 16 + register_index * 4;
            buffer[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
    }
    true
}

pub fn logical_processors() -> u32 {
    (unsafe { __cpuid(1) }.ebx >> 16) & 0xFF
}

pub fn usable_memory_bytes() -> u64 {
    let mut total = 0u64;
    let valid = crate::mm::memory_map::for_each_usable_region(|_, length| {
        total = total.saturating_add(length);
    });
    if valid { total } else { 0 }
}

pub fn print_dashboard() {
    use crate::console::terminal as term;
    term::write_line("================================================");
    term::write_line("                 VOIDX VNU v0.1");
    term::write_line("                THINK OUTSIDE THE BOX");
    term::write_line("================================================");
    term::write_line("");
    term::write_line("SYSTEM INFORMATION");

    let mut brand = [0u8; 48];
    if cpu_brand(&mut brand) {
        let end = brand.iter().rposition(|byte| *byte != b' ' && *byte != 0)
            .map(|index| index + 1).unwrap_or(0);
        let text = core::str::from_utf8(&brand[..end]).unwrap_or("Unknown CPU");
        term::write_str("CPU                    ");
        term::write_line(text);
    } else {
        term::write_line("CPU                    Unknown");
    }

    term::write_str("LOGICAL PROCESSORS/PKG ");
    term::write_str_u32(logical_processors());
    term::write_line("");

    let usable = usable_memory_bytes();
    term::write_str("USABLE MEMORY          ");
    term::write_u64(usable / (1024 * 1024));
    term::write_line(" MiB (Limine memory map)");

    let free = crate::mm::pmm::free_pages().saturating_mul(crate::mm::pmm::PAGE_SIZE);
    let managed = crate::mm::pmm::managed_pages().saturating_mul(crate::mm::pmm::PAGE_SIZE);
    term::write_str("PMM MANAGED MEMORY     ");
    term::write_u64(managed / (1024 * 1024));
    term::write_line(" MiB (4 GiB prototype cap)");
    term::write_str("PMM FREE MEMORY        ");
    term::write_u64(free / (1024 * 1024));
    term::write_line(" MiB");

    if let Some((width, height)) = crate::console::framebuffer::dimensions() {
        term::write_str("FRAMEBUFFER            ");
        term::write_u64(width as u64);
        term::write_str("x");
        term::write_u64(height as u64);
        term::write_line(" / 32 bpp");
    } else {
        term::write_line("FRAMEBUFFER            Not detected");
    }
    term::write_line("BOOT                   Limine / x86_64");
    term::write_line("KERNEL                 VNU v0.1");
    term::write_line("");
    term::write_line("Telemetry note: CPU temperature, utilization and GPU stats");
    term::write_line("are not exposed by the current prototype.");
    term::write_line("");
    term::write_line("Press ENTER to open the VNU terminal...");
}

pub fn print_memory() {
    use crate::console::terminal as term;
    let usable = usable_memory_bytes();
    let free = crate::mm::pmm::free_pages().saturating_mul(crate::mm::pmm::PAGE_SIZE);
    term::write_line("MEMORY STATUS");
    term::write_str("Usable physical regions: ");
    term::write_u64(usable / (1024 * 1024));
    term::write_line(" MiB");
    term::write_str("PMM free: ");
    term::write_u64(free / (1024 * 1024));
    term::write_line(" MiB");
    let managed = crate::mm::pmm::managed_pages().saturating_mul(crate::mm::pmm::PAGE_SIZE);
    term::write_str("PMM managed: ");
    term::write_u64(managed / (1024 * 1024));
    term::write_line(" MiB");
    term::write_str("PMM allocated: ");
    term::write_u64(managed.saturating_sub(free) / (1024 * 1024));
    term::write_line(" MiB");
}