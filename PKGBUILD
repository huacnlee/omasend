# Maintainer: Jason Lee <huacnlee@gmail.com>
pkgname=omasend
pkgver=0.6.2
pkgrel=1
pkgdesc='Omarchy-native LocalSend client'
arch=('x86_64' 'aarch64')
url='https://github.com/huacnlee/omasend'
license=('MIT')
depends=(
  'gcc-libs'
  'glibc'
  'gst-plugins-base-libs'
  'gstreamer'
  'gtk4>=4.14'
  'hicolor-icon-theme'
  'omarchy'
  'openssl'
  'xdg-desktop-portal'
)
makedepends=('cargo' 'clang' 'git' 'pkgconf' 'python')
optdepends=('wl-clipboard: paste clipboard content on Wayland')
options=('!debug')

# This recipe is built from a repository checkout, as used by Omarchy's local
# package workflow and by `makepkg` run from a clone.
source=()

build() {
  export CARGO_TARGET_DIR="$srcdir/target"
  cd "$startdir"
  # Build Rust without makepkg's RUSTFLAGS, as the releases are.
  unset RUSTFLAGS
  # The executable has no interface of its own: compile the TSX interface
  # with nshs and embed it through OMASEND_BUNDLE.
  scripts/build-interface.py -o "$srcdir/interface" --release
  test -f "$srcdir/interface/interface.nshc"
  export OMASEND_BUNDLE="$srcdir/interface"
  cargo build --manifest-path ext/omasend/Cargo.toml --release --locked --bin omasend
}

check() {
  unset RUSTFLAGS
  export CARGO_TARGET_DIR="$srcdir/target"
  cd "$startdir"
  cargo test --manifest-path ext/omasend/Cargo.toml --locked --no-default-features
  # Without an embedded interface the binary would only start with
  # OMASEND_BUNDLE set; make sure the bundle made it in.
  test -x "$srcdir/target/release/omasend"
  ! grep -q "This build has no interface" "$srcdir/target/release/omasend"
}

package() {
  cd "$startdir"
  install -Dm755 "$srcdir/target/release/omasend" "$pkgdir/usr/bin/omasend"
  install -Dm644 assets/omasend.desktop \
    "$pkgdir/usr/share/applications/omasend.desktop"
  install -Dm644 assets/omasend.png \
    "$pkgdir/usr/share/icons/hicolor/1024x1024/apps/omasend.png"
  install -Dm644 assets/icons/papercraft/omasend.svg.tpl \
    "$pkgdir/usr/share/omasend/icons/papercraft/omasend.svg.tpl"
  install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
