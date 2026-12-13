#!/usr/bin/env bash
# Установка IlahandGarden из GitHub Releases.
#
# Что делает: находит .deb в релизе, скачивает его во временный файл
# и устанавливает через apt (зависимости подтянутся сами).

set -euo pipefail

REPO="ilahand/IlahandGarden"
REQUESTED="${1:-}"

usage() {
    cat <<'EOF'
Установка IlahandGarden из GitHub Releases.

  bash install.sh            последняя версия
  bash install.sh v0.1.0     конкретная версия
  bash install.sh 0.1.0      то же самое
EOF
}

case "$REQUESTED" in
    -h|--help)
        usage
        exit 0
        ;;
esac

if ! command -v curl >/dev/null 2>&1; then
    echo "Нужен curl: sudo apt install curl" >&2
    exit 1
fi

case "$REQUESTED" in
    "")
        API="https://api.github.com/repos/$REPO/releases/latest"
        ;;
    v*)
        API="https://api.github.com/repos/$REPO/releases/tags/$REQUESTED"
        ;;
    *)
        API="https://api.github.com/repos/$REPO/releases/tags/v$REQUESTED"
        ;;
esac

echo "==> ищу пакет в релизе"
if ! JSON="$(curl -fsSL "$API")"; then
    echo "Не удалось получить релиз. Проверьте версию и что репозиторий публичный." >&2
    exit 1
fi
URL="$(
    printf '%s\n' "$JSON" \
        | grep -o '"browser_download_url": *"[^"]*_amd64\.deb"' \
        | head -n1 \
        | cut -d'"' -f4
)"

if [[ -z "$URL" ]]; then
    echo "Не нашёл .deb в релизе. Проверьте, что релиз опубликован." >&2
    exit 1
fi

TMP="$(mktemp --suffix=.deb)"
trap 'rm -f "$TMP"' EXIT

echo "==> скачиваю $(basename "$URL")"
curl -fL --retry 3 --progress-bar -o "$TMP" "$URL"

if ! dpkg-deb --info "$TMP" >/dev/null 2>&1; then
    echo "Скачанный файл не похож на .deb-пакет." >&2
    exit 1
fi

echo "==> устанавливаю (apt попросит пароль sudo)"
sudo apt install "$TMP"
