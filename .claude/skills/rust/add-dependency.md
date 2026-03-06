---
name: add-dependency
description: Add a Rust crate dependency with version lookup and feature selection. Triggers on "add crate", "add dependency", "install crate", "cargo add".
---

# Add Dependency Skill

Smart dependency management for Rust projects.

## CRITICAL: Version Lookup

**ALWAYS look up the latest version on crates.io before adding.**

Never guess or use outdated versions.

## Workflow

### Step 1: Parse Request

Extract:
- Crate name
- Optional version constraint
- Optional features

### Step 2: Look Up Crate

Search crates.io for the crate:
```bash
cargo search <crate-name> --limit 1
```

Get latest version and description.

### Step 3: Check Features

If the crate has features, list common ones:

**Common crates with features:**
- `serde` → `derive`, `json`
- `tokio` → `full`, `rt-multi-thread`, `macros`
- `clap` → `derive`, `cargo`
- `sqlx` → `runtime-tokio-rustls`, `postgres`, `mysql`

Ask user: "Do you need any specific features?"

### Step 4: Determine Location

Check if workspace:
```bash
cargo metadata --no-deps --format-version 1 | grep workspace_root
```

If workspace, ask which package to add to.

### Step 5: Add Dependency

**For binary/library crate:**
```bash
cargo add <crate>@<version> --features <features>
```

**For dev dependency:**
```bash
cargo add --dev <crate>@<version>
```

**For build dependency:**
```bash
cargo add --build <crate>@<version>
```

### Step 6: Verify

Run `cargo check` to ensure it compiles.

Show the added line from `Cargo.toml`.

### Step 7: Suggest Usage

Provide a basic usage example:

```rust
// For serde:
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
struct MyStruct {
    field: String,
}
```

## Common Crates Reference

| Crate | Purpose | Typical Features |
|-------|---------|------------------|
| `serde` | Serialization | `derive` |
| `tokio` | Async runtime | `full`, `macros` |
| `clap` | CLI parsing | `derive` |
| `anyhow` | Error handling | (none) |
| `thiserror` | Error derive | (none) |
| `sqlx` | SQL toolkit | `runtime-tokio-rustls`, `postgres` |
| `reqwest` | HTTP client | `json`, `blocking` |
| `tracing` | Logging | (none) |

## Examples

**User:** "add serde"

**Agent:**
1. Looks up latest: `serde = "1.0.197"`
2. Asks: "Need features? Common: derive, json"
3. User: "derive"
4. Runs: `cargo add serde@1.0.197 --features derive`
5. Verifies with `cargo check`
6. Shows usage example

**User:** "add tokio with full features"

**Agent:**
1. Looks up latest: `tokio = "1.36.0"`
2. Runs: `cargo add tokio@1.36.0 --features full`
3. Verifies compilation
4. Shows basic async example

## Error Handling

### Crate Not Found

If `cargo search` returns nothing:
```
Crate '{name}' not found on crates.io.

Did you mean one of these?
[suggest similar names]
```

### Compilation Fails

If `cargo check` fails after adding:
1. Show the error
2. Check if features are incompatible
3. Suggest removing and trying different features

### Version Conflict

If dependency conflicts with existing versions:
```
Version conflict detected:
- Existing: {crate} = "{version}"
- Requested: {crate} = "{new_version}"

Options:
1. Update existing dependency
2. Use compatible version
3. Cancel
```

---

**Skill Version:** 1.0
**Last Updated:** 2026-03-06
