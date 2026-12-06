#!/usr/bin/env bash
# Install simshot on an x86-64 Linux machine:
#
#   curl -fsSL https://raw.githubusercontent.com/kareem-g/SimShot/main/install.sh | bash
#
# Puts the simshot command in ~/.local/bin and its scripts and hooks in ~/.local/share/simshot/src. Then run
# `simshot setup` once (x86Sim, Apple's iOS runtime, a first phone; about half an hour), or set
# SIMSHOT_SETUP=1 to run it now.
#
# Environment: SIMSHOT_VERSION (a release tag, default the latest), SIMSHOT_HOME, SIMSHOT_BIN,
# SIMSHOT_TARBALL (a local release tarball instead of downloading one).
set -Eeuo pipefail

REPO=kareem-g/SimShot
HOME_DIR=${SIMSHOT_HOME:-$HOME/.local/share/simshot}
BIN=${SIMSHOT_BIN:-$HOME/.local/bin}
say() { printf '==> %s\n' "$*"; }
die() { printf 'simshot install: %s\n' "$*" >&2; exit 1; }

[ "$(uname -s)" = Linux ] || die "simshot runs on Linux (x86-64); on a Mac, use Apple's own simulator"
[ "$(uname -m)" = x86_64 ] || die "simshot needs an x86-64 machine (found $(uname -m))"
command -v curl >/dev/null || die "curl is needed"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
if [ -n "${SIMSHOT_TARBALL:-}" ]; then
	cp "$SIMSHOT_TARBALL" "$tmp/simshot.tar.gz"
else
	if [ -z "${SIMSHOT_VERSION:-}" ] || [ "$SIMSHOT_VERSION" = latest ]; then
		url="https://github.com/$REPO/releases/latest/download/simshot-x86_64-linux.tar.gz"
	else
		url="https://github.com/$REPO/releases/download/$SIMSHOT_VERSION/simshot-x86_64-linux.tar.gz"
	fi
	say "Downloading $url"
	curl -fL --progress-bar -o "$tmp/simshot.tar.gz" "$url" || die "download failed"
	if curl -fsL -o "$tmp/sum" "$url.sha256"; then
		(cd "$tmp" && echo "$(cut -d' ' -f1 sum)  simshot.tar.gz" | sha256sum -c --quiet) || die "checksum mismatch"
	fi
fi

say "Installing into $HOME_DIR/src"
mkdir -p "$HOME_DIR" "$BIN"
rm -rf "$HOME_DIR/src.new"
mkdir -p "$HOME_DIR/src.new"
tar -xzf "$tmp/simshot.tar.gz" -C "$HOME_DIR/src.new" --strip-components=1
rm -rf "$HOME_DIR/src"
mv "$HOME_DIR/src.new" "$HOME_DIR/src"
ln -sf "$HOME_DIR/src/bin/simshot" "$BIN/simshot"
"$BIN/simshot" --version

case ":$PATH:" in *":$BIN:"*) ;; *) say "Add $BIN to your PATH: export PATH=\"$BIN:\$PATH\"" ;; esac
if [ "${SIMSHOT_SETUP:-0}" = 1 ]; then
	"$BIN/simshot" setup
else
	say "Next: simshot setup     (once: x86Sim, Apple's iOS runtime and a first phone)"
	say "Then: simshot up && simshot snapshot"
fi
