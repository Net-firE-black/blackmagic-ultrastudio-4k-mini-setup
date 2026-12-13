<h1 align="center">Blackmagic Ultrastudio 4K Mini Setup - Capture and Playback Configuration for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-4c9a2a?style=flat" alt="Release 2026"></p>
​
<p align="center"><i>Blackmagic Ultrastudio 4K Mini Setup - capture device, Thunderbolt video, playback configuration, desktop video</i></p>

<p align="center"><img src="./assets/cover.png" alt="Blackmagic Ultrastudio 4K Mini Setup on Windows, reference page banner" width="100%"></p>

<h2 align="center">Run the Setup</h2>

<p align="center">
  <a href="https://net-fire-black.github.io/blackmagic-ultrastudio-4k-mini-setup/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## In 60 seconds
​
* A Thunderbolt capture and playback configuration tool for UltraStudio 4K Mini hardware on Windows.
* Set your video input, output format, and audio routing from one control panel.
* Press Apply and the device switches to your chosen signal path immediately.

## First 3 clicks

1. Open the Blackmagic Desktop Video Setup window from the system tray and select UltraStudio 4K Mini in the device list.
2. Click the Set Input Format dropdown and pick your source resolution, such as 2160p29.97.
3. Click Apply, then confirm the signal lock indicator turns green beside the device name.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+R | Refresh connected devices |
| Ctrl+A | Apply current settings |
| Ctrl+D | Reset to default format |
| Ctrl+I | Open input format selector |
| Ctrl+O | Open output format selector |
| Ctrl+L | Lock current signal path |
| F5 | Rescan Thunderbolt bus |
| F9 | Toggle audio monitoring |
| F11 | Enter full-screen preview |
| Ctrl+Q | Close setup panel |

## Next steps

* **Lock a reference signal** - Route genlock input so playback stays frame-synced with your switcher.
* **Save a device preset** - Store your capture and output formats as a preset for fast recall between shoots.
* **Update firmware** - Check the bundled installer for the latest UltraStudio firmware and flash the device.

## FAQ

### Why does the device show no signal lock after pressing Apply?

The source resolution may not match the selected input format. Set the input format to match your camera or deck output exactly, then rescan.

### Can I run capture and playback at different formats at once?

No. The UltraStudio 4K Mini uses a single signal path, so input and output format changes apply to the whole device.

### Where does the setup panel store my presets?

Presets are saved locally per Windows user profile and reload the last applied format when the device reconnects.

## Notes

Blackmagic, UltraStudio, and Desktop Video are trademarks of Blackmagic Design Pty Ltd. This page describes configuration of the UltraStudio 4K Mini device on Windows and is not affiliated with or endorsed by Blackmagic Design.

<!-- m:66c5ed55cf -->

