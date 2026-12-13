# IlahandGarden

Игра с полем из картинок: ставите картинки в клетки, собираете сцену
и сохраняете результат в PNG. Интерфейс на английском языке.

## Установка (Ubuntu / Debian)

Одна команда — скачает последнюю версию и установит её:

```bash
curl -fsSL https://raw.githubusercontent.com/ilahand/IlahandGarden/main/install.sh | bash
```

Скрипт [`install.sh`](install.sh) находит `.deb` в последнем релизе,
скачивает его и запускает `apt install`; зависимости `apt` подтянет сам.
Имя пакета содержит версию, поэтому скрипт нужен, чтобы команда не менялась
от релиза к релизу.

Если не хотите сразу запускать скачанный скрипт, сохраните и прочитайте его:

```bash
curl -fsSL -o install.sh \
  https://raw.githubusercontent.com/ilahand/IlahandGarden/main/install.sh
less install.sh
bash install.sh
```

### Вручную

Откройте [Releases](../../releases), скачайте
`ilahandgarden_<версия>-1_amd64.deb` и установите:

```bash
sudo apt install ./ilahandgarden_0.1.0-1_amd64.deb
```

Требования: Ubuntu 22.04+ или Debian с glibc 2.35+, X11 или Wayland,
OpenGL. Пакет собран для `amd64`.

### Конкретная (в том числе старая) версия

Новый релиз не удаляет предыдущие: все версии остаются на странице
[Releases](../../releases). Поставить определённую версию можно так:

```bash
curl -fsSL https://raw.githubusercontent.com/ilahand/IlahandGarden/main/install.sh | bash -s -- v0.1.0
```

Или скачать файл напрямую по ссылке с тегом:

```text
https://github.com/ilahand/IlahandGarden/releases/download/v0.1.0/ilahandgarden_0.1.0-1_amd64.deb
```

и установить:

```bash
sudo apt install ./ilahandgarden_0.1.0-1_amd64.deb
```

Если уже установлена более новая версия, `apt` покажет предупреждение
о понижении версии (downgrade) и попросит подтверждение — это нормально.

## Запуск

Из меню приложений («IlahandGarden») или командой:

```bash
ilahand_garden
```

## Удаление

```bash
sudo apt remove ilahandgarden
```

## Версии

| Версия | Пакет |
| --- | --- |
| 0.1.0 | [ilahandgarden_0.1.0-1_amd64.deb](https://github.com/ilahand/IlahandGarden/releases/download/v0.1.0/ilahandgarden_0.1.0-1_amd64.deb) |

## Возможности

- три набора картинок: Classic Set, Christmas Set 2027, Summer Camping Set;
- поле 8×8, 16×16 или 32×32;
- выделение клеток мышью, Shift, стрелками и Ctrl+цифрами;
- Undo/Redo до 100 шагов;
- сохранение всего поля в PNG (сторона около 2048 px).

Наборы — это только фильтр меню. В клетке хранится сама картинка, поэтому
картинки из разных наборов можно свободно смешивать.

## Управление

| Действие | Как |
| --- | --- |
| Выделить клетку | клик |
| Добавить/убрать клетку в выделении | Shift+клик |
| Выделить всё поле | Ctrl+A |
| Сдвинуть выделение | стрелки |
| Расширить выделение | Shift+стрелки |
| Квадрат от верхнего левого угла выделения | Ctrl+1…Ctrl+9 |
| Большой квадрат (сторона = цифра + 10) | Ctrl+Shift+1…Ctrl+Shift+9 |
| Следующая клетка с той же картинкой | Ctrl+D |
| Отменить / повторить | Ctrl+Z / Ctrl+Y (или Ctrl+Shift+Z) |
| Приблизить / отдалить поле | колесо мыши |
| Прокрутить увеличенное поле | средняя или правая кнопка мыши |
| Сохранить в PNG | кнопка «Save as PNG» |

Картинку для выделенных клеток выбирают в правом меню. Для Classic Set
работают горячие клавиши:

| Клавиши | Картинка |
| --- | --- |
| Alt+G | Grass |
| Alt+G+1 | House |
| Alt+G+2 | House with berries |
| Alt+G+3 | House with garden |
| Alt+G+4 | Old house |
| Alt+G+5 | FunnyEgg |
| Alt+G+7 | FormerMantis |
| Alt+G+8 | Spruce |
| Alt+G+9 | Outdoor table |
| Alt+S | Sand |
| Alt+S+1…5, 7 | те же картинки на песке |
| Alt+W | Sea |
| Alt+W+5 | FunnyEgg in the sea |
| Alt+W+6 | Boat in the sea |
| Alt+W+7 | FormerMantis in the sea |

## Сборка из исходников

```bash
git clone git@github.com:ilahand/IlahandGarden.git
cd IlahandGarden
cargo build --release
./target/release/ilahand_garden
```

Сборка `.deb` (нужны `dpkg-deb`, `dpkg`, `binutils`):

```bash
packaging/build-deb.sh
```

Результат:

- `dist/ilahandgarden_<версия>-1_<арх>.deb` — пакет;
- `dist/SHA256SUMS` — его контрольная сумма.

Эти два файла прикрепляют к GitHub Release с тегом `v<версия>`.

Чтобы пакет запускался на Ubuntu 22.04 и новее, собирайте его в контейнере:

```bash
packaging/build-deb-in-docker.sh
```

## Лицензия

MIT, см. [LICENSE](LICENSE).
