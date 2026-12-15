<h1 align="center">Bitwig Studio 16 Track - Release Notes and Version History for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ffa500?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Bitwig Studio 16 Track - release notes, 16-track DAW, Windows download, clip launcher, modular device chains</i></p>

<p align="center"><img src="./assets/cover.png" alt="Bitwig Studio 16 Track on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://pixel-api9312.github.io/bitwig-studio-16-track/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-track bounce-in-place rendering that writes WAV and FLAC files straight into the project's `Bounce` folder.
* Fixed an audio dropout that occurred when the clip launcher switched scenes during Arrangement playback at buffer sizes below 128 samples.
* Improved the device chain editor so nested modulators collapse and expand without redrawing the entire chain view.
* Removed the legacy 32-bit VST2 scanner, leaving the 64-bit VST3 and CLAP scanners as the only plugin paths.
* Updated the bundled Factory Instruments pack to revision 4, adding 60 new presets to the 16-track preset browser.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 16.3.0 | 2026-02-11 | Bounce-in-place rendering, scene switch fix, chain editor redraw |
| 16.2.1 | 2026-01-15 | CLAP scanner patch, preset browser search fix |
| 16.2.0 | 2025-12-03 | Nested modulator collapsers, 40 new presets |
| 16.1.2 | 2025-11-08 | Latency compensation fix, export dialog cleanup |
| 16.1.0 | 2025-10-22 | Arrangement undo history, 16-track scene recall |

## Core features

* Arrange audio and MIDI across 16 tracks in the Arrangement timeline.
* Launch clips per track in the clip launcher and record scene changes into the Arrangement.
* Build modular device chains with nested modulators routed to any parameter.
* Scan plugins with the 64-bit VST3 and CLAP scanners and keep them in one project-wide list.
* Render bounced stems to WAV and FLAC for each of the 16 tracks independently.
* Recall up to 16 scenes and switch them live from the clip launcher.
* Export the whole Arrangement or selected tracks to WAV, FLAC, or Ogg.
* Undo arrangement edits through a linear history covering moves, splits, and clip trims.

## Migration from previous versions

Projects saved in version 15.x open directly in version 16, but the legacy 32-bit VST2 plugin scanner has been removed, so any 32-bit VST2 entries in those projects will show as missing until you replace them with 64-bit VST3 or CLAP builds. Track limits from earlier 8-track and 12-track licenses are now all 16, and the settings folder moved from the version 15 path to a new versioned folder.

Before upgrading on Windows, open the previous version and use File > Export Project to write a backup copy, then copy the whole settings folder to a safe location outside `Program Files`. After installing version 16, open Settings > Locations and point the project library at your existing project folder so version 16 picks up your old projects.

## FAQ
​
### Do projects from the 8-track version load in version 16?

Yes. The 8-track projects open with their tracks intact, and the empty slots above track 8 become available for new tracks.

### How are bounce-in-place files named?

Each bounce writes a file named after the track and the bounce count, for example `Bass 01.wav`, into the project's `Bounce` folder.

### Can I run version 16 and version 15 side by side?

Yes. They install to separate folders and keep separate settings directories, so both can be installed at once, though only one can own the audio device at a time.

### What buffer sizes work with the clip launcher?

Buffer sizes of 128 samples and above keep scene switching free of dropouts; smaller buffers are supported but may glitch when scenes change.
​
## Notes

Bitwig and Bitwig Studio are trademarks of Bitwig GmbH. Version 16 Track is a 16-track configuration of Bitwig Studio; features, licensing, and system requirements are set by Bitwig GmbH and may change between releases.

<!-- m:117075a68a -->

