# Contributing

## Development

### Building

```bash
# Build all crates
cargo build

# Build specific crate
cargo build -p tagver-cli

# Build release version
cargo build --release
```

### Testing

```bash
# Run all tests
cargo test

# Run tests for specific crate
cargo test -p tagver

# Run integration tests
cargo test --test integration
```

### Homebrew formula regression

After `cargo build --workspace`, run:

```bash
python3 -m unittest discover -s scripts -p 'test_homebrew_formula.py'
python3 scripts/test-homebrew-formula.py --binary target/debug/tagver
```

This Linux x86_64 check selects GitHub's latest published Tagver release and downloads its archives and `SHA256SUMS`. It verifies the archives and runs the same [formula renderer](scripts/render-homebrew-formula.sh) the release chain uses, then exercises the generated formula's assertion against the released and built CLIs. CI also rehearses the release archives by installing and testing the formula with Homebrew.

### Example repositories

To test the implementation, you can create example Git repositories:

```bash
# Linear history with tags
git init linear-test
cd linear-test
git commit --allow-empty -m "Initial commit"
git tag 1.0.0
git commit --allow-empty -m "Second commit"
git commit --allow-empty -m "Third commit"

# Test with MinVer
minver --working-directory linear-test
```

## Releasing

[Intentional](https://wyrd.foo/docs/intentional/) manages release versions, changelogs, dependency ranges and tags. The configuration lives in `.intentional/config.yml`.

- `tagver` versions the crate manifests and `version` in `docs/user/docs.yml`. Its bare SemVer tag, such as `1.2.3`, publishes the CLI archives, both crates, the Homebrew formula and the product docs.
- `tagver-docs` versions the public docs independently through `docs-version` in `docs/user/docs.yml` and a tag such as `tagver-docs@1.2.3`. A docs-only release publishes the docs and a GitHub Release with their notes. The latest Tagver CLI release stays the default download.

1. Add an intent to each PR with a user-facing change. Use `tagver-docs:patch` for docs-only changes.

   ```bash
   intentional add --release-unit tagver:patch \
     --message "Describe the user-visible outcome."
   ```

   Use `major` for a breaking change, `minor` for a capability and `patch` for a fix. Before 1.0, a major bump advances the minor version and the other bumps advance the patch version. Commit the intent with the change.
2. After CI succeeds on `main`, the Version workflow opens or updates a release PR. It applies the pending intents and updates `Cargo.lock`.
3. Merge the release PR when the version is ready. After CI succeeds, the chain tags that commit, builds and smoke tests the release, then publishes it. The Action's floating major tag starts at 1.0. The docs workflow can also be dispatched for an existing tag or commit.

The [release-chain template](https://intentional.foo/docs/release/adopt/) owns the generated files recorded in `.toha.json`. Apply a template update through Toha. Keep the local archive, smoke, formula and publication hooks in their repository files.

## Public docs

The public docs are `docs/user/docs.yml` and the pages and downloadable examples under `docs/user/`. Everything under `docs/user/` is published to [wyrd.foo](https://wyrd.foo/tools/tagver/). Each page names its product with `product: tagver` in its front matter, and `docs.yml` lists every asset a page or product field uses. Other files in `docs/` are private. Do not edit `version` or `docs-version` in `docs.yml`: Intentional writes them.

- **Regenerate reference pages:** Run `task docs:generate` to regenerate `docs/user/usage.md`, `docs/user/config.md`, `docs/user/github-action-reference.md`, and `docs/user/rust-library.md` from the CLI parser, configuration defaults, `action.yml`, and `crates/core/src/*.rs`. Edit the source definitions and doc comments rather than hand-editing generated pages.
- **Regenerate terminal captures:** Run `task demo` (requires `vhs`, e.g. `brew install vhs`) to regenerate `docs/user/assets/demo.gif`, `docs/user/assets/install.png`, `docs/user/assets/configure.gif`, and `docs/user/assets/github-action.gif` from the scripts in `docs/demo/`. Capture `install.png` from a release-tag checkout (for example `0.1.8`) so `tagver --version` shows the released version rather than a post-tag pre-release.
- **Check docs compliance:** `cargo test --workspace` verifies generated reference freshness, obsolete generated pages, relative links and heading fragments, the ban on design-document links (Markdown, autolinks, bare URLs, and HTML links), per-listed-asset usage and navigation coverage, downloadable examples, CLI invocation parsing, and live offline execution of the Rust tutorial and how-to code (including `build.rs` tag-refresh behavior). `task lint` and `task check` also run `rumdl` and `ryl` for Markdown and YAML linting; install them with `brew install rumdl ryl` or `cargo install rumdl ryl`.

## Code Style

- Run `cargo fmt --all` before committing
- Ensure `cargo clippy --workspace --all-targets -- -D warnings` passes
- Follow Rust naming conventions and prefer small, focused functions

## Pull Request Process

1. Fork the repository and create a feature branch (`git checkout -b feature/my-feature`)
2. Make your changes with appropriate tests
3. Run `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`
4. Ensure commits are focused and well-described
5. Open a pull request with a clear summary and testing notes

## Reporting Issues

When filing an issue, please include:
- `tagver` version (`tagver --version`)
- Rust version (`rustc --version`)
- Operating system and shell
- Reproduction steps and expected vs. actual behavior
