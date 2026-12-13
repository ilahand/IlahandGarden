#!/usr/bin/env bash
# Сборка .deb вручную, без cargo-deb (вариант 3-альтернатива).
#
# Использование:
#   packaging/build-deb.sh              # собрать release и упаковать
#   packaging/build-deb.sh --no-build   # упаковать уже собранный target/release
#
# Результат:
#   dist/ilahandgarden_<версия>-1_<арх>.deb  — пакет с версией в имени;
#   dist/ilahandgarden_<арх>.deb             — копия с постоянным именем
#                                              (ассет GitHub Releases);
#   dist/SHA256SUMS                          — контрольные суммы.
#
# Скрипт можно запускать как на обычной Ubuntu, так и внутри контейнера
# ubuntu:22.04 (см. packaging/Dockerfile и packaging/build-deb-in-docker.sh).

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PKG="ilahandgarden"
BIN="ilahand_garden"
ARCH="$(dpkg --print-architecture)"
VERSION="$(sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' Cargo.toml | head -n1)"
MAINTAINER="${DEB_MAINTAINER:-Igor <igor@aspire.local>}"

if [[ -z "$VERSION" ]]; then
    echo "Не удалось прочитать version из Cargo.toml" >&2
    exit 1
fi

BUILD=1
for arg in "$@"; do
    case "$arg" in
        --no-build) BUILD=0 ;;
        *)
            echo "Неизвестный аргумент: $arg" >&2
            exit 2
            ;;
    esac
done

if [[ "$BUILD" -eq 1 ]]; then
    echo "==> cargo build --release"
    cargo build --release
fi

if [[ ! -x "target/release/$BIN" ]]; then
    echo "Нет бинарника target/release/$BIN — сначала соберите release" >&2
    exit 1
fi

# Минимальная версия glibc, которая реально нужна бинарнику.
MIN_GLIBC=""
if command -v objdump >/dev/null 2>&1; then
    MIN_GLIBC="$(
        objdump -T "target/release/$BIN" \
            | grep -o 'GLIBC_[0-9][0-9.]*' \
            | sed 's/^GLIBC_//' \
            | sort -V \
            | tail -n1 || true
    )"
fi
MIN_GLIBC="${MIN_GLIBC:-2.35}"

if command -v desktop-file-validate >/dev/null 2>&1; then
    desktop-file-validate "packaging/$PKG.desktop"
fi

STAGE="$(mktemp -d)"
# mktemp создаёт каталог с правами 700; корень пакета должен быть 755.
chmod 755 "$STAGE"
trap 'rm -rf "$STAGE"' EXIT

echo "==> раскладываю файлы пакета"
install -Dm755 "target/release/$BIN" "$STAGE/usr/bin/$BIN"
if command -v strip >/dev/null 2>&1; then
    strip --strip-unneeded "$STAGE/usr/bin/$BIN"
fi
install -Dm644 "packaging/ilahand_garden.png" \
    "$STAGE/usr/share/icons/hicolor/256x256/apps/$PKG.png"
install -Dm644 "packaging/$PKG.desktop" \
    "$STAGE/usr/share/applications/$PKG.desktop"
install -Dm644 "packaging/copyright" \
    "$STAGE/usr/share/doc/$PKG/copyright"
install -Dm644 "LICENSE" \
    "$STAGE/usr/share/doc/$PKG/LICENSE"

echo "==> генерирую DEBIAN/control"
mkdir -p "$STAGE/DEBIAN"
cat >"$STAGE/DEBIAN/control" <<EOF
Package: $PKG
Version: $VERSION-1
Architecture: $ARCH
Maintainer: $MAINTAINER
Section: games
Priority: optional
Depends: libc6 (>= $MIN_GLIBC), libgcc-s1, libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxi6, libxkbcommon0, libxkbcommon-x11-0, libxrender1, libgl1, libegl1, libwayland-client0, libwayland-egl1, libdbus-1-3
Recommends: xdg-desktop-portal
Description: IlahandGarden — игра-редактор поля из картинок
 Игра-редактор поля из картинок с сохранением результата в PNG.
 Интерфейс на английском языке (English (USA)).
EOF

cat >"$STAGE/usr/share/doc/$PKG/changelog.Debian" <<EOF
$PKG ($VERSION-1) unstable; urgency=medium

  * Сборка пакета из исходников.

 -- $MAINTAINER  $(date -R)
EOF
gzip -9n "$STAGE/usr/share/doc/$PKG/changelog.Debian"

mkdir -p dist
OUT="dist/${PKG}_${VERSION}-1_${ARCH}.deb"
echo "==> dpkg-deb --build"
dpkg-deb --root-owner-group --build "$STAGE" "$OUT" >/dev/null

# Копия с постоянным именем: ссылка releases/latest/download/ в README
# не должна зависеть от версии пакета.
STABLE="dist/${PKG}_${ARCH}.deb"
cp -f "$OUT" "$STABLE"
( cd dist && sha256sum "$(basename "$OUT")" "$(basename "$STABLE")" > SHA256SUMS )

echo
echo "Готово: $OUT"
echo "Ассет для GitHub Releases: $STABLE"
dpkg-deb -I "$OUT"
