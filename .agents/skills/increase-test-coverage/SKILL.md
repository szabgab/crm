---
name: increase-test-coverage
description: >-
  Use this skill when the user asks to increase test coverage, generate a test
  coverage report, find untested code paths, or add tests based on coverage gaps.
---

# Increase Test Coverage

Follow this workflow to measure current test coverage with `cargo-tarpaulin`,
identify uncovered lines, add targeted test cases, and verify coverage improved.

## Steps

1. **Generate the baseline coverage report**:
   Run `cargo tarpaulin` from the repository root (`/opt`) to print per-file
   coverage and exact uncovered line numbers (and optionally write a JSON/HTML
   report to `target/tarpaulin/`):
   ```bash
   cargo tarpaulin --engine llvm --all-targets --output-dir target/tarpaulin --out Stdout --out Json
   ```
   Record the baseline percentage and covered/total line counts.

2. **Identify high-value uncovered lines**:
   Inspect the uncovered lines reported by `cargo tarpaulin` (or parse
   `target/tarpaulin/tarpaulin-report.json` for `uncovered` line numbers) and
   read only those ranges in `src/lib.rs`, `src/main.rs`, or `src/tui.rs`.
   Prioritize:
   - Validation/error branches in `src/lib.rs`
   - CLI flag combinations in `src/main.rs`
   - Uncovered keybindings, modals, or rendering branches in `src/tui.rs`

3. **Add targeted test cases**:
   - Add CLI / data-validation tests to `tests/test_crm.rs`.
   - Add TUI / serialization tests to `tests/test_tui.rs`.
   - Clean up any temporary directories created during tests.
   - Do **not** modify `spec/main.md` or `spec/tui.md` unless application behavior changed.

4. **Verify all checks pass**:
   ```bash
   cargo fmt && cargo test && cargo clippy --all-targets -- -D warnings
   ```

5. **Re-run coverage and report the delta**:
   Run `cargo tarpaulin --all-targets --out Stdout` again and report:
   - Baseline vs. new coverage percentage (and covered lines)
   - Which uncovered lines/branches were targeted
   - The new test name(s) and file path(s)
