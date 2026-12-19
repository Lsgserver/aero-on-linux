SHELL := /bin/bash

.PHONY: check fmt clippy test build run

check:
	cargo check

fmt:
	cargo fmt --check

clippy:
	cargo clippy --all-targets -- -D warnings

test:
	cargo test

build:
	cargo build

run:
	cargo run
