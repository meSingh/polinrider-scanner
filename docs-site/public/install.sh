#!/bin/sh
# Installs polinrider from its GitHub release, for Linux and macOS on x86_64
# and arm64. Served at https://polinriderscanner.com/install.sh and attached
# to every release from 3.3.3 on.
#
#   curl -fsSL https://polinriderscanner.com/install.sh | sh
#   curl -fsSL https://polinriderscanner.com/install.sh | sh -s -- --version v3.3.3
#
# Options:
#   --version vX.Y.Z      a release other than the latest
#   --bin-dir DIR         where the polinrider link goes
#   --dir DIR             where the release is unpacked, one folder per version
#   --require-provenance  fail unless gh verifies the build provenance
#
# As a normal user it installs under ~/.local and needs no root. As root it
# installs under /usr/local. It checks every download against the release's
# SHA256SUMS and stops on a mismatch; with gh installed and signed in, it also
# verifies the archive's build provenance. It runs only `polinrider --version`,
# to confirm the copy starts and finds its indicators, and edits no shell
# startup file.
#
# Everything is inside main, called on the last line, so a download cut short
# runs nothing. POSIX sh: dash, busybox ash and bash all run it.

set -u

REPO="meSingh/polinrider-scanner"

say() { printf '%s\n' "$*"; }
row() { printf '  %-11s %s\n' "$1" "$2"; }
die() { printf 'polinrider installer: %s\n' "$*" >&2; exit 1; }

have() { command -v "$1" >/dev/null 2>&1; }

fetch() { # URL FILE
  if have curl; then
    curl -fsSL --proto '=https' --tlsv1.2 --retry 3 -o "$2" "$1"
  elif have wget && ! wget --help 2>&1 | grep -q BusyBox; then
    wget -q --https-only -O "$2" "$1"
  else
    # BusyBox wget does not always check the server's certificate.
    die "needs curl or GNU wget"
  fi
}

sha256_of() { # FILE
  if have sha256sum; then
    sha256sum "$1" | cut -d ' ' -f 1
  elif have shasum; then
    shasum -a 256 "$1" | cut -d ' ' -f 1
  elif have openssl; then
    openssl dgst -sha256 -r "$1" | cut -d ' ' -f 1
  else
    die "needs sha256sum, shasum or openssl to check the download"
  fi
}

platform() {
  os=$(uname -s)
  arch=$(uname -m)
  case "$os" in
    Linux) os=linux ;;
    Darwin)
      os=macos
      # A shell running under Rosetta reports x86_64 on Apple silicon.
      if [ "$arch" = x86_64 ] && [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ]; then
        arch=arm64
      fi
      ;;
    MINGW* | MSYS* | CYGWIN*)
      die "on Windows, install it with scoop or winget: https://polinriderscanner.com/docs/quick-start/" ;;
    *) die "no release for $os. Supported: Linux and macOS" ;;
  esac
  case "$arch" in
    x86_64 | amd64) arch=x86_64 ;;
    aarch64 | arm64) arch=arm64 ;;
    *) die "no release for $arch. Supported: x86_64 and arm64" ;;
  esac
  printf '%s-%s' "$os" "$arch"
}

main() {
  version=""
  bin_dir=""
  dir=""
  require_provenance=0

  while [ $# -gt 0 ]; do
    case "$1" in
      --version) [ $# -ge 2 ] || die "--version needs a value"; version=$2; shift 2 ;;
      --bin-dir) [ $# -ge 2 ] || die "--bin-dir needs a value"; bin_dir=$2; shift 2 ;;
      --dir) [ $# -ge 2 ] || die "--dir needs a value"; dir=$2; shift 2 ;;
      --require-provenance) require_provenance=1; shift ;;
      -h | --help)
        say "Usage: install.sh [--version vX.Y.Z] [--bin-dir DIR] [--dir DIR] [--require-provenance]"
        exit 0 ;;
      *) die "unknown option: $1" ;;
    esac
  done

  case "$version" in
    "") ;;
    v[0-9]*) ;;
    [0-9]*) version="v$version" ;;
    *) die "not a version: $version" ;;
  esac

  if [ "$(id -u)" = 0 ]; then
    : "${bin_dir:=/usr/local/bin}"
    : "${dir:=/usr/local/lib/polinrider}"
  else
    [ -n "${HOME:-}" ] || die "HOME is not set. Pass --bin-dir and --dir"
    : "${bin_dir:=$HOME/.local/bin}"
    : "${dir:=$HOME/.local/share/polinrider}"
  fi

  have tar || die "needs tar"
  target=$(platform) || exit 1

  tmp=$(mktemp -d 2>/dev/null || mktemp -d -t polinrider) || die "cannot make a temporary folder"
  trap 'rm -rf "$tmp"' EXIT
  trap 'exit 1' HUP INT TERM

  say "polinrider installer"
  row System "$(printf '%s' "$target" | sed 's/^linux/Linux/; s/^macos/macOS/; s/-/ /')"

  # SHA256SUMS names every asset with its tag, so the latest release's file
  # says which version "latest" is, and the archive is then fetched by that
  # exact tag.
  if [ -n "$version" ]; then
    sums_url="https://github.com/$REPO/releases/download/$version/SHA256SUMS"
  else
    sums_url="https://github.com/$REPO/releases/latest/download/SHA256SUMS"
  fi
  fetch "$sums_url" "$tmp/SHA256SUMS" || die "cannot download $sums_url"

  line=$(grep -E "  polinrider-v[0-9][^ ]*-$target\.tar\.gz\$" "$tmp/SHA256SUMS" | head -n 1)
  [ -n "$line" ] || die "the release has no archive for $target"
  want=${line%% *}
  file=${line#*  }
  tag=${file#polinrider-}
  tag=${tag%-"$target".tar.gz}
  row Release "$tag"

  fetch "https://github.com/$REPO/releases/download/$tag/$file" "$tmp/$file" \
    || die "cannot download $file"
  got=$(sha256_of "$tmp/$file")
  [ "$got" = "$want" ] || die "checksum mismatch for $file. Nothing was installed"
  row Checksum ok

  if have gh; then
    gh attestation verify "$tmp/$file" --repo "$REPO" >"$tmp/gh.log" 2>&1
    status=$?
    if [ "$status" = 0 ]; then
      row Provenance ok
    elif [ "$status" = 4 ]; then
      # gh exits 4 when it is not signed in.
      [ "$require_provenance" = 0 ] || die "gh is not signed in, so the provenance cannot be checked. Run gh auth login"
      row Provenance "skipped, gh not signed in"
    else
      cat "$tmp/gh.log" >&2
      die "the build provenance of $file did not verify. Nothing was installed"
    fi
  else
    [ "$require_provenance" = 0 ] || die "--require-provenance needs gh: https://cli.github.com"
    row Provenance "skipped, gh not installed"
  fi

  tar -xzf "$tmp/$file" -C "$tmp" || die "cannot unpack $file"
  unpacked="$tmp/polinrider-$tag-$target"
  if [ ! -x "$unpacked/polinrider" ] || [ ! -f "$unpacked/ioc/strong.txt" ]; then
    die "$file does not hold polinrider and its indicators"
  fi

  mkdir -p "$dir" "$bin_dir" || die "cannot create $dir or $bin_dir"
  dest="$dir/$tag"
  if [ -e "$dest" ]; then
    mv "$dest" "$tmp/previous" || die "cannot replace $dest"
  fi
  mv "$unpacked" "$dest" || die "cannot move the release into $dest"
  ln -sf "$dest/polinrider" "$bin_dir/polinrider" || die "cannot link $bin_dir/polinrider"

  # The installed copy has to start and find its indicators through the link.
  if ! out=$("$bin_dir/polinrider" --version 2>&1); then
    say "$out" >&2
    if [ "${target%%-*}" = linux ]; then
      die "$tag cannot start on this system. Releases before v3.3.3 need glibc 2.39 or later"
    fi
    die "$tag cannot start on this system"
  fi
  case "$out" in
    *"NOT USABLE"*) die "polinrider cannot find its indicators in $dest/ioc" ;;
  esac
  row Installed "$bin_dir/polinrider"

  case ":${PATH:-}:" in
    *":$bin_dir:"*) ;;
    *)
      say ""
      say "$bin_dir is not on your PATH. Add it:"
      say "  export PATH=\"$bin_dir:\$PATH\""
      ;;
  esac

  say ""
  say "Run it:  polinrider"
}

main "$@"
