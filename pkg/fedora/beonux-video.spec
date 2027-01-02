# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Cargo strips the programs, so there is nothing for a package of symbols.
%global debug_package %{nil}

Name:           beonux-video
Version:        0.0.1
Release:        1%{?dist}
Summary:        Play films in a window, read by a locked process
License:        GPL-3.0-or-later AND (MIT OR Apache-2.0)
URL:            https://github.com/beonux/beonux-video
Source0:        %{url}/releases/download/v%{version}/%{name}-%{version}.tar.gz
Source1:        %{url}/releases/download/v%{version}/%{name}-%{version}-crates.tar.gz
ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.92
BuildRequires:  gcc
BuildRequires:  make
BuildRequires:  python3
BuildRequires:  pkgconfig(gtk4) >= 4.20
BuildRequires:  pkgconfig(gstreamer-1.0) >= 1.24
BuildRequires:  pkgconfig(gstreamer-plugins-base-1.0)
BuildRequires:  gstreamer1-plugin-libav
BuildRequires:  gstreamer1-plugins-bad-free
BuildRequires:  gstreamer1-plugins-good
Requires:       gstreamer1-plugin-libav
Requires:       gstreamer1-plugins-bad-free
Requires:       gstreamer1-plugins-good

%description
Video Player plays the films on this computer. A process of its own reads each
film, and gives up the files of the person, the network and other programs
before it reads the first byte.

%prep
%setup -q
# The crates come after the source, because both bring a .cargo/config.toml.
tar -C .. -xf %{SOURCE1}

%build
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make build PREFIX=%{_prefix}

%check
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
cargo test --frozen

%install
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make install PREFIX=%{_prefix} DESTDIR=%{buildroot}
# Most crates ask that their licence goes along with the program.
python3 -I scripts/crate_licences.py > %{buildroot}%{_datadir}/licenses/%{name}/crates.txt

%files
%license %{_datadir}/licenses/%{name}
%dir %{_prefix}/lib/beonux-video
%{_bindir}/beonux-video
%{_prefix}/lib/beonux-video/beonux-video-decoder
%{_datadir}/applications/org.beonux.Video.desktop
%{_datadir}/bash-completion/completions/beonux-video
%{_datadir}/fish/vendor_completions.d/beonux-video.fish
%dir %{_docdir}/%{name}
%{_docdir}/%{name}/USER-MANUAL.md
%{_docdir}/%{name}/USER-MANUAL.fr.md
%{_mandir}/man1/beonux-video.1*
%{_mandir}/fr/man1/beonux-video.1*
%{_datadir}/zsh/site-functions/_beonux-video

%changelog
* Thu Dec 31 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com> - 0.0.1-1
- First package. It is not released yet.
