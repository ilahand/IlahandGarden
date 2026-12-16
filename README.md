# IlahandGarden

A game with a field made of pictures: you place pictures in the cells, assemble the scene, and save the result as a PNG. The interface is in English.

## Installation (Ubuntu / Debian)

One command will download the latest version and install it:

```bash
curl -fsSL https://raw.githubusercontent.com/ilahand/IlahandGarden/main/install.sh | bash
```

The [`install.sh`](install.sh) script finds the `.deb` in the latest release,
downloads it, and runs `apt install`; `apt` will handle the dependencies itself.
The package name contains the version, so the script is needed so that the command doesn’t change
from release to release.

If you don’t want to run the downloaded script right away, save and read it:

```bash
curl -fsSL -o install.sh \
  https://raw.githubusercontent.com/ilahand/IlahandGarden/main/install.sh
less install.sh
bash install.sh
```

### Manually

Open [Releases](../../releases), download
`ilahandgarden_<version>-1_amd64.deb` and install. For example:

```bash
sudo apt install ./ilahandgarden_1.1.1-1_amd64.deb
```

Requirements: Ubuntu 22.04+ or Debian with glibc 2.35+, X11 or Wayland,
OpenGL. The package is built for `amd64`.

### Specific (including old) version

The new release does not delete previous ones: all versions remain on the
[Releases](../../releases) page. You can specify a particular version like this:

```bash
curl -fsSL https://raw.githubusercontent.com/ilahand/IlahandGarden/main/install.sh | bash -s -- v0.1.0
```

Or download the file directly via the link with the tag:

```text
https://github.com/ilahand/IlahandGarden/releases/download/v0.1.0/ilahandgarden_0.1.0-1_amd64.deb
```

and install:

```bash
sudo apt install ./ilahandgarden_0.1.0-1_amd64.deb
```

If a newer version is already installed, `apt` will display a warning about a version downgrade (downgrade) and ask for confirmation — this is normal.

## Launch

From the application menu (“IlahandGarden”) or by running the command:

```bash
ilahand_garden
```

## Uninstall

```bash
sudo apt remove ilahandgarden
```

## Versions

| Version | Package |
| --- | --- |
| 1.1.1 | [ilahandgarden_1.1.1-1_amd64.deb](https://github.com/ilahand/IlahandGarden/releases/download/v1.1.1/ilahandgarden_1.1.1-1_amd64.deb) |
| 0.1.1 | [ilahandgarden_0.1.1-1_amd64.deb](https://github.com/ilahand/IlahandGarden/releases/download/v0.1.1/ilahandgarden_0.1.1-1_amd64.deb) |
| 0.1.0 | [ilahandgarden_0.1.0-1_amd64.deb](https://github.com/ilahand/IlahandGarden/releases/download/v0.1.0/ilahandgarden_0.1.0-1_amd64.deb) |

## Features

- Image sets: Classic Set, Island, Illyo City, Christmas Set 2027, Summer Camping, and more;
- field size: 8×8, 16×16, or 32×32;
- mode “Will go to Ilahandiya”;
- background music: SongOfWaves (Ctrl+Shift+W turns it off);
- selecting cells with the mouse, Shift, arrows, and Ctrl+numbers;
- Undo/Redo up to 100 steps;
- saving the entire field as a PNG (side length about 2048 px).

Sets are just a menu filter. The image itself is stored in the cell, so images from different sets can be freely mixed.

For multi-digit shortcuts, hold Alt and press the keys in order, for example
Alt+G, then 1, then 0.

## Building from source

```bash
git clone git@github.com:ilahand/IlahandGarden.git
cd IlahandGarden
cargo build --release
./target/release/ilahand_garden
```

Building a `.deb` (you need `dpkg-deb`, `dpkg`, `binutils`):

```bash
packaging/build-deb.sh
```

Result:

- `dist/ilahandgarden_<version>-1_<arch>.deb` — the package;
- `dist/SHA256SUMS` — its checksum.

These two files are attached to the GitHub Release with the tag `v<version>`.

To make the package run on Ubuntu 22.04 and later, build it in a container:

```bash
packaging/build-deb-in-docker.sh
```

## License

MIT, see [LICENSE](LICENSE).

