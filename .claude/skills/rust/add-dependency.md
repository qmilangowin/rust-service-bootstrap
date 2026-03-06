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

Check if this is a Cargo workspace (root `Cargo.toml` contains `[workspace]`):
```bash
grep -q '^\[workspace\]' Cargo.toml && echo "workspace" || echo "single crate"
```

**If single crate** → skip to Step 5 and use `cargo add` directly.

**If workspace** → follow the workspace pattern (Step 4a).

### Step 4a: Workspace Dependency Pattern

Workspaces centralise versions in `[workspace.dependencies]`. **NEVER add a
versioned dep directly to a crate's `Cargo.toml` in a workspace** — it bypasses
version pinning and creates drift.

**First, check if the crate is already in workspace deps:**
```bash
grep '<crate-name>' Cargo.toml
```

**If already in `[workspace.dependencies]`:**
Only add the reference to the target crate's `Cargo.toml`:
```toml
# In crates/<target>/Cargo.toml
[dependencies]
<crate> = { workspace = true }
```

**If NOT yet in `[workspace.dependencies]`:**
1. Add the versioned entry to the root `Cargo.toml` first:
```toml
# In root Cargo.toml [workspace.dependencies]
<crate> = { version = "<version>", features = ["<feature>"] }
```
2. Then add the reference to the target crate:
```toml
# In crates/<target>/Cargo.toml
[dependencies]
<crate> = { workspace = true }
```

Ask which crate(s) need the dependency before editing.

### Step 5: Add Dependency (single crate only)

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

Show the added lines from `Cargo.toml`.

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

**User:** "add uuid with v4 feature" (workspace project)

**Agent:**
1. Looks up latest: `uuid = "1.8.0"`
2. Asks: "Need features? Common: v4, v7, serde"
3. User: "v4"
4. Checks root `Cargo.toml` — `uuid` not in `[workspace.dependencies]`
5. Adds to root `Cargo.toml`:
   ```toml
   uuid = { version = "1.8.0", features = ["v4"] }
   ```
6. Asks: "Which crate(s) need uuid?"
7. User: "example-core"
8. Adds to `crates/example-core/Cargo.toml`:
   ```toml
   uuid = { workspace = true }
   ```
9. Verifies with `cargo check`

**User:** "add serde to example-config" (serde already in workspace deps)

**Agent:**
1. Checks root `Cargo.toml` — `serde` already in `[workspace.dependencies]`
2. Adds only the reference to `crates/example-config/Cargo.toml`:
   ```toml
   serde = { workspace = true }
   ```
3. Verifies with `cargo check`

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

**Skill Version:** 1.1
**Last Updated:** 2026-03-06
