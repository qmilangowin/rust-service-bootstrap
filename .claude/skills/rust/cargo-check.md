---
name: cargo-check
description: Run cargo check, clippy, and tests before committing Rust code. Triggers on "check rust", "cargo check", "run clippy", "before commit".
---

# Cargo Check Skill

Comprehensive pre-commit validation for Rust projects.

## Quick Reference

| Check | Command | Purpose |
|-------|---------|---------|
| Compilation | `cargo check` | Fast compile check |
| Lints | `cargo clippy` | Catch common mistakes |
| Tests | `cargo test` | Run test suite |
| Format | `cargo fmt --check` | Verify formatting |

## Workflow

### Step 1: Determine Scope

Ask user which checks to run:
- **Quick** - `cargo check` only
- **Standard** - check + clippy
- **Full** - check + clippy + tests + fmt

Default: Standard

### Step 2: Run Checks

Run each check in sequence. Stop on first failure.

**Cargo Check:**
```bash
cargo check --all-targets
```

If this fails, show errors and STOP. Do not proceed to clippy.

**Clippy (if Standard or Full):**
```bash
cargo clippy --all-targets -- -D warnings
```

If clippy fails, show warnings and ask:
- "Fix issues" - help resolve them
- "Continue anyway" - proceed despite warnings

**Tests (if Full):**
```bash
cargo test
```

If tests fail, show failures and STOP.

**Format Check (if Full):**
```bash
cargo fmt --check
```

If formatting issues found:
```bash
cargo fmt
```

### Step 3: Report Results

```
## Rust Check Results

✓ Compilation: PASS
✓ Clippy: PASS (or X warnings)
✓ Tests: PASS (X tests)
✓ Formatting: PASS

Ready to commit.
```

## Error Handling

### Compilation Errors

Show the error with file:line context.

Offer to:
1. Explain the error
2. Suggest a fix
3. Open the file in editor

### Clippy Warnings

Group by severity:
- **Deny** (must fix)
- **Warn** (should fix)
- **Allow** (optional)

### Test Failures

Show failed test names and assertion details.

Offer to:
1. Show the test code
2. Explain why it failed
3. Suggest a fix

## Examples

**User:** "check rust before committing"

**Agent:**
1. Runs `cargo check` - PASS
2. Runs `cargo clippy` - 2 warnings found
3. Shows warnings with file locations
4. Asks: "Fix these warnings or continue anyway?"

---

**Skill Version:** 1.0
**Last Updated:** 2026-03-06
