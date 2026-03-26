/*
 * V-USB configuration for Digispark (ATtiny85).
 *
 * Pin assignment:
 *   PB3 = USB D- (directly, active low via INT0)
 *   PB4 = USB D+
 *   PB0 = toggle switch input (active low with internal pull-up)
 */

#ifndef __usbconfig_h_included__
#define __usbconfig_h_included__

/* ----------------------------- Hardware Config ----------------------------- */

#define USB_CFG_IOPORTNAME      B
#define USB_CFG_DMINUS_BIT      3
#define USB_CFG_DPLUS_BIT       4
#define USB_CFG_CLOCK_KHZ       (F_CPU / 1000)

/* USB D- is on PB3.  On ATtiny85, INT0 is on PB2 (wrong pin), so we
   must use Pin Change Interrupt on PCINT3 instead. */
#define USB_INTR_CFG            PCMSK
#define USB_INTR_CFG_SET        (1 << PCINT3)
#define USB_INTR_CFG_CLR        0
#define USB_INTR_ENABLE         GIMSK
#define USB_INTR_ENABLE_BIT     PCIE
#define USB_INTR_PENDING        GIFR
#define USB_INTR_PENDING_BIT    PCIF
#define USB_INTR_VECTOR         PCINT0_vect

/* --------------------------- Functional Config ---------------------------- */

#define USB_CFG_HAVE_INTRIN_ENDPOINT    1
#define USB_CFG_HAVE_INTRIN_ENDPOINT3   0
#define USB_CFG_EP3_NUMBER              3
#define USB_CFG_IMPLEMENT_HALT          0
#define USB_CFG_SUPPRESS_INTR_CODE      0
#define USB_CFG_INTR_POLL_INTERVAL      10
#define USB_CFG_IS_SELF_POWERED         0
#define USB_CFG_MAX_BUS_POWER           50
#define USB_CFG_IMPLEMENT_FN_WRITE      0
#define USB_CFG_IMPLEMENT_FN_READ       0
#define USB_CFG_IMPLEMENT_FN_WRITEOUT   0
#define USB_CFG_HAVE_FLOWCONTROL        0
#define USB_CFG_DRIVER_FLASH_PAGE       0
#define USB_CFG_LONG_TRANSFERS          0
#define USB_COUNT_SOF                   0
#define USB_CFG_CHECK_DATA_TOGGLING     0
#define USB_CFG_HAVE_MEASURE_FRAME_LENGTH 0
#define USB_CFG_CHECK_CRC               0

/* ------------------------------ Device Descriptor ------------------------- */

/* Shared VID/PID for V-USB HID devices (obdev free-use pair). */
#define USB_CFG_VENDOR_ID       0xc0, 0x16  /* 0x16c0 little-endian */
#define USB_CFG_DEVICE_ID       0xdf, 0x05  /* 0x05df little-endian */
#define USB_CFG_DEVICE_VERSION  0x00, 0x01  /* 1.00 */
#define USB_CFG_VENDOR_NAME     'k','e','y','l','o','c','k'
#define USB_CFG_VENDOR_NAME_LEN 7
#define USB_CFG_DEVICE_NAME     'K','e','y','L','o','c','k'
#define USB_CFG_DEVICE_NAME_LEN 7
#define USB_CFG_SERIAL_NUMBER_LEN 0

#define USB_CFG_DEVICE_CLASS        0    /* Defined at interface level */
#define USB_CFG_DEVICE_SUBCLASS     0
#define USB_CFG_INTERFACE_CLASS     3    /* HID */
#define USB_CFG_INTERFACE_SUBCLASS  1    /* Boot Interface */
#define USB_CFG_INTERFACE_PROTOCOL  1    /* Keyboard */
#define USB_CFG_HID_REPORT_DESCRIPTOR_LENGTH 63

#endif /* __usbconfig_h_included__ */
