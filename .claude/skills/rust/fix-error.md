---
name: fix-error
description: Analyze and fix Rust compiler errors with context and suggestions. Triggers on "fix error", "help with error", "rust error", "compiler error".
---

# Fix Rust Error Skill

Systematic approach to resolving Rust compiler errors.

## Workflow

### Step 1: Identify Error

If user provides error text, use that.

Otherwise, run:
```bash
cargo check --message-format=short 2>&1
```

`--message-format=short` gives clean `file:line:col: error[EXXXX]: message` lines
without the JSON noise. Easier to parse and read than the default or JSON output.

If you need the full compiler suggestion (e.g. to see the `help:` note), run without
the flag:
```bash
cargo check 2>&1
```

Parse the error to extract:
- Error code (e.g., `E0308`)
- File and line number
- Error message
- Suggested fixes (if any)

### Step 2: Read Context

Read the file at the error location with context:
- 10 lines before
- The error line
- 10 lines after

Show the code with the error highlighted.

### Step 3: Explain Error

Provide a clear explanation:

**Common Rust Errors:**

| Code | Meaning | Common Fix |
|------|---------|------------|
| E0308 | Type mismatch | Add conversion, fix return type |
| E0382 | Use after move | Clone, borrow, or restructure |
| E0499 | Multiple mutable borrows | Reduce borrow scope |
| E0277 | Trait not implemented | Add trait bound or impl |
| E0425 | Cannot find value | Import or define it |
| E0433 | Failed to resolve | Add dependency or fix path |
| E0507 | Cannot move out of borrowed | Use reference or clone |
| E0597 | Borrowed value doesn't live long enough | Adjust lifetimes |

### Step 4: Suggest Fix

Provide 2-3 concrete fix options:

**Option 1:** [Most idiomatic fix]
```rust
// Show the fixed code
```

**Option 2:** [Alternative approach]
```rust
// Show alternative
```

**Option 3:** [If applicable, explain why error exists]

### Step 5: Wait for Approval

Ask: "Which fix would you like? Reply 1, 2, or describe another approach."

DO NOT apply changes until user approves.

### Step 6: Apply Fix

Use the Edit tool to make the change.

Run `cargo check` to verify the fix worked.

If new errors appear, explain and offer to fix those too.

### Step 7: Explain Why

After fixing, briefly explain:
- Why the original code failed
- Why the fix works
- Best practice for avoiding this in future

## Common Error Patterns

### Ownership Errors

**Pattern:** "cannot move out of borrowed content"

**Fix approaches:**
1. Clone the value: `.clone()`
2. Use a reference: `&value`
3. Restructure to avoid the move

### Lifetime Errors

**Pattern:** "borrowed value does not live long enough"

**Fix approaches:**
1. Extend the lifetime of the borrowed value
2. Use `'static` if appropriate
3. Restructure to avoid the borrow

### Type Errors

**Pattern:** "expected X, found Y"

**Fix approaches:**
1. Add explicit conversion: `.into()`, `.try_into()`, `From::from()`
2. Change the type annotation
3. Fix the return type

### Trait Errors

**Pattern:** "trait X is not implemented for Y"

**Fix approaches:**
1. Add trait bound: `where T: Trait`
2. Implement the trait
3. Use a different type that implements it

## Examples

**User:** "fix error E0308"

**Agent:**
1. Runs `cargo check` to find error
2. Error: "expected `String`, found `&str`" at line 42
3. Reads context around line 42
4. Explains: "You're returning a string slice but function expects owned String"
5. Suggests:
   - Option 1: `.to_string()`
   - Option 2: Change return type to `&str`
6. User: "1"
7. Applies fix, verifies with `cargo check`
8. Explains: "`.to_string()` creates an owned copy"

## Error Handling

### Multiple Errors

If `cargo check` shows multiple errors:
1. List all errors with file:line
2. Ask: "Fix all or choose specific error?"
3. If "all", fix one at a time, re-checking after each

### Cascading Errors

If fixing one error reveals new ones:
```
Fixed original error, but found 2 new errors:
1. [error 1]
2. [error 2]

These may be related. Continue fixing?
```

### Cannot Determine Fix

If error is complex or ambiguous:
```
This error requires more context:
- [What's unclear]
- [What information is needed]

Can you provide:
1. [specific question]
2. [specific question]
```

---

**Skill Version:** 1.1
**Last Updated:** 2026-03-06
