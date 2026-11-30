.PHONY: fmt-check version-check build test clippy run check help menubar-build menubar-build-nobundle

help:
	@echo "Build targets:"
	@echo "  make fmt-check            - check Rust formatting"
	@echo "  make version-check        - check Cargo/Tauri version consistency"
	@echo "  make build                - build Rust binary (target/debug/insomniac)"
	@echo "  make test                 - run Rust tests"
	@echo "  make clippy               - run cargo clippy with -D warnings"
	@echo "  make run                  - run Rust binary"
	@echo "  make check                - full verification gate (fmt, version, build, test, clippy)"
	@echo "  make menubar-build        - bundle Insomniac.app via cargo tauri build"
	@echo "  make menubar-build-nobundle - release menubar binary without bundling"

fmt-check:
	mise exec -- cargo fmt --check

version-check:
	./scripts/version.sh check

build:
	mise exec -- cargo build

test:
	mise exec -- cargo test

clippy:
	mise exec -- cargo clippy -- -D warnings

run:
	mise exec -- cargo run -p insomniac

check: fmt-check version-check build test clippy

menubar-build:
	cd apps/menubar && CI=true mise exec -- cargo tauri build

menubar-build-nobundle:
	cd apps/menubar && mise exec -- cargo tauri build --no-bundle
