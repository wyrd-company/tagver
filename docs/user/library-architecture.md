---
product: tagver
title: Library architecture
order: 11
---

The `tagver` library crate exposes the same Git discovery and version calculation engine that powers the `tagver` CLI, without depending on `clap`, environment variables, or an external `git` binary.

## Strict vs. fallback entry points

The crate root provides two top-level functions for two distinct caller needs:

- **`calculate_version`** discovers a Git repository at or above the given path and returns `TagVerError::GitRepoNotFound` if opening it fails. Use it in release automation and CLI tools where running outside a valid repository is a configuration error.
- **`calculate_version_with_fallback`** treats `TagVerError::GitRepoNotFound` as an untagged repository and synthesizes the default version (`0.0.0-alpha.0`, honoring `default_prerelease_identifiers`, `minimum_major_minor`, and `build_metadata`). Because `Repository::discover` maps every failure to open a repository (including a malformed `.git/config`) to `TagVerError::GitRepoNotFound`, any repository-opening failure takes the fallback; `TagVerError::Other` errors from reading references or `HEAD` after opening still propagate. Use it in build scripts (`build.rs`) or tools that may run from extracted source tarballs.

Both functions take the repository path from their `work_dir` parameter (ignoring `Config::work_dir` and `Config::verbosity`, which are populated for callers such as the CLI) and return `CalculationResult`, which carries `version`, `height`, `is_from_tag`, and `work_dir`, and implements `Display` and `serde::Serialize`.

## Pure-Rust Git discovery and traversal

`Repository::discover` delegates to `gitoxide` (`gix::discover`) to walk upwards from the given path until it finds a Git repository (supporting both standard checkouts and linked worktrees). `parse_tags` reads references under `refs/tags/`, strips `Config::tag_prefix`, parses each remaining tag name with `semver::Version`, and peels annotated tags to their target commit object IDs.

Traversal walks from `HEAD` along each commit's first parent (`parents[0]`) without running `git` subprocesses. When `HEAD` is unborn (a freshly initialized repository with no commits), `calculate_version` returns the default version with `height == 0` and `is_from_tag == false`.

## Shallow clone detection

During discovery, `Repository::discover` records `gix::Repository::is_shallow()`. When `calculate_version` detects a shallow repository, it logs a warning through `tracing::warn!` advising the caller to run `git fetch --unshallow`, and continues calculating with the commits available locally.

## Version parsing and comparison notes

When reading Git tags internally, `parse_tags` constructs each `Version` via `Version::from_semver_full`, which preserves pre-release identifiers and build metadata. Direct callers parsing strings with `str::parse::<Version>()` use `Version::from_semver`, which retains only `major`, `minor`, and `patch`. Likewise, `Version`'s `Ord` implementation compares only `major`, `minor`, and `patch`.

For runnable library examples, see [Rust library tutorial](rust-library-tutorial.md) and [Embed repository versions in Rust](embed-version-in-rust.md). For every public signature, see [Rust library](rust-library.md).
