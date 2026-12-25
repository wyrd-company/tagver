---
product: tagver
title: Configure versioning
order: 3
---

Customize how `tagver` discovers tags, increments versions, formats pre-release identifiers, enforces a version floor, and attaches build metadata using command-line flags or `TAGVER_*` environment variables.

For the complete list of flags, environment variables, accepted values, and defaults, see [Command line](usage.md) and [Configuration](config.md).

![Terminal recording showing tagver filtering release- prefixed tags, reading TAGVER_ environment variables, and overriding them with CLI flags.](assets/configure.gif)

In the recording above, we run `tagver --tag-prefix release-` one commit after `release-1.0.0` (`1.0.1-alpha.0.1`), export `TAGVER_TAGPREFIX=release-` and `TAGVER_AUTOINCREMENT=minor` to get `1.1.0-alpha.0.1`, and then override the environment with `tagver --auto-increment major --build-metadata ci.42` (`2.0.0-alpha.0.1+ci.42`).

## Filter tags by prefix

When your repository uses prefixed release tags such as `v1.2.3` or `release-1.2.3`, pass `--tag-prefix` (or set `TAGVER_TAGPREFIX`) so `tagver` strips the prefix and ignores unrelated tags:

```sh
tagver --tag-prefix v
tagver --tag-prefix release-
```

Tags that do not start with the prefix are ignored.

## Choose which version component increments

After a stable release tag, `tagver` increments `patch` by default. Pass `--auto-increment` with `minor` or `major` when preparing the next feature or breaking release:

```sh
tagver --auto-increment minor
tagver --auto-increment major
```

## Customize default pre-release identifiers

Replace the default `alpha.0` pre-release label with dot-separated SemVer identifiers using `--default-pre-release-identifiers`:

```sh
tagver --default-pre-release-identifiers preview.1
```

One commit after `1.2.3`, this produces `1.2.4-preview.1.1`.

## Enforce a minimum major.minor version

Set a version floor with `--minimum-major-minor` when a repository has no tags yet or when the next release should jump ahead of earlier tags:

```sh
tagver --minimum-major-minor 2.0
```

When `HEAD` is not directly on a tag and the calculated version is below `2.0`, `tagver` raises it to `2.0.0-alpha.0` (using your configured default pre-release identifiers). If `HEAD` sits directly on a tag, the tag's own version is kept.

## Append build metadata

Attach CI build numbers or commit context after `+` with `--build-metadata`:

```sh
tagver --build-metadata ci.42
```

On an exact tag that already carries build metadata (such as `1.2.3+local`), `tagver` joins both values with a dot (`1.2.3+local.ci.42`). On commits past a tag, tag metadata is not carried forward and only your configured `--build-metadata` value is appended.

## Suppress commit height

Pass `--ignore-height` when you want version synthesis to omit the commit distance from the nearest tag:

```sh
tagver --ignore-height
```

One commit after `1.2.3`, `tagver --ignore-height` outputs `1.2.3` instead of `1.2.4-alpha.0.1`. In `--format json` output, `height` still reports the actual walked commit distance (`1`) and `is_from_tag` remains `false`.

## Set job-wide defaults with environment variables

In CI jobs or shell sessions where multiple commands call `tagver`, export `TAGVER_*` variables once so every run shares the same policy:

```sh
export TAGVER_TAGPREFIX=release-
export TAGVER_AUTOINCREMENT=minor
export TAGVER_MINIMUMMAJORMINOR=1.0
tagver --format json
```

Command-line flags override environment variables for a single run:

```sh
TAGVER_AUTOINCREMENT=minor tagver --auto-increment patch
```

Note that `TAGVER_IGNOREHEIGHT=true` cannot be turned off with a CLI flag; unset or set `TAGVER_IGNOREHEIGHT=false` instead.

## Analyze another repository directory

Pass a path as the positional working-directory argument to calculate a version without changing directories:

```sh
tagver ../other-repo --format json
```

## Verify the resolved configuration

Run `tagver` with `--format json` to inspect the calculated version fields, or pass `-v debug` when debugging locally to print the resolved `Config` struct and traversal details:

```sh
tagver -v quiet --format json
tagver -v debug
```

Tracing logs share standard output with the calculated version, and the default `normal` verbosity prints `WARN` lines (for example on a shallow clone) before the version or JSON output. Whenever a script parses `tagver` output, pass the `-v quiet` CLI flag (`TAGVER_VERBOSITY` does not configure CLI logging).
