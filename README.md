<p align="center">
  <img src="assets/banner.svg" alt="music-cli — Hi-Res Terminal Audio Player in Rust" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/ivluk4/music-cli/releases/latest">
    <img src="https://img.shields.io/github/v/release/ivluk4/music-cli?style=for-the-badge&logo=github&color=3FE0A8&labelColor=0D1117" alt="Latest Release" />
  </a>
  <a href="https://github.com/ivluk4/music-cli/actions/workflows/build.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/ivluk4/music-cli/build.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=CI&labelColor=0D1117" alt="CI Status" />
  </a>
  <a href="https://github.com/ivluk4/music-cli/releases">
    <img src="https://img.shields.io/github/downloads/ivluk4/music-cli/total?style=for-the-badge&logo=icloud&logoColor=5CE1E6&color=5CE1E6&labelColor=0D1117" alt="Downloads" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/github/license/ivluk4/music-cli?style=for-the-badge&color=7B8CFF&labelColor=0D1117" alt="License MIT" />
  </a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2024-DEA584?style=flat-square&logo=rust&logoColor=white&labelColor=121A24" alt="Rust" />
  <img src="https://img.shields.io/badge/Windows-x64%20%7C%20x86-0078D6?style=flat-square&logo=windows&logoColor=white&labelColor=121A24" alt="Windows" />
  <img src="https://img.shields.io/badge/Linux-x86__64-FCC624?style=flat-square&logo=linux&logoColor=black&labelColor=121A24" alt="Linux" />
  <img src="https://img.shields.io/badge/macOS-Apple%20Silicon%20%7C%20Intel-999999?style=flat-square&logo=apple&logoColor=white&labelColor=121A24" alt="macOS" />
</p>

<p align="center">
  <b>Fast, clean Hi-Res terminal audio player written in Rust</b> (<code>ratatui</code>, <code>symphonia</code>, <code>cpal</code>, <code>rustfft</code>)<br/>
  Local lossless audio, YouTube Music, SoundCloud (Discover, Likes, Collections, Search), 5-band EQ, and responsive Compact/Standard layouts.
</p>

<p align="center">
  <a href="#features"><b>Features</b></a> ·
  <a href="#installation"><b>Installation</b></a> ·
  <a href="#keybindings"><b>Keybindings</b></a> ·
  <a href="docs/APPEARANCE.md"><b>Appearance</b></a> ·
  <a href="docs/SECURITY.md"><b>Security</b></a>
</p>

---

## Features

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🎧 Hi-Res Audio Out of the Box</h3>
      Single binary with zero external codecs: <b>FLAC, WAV, ALAC, MP3, OGG, Opus, AAC/M4A</b>, sinc resampling (<code>rubato</code>).<br/>
      • <b>Windows:</b> WASAPI Shared + event-driven <b>WASAPI Exclusive</b> with DAC selection (<code>O</code>)<br/>
      • <b>Linux:</b> ALSA / PipeWire / PulseAudio (F32/F64/I32/I16/U16)<br/>
      • <b>macOS:</b> native CoreAudio with auto-recovery on DAC disconnect
    </td>
    <td width="50%" valign="top">
      <h3>🖥️ Responsive UI & Display Modes</h3>
      • <b>Standard mode:</b> split view with live <b>waveform visualizer</b> on the left and track list on the right<br/>
      • <b>Compact mode (<code>O → Display</code>):</b> list on top with a clean bottom player bar and controls<br/>
      • <b>Responsive layout:</b> automatically switches to Compact layout on narrow or short terminal windows
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🌐 3 Music Sources</h3>
      • <b>[1] Local Library:</b> <code>F1</code> All tracks, <code>F2</code> Playlists (folders), instant indexing<br/>
      • <b>[2] YouTube:</b> Home, Navigator, Library, Likes (<code>F1</code>–<code>F4</code>), Collections (<code>F5</code>), seekable streaming, download with tags & cover (<code>D</code>)<br/>
      • <b>[3] SoundCloud:</b> <code>F1</code> Discover (trending & fresh tracks), <code>F2</code> Likes, <code>F3</code> Collections, <code>F4</code> Search or paste URL, account login (<code>L</code>)
    </td>
    <td width="50%" valign="top">
      <h3>🎛️ Equalizer & Background Controls</h3>
      • <b>5-band equalizer</b> in real time with presets (Flat, Bass Boost, Vocal, Rock, Electronic, Acoustic, Custom)<br/>
      • <b>Background controls:</b> Windows SMTC + global hotkeys + tray (<code>F8</code>), Linux MPRIS2<br/>
      • <b>Mouse & keyboard:</b> full click/scroll support across tabs, lists, transport controls, and progress bar
    </td>
  </tr>
</table>

---

## Installation

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/ivluk4/music-cli/main/install.ps1 | iex
```

### Linux (Ubuntu, Debian, Fedora, Arch) & macOS

```sh
curl -fsSL https://raw.githubusercontent.com/ivluk4/music-cli/main/install.sh | sh
```

### Build from Source

Requires Rust (`cargo`), a C compiler, `pkg-config`, and ALSA headers on Linux (`libasound2-dev` on Debian/Ubuntu, `alsa-lib-devel` on Fedora, `alsa-lib` on Arch). Optionally install `ffmpeg` for SoundCloud HLS remuxing.

```sh
cargo build --release --locked
install -Dm755 target/release/term-player "$HOME/.local/bin/music"
```

---

## Running in the Terminal

```sh
music                # restore last folder and tab
music ~/Music        # Linux / macOS — open a specific folder
music "D:\Music"     # Windows — open a specific folder
```

---

## Keybindings

| Key | Action |
|---|---|
| `1`–`3` | Switch source: Local / YouTube / SoundCloud |
| `F1`–`F2` (Local) | `F1` All tracks · `F2` Playlists (folders) · `F5` Play folder |
| `F1`–`F4` (YouTube) | Home / Navigator / Library / Likes · `F5` Collections |
| `F1`–`F4` (SoundCloud) | `F1` Discover · `F2` Likes · `F3` Collections · `F4` Search · `F5` Refresh |
| `Space` | Play / Pause |
| `←` / `→` | Seek −10s / +10s |
| `N` / `P` | Next / Previous track |
| `-` / `+` (`[` / `]`) | Volume −5% / +5% |
| `↑` / `↓` (`J` / `K`) | Navigate list |
| `/` or `.` | Search (`Esc` to exit) |
| `S` / `Shift+S` | Cycle sort field / direction |
| `Z` / `R` | Shuffle / Repeat |
| `D` / `L` | Download track (YouTube) / Account login (YouTube / SoundCloud) |
| `O` | Settings (Display: Standard/Compact, Icons, Audio device, Equalizer, Hotkeys) |
| `?` / `Q` | Help / Quit |

---

## Cache & Uninstall

- `music --cache-info` — paths and sizes of settings, library index, and downloaded tracks.
- `music --clear-cache` — clears the library index cache.
- **Uninstall Linux / macOS:** `sh install.sh --uninstall` (add `--purge-data` to remove data).
- **Uninstall Windows:** `powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall`.

---

## Contributors

- [@obezglavlen](https://github.com/obezglavlen) — initial macOS support
- [@mijock](https://github.com/mijock) — YouTube Music stream 403 fix
- [@vrtxm](https://github.com/vrtxm) and [@scitchy](https://github.com/scitchy) — SoundCloud ideas
- [@Namilsk](https://github.com/Namilsk) — Arch Linux packaging help

---

<p align="center">
  <sub>Built with Rust · Licensed under <a href="LICENSE">MIT</a></sub>
</p>
