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
  <a href="https://github.com/ivluk4/music-cli/stargazers">
    <img src="https://img.shields.io/github/stars/ivluk4/music-cli?style=for-the-badge&logo=starship&logoColor=FFBD2E&color=FFBD2E&labelColor=0D1117" alt="Stars" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/github/license/ivluk4/music-cli?style=for-the-badge&color=7B8CFF&labelColor=0D1117" alt="License MIT" />
  </a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-2024-DEA584?style=flat-square&logo=rust&logoColor=white&labelColor=121A24" alt="Rust" />
  <img src="https://img.shields.io/badge/Windows-x64%20%7C%20x86-0078D6?style=flat-square&logo=windows&logoColor=white&labelColor=121A24" alt="Windows" />
  <img src="https://img.shields.io/badge/Linux-x86__64%20%7C%20Arch-FCC624?style=flat-square&logo=linux&logoColor=black&labelColor=121A24" alt="Linux" />
  <img src="https://img.shields.io/badge/macOS-Apple%20Silicon%20%7C%20Intel-999999?style=flat-square&logo=apple&logoColor=white&labelColor=121A24" alt="macOS" />
  <img src="https://img.shields.io/badge/Android-8.0%2B%20APK-3DDC84?style=flat-square&logo=android&logoColor=white&labelColor=121A24" alt="Android" />
  <img src="https://img.shields.io/badge/Termux-CLI-000000?style=flat-square&logo=gnubash&logoColor=white&labelColor=121A24" alt="Termux" />
</p>

<p align="center">
  <b>Fast, portable Hi-Res terminal audio player written in Rust</b> (<code>ratatui</code>, <code>symphonia</code>, <code>cpal</code>, <code>rustfft</code>)<br/>
  Local lossless audio, YouTube Music, Yandex Music, SoundCloud, Internet Radio, karaoke lyrics, 5-band EQ, and a companion Android app.
</p>

<p align="center">
  <a href="#official-builds"><b>Download</b></a> ·
  <a href="#features"><b>Features</b></a> ·
  <a href="#installation"><b>Installation</b></a> ·
  <a href="#android"><b>Android</b></a> ·
  <a href="#keybindings"><b>Keybindings</b></a> ·
  <a href="docs/APPEARANCE.md"><b>Appearance</b></a> ·
  <a href="docs/SECURITY.md"><b>Security</b></a>
</p>

---

<p align="center">
  <img src="assets/demo.gif" alt="music-cli demo" width="820" />
  <br/>
  <sub><a href="docs/APPEARANCE.md">How to configure font, transparency, and HD covers like in the video →</a></sub>
</p>

<p align="center">
  <img src="assets/platforms-card.svg" alt="music-cli ecosystem: 5 audio sources, Rust core, 5 platforms" width="100%" />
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
      <h3>🎨 Covers, FFT & Zen Karaoke</h3>
      • Cover modes: <code>ASCII</code>, <code>Pixel</code> (<code>▀</code>), and <code>HD</code> (Kitty / Sixel / iTerm2)<br/>
      • Animations: <code>disc</code>, <code>3d axis</code>, <code>static</code> (<code>V</code>), particle assembly<br/>
      • Live <b>FFT visualizer</b> around the cover or as bars (<code>E</code>)<br/>
      • <b>Karaoke</b> with active word highlighting (<code>.lrc</code>, tags, <code>lrclib.net</code>, attach with <code>T</code>)
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🌐 5 Music Sources</h3>
      • <b>[1] Local Library:</b> all tracks (<code>F1</code>), folder playlists (<code>F4</code>), instant indexing<br/>
      • <b>[2] YouTube Music:</b> catalog, "My Vibe", seekable streaming, download with tags & cover (<code>D</code>)<br/>
      • <b>[3] Internet Radio:</b> 21+ stations (Radio Paradise FLAC, SomaFM, Nightride FM) + <code>radio-browser.info</code><br/>
      • <b>[4] Yandex Music:</b> search, "My Vibe", likes, playlists (<code>L</code>)<br/>
      • <b>[5] SoundCloud:</b> search, streaming, likes, and playlists (<code>L</code>)
    </td>
    <td width="50%" valign="top">
      <h3>🎛️ EQ, Background, Playlists & Discord</h3>
      • <b>5-band equalizer</b> in real time with presets (Flat, Bass Boost, Vocal, Rock, Electronic, Acoustic, Custom)<br/>
      • <b>Background controls:</b> Windows SMTC + global hotkeys + tray (<code>F8</code>), Linux MPRIS2<br/>
      • <b>Playlist import (<code>F7</code>):</b> Spotify links, <code>.m3u/.m3u8</code>, <code>.csv</code> Exportify, <code>.txt</code>, <code>.json</code><br/>
      • <b>Discord Rich Presence</b> in settings (<code>O</code>) with zero third-party libraries
    </td>
  </tr>
</table>

---

## Official Builds

> [!TIP]
> All official binaries are built automatically in GitHub Actions and published with `SHA256SUMS` checksums on [GitHub Releases](https://github.com/ivluk4/music-cli/releases/latest).

| Platform | Install Method | Release File |
|---|---|---|
| **Windows x64** | [PowerShell installer](#windows-powershell) | `music.exe` |
| **Windows x86 (32-bit)** | [Same PowerShell installer](#windows-powershell) | `music-windows-x86.exe` |
| **Arch Linux / Manjaro / EndeavourOS** | [Prebuilt `pacman -U` package](#arch-linux-manjaro-and-endeavouros-x86_64) | `music-cli-<version>-1-x86_64.pkg.tar.zst` |
| **Ubuntu / Debian / Fedora / Linux x64** | [`install.sh` script](#ubuntu-debian-fedora-and-other-linux-x86_64) | `music-linux-x86_64` |
| **Linux ARM64 & others** | [Build from source](#build-from-source) | Source |
| **macOS (Apple Silicon & Intel)** | [`install.sh` script](#macos-apple-silicon-and-intel) | `music-macos-arm64`, `music-macos-x86_64` |
| **Android 8.0+** | [Native app (Compose + Media3)](#android) | `music-cli-android.apk` |
| **Termux (Android CLI)** | [Build in Termux](docs/TERMUX.md) | `scripts/build-termux.sh` |

<p align="center">
  <a href="https://github.com/ivluk4/music-cli/releases/latest">
    <img src="https://img.shields.io/badge/Download_Latest_Release-GitHub_Releases-3FE0A8?style=for-the-badge&logo=github&logoColor=0D1117&labelColor=102924" alt="Download Latest Release" />
  </a>
  <a href="docs/SECURITY.md">
    <img src="https://img.shields.io/badge/SHA--256_&_Security-docs%2FSECURITY.md-5CE1E6?style=for-the-badge&logo=shield&logoColor=0D1117&labelColor=132232" alt="Security and SHA-256" />
  </a>
</p>

---

## Installation

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/ivluk4/music-cli/main/install.ps1 | iex
```

The installer automatically picks `music.exe` (x64) or `music-windows-x86.exe` (x86), verifies `SHA256SUMS`, and adds the command to `PATH`. Running it may require the Visual C++ Redistributable of the matching architecture.

<details>
<summary>Install via CMD or with a custom command name (<code>music-cli</code>)</summary>

**CMD (Command Prompt):**
```cmd
powershell -NoProfile -ExecutionPolicy Bypass -Command "irm https://raw.githubusercontent.com/ivluk4/music-cli/main/install.ps1 | iex"
```

**If the `music` command is already taken:**
```powershell
irm https://raw.githubusercontent.com/ivluk4/music-cli/main/install.ps1 -OutFile install.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -CommandName music-cli
```

</details>

### Ubuntu, Debian, Fedora, and Other Linux (x86_64)

```sh
curl -fsSL https://raw.githubusercontent.com/ivluk4/music-cli/main/install.sh | sh
```

Downloads the prebuilt `music-linux-x86_64` and verifies SHA-256 against `SHA256SUMS`. Requires a compatible glibc and ALSA (`libasound2` / `libasound2t64` on Debian/Ubuntu, `alsa-lib` on Fedora). For a different command name, pass `sh -s -- --name music-cli`.

### Arch Linux, Manjaro, and EndeavourOS (x86_64)

Download the prebuilt `music-cli-<version>-1-x86_64.pkg.tar.zst` from [GitHub Releases](https://github.com/ivluk4/music-cli/releases/latest) (built automatically via `arch-package.yml`, no local Rust compilation required):

```sh
sudo pacman -U ./music-cli-*-x86_64.pkg.tar.zst
```

### macOS (Apple Silicon and Intel)

```sh
curl -fsSL https://raw.githubusercontent.com/ivluk4/music-cli/main/install.sh | sh
```

The installer selects `music-macos-arm64` or `music-macos-x86_64` and verifies `SHA256SUMS`. HD covers work in Kitty, iTerm2, and Sixel-capable terminals; the YouTube Music helper automatically installs the universal `yt-dlp_macos` with SHA-256 verification.

> [!NOTE]
> To update, close the player and run the same installer again. On Windows, open a new terminal window after the first install; on Linux/macOS, make sure `$HOME/.local/bin` is in `PATH`.

---

## Android

For **Android 8.0+**, a dedicated native app built with **Kotlin + Jetpack Compose + AndroidX Media3 (ExoPlayer)** is available in the signature `music-cli` terminal style:

- Local media library (FLAC, MP3, etc. via MediaStore) with search, folder filter, and album art
- YouTube Music catalog search, queue, repeat, shuffle, and seeking
- Background playback (`MediaSessionService`), media notification, and lock-screen controls

Download `music-cli-android.apk` and `SHA256SUMS` from [GitHub Releases](https://github.com/ivluk4/music-cli/releases/latest). See [android/README.md](android/README.md) for build details and permissions.

---

## Running in the Terminal

```sh
music                # restore last folder and tab
music ~/Music        # Linux / macOS — open a specific folder
music "D:\Music"     # Windows — open a specific folder
```

- `F1` — **all tracks** in the library without duplicates (prefers copies closer to the root).
- `F4` — **folder playlists**; `F5` — play an entire folder including subfolders.
- `F7` — **import playlists** from `.m3u/.m3u8`, `.csv` (Exportify/Spotify), `.txt`, `.json`, and public Spotify links (`open.spotify.com/...`), matching against your local library and YouTube Music.

## Keybindings

| Key | Action |
|---|---|
| `Space` | Play / Pause |
| `←` / `→` | Seek −10s / +10s |
| `N` / `P` | Next / Previous track |
| `Tab` / `F` | Player view: Split → Cover + Karaoke → Cover \| Lyrics → Clean Cover · `Esc` back |
| `V` / `G` / `E` | Cover mode (`disc` / `3d axis` / `static`) · `ASCII → Pixel → HD` · FFT visualizer |
| `H` | Show or hide hands in Zen mode |
| `1`–`5` | Local / YouTube Music / Radio / Yandex Music / SoundCloud |
| `/` · `S` · `Z` / `R` | Search · Sort (`Shift+S` — reverse) · Shuffle (`⇄`) / Repeat (`↻`) |
| `D` / `B` / `L` | Download track with tags (YTM) · Radio favorites · Account login (Yandex / SoundCloud) |
| `O` | Settings: folder (`C`), DAC, WASAPI (`M`), equalizer, background controls, Discord RPC |
| `F7` / `F8` / `T` | Import playlists · Windows tray · Attach local lyrics (`.lrc` / `.txt`) |
| `?` / `Q` | Help / Quit |

---

## Details & Fine-Tuning

<details>
<summary><b>🎛️ Equalizer, Discord Rich Presence, and Local Lyrics</b></summary>

- **Equalizer (`O → Equalizer`):** toggle with `Enter`, use `←` / `→` to pick a preset (`Flat`, `Bass Boost`, `Vocal`, `Rock`, `Electronic`, `Acoustic`), or adjust bands from −12 to +12 dB (saved as `Custom`).
- **Discord Rich Presence (`O → Background`):** enter your Application ID from the [Discord Developer Portal](https://discord.com/developers/applications) and enable the integration. Displays track, artist, album, and elapsed timer; clears on pause. Disabled by default.
- **Local Lyrics (`T`):** on a selected local track or in Zen mode, enter the path to a UTF-8 `.lrc`/`.txt` file, or press `Tab` to paste lyrics directly and save with `F2`. LRC timestamps are picked up immediately.

</details>

<details>
<summary><b>⌨️ Background Controls, System Tray, and Hotkey Config</b></summary>

- **Windows:** system media overlay (SMTC), media keys, and headset buttons work in the background. In `O → Background`, you can rebind shortcuts and enable the tray icon (`F8` hides/restores a classic console window; in Windows Terminal, the tray menu works without hiding the shared window).
- **Linux:** media keys work via MPRIS2 (e.g. `playerctl --player=music_cli play-pause`, `next`, `previous`). If D-Bus is unavailable, the player continues running normally.
- **macOS:** media keys in terminals supporting the Kitty keyboard protocol, Discord RPC via local Unix socket.
- **DAC Recovery:** if the audio device disconnects, the player automatically falls back to the system default output and preserves the local track position.

| Field in `config.json` | Default |
|---|---|
| `global_hotkeys_enabled` | `true` |
| `hotkey_play_pause` | `Ctrl+Alt+Space` |
| `hotkey_next` | `Ctrl+Alt+Right` |
| `hotkey_previous` | `Ctrl+Alt+Left` |
| `tray_enabled` | `true` (Windows) |

Supported modifiers: `Ctrl`, `Alt`, `Shift`, `Super` (`Win`), and keys: `Space`, arrow keys, `A`–`Z`, `0`–`9`, `F1`–`F12`, `MediaPlayPause`, `MediaNext`, `MediaPrev`.

</details>

<details>
<summary><b>🧹 Cache & Uninstall</b></summary>

- `music --cache-info` — paths and sizes of settings, library index, lyrics cache, and downloaded tracks.
- `music --clear-cache` — clears the library index and lyrics cache (close other running instances first).
- **Uninstall Windows:** `powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall` (add `-PurgeData` to remove settings and cache).
- **Uninstall Linux / macOS:** `sh install.sh --uninstall` (add `--purge-data` to remove data).
- **Uninstall Arch:** `sudo pacman -Rns music-cli`.

Local music and downloaded tracks are never deleted during uninstallation.

</details>

<details>
<summary id="build-from-source"><b>🛠️ Build from Source (Linux, macOS, Termux)</b></summary>

**Linux (ARM64 and other architectures):**
Requires Rust (`cargo`), a C compiler, `pkg-config`, and ALSA headers:
- Debian / Ubuntu: `sudo apt install libasound2-dev pkg-config`
- Fedora: `sudo dnf install alsa-lib-devel pkgconf-pkg-config`
- Arch: `sudo pacman -S alsa-lib pkgconf`

```sh
cargo build --release --locked
install -Dm755 target/release/term-player "$HOME/.local/bin/music"
```

**macOS:**
Install [Rust](https://rustup.rs/) and Command Line Tools:
```sh
xcode-select --install
./scripts/build-macos.sh
```
For Intel cross-compilation on Apple Silicon: `CARGO_TARGET=x86_64-apple-darwin ./scripts/build-macos.sh --no-install`.

**Termux (Android CLI):**
Instructions and `scripts/build-termux.sh` are in [docs/TERMUX.md](docs/TERMUX.md).

</details>

---

## Contributors

- [@obezglavlen](https://github.com/obezglavlen) — initial macOS support ([PR #12](https://github.com/noobsera13-hash/music-cli/pull/12))
- [@mijock](https://github.com/mijock) — fix HTTP 403 when starting a new YouTube Music stream ([PR #15](https://github.com/noobsera13-hash/music-cli/pull/15))
- [@vrtxm](https://github.com/vrtxm) and [@scitchy](https://github.com/scitchy) — ideas and community forks for Yandex Music and SoundCloud
- [@Namilsk](https://github.com/Namilsk) — Arch Linux packaging help ([PR #1](https://github.com/noobsera13-hash/music-cli/pull/1))

Thanks to all contributors and the Telegram community for testing, bug reports, and ideas for new platforms!

---

<p align="center">
  <sub>Built with Rust · Licensed under <a href="LICENSE">MIT</a></sub>
</p>
