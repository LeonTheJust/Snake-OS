# SnakeOS

SnakeOS is a small x86-64 operating system kernel written in Rust (`no_std`) and run in QEMU.

I started it to get a better understanding of what happens underneath the programs I normally write: interrupts, memory management, hardware input, and how those pieces fit together. It's still an experimental kernel, but it now has an interactive terminal and a basic filesystem running entirely in RAM.

## Features

- **Memory management:** Physical frame allocation from the bootloader memory map, virtual memory mapping with x86-64 paging, and a custom bump allocator managing a 64 KiB heap.
- **Interrupts and hardware:** GDT, IDT, TSS, basic exception handling, timer interrupts, PS/2 keyboard input, and serial logging.
- **Terminal:** Text rendering with an 8x8 bitmap font (scaled 3x), keyboard scancode decoding, command input, Enter, and Backspace.
- **Filesystem:** A small RAM filesystem supporting nested directories and file creation, lookup, reading, writing, listing, and deletion. The current implementation supports 16 files and 16 directories in addition to the root directory, with names up to 16 bytes and file contents up to 256 bytes.

Use `createdir notes` to create a directory and `cd notes` to enter it. Use `cd ..` to go up or `cd /` to return to the root. `ls` shows files and directories in the current directory.

## Demo



https://github.com/user-attachments/assets/21951440-54ee-4071-aefb-adb3bd7c1881



## Build and run

You'll need a Rust nightly toolchain and QEMU (`qemu-system-x86_64`) installed. From the repository root:

```sh
cargo run
```

The build script creates a BIOS boot image, and the launcher starts QEMU with serial output connected to the host terminal.

## Limitations

- The filesystem is in memory, so files and directories disappear after a reboot.
- The heap uses a bump allocator, so freed allocations are not reclaimed.
- Terminal input and rendering are basic, and there is no userspace or process scheduling.

The goal is to keep learning about systems programming by building and improving the kernel one subsystem at a time.
