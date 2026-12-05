# Maintainer: Jason Lee <huacnlee@gmail.com>
pkgname=omasend
pkgver=0.5.0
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
makedepends=('cargo' 'clang' 'pkgconf')
optdepends=('wl-clipboard: paste clipboard content on Wayland')
options=('!debug')

# This recipe is built from a repository checkout, as used by Omarchy's local
# package workflow and by `makepkg` run from a clone.
source=()

build() {
  export CARGO_TARGET_DIR="$srcdir/target"
  cd "$startdir"
  cargo build --manifest-path ext/omasend/Cargo.toml --release --locked
}

check() {
  export CARGO_TARGET_DIR="$srcdir/target"
  cd "$startdir"
  cargo test --manifest-path ext/omasend/Cargo.toml --locked --no-default-features
}

package() {
  cd "$startdir"
  install -Dm755 "$srcdir/target/release/omasend" "$pkgdir/usr/bin/omasend"
  install -Dm644 assets/omasend.desktop \
    "$pkgdir/usr/share/applications/omasend.desktop"
  install -Dm644 assets/omasend.png \
    "$pkgdir/usr/share/icons/hicolor/1024x1024/apps/omasend.png"
  # Omarchy's papercraft icon set draws it in the theme's colors.
  install -Dm644 assets/icons/papercraft/omasend.svg.tpl \
    "$pkgdir/usr/share/omarchy/icons/papercraft/omasend.svg.tpl"
  install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
