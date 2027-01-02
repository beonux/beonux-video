# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0

# make test      everything that must pass before a push; CI runs the same
# make app       build the program and its decoder as a package needs them
# make install   put them, the menu entry, the manual page and the licences under DESTDIR
# make window    the window: lint, every line and region reached by a test, and how long a person
#                waits. It needs GTK 4.20, and xvfb for a screen that nobody sees
# make coverage  every line, function and region is reached by a test, in the decoder too
# make bench     how long each public step takes, and how long a person waits for a film
# make seeds     every kept input once through its fuzz target, with normal Rust
# make fuzz      run each fuzz target for a while (nightly)
# make damage    a minute of films that are damaged by chance
# make lean      what is proved about the rules, checked by Lean
# make anneal    what is proved about the compiled Rust, checked by Anneal
# make licences  every file names its licence (reuse)

.PHONY: uninstall check test app build install verify-install window fmt lint doc deny complexity dependencies names pages coverage bench seeds fuzz damage lean anneal licences clean
PREFIX ?= /usr
DESTDIR ?=

# The library and the decoder build without GTK. `make window` is for the window.
CORE := -p beonux-video -p beonux-video-decoder
SCREEN := GDK_BACKEND=x11 GSK_RENDERER=cairo GSETTINGS_BACKEND=memory GTK_A11Y=none \
	GSETTINGS_SCHEMA_DIR=$(CURDIR)/target/schemas xvfb-run -a

test: check seeds
	@cargo test --locked $(CORE)

# Recipes for packages call it like this in every repository.
build: app

app:
	@cargo build --release --locked -p beonux-video-app -p beonux-video-decoder

# The window looks for its decoder in /usr/lib/beonux-video, so there is no other prefix.
install: app
	@install -Dm0755 target/release/beonux-video "$(DESTDIR)$(PREFIX)/bin/beonux-video"
	@install -Dm0755 target/release/beonux-video-decoder "$(DESTDIR)$(PREFIX)/lib/beonux-video/beonux-video-decoder"
	@install -Dm0644 app/data/org.beonux.Video.desktop "$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Video.desktop"
	@install -Dm0644 man/beonux-video.1 "$(DESTDIR)$(PREFIX)/share/man/man1/beonux-video.1"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/man/fr/man1" man/fr/beonux-video.1
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/licenses/beonux-video" LICENSES/GPL-3.0-or-later.txt LICENSES/MIT.txt LICENSES/Apache-2.0.txt
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/doc/beonux-video" docs/USER-MANUAL.md docs/USER-MANUAL.fr.md
	@install -Dm0644 completions/beonux-video.bash "$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-video"
	@install -Dm0644 completions/beonux-video.fish "$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-video.fish"
	@install -Dm0644 completions/_beonux-video "$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-video"

uninstall:
	@rm -f "$(DESTDIR)$(PREFIX)/bin/beonux-video" \
		"$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Video.desktop" \
		"$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-video" \
		"$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-video.fish" \
		"$(DESTDIR)$(PREFIX)/share/man/man1/beonux-video.1" \
		"$(DESTDIR)$(PREFIX)/share/man/fr/man1/beonux-video.1" \
		"$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-video"
	@rm -f "$(DESTDIR)$(PREFIX)/share/doc/beonux-video/USER-MANUAL.md"
	@rm -f "$(DESTDIR)$(PREFIX)/share/doc/beonux-video/USER-MANUAL.fr.md"
	@rmdir "$(DESTDIR)$(PREFIX)/share/doc/beonux-video" 2>/dev/null || true
	@rm -f "$(DESTDIR)$(PREFIX)/share/licenses/beonux-video/GPL-3.0-or-later.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-video/MIT.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-video/Apache-2.0.txt" \
		"$(DESTDIR)$(PREFIX)/lib/beonux-video/beonux-video-decoder"
	@# A folder goes only when it is empty: what somebody else put there stays.
	@rmdir "$(DESTDIR)$(PREFIX)/share/licenses/beonux-video" "$(DESTDIR)$(PREFIX)/lib/beonux-video" 2>/dev/null || true

verify-install:
	@rm -rf target/stage
	@$(MAKE) --no-print-directory install PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@python3 -I scripts/check_install.py target/stage
	@python3 -I scripts/check_manual.py man/beonux-video.1 target/stage/usr/bin/beonux-video --help-all
	@python3 -I scripts/check_manual.py man/fr/beonux-video.1 target/stage/usr/bin/beonux-video --help-all
	@python3 -I scripts/check_completions.py target/stage/usr/bin/beonux-video
	@touch target/stage/usr/share/licenses/beonux-video/of-somebody-else
	@$(MAKE) --no-print-directory uninstall PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@rm target/stage/usr/share/licenses/beonux-video/of-somebody-else # it stayed, or this fails
	@$(MAKE) --no-print-directory uninstall PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@python3 -I scripts/check_install.py target/stage --gone
	@test ! -e target/stage/usr/share/licenses/beonux-video -a ! -e target/stage/usr/lib/beonux-video

window:
	@cargo clippy -p beonux-video-app --all-targets --locked -- -D warnings
	@RUSTDOCFLAGS='-D warnings' cargo doc -p beonux-video-app --no-deps --locked
	@mkdir -p target/schemas && glib-compile-schemas --strict --targetdir=target/schemas app/tests/schemas
	@$(SCREEN) bash scripts/coverage.sh app
	@cargo build --release --locked -p beonux-video-decoder
	@$(SCREEN) cargo bench --locked -p beonux-video-app

check: fmt lint doc deny complexity dependencies names pages

fmt:
	@cargo fmt --all -- --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check

lint:
	@cargo clippy $(CORE) --all-targets --locked -- -D warnings
	@cargo clippy --manifest-path fuzz/Cargo.toml --locked -- -D warnings

doc:
	@RUSTDOCFLAGS='-D warnings' cargo doc $(CORE) --no-deps --locked

deny:
	@cargo deny --locked --workspace check

complexity:
	@python3 -I scripts/complexity_check.py

dependencies:
	@python3 -I scripts/dependency_check.py

names:
	@python3 -I scripts/check_names.py
	@python3 -I scripts/check_unsafe.py app/src/remote/mac.rs app/src/texture.rs app/tests/support/buffer.rs decoder/src/picture.rs

pages:
	@python3 scripts/check-readme.py
	@python3 scripts/check-name.py
	@python3 scripts/check-diagrams.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_form.py
	@python3 -B -m unittest discover -q -s tests
	@python3 -I scripts/check_versions.py

coverage:
	@cargo llvm-cov --locked --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100
	@bash scripts/coverage.sh decoder

bench:
	@cargo bench --locked $(CORE)

seeds:
	@bash scripts/check_seeds.sh

fuzz:
	@for target in film line places srt wish; do \
		mkdir -p fuzz/found/$$target; \
		cargo +nightly fuzz run $$target fuzz/found/$$target fuzz/corpus/$$target -- \
			-max_total_time=20 -max_len=4000 || exit 1; \
	done

damage:
	@cargo build --release --locked -p beonux-video-decoder --bins --examples
	@python3 -I scripts/damage.py 60

anneal:
	@cargo anneal verify --request proofs/anneal/alone.json

lean:
	@! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c 'cd proofs && lake build'

licences:
	@reuse lint --quiet

clean:
	@cargo clean
