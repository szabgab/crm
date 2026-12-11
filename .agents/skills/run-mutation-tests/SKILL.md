---
name: run-mutation-tests
description: >-
  Use this skill when the user asks to run mutation testing, find missed
  mutants with cargo-mutants, or add tests to eliminate missed mutation cases.
---

# Run Mutation Tests

Follow this workflow to run `cargo mutants`, inspect any missed mutants, add
targeted tests so those mutations are caught, and verify all project checks
pass.

## Steps

1. **Run mutation tests**:
   From the repository root (`/opt`), run `cargo mutants`:
   ```bash
   cargo mutants -j 4 --output target/mutants
   ```
   For faster iteration on a single module, pass `--file <path>` (for example,
   `cargo mutants -j 4 --file src/lib.rs --output target/mutants`).

2. **Inspect missed mutants**:
   Check `target/mutants/mutants.out/missed.txt` (and the corresponding diffs in
   `target/mutants/mutants.out/diff/` or logs in `target/mutants/mutants.out/log/`)
   to see which functions, conditions, return values, or operators survived the
   test suite.

3. **Add targeted tests for missed cases**:
   - Add CLI / data / library tests to `tests/test_crm.rs`.
   - Add organized-events tests to `tests/test_events.rs`.
   - Add TUI / key-handling / rendering tests to `tests/test_tui.rs` (or the
     module's `#[cfg(test)] mod tests` for private helpers).
   - Assert exact behavior, error messages, state changes, or return values that
     distinguish the original code from the mutant.
   - Clean up any temporary directories created during tests.
   - Do **not** modify files in `spec/` unless application behavior changed.

4. **Re-run mutation tests to verify zero missed cases**:
   Re-run `cargo mutants` (or `cargo mutants --file <path>`) and confirm
   `missed.txt` is empty.

5. **Verify all project checks pass**:
   ```bash
   cargo fmt
   cargo test
   cargo clippy --all-targets -- -D clippy::cognitive_complexity -D warnings
   cargo tarpaulin --engine llvm --all-targets --fail-under 99.4 --out Stdout
   ```
   Report the mutation summary (total, caught, missed, unviable/timeout) and
   the new or updated test names and file paths.
