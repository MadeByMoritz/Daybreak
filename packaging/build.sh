#!/bin/sh
# SPDX-License-Identifier: LicenseRef-MOL-1.0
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
install -Dm644 LICENSE "$stage/usr/share/doc/daybreak/copyright"
install -Dm644 THIRD-PARTY-LICENSES "$stage/usr/share/doc/daybreak/THIRD-PARTY-LICENSES"
gzip -9n "$stage/usr/share/doc/daybreak/THIRD-PARTY-LICENSES"
printf 'daybreak (%s) stable; urgency=medium\n\n  * Release %s, see https://github.com/MadeByMoritz/Daybreak/releases\n\n -- PinkStarOS <noreply@users.noreply.github.com>  %s\n' \
    "$version" "$version" "$(date -R -u -d "@${SOURCE_DATE_EPOCH:-$(date +%s)}")" |
    gzip -9n > "$stage/usr/share/doc/daybreak/changelog.gz"
mkdir -p "$stage/DEBIAN"
echo /etc/xdg/autostart/daybreak-first-run.desktop > "$stage/DEBIAN/conffiles"
cat > "$stage/DEBIAN/control" <<CONTROL
Package: daybreak
Version: $version
Architecture: $arch
Section: x11
Priority: optional
Maintainer: PinkStarOS <noreply@users.noreply.github.com>
Depends: orbit-settings (>= 1.3.0), orbit-theme-icons, libc6 (>= 2.41), libgcc-s1, libxkbcommon0, libpam0g, libcrypt1, pkexec
Suggests: zenit (>= 1.1)
Description: Welcome and desktop setup for PinkStarOS Orbit
 DayBreak greets a new account after the first sign-in and leads
 through appearance, panel, displays and devices with the pages of the
 Orbit settings. It can be opened again from the start menu at any time.
CONTROL
dpkg-deb --root-owner-group --build "$stage" "target/daybreak_${version}_${arch}.deb"
