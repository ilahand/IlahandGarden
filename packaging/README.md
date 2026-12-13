# Сборка .deb для IlahandGarden

Пакет собирается вручную через `dpkg-deb` (без `cargo-deb`).

## Файлы

- `ilahandgarden.desktop` — ярлык в меню приложений.
- `copyright` — данные об авторских правах (правьте под себя).
- `build-deb.sh` — ручная сборка пакета.
- `Dockerfile` — окружение Ubuntu 22.04 для совместимого бинарника.
- `build-deb-in-docker.sh` — сборка через Docker.

## Локальная сборка

Собирает release и упаковывает. Требует `dpkg-deb`, `dpkg`, `binutils`.

```bash
packaging/build-deb.sh
```

Готовые файлы:

- `dist/ilahandgarden_0.1.1-1_amd64.deb` — пакет с версией в имени;
- `dist/SHA256SUMS` — его контрольная сумма.

Оба файла прикрепляют к GitHub Release.

Если release уже собран:

```bash
packaging/build-deb.sh --no-build
```

Установка:

```bash
sudo apt install ./dist/ilahandgarden_0.1.1-1_amd64.deb
```

Удаление:

```bash
sudo apt remove ilahandgarden
```

## Сборка для старой Ubuntu (22.04+)

Локальная сборка на новой системе требует новую glibc. Чтобы пакет
запускался на Ubuntu 22.04 и новее, соберите его в контейнере:

```bash
packaging/build-deb-in-docker.sh
```

Перед этим пользователь должен иметь доступ к Docker:

```bash
sudo usermod -aG docker "$USER"
newgrp docker
```

Или запускать через `sudo`.

## Релизы на GitHub

На каждый релиз:

1. Поднять `version` в `Cargo.toml`.
2. Тег `v<версия>` (например, `v0.2.0`).
3. Ассеты:
   - `ilahandgarden_<версия>-1_<арх>.deb` — сам пакет;
   - `SHA256SUMS` — контрольная сумма.
4. Обновить таблицу версий в корневом `README.md`.

Имя файла всегда содержит версию, поэтому `install.sh` ищет `.deb`
в последнем релизе через GitHub API, а не по фиксированной ссылке.

Старые релизы **не удалять**: на них ведут ссылки конкретных версий
`releases/download/v<версия>/...`, и они остаются доступными.

## Автор пакета и лицензия

По умолчанию `Maintainer` — `Igor <368499443+ilahand@users.noreply.github.com>`
(приватный адрес GitHub, личный email не публикуется). Переопределить без
правки скрипта можно переменной окружения:

```bash
DEB_MAINTAINER="Ваше Имя <you@example.com>" packaging/build-deb.sh
```

Проект распространяется под лицензией MIT (см. `LICENSE` и
`packaging/copyright`). Если меняете лицензию — обновите оба файла
и поле `license` в `Cargo.toml`.

## Что попадает в пакет

```
/usr/bin/ilahand_garden
/usr/share/applications/ilahandgarden.desktop
/usr/share/icons/hicolor/256x256/apps/ilahandgarden.png
/usr/share/doc/ilahandgarden/copyright
/usr/share/doc/ilahandgarden/LICENSE
/usr/share/doc/ilahandgarden/changelog.Debian.gz
```

Картинки игры вшиты в бинарник через `include_bytes!`, поэтому отдельных
файлов ассетов в пакете нет.
