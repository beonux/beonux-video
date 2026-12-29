# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0

# make test      everything that must pass before a push; CI runs the same
# make coverage  every line, function and region is reached by a test
# make bench     how long each public step takes
# make lean      what is proved about the rules, checked by Lean
# make licences  every file names its licence (reuse)

.PHONY: check test fmt lint doc deny complexity dependencies names pages coverage bench lean licences clean

test: check
	@cargo test --locked

check: fmt lint doc deny complexity dependencies names pages

fmt:
	@cargo fmt -- --check

lint:
	@cargo clippy --all-targets --locked -- -D warnings

doc:
	@RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --locked

deny:
	@cargo deny --locked check

complexity:
	@python3 -I scripts/complexity_check.py

dependencies:
	@python3 -I scripts/dependency_check.py

names:
	@python3 -I scripts/check_names.py

pages:
	@python3 scripts/check-readme.py
	@python3 scripts/check-name.py
	@python3 scripts/check-diagrams.py

coverage:
	@cargo llvm-cov --locked --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100

bench:
	@cargo bench --locked

lean:
	@! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c 'cd proofs && lake build'

licences:
	@reuse lint --quiet

clean:
	@cargo clean
