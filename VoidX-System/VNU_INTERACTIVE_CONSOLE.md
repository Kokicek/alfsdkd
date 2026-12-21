# VNU Interactive Console (prototype)

This document describes the first interactive console implementation in the VNU kernel.

## Startup flow

1. Initialize COM1 serial output.
2. Request a Limine RGB framebuffer and initialize the text renderer when a compatible 32-bpp framebuffer is available.
3. Validate the Limine memory map and initialize the physical memory manager.
4. Run the existing PMM stress tests.
5. Display a hardware-information dashboard.
6. Wait for Enter from the PS/2 keyboard.
7. Enter the VNU command loop.

COM1 output is retained. Terminal output is mirrored to COM1 so the serial log remains useful for debugging.

## Hardware information

The dashboard reports values obtained from hardware or bootloader interfaces:

- CPU brand string: CPUID extended leaves 0x80000002–0x80000004.
- Logical processors per package: CPUID leaf 1 EBX[23:16].
- Usable physical memory: sum of Limine memory-map regions marked usable.
- PMM managed and free memory: current VNU PMM bitmap accounting. The prototype PMM manages physical addresses below 4 GiB.
- Framebuffer dimensions: Limine framebuffer response.

These values are not estimates of installed DIMM capacity. Usable memory is the amount exposed as usable by the bootloader. The PMM-managed range is currently capped at 4 GiB.

CPU utilization, CPU temperature, clock frequency, GPU model/usage/temperature, storage devices and network statistics are not implemented. They must not be presented as detected values until dedicated drivers or measurement facilities exist.

## Keyboard and display limitations

- Keyboard input currently polls the legacy PS/2 controller (ports 0x64/0x60).
- The keymap is US QWERTY and uses the conventional Set-1 make/break scancodes expected by the current QEMU test setup.
- The framebuffer renderer currently accepts 32-bpp RGB framebuffers.
- COM1 remains the diagnostic output path. Keyboard input is currently PS/2, not serial input.

## Commands

| Command | Description |
|---|---|
| `help` | List commands |
| `clear` | Clear the framebuffer terminal |
| `info` | Re-read and display hardware information |
| `mem` | Display usable and PMM memory accounting |
| `tests` | Run PMM allocation and safety tests again |
| `version` | Display VNU version |
| `echo TEXT` | Print text |

## Known prototype limitations

- No scheduler or timer-based periodic refresh exists yet. The dashboard is a startup snapshot; `info` and `mem` query current values when invoked.
- No line history, cursor editing, Unicode, serial input, shell scripting, filesystem commands or process management.
- The PS/2 polling loop is intentionally simple and can block if no keyboard is available.
- Framebuffer support is intentionally limited to the format described above.

## Build and manual test

From the repository root:

```powershell
cargo build -p vnu
if ($LASTEXITCODE -ne 0) { throw "VNU build failed" }
```

Copy the resulting kernel to the ISO staging directory, rebuild the ISO with the existing Limine/xorriso process, and boot QEMU with a visible display and keyboard. Keep `-serial stdio` enabled to retain the COM1 log.

At the startup dashboard, press Enter and test `help`, `info`, `mem`, `tests`, `echo hello` and `clear`.
