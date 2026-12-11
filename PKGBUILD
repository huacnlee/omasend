# Maintainer: Jason Lee <huacnlee@gmail.com>
pkgname=omasend
pkgver=0.6.0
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
makedepends=('cargo' 'clang' 'git' 'pkgconf')
optdepends=('wl-clipboard: paste clipboard content on Wayland')
options=('!debug')

# This recipe is built from a repository checkout, as used by Omarchy's local
# package workflow and by `makepkg` run from a clone.
source=()

build() {
  export CARGO_TARGET_DIR="$srcdir/target"
  cd "$startdir"
  # The executable has no interface of its own: bundle the TSX interface with
  # the pinned NSH CLI and embed it through OMASEND_BUNDLE.
  # makepkg's RUSTFLAGS together with its C flags make quickjs-jit fail to
  # find its renamed macro crate (E0463); build all Rust without them.
  unset RUSTFLAGS
  scripts/setup-nightly.sh
  .nsh/bin/nsh build --release -o "$srcdir/interface"
  test -f "$srcdir/interface/bundle.js"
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
