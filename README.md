<div align="center">

<img src="simge/io.pano.Pano.svg" width="112" alt="Panoclip icon">

# panoclip

**Fast clipboard history for Zorin OS and GNOME on X11.**

Everything you copy, one shortcut away. Built with Rust, GTK4 and libadwaita.

English | [Türkçe](README.tr.md)

<img src="docs/images/screenshot-en.png" width="480" alt="The Panoclip window: pinned items on top, then the history with links, text and image thumbnails">

</div>

## Features

- Saves the **text, links and images** you copy, including GNOME screenshots.
- Opens with `Super+V`. Pick an item to copy it again.
- **Search** as you type, or filter by links, images or text.
- **Pin** the items you want to keep. Pinned items are never removed automatically.
- **Pause** recording whenever you want. Deleted items can be restored for a few seconds.
- Stays on your computer: no network access, no account, no telemetry.

The app calls itself **Pano** on your desktop, which is Turkish for "clipboard".
The interface follows your system language: **Turkish** on Turkish systems,
**English** everywhere else.

## Requirements

| | |
|---|---|
| Desktop | GNOME on an **X11** session |
| Libraries | GTK 4.14 or newer, libadwaita 1.5 or newer |
| Build tools | Rust 1.92 or newer, a C compiler, Python 3 |

Developed and tested on Zorin OS 18.2 (GNOME 46). Other GNOME distributions that
meet these requirements, such as Ubuntu 24.04, should work but are untested.

**Wayland is not supported.** GNOME 46 does not let background apps watch the
clipboard there. To switch, log out, click the gear icon on the login screen and
choose the X11 (Xorg) session.

## Install

**The easy way:** install [Farika](https://github.com/FarukSavur/farika), then click *Install*
next to Pano. It also keeps Pano up to date. No compiling needed.

### Build from source

1. Install the build dependencies:

   ```bash
   sudo apt install git build-essential pkg-config libgtk-4-dev libadwaita-1-dev
   ```

2. Install Rust from [rustup.rs](https://rustup.rs) if you do not have it.

3. Build and install Panoclip. Do not use `sudo` here, it installs for your user only:

   ```bash
   git clone https://github.com/FarukSavur/panoclip.git
   cd panoclip
   ./kur.sh
   ```

The first build takes a few minutes. After that, press `Super+V`.

<details>
<summary>What the installer changes</summary>

- Installs the program to `~/.local/bin/pano`.
- Adds an application menu entry, an icon and an autostart entry for your user.
- Assigns `Super+V` to the app. GNOME uses this shortcut for the notification
  list by default, which stays available on `Super+M`.

</details>

### Update

```bash
git pull
./kur.sh
```

### Uninstall

```bash
./kaldir.sh
```

This removes the app and gives `Super+V` back to the notification list. Your
history is kept in `~/.local/share/pano`. Delete that folder to erase it.

## Usage

| Key | Action |
|---|---|
| `Super+V` | Open or close |
| Type | Search |
| `↑` `↓` | Move the selection |
| Click | Copy the item and keep the window open |
| `Enter` | Copy the item and close |
| `Esc` | Close |

The window also closes when you switch to another one. If your GNOME focus mode
follows the mouse (`sloppy` or `mouse`), it opens under the pointer and stays on
top until you close it.

### Limits

- Keeps the 200 most recent items. Pinned items do not count.
- Skips text over 1 MB and images over 50 MB.
- Text is stored without formatting.

## Privacy

> [!WARNING]
> **The history is not encrypted.** Passwords you copy can end up in it.

- Content that a password manager marks as secret (`x-kde-passwordManagerHint`)
  is skipped. Not every password manager sets this mark. Pause recording or
  delete the item when in doubt.
- The files in `~/.local/share/pano` are readable only by your user account.
- Nothing is recorded while paused.

## Development

```bash
cargo test
python3 -m unittest discover -s betik
```

Some tests need a running X11 session. Set `PANO_VERI_KLASORU` to use a separate
data folder while experimenting. The code and design documents are in Turkish.

Interface texts live in `src/dil.rs`. To add a language, fill in one more
`Metinler` table there and add its code to `dil_sec`.

Bug reports and pull requests are welcome in the
[issue tracker](https://github.com/FarukSavur/panoclip/issues).

## License

[MIT](LICENSE)
