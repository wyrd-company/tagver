---
product: tagver
title: GitHub Action
order: 4
---

Run `tagver` in GitHub Actions to calculate your repository's version and pass the full version and its individual SemVer components to later workflow steps.

Before 1.0, pin the Action to an exact release tag such as `wyrd-company/tagver@0.1.8` rather than a floating major tag. For the full generated list of Action inputs, outputs, and runner requirements, see [GitHub Action reference](github-action-reference.md).

## Calculate a version in a workflow

Save [tagver-workflow.yml](examples/tagver-workflow.yml) as `.github/workflows/version.yml`:

```yaml
name: Calculate version

on:
  push:
    branches: [main]
  pull_request:

permissions:
  contents: read

jobs:
  version:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0

      - name: Calculate version
        id: tagver
        uses: wyrd-company/tagver@0.1.8

      - name: Print version outputs
        run: |
          echo "Full:           ${{ steps.tagver.outputs.version }}"
          echo "Major:          ${{ steps.tagver.outputs.major }}"
          echo "Minor:          ${{ steps.tagver.outputs.minor }}"
          echo "Patch:          ${{ steps.tagver.outputs.patch }}"
          echo "Pre-release:    ${{ steps.tagver.outputs.pre-release }}"
          echo "Build-metadata: ${{ steps.tagver.outputs.build-metadata }}"
```

Set `fetch-depth: 0` on `actions/checkout` so Git fetches all commits and tags. On a shallow clone, `tagver` prints a `WARN` line to standard output before the JSON payload, which causes the Action's Calculate step to fail with exit code `1` (`Error parsing JSON: Expecting value: line 1 column 1`), in addition to preventing `tagver` from reaching the nearest ancestor tag.

## Customize Action inputs for tagged releases

To filter prefixed tags, change the auto-increment component, enforce a minimum `major.minor` floor, stamp build metadata, or pin the downloaded `tagver` CLI version, save [tagver-release-workflow.yml](examples/tagver-release-workflow.yml):

```yaml
name: Release version

on:
  push:
    tags:
      - 'release-*'
  workflow_dispatch:

permissions:
  contents: read

jobs:
  version:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0

      - name: Calculate release version
        id: tagver
        uses: wyrd-company/tagver@0.1.8
        with:
          tag-prefix: 'release-'
          auto-increment: minor
          default-pre-release-identifiers: 'alpha.0'
          minimum-major-minor: '1.0'
          build-metadata: ci
          ignore-height: false
          working-directory: '.'
          tagver-version: '0.1.8'

      - name: Print calculated version
        run: echo "Calculated ${{ steps.tagver.outputs.version }}"
```

Pass bare SemVer release tags without a leading `v` to `tagver-version` (for example `'0.1.8'`), or omit it to use `'latest'`.

## Verify the expected outputs locally

The Action runs `tagver --format json` and maps the JSON fields to step outputs (`pre_release` joins its array items with `.` for the `pre-release` output, and `null` `build_metadata` becomes an empty string). To verify what your workflow will receive before pushing, run `tagver` locally with the same flags:

```sh
tagver --tag-prefix release- --auto-increment minor --minimum-major-minor 1.0 --build-metadata ci --format json
```

![Terminal recording showing tagver --format json and a local script reproducing the Action output mapping for version, major, minor, patch, pre-release, and build-metadata one commit after tag release-1.0.0.](assets/github-action.gif)

In the recording above, one commit after `release-1.0.0`, `tagver` emits JSON with `version` `"1.1.0-alpha.0.1+ci"`, `major` `1`, `minor` `1`, `patch` `0`, `pre_release` `["alpha", "0", "1"]`, and `build_metadata` `"ci"`, and `parse_outputs.py` reproduces the Action's JSON-to-step-outputs mapping locally (`version=1.1.0-alpha.0.1+ci`, `major=1`, `minor=1`, `patch=0`, `pre-release=alpha.0.1`, and `build-metadata=ci`).
