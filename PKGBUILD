# SPDX-FileCopyrightText: 2026 Parch GNU/Linux
# SPDX-License-Identifier: AGPL-3.0-or-later

pkgname=parch-hello
pkgver=0.1.0
pkgrel=1
pkgdesc="Facial authentication for Parch GNU/Linux with Soft-Light and Plasma Login Manager / SDDM / GDM support"
arch=('x86_64')
url="https://parchlinux.com"
license=('AGPL-3.0-or-later')
depends=(
  'gcc-libs'
  'glibc'
  'gtk4'
  'libadwaita'
  'opencv'
  'pam'
  'polkit'
  'tpm2-tss'
  'v4l-utils'
)
makedepends=(
  'cargo'
  'clang'
  'pkgconf'
  'rust'
)
optdepends=(
  'plasma-login-manager: Plasma Login Manager integration'
  'sddm: SDDM login screen integration'
  'gdm: GNOME Display Manager integration'
)
backup=('etc/parch-hello/config.toml')
options=('!lto')

build() {
  cd "$startdir"
  export OPENCV_PKGCONFIG_NAME=opencv4
  if pkg-config --exists opencv5 2>/dev/null; then
    export OPENCV_PKGCONFIG_NAME=opencv5
  fi

  # Build daemon separately so ORT/OpenCV do not unify into PAM or GUI clients
  cargo build --release --locked -p parch-hellod
  cargo build --release --locked -p parch-hello-cli -p parch-hello-gui -p pam-parch-hello
}

package() {
  cd "$startdir"

  # Binaries & PAM module
  install -Dm755 target/release/parch-hellod "$pkgdir/usr/bin/parch-hellod"
  install -Dm755 target/release/parch-hello "$pkgdir/usr/bin/parch-hello"
  install -Dm755 target/release/parch-hello-gui "$pkgdir/usr/bin/parch-hello-gui"
  install -Dm755 target/release/libpam_parch_hello.so "$pkgdir/usr/lib/security/pam_parch_hello.so"

  # Config, systemd, DBus, polkit
  install -Dm644 packaging/config/config.toml "$pkgdir/etc/parch-hello/config.toml"
  install -Dm644 packaging/config/parch-hellod.service "$pkgdir/usr/lib/systemd/system/parch-hellod.service"
  install -Dm644 packaging/config/com.parchlinux.hello.conf "$pkgdir/usr/share/dbus-1/system.d/com.parchlinux.hello.conf"
  install -Dm644 packaging/config/com.parchlinux.hello.policy "$pkgdir/usr/share/polkit-1/actions/com.parchlinux.hello.policy"

  # Plasma Login Manager & SDDM Soft-Light QML overlays + sample PAM snippets
  install -Dm644 integrations/plasma-login-manager/qml/SoftLightOverlay.qml \
    "$pkgdir/usr/share/parch-hello/integrations/plasma-login-manager/SoftLightOverlay.qml"
  install -Dm644 integrations/plasma-login-manager/pam/plasma-login \
    "$pkgdir/usr/share/parch-hello/integrations/plasma-login-manager/plasma-login.pam"

  install -Dm644 integrations/sddm/qml/SoftLightOverlay.qml \
    "$pkgdir/usr/share/parch-hello/integrations/sddm/SoftLightOverlay.qml"
  install -Dm644 integrations/sddm/pam/sddm \
    "$pkgdir/usr/share/parch-hello/integrations/sddm/sddm.pam"

  # State & cache directories
  install -dm700 "$pkgdir/var/lib/parch-hello/users"
  install -dm755 "$pkgdir/var/cache/parch-hello"

  # License
  install -Dm644 LICENSES/AGPL-3.0-or-later.txt "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
