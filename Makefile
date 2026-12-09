BUILD_DIR := build
SRC       := src/kernel.rs

EFI       := $(BUILD_DIR)/BOOTX64.EFI
FAT_IMG   := $(BUILD_DIR)/fat.img

OVMF_DIR  := /usr/share/OVMF
OVMF_CODE := $(OVMF_DIR)/OVMF_CODE_4M.fd
OVMF_VARS := $(BUILD_DIR)/OVMF_VARS_4M.fd

RUSTC     := rustc
RUSTFLAGS := --edition=2024 \
             --target x86_64-unknown-uefi \
             -C panic=abort \
             -C opt-level=2

.PHONY: all compile fat run clean

all: fat

$(BUILD_DIR):
	mkdir -p $@

$(EFI): $(SRC) | $(BUILD_DIR)
	$(RUSTC) $(RUSTFLAGS) $< -o $@

$(FAT_IMG): $(EFI)
	dd if=/dev/zero of=$@ bs=1k count=1440
	mformat -i $@ -f 1440 ::
	mmd -i $@ ::/EFI
	mmd -i $@ ::/EFI/BOOT
	mcopy -i $@ $< ::/EFI/BOOT

$(OVMF_VARS): | $(BUILD_DIR)
	cp $(OVMF_DIR)/OVMF_VARS_4M.fd $@

compile: $(EFI)

fat: $(FAT_IMG)

run: $(FAT_IMG) $(OVMF_VARS)
	qemu-system-x86_64 \
		-drive if=pflash,format=raw,readonly=on,file=$(OVMF_CODE) \
		-drive if=pflash,format=raw,file=$(OVMF_VARS) \
		-drive format=raw,file=$(FAT_IMG)

clean:
	rm -rf $(BUILD_DIR)
