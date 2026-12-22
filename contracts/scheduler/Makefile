PROJECT_ROOT := $(abspath $(dir $(lastword $(MAKEFILE_LIST)))/../..)
WASM_PATH := $(PROJECT_ROOT)/target/wasm32v1-none/release/scheduler.wasm
STELLAR ?= stellar

.PHONY: default all build test fmt clippy clean

default: build

all: build test

build:
	cd "$(PROJECT_ROOT)" && $(STELLAR) contract build --package scheduler --locked
	test -s "$(WASM_PATH)"
	@printf 'Verified Scheduler Wasm: %s\n' "$(WASM_PATH)"

test:
	cd "$(PROJECT_ROOT)" && cargo test --locked --package scheduler

fmt:
	cd "$(PROJECT_ROOT)" && cargo fmt --all -- --check

clippy:
	cd "$(PROJECT_ROOT)" && cargo clippy --locked --package scheduler --all-targets -- -D warnings

clean:
	cd "$(PROJECT_ROOT)" && cargo clean
