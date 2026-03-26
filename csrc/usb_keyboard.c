/*
 * Thin wrappers for V-USB macros that Rust cannot call via FFI.
 * Everything else (report descriptor, callbacks, logic) is in Rust.
 */

#include <util/delay.h>
#include "usbdrv.h"

void vusb_device_disconnect(void) {
    usbDeviceDisconnect();
}
void vusb_device_connect(void) {
    usbDeviceConnect();
}

uint8_t vusb_interrupt_is_ready(void) {
    return usbInterruptIsReady();
}

void avr_delay_1ms(void) {
    _delay_ms(1);
}
