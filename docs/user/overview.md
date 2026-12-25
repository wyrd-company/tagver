---
product: tagver
title: Overview
order: 5
---

Tagver calculates SemVer 2.0.0 version numbers directly from Git tags and commit history, with no version files to commit and no branch-naming conventions to maintain.

It is inspired by [MinVer](https://github.com/adamralph/minver) and built in Rust on [gitoxide](https://github.com/GitoxideLabs/gitoxide) so it runs as a single statically linked binary or an embedded Rust library without shelling out to `git`.

## Why tag-driven versioning

Versioning workflows typically fail in one of two ways: committed version files drift out of sync with release tags and add bump commits to history, while branch-inference tools couple version numbers to a specific branching model.

Tagver treats Git tags as the single source of truth. Any commit carrying a matching SemVer tag resolves to that exact version. Every commit after a tag derives its version deterministically from the nearest ancestor tag and the number of commits since that tag, regardless of branch name.

## How commit traversal works

When `tagver` runs in a repository, it walks the Git history in five steps:

1. **Tag discovery** — reads all tags under `refs/tags/` and keeps those matching the configured tag prefix.
2. **SemVer parsing** — strips the tag prefix and parses each remaining tag name as a strict SemVer 2.0.0 version, resolving annotated tags to their target commits. When multiple matching tags point to the same commit, `tagver` selects the highest `major.minor.patch` version; pre-release precedence is not compared, so tags sharing the same `major.minor.patch` resolve by Git reference order.
3. **First-parent traversal** — starts at `HEAD` and walks backwards following only the first parent of each commit until it reaches a tagged commit or the root commit.
4. **Height calculation** — counts the commits stepped from `HEAD` to that base commit.
5. **Version synthesis** — turns the base tag (or `0.0.0` if no tag was found), commit height, and runtime configuration into the final SemVer string.

Following only the first parent keeps commit height aligned with the mainline branch: merging a feature branch with many intermediate commits increments the mainline height by one merge commit rather than inflating it with side-branch history or picking up tags from merged branches.

## Version synthesis rules

The synthesized version depends on whether `HEAD` sits on a tag, past a stable (RTM) tag, past a pre-release tag, or in an untagged repository:

| Repository state | Rule applied | Example result |
| --- | --- | --- |
| Directly on tag `1.0.0` (height `0`) | Use the tag version unchanged. | `1.0.0` |
| 5 commits after RTM tag `1.0.0` | Increment the configured part (`patch` by default), add default pre-release identifiers (`alpha.0`), and append height. | `1.0.1-alpha.0.5` |
| Directly on pre-release tag `1.0.0-beta.1` | Use the pre-release tag unchanged. | `1.0.0-beta.1` |
| 3 commits after pre-release tag `1.0.0-beta.1` | Keep the version and pre-release identifiers, and append height. | `1.0.0-beta.1.3` |
| No matching tags, root commit (height `0`) or unborn `HEAD` | Start at `0.0.0` with default pre-release identifiers. | `0.0.0-alpha.0` |
| No matching tags, 2 commits after root (height `2`) | Start at `0.0.0` with default pre-release identifiers and append height. | `0.0.0-alpha.0.2` |

Incrementing past a stable tag ensures commits added after `1.0.0` never reuse `1.0.0` and sort below the upcoming `1.0.1` release under SemVer precedence.

## How modifiers interact

- **Minimum `major.minor` floor:** Applied only when `HEAD` is not directly on a matching tag (or when no tag exists). If the synthesized version is below the floor, `tagver` replaces it with `<major>.<minor>.0-<default-pre-release>` (without carrying the commit height into the raised version string).
- **Ignore height:** Zeroes the height used during version synthesis so commits past a tag stay at the base tag version. The reported `height` and `is_from_tag` fields in JSON output and `CalculationResult` still reflect the true walked commit distance.
- **Build metadata:** On an exact tag (`height == 0`), tag build metadata and configured build metadata merge as `<tag-meta>.<config-meta>`. On commits past a tag (`height > 0`), tag build metadata is dropped and only configured build metadata is appended.

To try Tagver hands-on, start with [Getting started](getting-started.md). For exact CLI flags, environment variables, and Rust API signatures, see [Command line](usage.md), [Configuration](config.md), and [Rust library](rust-library.md).
