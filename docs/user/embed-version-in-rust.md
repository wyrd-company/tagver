---
product: tagver
title: Embed repository versions in Rust
order: 10
---

Embed a Git-tag version into a Rust binary at compile time using a Cargo `build.rs` script that stays safe outside a Git checkout (such as crates.io installs), refreshes when Git tags or `HEAD` change, and supports custom `Config` rules.

For every public type and method signature, see [Rust library](rust-library.md).

## Add `tagver` as a build dependency

From the root of your Rust crate, add `tagver` under `[build-dependencies]` so `build.rs` can import it (use `cargo add tagver` if you also call `tagver` at runtime from `src/`):

```sh
cargo add --build tagver@0.1
```

## Write `build.rs` with fallback and rebuild triggers

Create `build.rs` at the crate root. Use `calculate_version_with_fallback` so builds outside a Git checkout resolve to `0.0.0-alpha.0` instead of failing, and emit `cargo:rerun-if-changed` directives for the Git directory's `HEAD`, `refs`, and `packed-refs` so Cargo reruns the script after new commits or tags:

```rust
use std::path::PathBuf;
use tagver::{calculate_version_with_fallback, Config, Repository};

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());

    if let Ok(repo) = Repository::discover(&manifest_dir) {
        let git_dir = repo.inner().git_dir();
        println!("cargo:rerun-if-changed={}", git_dir.join("HEAD").display());
        println!("cargo:rerun-if-changed={}", git_dir.join("refs").display());
        let packed_refs = git_dir.join("packed-refs");
        if packed_refs.exists() {
            println!("cargo:rerun-if-changed={}", packed_refs.display());
        }
    }

    let version = calculate_version_with_fallback(&manifest_dir, &Config::default())
        .map(|result| result.version.to_string())
        .unwrap_or_else(|_| env!("CARGO_PKG_VERSION").to_owned());

    println!("cargo:rustc-env=APP_VERSION={version}");
}
```

If you run inside a linked Git worktree where shared tags live under the common Git directory, run `cargo clean -p <your-crate>` after tagging if Cargo caches an older `build.rs` output.

## Read the embedded version in `src/main.rs`

Read the compile-time environment variable with `env!("APP_VERSION")`:

```rust
fn main() {
    println!("App version: {}", env!("APP_VERSION"));
}
```

## Verify the embedded version and tag refresh

Run your crate inside a Git repository tagged `1.0.0`, then commit and tag `2.0.0` to confirm `build.rs` refreshes automatically:

```sh
cargo run
```

```text
App version: 1.0.0
```

After committing a change and running `git tag 2.0.0`, run `cargo run` again:

```sh
cargo run
```

```text
App version: 2.0.0
```

## Customize `Config` for release prefixes and floors

When calling `tagver` from library or binary code (`cargo add tagver@0.1`), construct a `Config` starting from `Config::default()` and override only the fields you need:

```rust
use std::path::Path;
use tagver::config::MajorMinor;
use tagver::{calculate_version, CalculationResult, Config, TagVerError, VersionPart};

pub fn calculate_release_candidate(repo_dir: &Path) -> Result<CalculationResult, TagVerError> {
    let min_floor = MajorMinor::parse("1.0").map_err(TagVerError::InvalidMajorMinor)?;
    let config = Config {
        tag_prefix: "release-".to_owned(),
        auto_increment: VersionPart::Minor,
        minimum_major_minor: Some(min_floor),
        default_prerelease_identifiers: vec!["rc".to_owned(), "0".to_owned()],
        build_metadata: Some("ci".to_owned()),
        ..Config::default()
    };

    calculate_version(repo_dir, &config)
}
```

One commit after tag `release-1.0.0`, `calculate_release_candidate` returns `1.1.0-rc.0.1+ci`. Because it calls `calculate_version`, it returns `TagVerError::GitRepoNotFound` if pointed at a non-Git directory.
