---
product: tagver
title: Getting started
order: 1
---

In this tutorial we create a small Git repository, tag a release, add a new commit, calculate text and JSON versions with `tagver`, and change an option to adjust the next version. It takes about three minutes.

Before we start, install `tagver` ([Installation](install.md)) and confirm that `tagver --version` runs in your terminal. You can also download and run the full synthetic history script in [tagver-demo-history.sh](examples/tagver-demo-history.sh).

![Terminal recording of tagver printing the version as text and as JSON one commit after the 1.2.3 tag.](assets/demo.gif)

In the recording above, we inspect a repository with a `1.2.3` tag and one commit on top of it, run `tagver` (`1.2.4-alpha.0.1`), run `tagver --format json`, and pass `--auto-increment minor` (`1.3.0-alpha.0.1`). Let us build that repository step by step so we can run every command ourselves.

## Create a sample repository

First we create a fresh directory, initialize a Git repository, make an initial commit, and tag it `1.2.3`:

```sh
mkdir tagver-demo && cd tagver-demo
git init -q
git config user.name "Demo Author"
git config user.email "demo@example.com"
printf '# demo\n' > README.md
git add README.md
git commit -q -m "Initial commit"
git tag 1.2.3
```

## Calculate the version on a tag

Now we run `tagver` while `HEAD` sits directly on the `1.2.3` tag:

```sh
tagver
```

```text
1.2.3
```

Because `HEAD` is on an exact SemVer tag, `tagver` prints `1.2.3` unchanged.

## Add a commit and inspect commit height

Now we add a file and commit it on top of `1.2.3`:

```sh
printf 'hello\n' > app.txt
git add app.txt
git commit -q -m "Add app file"
```

Now we run `tagver` again:

```sh
tagver
```

```text
1.2.4-alpha.0.1
```

Notice three things in that result: the patch number incremented from `3` to `4`, the default pre-release identifiers `alpha.0` were added, and `.1` records the commit height of `1` commit since `1.2.3`. See [Overview](overview.md) for why `tagver` increments past a stable tag this way.

## Request JSON output

Now we ask `tagver` for machine-readable JSON output:

```sh
tagver --format json
```

```json
{
  "build_metadata": null,
  "height": 1,
  "is_from_tag": false,
  "major": 1,
  "minor": 2,
  "patch": 4,
  "pre_release": [
    "alpha",
    "0",
    "1"
  ],
  "version": "1.2.4-alpha.0.1"
}
```

We see the full `version` alongside its numeric parts (`major`, `minor`, `patch`), the `pre_release` list, `height` (`1`), and `is_from_tag` (`false`).

## Change an option to bump the minor version

By default, `tagver` increments the patch version after a release tag. Now we pass `--auto-increment minor` (documented in [Command line](command-line.md)) to target the next minor version instead:

```sh
tagver --auto-increment minor
```

```text
1.3.0-alpha.0.1
```

`tagver` increments `1.2.3` to `1.3.0` and keeps the same pre-release identifiers and commit height.

## Where to go next

We built a Git history, calculated versions on and after a release tag in text and JSON, and changed the auto-increment target. From here:

- Configure tag prefixes, environment variables, version floors, and build metadata in [Configure versioning](configure-versioning.md).
- Run `tagver` in CI with [GitHub Action](github-action.md).
- Read how first-parent traversal and version synthesis work in [Overview](overview.md).
- Look up every flag, default, and JSON field in [Command line](command-line.md) and [Configuration](config.md).
