---
product: tagver
title: Installation
order: 2
install: true
---

Install the `tagver` CLI with Homebrew, Cargo, a prebuilt GitHub release archive, or by building from source.

## Homebrew

Install from the Wyrd Company Homebrew tap on macOS (Apple Silicon) or Linux (Intel Mac users should install with Cargo instead):

```sh
brew install wyrd-company/tools/tagver
```

Or tap once and install by short name:

```sh
brew tap wyrd-company/tools
brew install tagver
```

## Cargo

The CLI crate is published on crates.io as `tagver-cli` and installs the `tagver` binary. Building from source with Cargo requires Rust 1.88 or later; pass `--locked` so Cargo uses the release's locked dependency versions compatible with Rust 1.88:

```sh
cargo install tagver-cli --locked
```

To embed version calculation in a Rust program instead, add the `tagver` library crate (see [Rust library tutorial](rust-library-tutorial.md)):

```sh
cargo add tagver
```

## Prebuilt release archives

Download a release archive for your platform from the [latest GitHub release](https://github.com/wyrd-company/tagver/releases/latest):

| Platform | Archive asset |
| --- | --- |
| Linux x86_64 | `tagver-linux-x86_64.tar.gz` |
| Linux arm64 | `tagver-linux-arm64.tar.gz` |
| macOS arm64 (Apple Silicon) | `tagver-macos-arm64.tar.gz` |
| Windows x86_64 | `tagver-windows-x86_64.zip` |

Unix `.tar.gz` archives contain a directory holding the `tagver` binary. Prebuilt Linux binaries are dynamically linked and require glibc 2.34 or later (Ubuntu 22.04+, Debian 12+, or newer); on older glibc distributions such as Ubuntu 20.04 or musl distributions such as Alpine, install from source with Cargo instead. For Linux x86_64, extract and install it onto your `PATH`:

```sh
curl -LO https://github.com/wyrd-company/tagver/releases/latest/download/tagver-linux-x86_64.tar.gz
tar -xzf tagver-linux-x86_64.tar.gz
sudo install tagver-linux-x86_64/tagver /usr/local/bin/tagver
```

The Windows archive (`tagver-windows-x86_64.zip`) contains `tagver.exe` directly at the archive root. Extract `tagver.exe` into a directory on your `PATH`.

## Build from source

Building from a local clone requires Rust 1.88 or later:

```sh
git clone https://github.com/wyrd-company/tagver.git
cd tagver
cargo install --path crates/cli
```

## Verify the installation

Confirm that `tagver` is on your `PATH` and check its build details:

```sh
tagver --version
tagver --help
```

![Terminal screenshot of tagver --version showing build metadata and tagver --help listing all arguments and options.](assets/install.png)

In the terminal output, `tagver --version` prints the installed version alongside the Git commit, build timestamp, and Rust compiler version, and `tagver --help` lists the positional `[WORKING_DIRECTORY]` argument and every command-line option.

Follow [Getting started](getting-started.md) to walk through your first version calculation.
