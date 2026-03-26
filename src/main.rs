#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]

use core::panic::PanicInfo;
use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

// ATtiny85 port B registers (data-space addresses).
const PINB: *const u8 = 0x36 as *const u8;
const DDRB: *mut u8 = 0x37 as *mut u8;
const PORTB: *mut u8 = 0x38 as *mut u8;

// Toggle switch is wired between PB0 and GND.
const SWITCH_PIN: u8 = 0;

// USB HID modifier / keycode for Win+Esc.
const MOD_LEFT_GUI: u8 = 0x08;
const KEY_ESC: u8 = 0x29;

// Debounce: number of consecutive 10 ms ticks the new level must be stable.
const DEBOUNCE_TICKS: u8 = 5; // ~50 ms

const REPORT_LEN: u8 = 8;

// ---- USB HID report descriptor (63 bytes, standard boot keyboard) ----

#[no_mangle]
#[link_section = ".progmem.data"]
pub static usbDescriptorHidReport: [u8; 63] = [
    0x05, 0x01, //  Usage Page (Generic Desktop)
    0x09, 0x06, //  Usage (Keyboard)
    0xA1, 0x01, //  Collection (Application)
    0x05, 0x07, //    Usage Page (Keyboard/Keypad)
    0x19, 0xE0, //    Usage Minimum (Left Control)
    0x29, 0xE7, //    Usage Maximum (Right GUI)
    0x15, 0x00, //    Logical Minimum (0)
    0x25, 0x01, //    Logical Maximum (1)
    0x75, 0x01, //    Report Size (1)
    0x95, 0x08, //    Report Count (8)
    0x81, 0x02, //    Input (Data, Variable, Absolute) — modifier byte
    0x95, 0x01, //    Report Count (1)
    0x75, 0x08, //    Report Size (8)
    0x81, 0x01, //    Input (Constant) — reserved byte
    0x95, 0x05, //    Report Count (5)
    0x75, 0x01, //    Report Size (1)
    0x05, 0x08, //    Usage Page (LEDs)
    0x19, 0x01, //    Usage Minimum (Num Lock)
    0x29, 0x05, //    Usage Maximum (Kana)
    0x91, 0x02, //    Output (Data, Variable, Absolute) — LED report
    0x95, 0x01, //    Report Count (1)
    0x75, 0x03, //    Report Size (3)
    0x91, 0x01, //    Output (Constant) — LED padding
    0x95, 0x06, //    Report Count (6)
    0x75, 0x08, //    Report Size (8)
    0x15, 0x00, //    Logical Minimum (0)
    0x25, 0x65, //    Logical Maximum (101)
    0x05, 0x07, //    Usage Page (Keyboard/Keypad)
    0x19, 0x00, //    Usage Minimum (0)
    0x29, 0x65, //    Usage Maximum (101)
    0x81, 0x00, //    Input (Data, Array) — keycodes
    0xC0,       //  End Collection
];

// ---- Shared state ----

// Keyboard report: [modifier, reserved, keycode0..5].
// Also read by usbFunctionSetup (below) when the host requests GET_REPORT.
static mut KEYBOARD_REPORT: [u8; REPORT_LEN as usize] = [0; REPORT_LEN as usize];

static mut IDLE_RATE: u8 = 0;

// ---- V-USB FFI ----

extern "C" {
    // V-USB functions (real C functions, callable directly).
    fn usbInit();
    fn usbPoll();
    fn usbSetInterrupt(data: *const u8, len: u8);

    // V-USB global: pointer returned to the host for control transfers.
    static mut usbMsgPtr: *mut u8;

    // Wrappers for V-USB macros (defined in usb_keyboard.c).
    fn vusb_device_disconnect();
    fn vusb_device_connect();
    fn vusb_interrupt_is_ready() -> u8;

    // avr-libc _delay_ms(1) wrapper.
    fn avr_delay_1ms();
}

// ---- V-USB callback (called from V-USB's C code) ----

// USB HID class request constants.
const USBRQ_TYPE_MASK: u8 = 0x60;
const USBRQ_TYPE_CLASS: u8 = 0x20;
const USBRQ_HID_GET_REPORT: u8 = 0x01;
const USBRQ_HID_GET_IDLE: u8 = 0x02;
const USBRQ_HID_SET_IDLE: u8 = 0x0A;

/// V-USB setup callback.  Called from C when the host sends a control request.
#[no_mangle]
pub unsafe extern "C" fn usbFunctionSetup(data: *mut u8) -> u8 {
    let bm_request_type = *data;
    let b_request = *data.add(1);

    if (bm_request_type & USBRQ_TYPE_MASK) == USBRQ_TYPE_CLASS {
        match b_request {
            USBRQ_HID_GET_REPORT => {
                usbMsgPtr = addr_of_mut!(KEYBOARD_REPORT).cast();
                return REPORT_LEN;
            }
            USBRQ_HID_GET_IDLE => {
                usbMsgPtr = addr_of_mut!(IDLE_RATE);
                return 1;
            }
            USBRQ_HID_SET_IDLE => {
                IDLE_RATE = *data.add(3); // wValue high byte
                return 0;
            }
            _ => {}
        }
    }
    0
}

// ---- Application logic ----

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {}
}

/// Delay for `ms` milliseconds, keeping USB alive.
unsafe fn delay_ms(ms: u16) {
    for _ in 0..ms {
        avr_delay_1ms();
        usbPoll();
    }
}

/// Send a complete keystroke (press + release) over USB HID.
unsafe fn send_keystroke(modifier: u8, keycode: u8) {
    KEYBOARD_REPORT[0] = modifier;
    KEYBOARD_REPORT[2] = keycode;
    while vusb_interrupt_is_ready() == 0 { usbPoll(); }
    usbSetInterrupt(addr_of!(KEYBOARD_REPORT).cast(), REPORT_LEN);

    while vusb_interrupt_is_ready() == 0 { usbPoll(); }
    avr_delay_1ms();

    KEYBOARD_REPORT[0] = 0;
    KEYBOARD_REPORT[2] = 0;
    while vusb_interrupt_is_ready() == 0 { usbPoll(); }
    usbSetInterrupt(addr_of!(KEYBOARD_REPORT).cast(), REPORT_LEN);
}

/// Initialise V-USB and re-enumerate on the bus.
unsafe fn usb_init() {
    usbInit();
    vusb_device_disconnect();
    for _ in 0..500u16 { avr_delay_1ms(); }
    vusb_device_connect();
    core::arch::asm!("sei");
}

#[inline(always)]
fn switch_is_pressed() -> bool {
    unsafe { read_volatile(PINB) & (1 << SWITCH_PIN) == 0 }
}

#[no_mangle]
pub extern "C" fn rust_main() -> ! {
    unsafe {
        // PB0 = input (DDR bit clear) with internal pull-up (PORT bit set).
        let ddr = read_volatile(DDRB);
        write_volatile(DDRB, ddr & !(1 << SWITCH_PIN));
        let port = read_volatile(PORTB);
        write_volatile(PORTB, port | (1 << SWITCH_PIN));
    }

    unsafe { usb_init(); }

    let mut prev_pressed = switch_is_pressed();
    let mut debounce: u8 = 0;

    loop {
        unsafe { usbPoll(); }

        let pressed = switch_is_pressed();

        if pressed != prev_pressed {
            debounce += 1;
            if debounce >= DEBOUNCE_TICKS {
                prev_pressed = pressed;
                debounce = 0;
                unsafe { send_keystroke(MOD_LEFT_GUI, KEY_ESC); }
            }
        } else {
            debounce = 0;
        }

        unsafe { delay_ms(10); }
    }
}
