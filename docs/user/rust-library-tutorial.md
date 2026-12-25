---
product: tagver
title: Rust library tutorial
order: 9
---

In this tutorial we build a small Rust program that uses the `tagver` crate to calculate the version of a Git repository, print its commit height and tag status, and override `Config` to bump the minor version. It takes about five minutes.

Before we start, make sure you have Rust 1.88 or later installed and the two-commit `tagver-demo` repository from [Getting started](getting-started.md) ready on disk.

## Create a binary crate

First we move to the parent directory of `tagver-demo` (omit `cd ..` if you are already outside `tagver-demo`), create a new Cargo binary project beside it, and add the `tagver` crate:

```sh
cd ..
cargo new tagver-consumer
cd tagver-consumer
cargo add tagver@0.1
```

## Calculate versions with default and custom configuration

Now we replace `src/main.rs` with a program that calculates the version of the current directory using `Config::default()` and then recalculates with `VersionPart::Minor`:

```rust
use tagver::{calculate_version, Config, TagVerError, VersionPart};

fn main() -> Result<(), TagVerError> {
    let default_result = calculate_version(".", &Config::default())?;
    println!(
        "Default version: {} (height: {}, from tag: {})",
        default_result.version, default_result.height, default_result.is_from_tag
    );

    let mut minor_config = Config::default();
    minor_config.auto_increment = VersionPart::Minor;
    let minor_result = calculate_version(".", &minor_config)?;
    println!("Minor auto-increment: {}", minor_result.version);

    Ok(())
}
```

`calculate_version` returns a [`CalculationResult`](rust-library.md#crate-root-tagver) containing the parsed [`Version`](rust-library.md#tagverversion), the first-parent commit `height`, and `is_from_tag`. See [Library architecture](library-architecture.md) for how strict discovery differs from fallback discovery.

## Run against the sample repository

Because `cargo new` creates a repository with no tags, we run our binary inside the sibling `tagver-demo` repository (which has one commit on top of tag `1.2.3`) using `--manifest-path`:

```sh
cd ../tagver-demo
cargo run --manifest-path ../tagver-consumer/Cargo.toml
```

We see the default patch pre-release version, its commit height and tag flag, and the minor auto-increment result:

```text
Default version: 1.2.4-alpha.0.1 (height: 1, from tag: false)
Minor auto-increment: 1.3.0-alpha.0.1
```

## Where to go next

We built a Rust binary that reads Git tag versions directly through `tagver`. From here:

- Embed versions safely in a `build.rs` script with fallback handling in [Embed repository versions in Rust](embed-version-in-rust.md).
- Read how `tagver` discovers repositories and handles shallow clones in [Library architecture](library-architecture.md).
- Look up every public module, struct, enum, and function in [Rust library](rust-library.md).
