CARGO_TARGET_DIR ?= target
export CARGO_TARGET_DIR

CARGO := $(shell command -v cargo 2>/dev/null || echo $(HOME)/.cargo/bin/cargo)
WASM := $(CARGO_TARGET_DIR)/wasm32-unknown-unknown/release/grimoire_daily_latin.wasm
# A checkout of PerseusDL/canonical-latinLit
PERSEUS ?= $(CARGO_TARGET_DIR)/perseus

.PHONY: build package test check verify headless

build:
	$(CARGO) build --release --target wasm32-unknown-unknown

package: build
	cp $(WASM) daily-latin.bin
	python3 tools/package.py

test:
	$(CARGO) test

check:
	python3 tools/package.py --check

# Check the Latin word for word against the Perseus texts
verify:
	test -d $(PERSEUS) || git clone --depth 1 https://github.com/PerseusDL/canonical-latinLit $(PERSEUS)
	python3 tools/verify.py $(PERSEUS)

# Run the package in Grimoire's headless runner (GRIMOIRE_SRC, default ../grimoire-scribe, needs
# `make headless` built there); screenshots land in $(CARGO_TARGET_DIR)/shots
headless: package
	sh tools/headless.sh daily
	sh tools/headless.sh daily-classic
