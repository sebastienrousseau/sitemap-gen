# Makefile using cargo for managing builds and dependencies in a Rust project.

# Default target executed when no arguments are given to make.
.PHONY: all
all: help ## Display this help.

# Build the project including all workspace members.
.PHONY: build
build: ## Build the project.
	@echo "Building all project components..."
	@cargo build --all

# Lint the project with stringent rules using Clippy, install Clippy if not present.
.PHONY: lint
lint: ensure-clippy ## Lint the project with Clippy.
	@echo "Linting with Clippy..."
	@cargo clippy --all-features --all-targets --all -- \
		--deny clippy::dbg_macro --deny clippy::unimplemented --deny clippy::todo --deny warnings \
		--deny missing_docs --deny broken_intra_doc_links --forbid unused_must_use --deny clippy::result_unit_err

# Run all unit and integration tests in the project.
.PHONY: test
test: ## Run tests for the project.
	@echo "Running tests..."
	@cargo test

# Check the project for errors without producing outputs.
.PHONY: check
check: ## Check the project for errors without producing outputs.
	@echo "Checking code formatting..."
	@cargo check

# Format all code in the project according to rustfmt's standards, install rustfmt if not present.
.PHONY: format
format: ensure-rustfmt ## Format the code.
	@echo "Formatting all project components..."
	@cargo fmt --all

# Check code formatting without making changes, with verbose output, install rustfmt if not present.
.PHONY: format-check-verbose
format-check-verbose: ensure-rustfmt ## Check code formatting with verbose output.
	@echo "Checking code format with verbose output..."
	@cargo fmt --all -- --check --verbose

# Apply fixes to the project using cargo fix, install cargo-fix if necessary.
.PHONY: fix
fix: ensure-cargo-fix ## Automatically fix Rust lint warnings using cargo fix.
	@echo "Applying cargo fix..."
	@cargo fix --all

# Use cargo-deny to check for security vulnerabilities, licensing issues, and more, install if not present.
.PHONY: deny
deny: ensure-cargo-deny ## Run cargo deny checks.
	@echo "Running cargo deny checks..."
	@cargo deny check

# Check for outdated dependencies only for the root package, install cargo-outdated if necessary.
.PHONY: outdated
outdated: ensure-cargo-outdated ## Check for outdated dependencies for the root package only.
	@echo "Checking for outdated dependencies..."
	@cargo outdated --root-deps-only

# Run the CI gates that need no network: format, versions, lint, docs, tests, deny.
.PHONY: ci
ci: ## Run the local CI gates (format, versions, clippy, docs, tests, cargo deny).
	@cargo fmt --all -- --check
	@bash scripts/verify-release-versions.sh
	@cargo clippy --all-targets --all-features -- -D warnings
	@cargo clippy --all-targets --no-default-features -- -D warnings
	@RUSTDOCFLAGS='-D warnings' cargo doc --all-features --no-deps
	@cargo test --all-features
	@cargo test --no-default-features
	@cargo deny check

# Version agreement, and the release workflow's page steps against stubs.
.PHONY: versions
versions: ## Verify versions against Cargo.toml and test the release-page steps.
	@bash scripts/verify-release-versions.sh
	@bash scripts/release-preflight.sh
	@python3 -I scripts/test-release-page.py

# The manual pages come from the definition of the command line
# (examples/gen_man.rs); nothing generated is committed.
PREFIX  ?= /usr/local
BINDIR  ?= $(PREFIX)/bin
MANDIR  ?= $(PREFIX)/share/man/man1
INSTALL ?= install

.PHONY: man
man: ## Write the manual pages to target/man.
	@rm -rf target/man
	@cargo run --quiet --locked --example gen_man -- target/man

.PHONY: install
install: man ## Install the program and its manual pages under PREFIX.
	cargo build --release --locked --bin sitemap-gen
	$(INSTALL) -d "$(DESTDIR)$(BINDIR)" "$(DESTDIR)$(MANDIR)"
	$(INSTALL) -m 755 target/release/sitemap-gen "$(DESTDIR)$(BINDIR)/sitemap-gen"
	$(INSTALL) -m 644 target/man/*.1 "$(DESTDIR)$(MANDIR)"

.PHONY: uninstall
uninstall: ## Remove what install put there.
	rm -f "$(DESTDIR)$(BINDIR)/sitemap-gen" "$(DESTDIR)$(MANDIR)/sitemap-gen.1" \
	  "$(DESTDIR)$(MANDIR)"/sitemap-gen-*.1

.PHONY: man-check
man-check: ## Install into an empty folder and check the manual pages there.
	@rm -rf target/stage
	@$(MAKE) DESTDIR=target/stage PREFIX=/usr install
	@./scripts/check-man.sh target/stage/usr

# Record the README's terminal demo with VHS (needs vhs, ttyd and ffmpeg).
.PHONY: demo
demo: ## Generate the terminal demo GIF (.github/demo.gif) using VHS.
	vhs .github/demo.tape

# Installation checks and setups
.PHONY: ensure-clippy ensure-rustfmt ensure-cargo-fix ensure-cargo-deny ensure-cargo-outdated
ensure-clippy:
	@cargo clippy --version || rustup component add clippy

ensure-rustfmt:
	@cargo fmt --version || rustup component add rustfmt

ensure-cargo-fix:
	@cargo fix --version || rustup component add rustfix

ensure-cargo-deny:
	@command -v cargo-deny || cargo install cargo-deny

ensure-cargo-outdated:
	@command -v cargo-outdated || cargo install cargo-outdated

# Help target to display callable targets and their descriptions.
.PHONY: help
help: ## Display this help.
	@echo "Usage: make [target]..."
	@echo ""
	@echo "Targets:"
	@awk 'BEGIN {FS = ":.*?##"} /^[a-zA-Z_-]+:.*?##/ {printf "  %-30s %s\n", $$1, $$2}' $(MAKEFILE_LIST)