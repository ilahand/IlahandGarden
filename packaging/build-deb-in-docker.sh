#!/usr/bin/env bash
# Собирает .deb внутри контейнера ubuntu:22.04 (glibc 2.35),
# используя ручную упаковку из packaging/build-deb.sh.
#
# Требует доступа к Docker (пользователь должен быть в группе docker
# либо запускать через sudo).
#
# Результат: dist/ilahandgarden_<версия>-1_amd64.deb

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
IMAGE="ilahandgarden-builder"

echo "==> docker build ($IMAGE)"
docker build -t "$IMAGE" "$ROOT/packaging"

echo "==> docker run: сборка внутри ubuntu:22.04"
docker run --rm \
    -v "$ROOT:/src" \
    -w /src \
    "$IMAGE" \
    bash -c "packaging/build-deb.sh"

# Внутри контейнера файлы создаются от root — возвращаем их хостовому
# пользователю. Если скрипт запущен через sudo, берём SUDO_UID/SUDO_GID.
OWNER_UID="${SUDO_UID:-$(id -u)}"
OWNER_GID="${SUDO_GID:-$(id -g)}"
echo "==> возвращаю владельца target/ и dist/ ($OWNER_UID:$OWNER_GID)"
docker run --rm \
    -v "$ROOT:/src" \
    -w /src \
    "$IMAGE" \
    bash -c "chown -R $OWNER_UID:$OWNER_GID target dist 2>/dev/null || true"

echo "Готово: $ROOT/dist/"
ls -la "$ROOT/dist/"
