SHELL := /usr/bin/env bash
ARCH ?= x86_64
VERSION := 0.1
CODENAME := Plume
ISO_NAME := ConureOS-$(VERSION)-$(CODENAME)-$(ARCH).iso
OUT_DIR := out
WORK_DIR ?= work

.PHONY: all check check-branding generate-branding preview-plymouth test-vm smoke-v015 build-rust build-iso verify-iso audit-rss clean

all: check

check:
	./scripts/verify-repo.sh
	./scripts/preview-plymouth.sh --check

check-branding:
	./scripts/preview-plymouth.sh --check

generate-branding:
	python3 ./scripts/generate-branding-pngs.py

preview-plymouth:
	sudo ./scripts/preview-plymouth.sh --plymouthd --duration 5

test-vm:
	./scripts/preview-plymouth.sh --vm

smoke-v015:
	./archiso/airootfs/usr/local/bin/featherback status
	./archiso/airootfs/usr/local/bin/featherback rollback --dry-run
	./archiso/airootfs/usr/local/bin/talonlock status
	./archiso/airootfs/usr/local/bin/roost-wizard --dry-run

build-rust:
	cd rust-userland && cargo build --release --workspace
	@mkdir -p archiso/airootfs/usr/local/bin
	@for bin in nestkeeper plumage molt wingspan roost chirp roost-gui; do \
		install -m 0755 "rust-userland/target/release/$$bin" "archiso/airootfs/usr/local/bin/$$bin"; \
	done

build-iso:
	./scripts/build-iso.sh --arch "$(ARCH)" --work-dir "$(WORK_DIR)" --out-dir "$(OUT_DIR)"

verify-iso:
	@test -f "$(OUT_DIR)/$(ISO_NAME)" || { echo "Missing $(OUT_DIR)/$(ISO_NAME)"; exit 1; }
	@test -f "$(OUT_DIR)/$(ISO_NAME).sha256" || { echo "Missing $(OUT_DIR)/$(ISO_NAME).sha256"; exit 1; }
	cd "$(OUT_DIR)" && sha256sum -c "$(ISO_NAME).sha256"
	ls -lh "$(OUT_DIR)/$(ISO_NAME)" "$(OUT_DIR)/$(ISO_NAME).sha256"

audit-rss:
	./scripts/measure-idle-rss.sh

clean:
	rm -rf "$(WORK_DIR)" rust-userland/target
	rm -f archiso/airootfs/usr/local/bin/{nestkeeper,plumage,molt,wingspan,roost,chirp,roost-gui}
