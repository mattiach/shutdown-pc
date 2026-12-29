<p align="center">
  <img src="assets/icon.png" width="112" height="112" alt="Shutdown Timer logo">
</p>

<h1 align="center">Shutdown PC Timer - Auto Shutdown Utility</h1>

<p align="center">
  A small Windows app that shuts down the PC after a set amount of time.
</p>

Set a time, press Start, walk away. When the countdown reaches zero the PC shuts down. Cancel it, or just close
the window, and nothing happens.

![Set the time, wait for the countdown, the PC shuts down](preview/renders/wide/00-overview.png)

## Features

- Presets for 15 minutes, 30 minutes, 1, 2 and 4 hours.
- Any time up to 99:59: click a field to type, scroll over it or drag it up and down. The arrows step hours
  by 1 and minutes by 5.
- Countdown ring with the time left. Time spent in sleep or hibernation counts too.
- 16 languages (cs, de, el, en, es, fi, fr, hu, it, nl, pl, pt, ru, sv, tr, uk), picked from the Windows language; English otherwise.
- Acrylic background on Windows 11 22H2 and later, a plain dark one elsewhere.
- One small exe, no background service, no network access.

## How it works

When the countdown ends, the app runs `%SystemRoot%\System32\shutdown.exe /p /f`. The shutdown is
**forced**: open programs are closed without asking, so unsaved work is lost. The timer lives in the app
window: closing it, or pressing Cancel, stops the timer.

`/p` asks Windows for a full power-off. Earlier versions used `/s`, which on one test PC was followed by a black
screen at the next start after several hours off.

## Install

Download from the [latest release](https://github.com/mattiach/shutdown-pc/releases/latest):

- **Setup** (`shutdown-timer-<version>-setup.exe`): installs to Program Files for all users (needs
  administrator rights), with a Start menu shortcut and an uninstaller.
- **MSI** (`shutdown-timer-<version>-x64.msi`): the same install, for deployment tools.
- **Portable** (`shutdown-timer-<version>-portable.exe`): no install, run it from anywhere.

## Contributing

Building from the terminal, checks and releases: [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE.md)
