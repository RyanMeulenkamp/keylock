# KeyLock

Embedded Rust firmware for the [Digispark](http://digistump.com/products/1) (ATtiny85) that turns a toggle switch into a USB keyboard shortcut. Toggling the switch sends **Win+Esc**.

USB HID is handled by [V-USB](https://github.com/obdev/v-usb) (software USB via C/ASM FFI); all application logic is written in Rust.

## Wiring

Connect a toggle switch between **P0 (PB0)** and **GND**. The internal pull-up resistor is enabled, so no external resistor is needed.

## Prerequisites

- Rust nightly toolchain (installed automatically via `rust-toolchain.toml`)
- `avr-gcc`, `avr-objcopy`, `avr-size` (AVR toolchain)
- `micronucleus` (Digispark flasher)

On Arch Linux:

```sh
pacman -S avr-gcc avr-libc micronucleus
```

## Building

```sh
git clone --recursive https://github.com/<you>/keylock.git
cd keylock
make build
```

If you cloned without `--recursive`, initialize the V-USB submodule first:

```sh
git submodule update --init
```

## Flashing

```sh
make flash
```

Plug in the Digispark within 5 seconds of running the command.

## Customising the key combination

Edit the constants at the top of `src/main.rs`:

```rust
const MOD_LEFT_GUI: u8 = 0x08;
const KEY_ESC: u8 = 0x29;
```

Modifier bits: `0x01` LCtrl, `0x02` LShift, `0x04` LAlt, `0x08` LGui, `0x10` RCtrl, `0x20` RShift, `0x40` RAlt, `0x80` RGui. Keycodes follow the [USB HID usage table](https://usb.org/sites/default/files/hut1_4.pdf#chapter.10).

## Project structure

```
src/main.rs          Rust firmware (GPIO, debounce, USB init, HID keystroke logic)
csrc/usb_keyboard.c  Thin C wrappers for V-USB macros (4 functions)
csrc/usbconfig.h     V-USB hardware configuration for the Digispark
csrc/startup.S       .init9 trampoline (bridges AVR crt0 to Rust entry point)
vendor/v-usb/        V-USB library (git submodule)
```

## License

This project is licensed under the [MIT License](LICENSE).

Note: the bundled [V-USB](vendor/v-usb/) library is licensed under [GNU GPLv2+](vendor/v-usb/License.txt).
