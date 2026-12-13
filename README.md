# IlahandGarden

Игра с полем из картинок: ставите картинки в клетки, собираете сцену
и сохраняете результат в PNG. Интерфейс на английском языке.

## Установка (Ubuntu / Debian)

Скачать последний пакет и установить:

```bash
curl -fL -o /tmp/ilahandgarden.deb \
  https://github.com/ilahand/IlahandGarden/releases/latest/download/ilahandgarden_amd64.deb
sudo apt install /tmp/ilahandgarden.deb
```

`apt` сам подтянет зависимости. Можно и вручную: открыть
[последний релиз](../../releases/latest), скачать `ilahandgarden_amd64.deb`,
затем выполнить `sudo apt install ./ilahandgarden_amd64.deb`.

Требования: Ubuntu 22.04+ или Debian с glibc 2.35+, X11 или Wayland,
OpenGL. Пакет собран для `amd64`.

### Установка конкретной версии

Новый релиз не удаляет предыдущие: все версии остаются на странице
[Releases](../../releases). Пакет нужной версии скачивается по ссылке вида

```text
https://github.com/ilahand/IlahandGarden/releases/download/v0.1.0/ilahandgarden_0.1.0-1_amd64.deb
```

и ставится так же:

```bash
sudo apt install ./ilahandgarden_0.1.0-1_amd64.deb
```

Если уже установлена более новая версия, `apt` покажет предупреждение
о понижении версии (downgrade) и попросит подтверждение — это нормально.

Ссылка `releases/latest/download/ilahandgarden_amd64.deb` всегда ведёт на
самую новую версию, а ссылки с тегом (`releases/download/v0.1.0/...`)
ведут на конкретную версию и не меняются.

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

- `dist/ilahandgarden_<версия>-1_<арх>.deb` — пакет с версией в имени;
- `dist/ilahandgarden_<арх>.deb` — копия с постоянным именем для ассета
  GitHub Releases;
- `dist/SHA256SUMS` — контрольные суммы.

Чтобы пакет запускался на Ubuntu 22.04 и новее, собирайте его в контейнере:

```bash
packaging/build-deb-in-docker.sh
```

## Лицензия

MIT, см. [LICENSE](LICENSE).
