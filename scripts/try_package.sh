#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
#
# Build the package of this system from the archives of a release, install it, ask its program for
# an answer, and take it away again. It changes the system, so it runs as root in a container of CI.
#
#   scripts/try_package.sh FOLDER PACKAGE ARCHIVE VERSION PROGRAM ANSWER [ARGUMENT...]
#
# FOLDER has what scripts/release.sh wrote, and ARCHIVE is the name of its archives. PROGRAM, called with
# each ARGUMENT, has to say ANSWER. Debian, Ubuntu, Fedora and Arch Linux are known.
set -euo pipefail

from=$(cd "$1" && pwd) name=$2 archive=$3 version=$4 program=$5 answer=$6
shift 6
arguments=("$@")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
archives=("$from/$archive-$version.tar.gz")
[ ! -f "$from/$archive-$version-crates.tar.gz" ] || archives+=("$from/$archive-$version-crates.tar.gz")

try_debian() {
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    apt-get install -qq -y --no-install-recommends build-essential ca-certificates > /dev/null
    for each in "${archives[@]}"; do tar -C "$work" -xf "$each"; done
    cd "$work/$archive-$version"
    cp -r pkg/debian debian
    apt-get build-dep -qq -y --no-install-recommends "$PWD" > /dev/null
    if command -v rustup > /dev/null; then rustup toolchain install stable --profile minimal; fi
    dpkg-buildpackage -b -us -uc -nc
    # The container leaves manual pages out, and a person does not.
    apt-get install -y --no-install-recommends -o 'Dpkg::Options::=--path-include=/usr/share/*' \
        "$work/${name}_$version"-*.deb
    ask
    dpkg --verify "$name"
    apt-get purge -y "$name"
}

try_fedora() {
    dnf install -q -y rpm-build dnf5-plugins
    mkdir -p "$work/SOURCES"
    cp "${archives[@]}" "$work/SOURCES"
    tar -C "$work" --strip-components=3 -xf "${archives[0]}" "$archive-$version/pkg/fedora/$name.spec"
    dnf builddep -q -y "$work/$name.spec"
    rpmbuild -bb --define "_topdir $work" "$work/$name.spec"
    dnf install -q -y "$work"/RPMS/*/"$name-$version"-*.rpm
    ask
    rpm -V "$name"
    dnf remove -q -y "$name"
}

try_arch() {
    cp "${archives[@]}" "$from/PKGBUILD" "$work"
    local depends=() makedepends=() checkdepends=()
    # shellcheck source=/dev/null
    . "$work/PKGBUILD"
    pacman -Syu --needed --noconfirm "${depends[@]}" "${makedepends[@]}" "${checkdepends[@]}" > /dev/null
    # makepkg refuses to be root.
    chown -R nobody "$work"
    (cd "$work" && runuser -u nobody -- env HOME="$work" makepkg)
    # The container leaves manual pages out, and a person does not.
    sed '/^NoExtract/d' /etc/pacman.conf > "$work/pacman.conf"
    pacman --config "$work/pacman.conf" -U --noconfirm "$work/$name-$version"-*.pkg.tar.*
    ask
    pacman -Qkk "$name"
    pacman -Rn --noconfirm "$name"
}

ask() {
    local said
    said=$("$program" "${arguments[@]}" 2>&1) || true
    grep -qF -- "$answer" <<< "$said" || { echo "$program says: $said" >&2; exit 1; }
    test -d "/usr/share/licenses/$name"
}

# shellcheck source=/dev/null
. /etc/os-release
case $ID in
debian | ubuntu) try_debian ;;
fedora) try_fedora ;;
arch) try_arch ;;
*)
    echo "try_package.sh: $ID is not known here" >&2
    exit 2
    ;;
esac
if command -v "$program" || [ -e "/usr/share/licenses/$name" ]; then
    echo "try_package.sh: the package left something behind" >&2
    exit 1
fi
echo "$PRETTY_NAME: $name $version was built, installed, asked and taken away"
