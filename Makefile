.PHONY: build install

build:
	cargo build --release

install: build
	sudo cp target/release/polymarket /usr/local/bin/
