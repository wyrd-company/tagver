---
product: tagver
title: Embed repository versions in Rust
order: 10
---

Calculate a repository version from Rust code (including Cargo `build.rs` build scripts) without failing when a crate is compiled outside a Git checkout, and apply custom tag prefixes, minimum version floors, or build metadata.

For every public type and method signature, see [Rust library](rust-library.md).

## Compute a version with fallback for non-Git builds

When a crate is installed from crates.io or extracted from a source tarball, no `.git` directory is present. Use `calculate_version_with_fallback` so non-Git directories resolve cleanly to the default version (`0.0.0-alpha.0` with default configuration) instead of returning `TagVerError::GitRepoNotFound`:

```rust
use std::path::Path;
use tagver::{calculate_version_with_fallback, Config, TagVerError};

pub fn resolve_build_version(repo_dir: &Path) -> Result<String, TagVerError> {
    let result = calculate_version_with_fallback(repo_dir, &Config::default())?;
    Ok(result.version.to_string())
}
```

In a `build.rs` script, pass `env!("CARGO_MANIFEST_DIR")` (or the workspace root) to `resolve_build_version` and emit `println!("cargo:rustc-env=APP_VERSION={version}");` so your binary can read `env!("APP_VERSION")` at compile time.

## Configure tag prefixes, version floors, and metadata

Build a `Config` starting from `Config::default()` and override only the fields your application needs:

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

`calculate_version` returns `TagVerError::GitRepoNotFound` if `repo_dir` is not inside a Git repository, ensuring release tooling fails loudly when pointed at the wrong directory.

## Check the result

Run `cargo test` in your crate against both a temporary Git repository (verifying `result.is_from_tag` and `result.height`) and a plain directory (confirming `calculate_version_with_fallback` returns `0.0.0-alpha.0`).
