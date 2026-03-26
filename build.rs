use std::process::Command;

fn main() {
    let out_dir = std::env::var("OUT_DIR").unwrap();

    if !std::path::Path::new("vendor/v-usb/usbdrv/usbdrv.c").exists() {
        panic!(
            "\n\n\
            V-USB source not found in vendor/v-usb/.\n\
            Initialize the git submodule:\n\n    \
            git submodule update --init\n\n"
        );
    }

    // Compile V-USB and keyboard wrapper into a static library.
    cc::Build::new()
        .compiler("avr-gcc")
        .archiver("avr-ar")
        .flag("-mmcu=attiny85")
        .flag("-DF_CPU=16500000UL")
        .flag("-Os")
        .include("vendor/v-usb/usbdrv")
        .include("csrc")
        .file("vendor/v-usb/usbdrv/usbdrv.c")
        .file("vendor/v-usb/usbdrv/usbdrvasm.S")
        .file("csrc/usb_keyboard.c")
        .compile("usb_keyboard");

    // Compile the .init9 startup trampoline as a standalone object file.
    // It must NOT go into an archive—the linker only pulls archive members
    // that satisfy an existing undefined reference, and nothing references
    // __call_main by name.  A bare .o is always included.
    let startup_obj = format!("{out_dir}/startup.o");
    let status = Command::new("avr-gcc")
        .args(["-c", "-mmcu=attiny85", "csrc/startup.S", "-o", &startup_obj])
        .status()
        .expect("failed to run avr-gcc");
    assert!(status.success(), "avr-gcc failed to compile startup.S");

    println!("cargo:rustc-link-arg={startup_obj}");
    println!("cargo:rerun-if-changed=csrc/startup.S");
}
