ELF = target/avr-none/release/keylock.elf
HEX = target/avr-none/release/keylock.hex

.PHONY: build flash clean

build:
	cargo build --release
	avr-objcopy -O ihex -R .eeprom $(ELF) $(HEX)
	avr-size $(ELF)

flash: build
	micronucleus --run $(HEX)

clean:
	cargo clean
