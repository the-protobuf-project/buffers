#!/bin/sh
# Writes the Homebrew cask for buffers to stdout, from the release version and
# the checksums.txt of the release archives.
#
#   cask.sh VERSION CHECKSUMS_FILE
#
# VERSION has no leading v. CHECKSUMS_FILE has "SHA256  buffers_VERSION_OS_ARCH.ext"
# lines (sha256sum output). The cask is what GoReleaser's homebrew_casks wrote
# up to v0.2.4 from .github/release/goreleaser.yaml of that tag (same description, binaries and macOS
# quarantine step), plus a dependency on the kiln cask of the tap, because
# protoc-gen-buffers runs kiln. Linux and macOS archives only: Homebrew has no
# Windows. Exit 0 on success, 1 when an archive has no checksum, 2 on a wrong call.
set -eu

[ $# -eq 2 ] || { echo "usage: cask.sh VERSION CHECKSUMS_FILE" >&2; exit 2; }
version=$1
sums=$2
[ -f "$sums" ] || { echo "cask.sh: no such file: $sums" >&2; exit 2; }
case $version in v*|"") echo "cask.sh: VERSION must not start with v" >&2; exit 2 ;; esac

repo=https://github.com/the-protobuf-project/buffers

# sha OS ARCH: the sha256 of the archive for that platform.
sha() {
  name="buffers_${version}_$1_$2.tar.gz"
  found=$(awk -v n="$name" '$2 == n || $2 == "*" n { print $1; exit }' "$sums")
  [ -n "$found" ] || { echo "cask.sh: no checksum for $name" >&2; exit 1; }
  printf '%s' "$found"
}

# url_block OS ARCH: the url and sha256 lines for one platform.
url_block() {
  printf '      url "%s/releases/download/v%s/buffers_%s_%s_%s.tar.gz"\n' "$repo" "$version" "$version" "$1" "$2"
  printf '      sha256 "%s"\n' "$(sha "$1" "$2")"
}

# platform OS: the on_intel and on_arm blocks of one OS.
platform() {
  printf '  on_%s do\n    on_intel do\n' "$1"
  url_block "$2" amd64
  printf '    end\n    on_arm do\n'
  url_block "$2" arm64
  printf '    end\n  end\n\n'
}

# Collect first, so that a missing checksum prints no half-written cask.
out=$(
  printf 'cask "buffers" do\n'
  printf '  desc "Generate FlatBuffers, Cap n Proto, ROS and Wire schema from AIP-annotated protobuf"\n'
  printf '  homepage "https://github.com/the-protobuf-project/buffers"\n'
  printf '  version "%s"\n\n' "$version"
  platform macos darwin
  platform linux linux
  printf '  binary "protoc-gen-buffers"\n'
  printf '  binary "buffers"\n\n'
  printf '  depends_on cask: "the-protobuf-project/tap/kiln"\n\n'
  cat <<'EOF'
  postflight_steps do
    on_macos do
      run "/usr/bin/xattr", args: ["-dr", "com.apple.quarantine", "protoc-gen-buffers"], chdir: "."
      run "/usr/bin/xattr", args: ["-dr", "com.apple.quarantine", "buffers"], chdir: "."
    end
  end
end
EOF
) || exit 1
printf '%s\n' "$out"
