# Library workspace checks. No target removes user outputs or publishes.
.DEFAULT_GOAL := help
.PHONY: help info build build-release check check-all test lint format coverage coverage-html package publish-dry-run check-tools tracked-files verovio check-goldberg

help:
	@printf '%s\n' 'Verovioxide workspace' \
	  'build / build-release  Build workspace and install bin/vvoxide' \
	  'check                  Build, lint and test' \
	  'check-all              Build, lint and coverage' \
	  'test / lint / format   Workspace tests, lint or formatting' \
	  'coverage               Rust line coverage, 95% minimum (sys excluded)' \
	  'check-goldberg         Exercise the workspace long score with vvoxide' \
	  'package                Verify workspace packages in a new temporary target' \
	  'publish-dry-run        Cargo workspace publish dry run only'

info:
	@rustc --version
	@cargo --version
	@git status --short --branch

build:
	python3 scripts/install-cli.py

build-release:
	python3 scripts/install-cli.py --release

test:
	RUST_TEST_THREADS=1 cargo test --workspace --locked
	python3 -m unittest discover -s scripts/tests

lint:
	cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
	cargo fmt --all -- --check

format:
	cargo fmt --all

coverage:
	RUST_TEST_THREADS=1 cargo llvm-cov --workspace --locked --ignore-filename-regex 'verovioxide-sys' --fail-under-lines 95

coverage-html:
	RUST_TEST_THREADS=1 cargo llvm-cov --workspace --locked --html --ignore-filename-regex 'verovioxide-sys' --fail-under-lines 95

check-goldberg: build
	PATH="$(CURDIR)/bin:$$PATH" python3 scripts/check-goldberg.py

check-tools:
	@command -v rustc
	@command -v cargo
	@cargo fmt --version
	@cargo clippy --version
	@cargo llvm-cov --version

tracked-files:
	@git ls-files

# Explicit local setup only. This does not change the pinned gitlink.
verovio:
	git submodule update --init --recursive -- verovio

check: build lint test

check-all: build lint coverage

package:
	@target=$$(mktemp -d) || exit 1; \
	  echo "Package target: $$target"; \
	  CARGO_TARGET_DIR="$$target" cargo package --workspace --locked

publish-dry-run:
	@target=$$(mktemp -d) || exit 1; \
	  echo "Dry-run target: $$target"; \
	  CARGO_TARGET_DIR="$$target" cargo publish --workspace --dry-run --locked
