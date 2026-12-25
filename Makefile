KERNEL_NAME := kernel_panic
TARGET := x86_64-unknown-none
KERNEL_BIN_DBG := target/$(TARGET)/debug/$(KERNEL_NAME)
KERNEL_BIN_REL := target/$(TARGET)/release/$(KERNEL_NAME)

ISO_NAME := kernel_panic.iso
ISO_DIR := iso_root

LIMINE_DIR := limine

QEMU := qemu-system-x86_64
QEMU_FLAGS := \
	-M q35 \
	-m 512M \
	-drive if=pflash,format=raw,readonly=on,file=/usr/share/ovmf/OVMF.fd \
	-cdrom $(ISO_NAME) \
	-serial stdio \
	-no-reboot \
	-no-shutdown

.PHONY: all build-dbg build-release iso-dbg iso-release run-dbg run-release clean distclean limine

$(LIMINE_DIR):
	git clone https://github.com/limine-bootloader/limine.git --branch=v11.x-binary --depth=1 $(LIMINE_DIR)
	$(MAKE) -C $(LIMINE_DIR)

build-dbg:
	cargo build --target $(TARGET)

build-release:
	cargo build --release --target $(TARGET)

iso-dbg: build-dbg
	rm -rf $(ISO_DIR)
	mkdir -p $(ISO_DIR)/boot/limine $(ISO_DIR)/EFI/BOOT
	cp $(KERNEL_BIN_DBG) $(ISO_DIR)/boot/kernel.elf
	cp limine.conf $(ISO_DIR)/boot/limine/
	cp $(LIMINE_DIR)/limine-bios.sys $(LIMINE_DIR)/limine-bios-cd.bin $(LIMINE_DIR)/limine-uefi-cd.bin $(ISO_DIR)/boot/limine/
	cp $(LIMINE_DIR)/BOOTX64.EFI $(LIMINE_DIR)/BOOTIA32.EFI $(ISO_DIR)/EFI/BOOT/
	xorriso -as mkisofs -b boot/limine/limine-bios-cd.bin \
		-no-emul-boot -boot-load-size 4 -boot-info-table \
		--efi-boot boot/limine/limine-uefi-cd.bin \
		-efi-boot-part --efi-boot-image --protective-msdos-label \
		$(ISO_DIR) -o $(ISO_NAME)

iso-release: build-release
	rm -rf $(ISO_DIR)
	mkdir -p $(ISO_DIR)/boot/limine $(ISO_DIR)/EFI/BOOT
	cp $(KERNEL_BIN_REL) $(ISO_DIR)/boot/kernel.elf
	cp limine.conf $(ISO_DIR)/boot/limine/
	cp $(LIMINE_DIR)/limine-bios.sys $(LIMINE_DIR)/limine-bios-cd.bin $(LIMINE_DIR)/limine-uefi-cd.bin $(ISO_DIR)/boot/limine/
	cp $(LIMINE_DIR)/BOOTX64.EFI $(LIMINE_DIR)/BOOTIA32.EFI $(ISO_DIR)/EFI/BOOT/
	xorriso -as mkisofs -b boot/limine/limine-bios-cd.bin \
		-no-emul-boot -boot-load-size 4 -boot-info-table \
		--efi-boot boot/limine/limine-uefi-cd.bin \
		-efi-boot-part --efi-boot-image --protective-msdos-label \
		$(ISO_DIR) -o $(ISO_NAME)

run-dbg: iso-dbg
	$(QEMU) $(QEMU_FLAGS) -bios /usr/share/ovmf/OVMF.fd

run-release: iso-release
	$(QEMU) $(QEMU_FLAGS) -bios /usr/share/ovmf/OVMF.fd

clean:
	cargo clean
	rm -rf $(ISO_DIR) $(ISO_NAME)

distclean: clean
	rm -rf $(LIMINE_DIR)
