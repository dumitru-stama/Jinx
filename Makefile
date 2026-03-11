.PHONY: build release clean windows

build:
	cargo build

release:
	cargo build --release

windows:
	cargo build --release --target x86_64-pc-windows-gnu

clean:
	cargo clean
