#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --release --locked --offline --target-dir target
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
arch=$(dpkg --print-architecture)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
install -Dm755 target/release/daybreak "$stage/usr/bin/daybreak"
install -Dm644 packaging/daybreak-first-run.desktop "$stage/etc/xdg/autostart/daybreak-first-run.desktop"
install -Dm644 packaging/org.pinkstaros.Daybreak.desktop "$stage/usr/share/applications/org.pinkstaros.Daybreak.desktop"
install -Dm644 SETUP.md "$stage/usr/share/doc/daybreak/SETUP.md"
mkdir -p "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<CONTROL
Package: daybreak
Version: $version
Architecture: $arch
Section: x11
Priority: optional
Maintainer: PinkStarOS <noreply@users.noreply.github.com>
Depends: orbit-settings (>= 1.1.4), orbit-theme-icons, libc6 (>= 2.41), libgcc-s1, libxkbcommon0, libpam0g, libcrypt1, pkexec
Suggests: zenit (>= 1.1)
Description: Welcome and desktop setup for PinkStarOS Orbit
CONTROL
dpkg-deb --root-owner-group --build "$stage" "target/daybreak_${version}_${arch}.deb"
