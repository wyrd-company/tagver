#!/usr/bin/env bash
set -euo pipefail

release="${1:?release tag is required}"
version="${2:?version is required}"
files="${3:?archive directory is required}"
output="${4:?formula path is required}"
repository="${GITHUB_REPOSITORY:?repository is required}"
url="https://github.com/$repository/releases/download/$release"

checksum() {
    local digest
    digest="$(sha256sum -- "$files/$1")"
    printf '%s\n' "${digest%% *}"
}

linux_x86_64=tagver-linux-x86_64.tar.gz
linux_arm64=tagver-linux-arm64.tar.gz
macos_arm64=tagver-macos-arm64.tar.gz
linux_x86_64_sha="$(checksum "$linux_x86_64")"
linux_arm64_sha="$(checksum "$linux_arm64")"
macos_arm64_sha="$(checksum "$macos_arm64")"

# Homebrew reads the version from these URLs only when the tag is the version
# and is dot-separated numbers, and `brew audit` rejects a version line that
# repeats it. From any other tag, such as 1.2.3-rc.1, it reads part of the file
# name, so the line names the version.
version_line="
  version \"$version\""
if [[ "$release" == "$version" && "$version" =~ ^[0-9]+(\.[0-9]+)*$ ]]; then
    version_line=""
fi

mkdir -p "$(dirname "$output")"
cat > "$output" <<FORMULA
class Tagver < Formula
  desc "Command-line tool for minimalistic versioning using Git tags"
  homepage "https://github.com/$repository"
  url "$url/$macos_arm64"$version_line
  sha256 "$macos_arm64_sha"
  license "Apache-2.0"

  on_macos do
    depends_on arch: :arm
  end

  on_linux do
    on_arm do
      url "$url/$linux_arm64"
      sha256 "$linux_arm64_sha"
    end

    on_intel do
      url "$url/$linux_x86_64"
      sha256 "$linux_x86_64_sha"
    end
  end

  def install
    bin.install "tagver"
    prefix.install_metafiles
  end

  test do
    assert_match "Calculate version numbers", shell_output("#{bin}/tagver --help")
  end
end
FORMULA
