# Specification: `term-player` — Terminal Hi-Res Audio Player with ASCII Animations

**Status:** Draft specification under review  
**Project directory:** `projects/term-player/`  
**Platform:** Windows (Windows Terminal, PowerShell; cross-platform Rust core)  
**Stack:** Rust (`ratatui` + `crossterm` + `symphonia` + `cpal` + `rustfft` + `lofty` + `image` + `reqwest`)

---

## 1. Goal and Core Architectural Principle

Build a fast, self-contained terminal music player in a single `.exe`:
- plays local music at maximum quality (FLAC/WAV/ALAC up to 24-bit/192 kHz, MP3/OGG/Opus/AAC) out of the box without installing external codecs or DLLs;
- supports streaming (YouTube / YouTube Music + direct URLs / internet radio);
- renders album artwork with colored ASCII characters featuring smooth 30–60 fps animations, pseudo-glow (bloom halo), and transparency/fading in the style of the reference scripts (`butterfly.py`, `bloom3d.py`, `gods_hand.py`);
- displays live audio visualization (FFT / waveform) and synchronized lyrics.

**Key Architectural Decision (safeguard for migrating to a GPU window):**  
The engine is strictly split into independent modules:
- `core/` — audio decoder, WASAPI output, FFT analyzer, library, streaming, LRC lyrics, ASCII artwork buffer (`Grid<AsciiCell>` with RGB, brightness, pseudo-bloom, and alpha);
- `ui/` — `ratatui` rendering in a real terminal.

If we later decide to move to a graphical GPU window with a true bloom shader (Option A), all of `core/` remains unchanged — only the `ui/` layer is replaced.

---

## 2. Interface and Screens

### 2.1. Main Mode (Split View — based on user sketch)
Left column (~42% width) — player; right column (~58% width) — library and search.

```text
┌────────── Player (~42%) ─────────┬──────── Library (~58%) ───────────┐
│                                  │ [Local]     [YouTube] [Radio]     │
│        .::+*#%@%#*+::.           │ / Search...  [Sort: Artist ▼]     │
│      .:+*#  (●)  #*+:.           │ ───────────────────────────────── │
│        '::+*#%@%#*+::'           │ ▶ 01. Track One      FLAC 24/96   │
│    [Disc · 3D · Reveal · Static] │   02. Track Two      FLAC 16/44   │
│                                  │   03. Track Three    OPUS Stream  │
│  ▂▅█▇▄▆█▅▃▂▁▂▄▆█▇▅▃  (FFT/Wave)  │   04. Track Four     FLAC 16/44   │
│                                  │   ...                             │
│  ARTIST                          │                                   │
│  TRACK TITLE      [FLAC 24/96]   │                                   │
│  -10  ⏮  ⏯  ⏭  +10   🔀 🔁 🔊85% │                                   │
│  0:00 ━━━━━●━━━━━━━━━━━━━━ 1:50  │                                   │
└──────────────────────────────────┴───────────────────────────────────┘
```

- **Left pane:**
  1. **Album art** (large, adaptively scaled to window height, accounting for the ~1:2 terminal font cell aspect ratio).
  2. **Visualizer** directly below the album art (or hideable).
  3. **Artist** (muted color) and **Track Title** (bold/bright, scrolling marquee for long titles) + **format badge** (`FLAC 24-bit/96kHz`, `OPUS 160k`).
  4. **Button bar:** `-10s`, `⏮`, `⏯`, `⏭`, `+10s`, indicators for `Shuffle`, `Repeat (Off/All/One)`, `Volume`. All buttons respond to both mouse clicks and keyboard shortcuts.
  5. **Progress bar:** `0:00 ━━━━━●━━━━━━━━━━ 1:50`, seek by clicking anywhere along the bar.

- **Right pane:**
  1. **Source tabs:** `1` Local · `2` YouTube / Streaming · `3` Radio / URL.
  2. **Search bar (`/`)** and **sort indicator (`s`)** + order (`↑`/`↓`).
  3. **Track list:** number, title, artist, duration, quality badge. Scrollable via mouse wheel and arrow keys / `j`/`k`.

### 2.2. "Focus / Zen" Mode (toggled with `Tab` or `F`)
The list is hidden completely, turning the screen into a meditative visual player:

```text
┌──────────────────────────────────────────────────────────────────────┐
│                                                                      │
│                       .::+*#%@@@@%#*+::.                             │
│                     .:+*#%   (●)   %#*+:.   ← enlarged artwork       │
│                       '::+*#%@@@@%#*+::'      + beat-synced glow     │
│                                                                      │
│                    previous lyric line (dim)                         │
│                 ▶ CURRENT LYRIC LINE (bright + accent)               │
│                      next lyric line (dim)                           │
│                                                                      │
│  ARTIST — TITLE           0:00 ━━━━●━━━━━━━━ 1:50      [Tab: list]   │
└──────────────────────────────────────────────────────────────────────┘
```

- Supports switching sub-layouts in Zen mode (`L`):
  - **Centered artwork + 3–5 lines of karaoke lyrics below** (default);
  - **Oversized artwork + visualizer only** (when a track has no lyrics or for pure visuals);
  - **Artwork on the left + full scrolling lyrics on the right**.

---

## 3. Artwork, ASCII Style, Pseudo-Glow, and Animations

### 3.1. Visual Style (adapting the references to the terminal)
Since a real terminal does not support a pixel-level GPU `BLEND_ADD` shader, we use techniques that approximate the reference visuals (`butterfly.py` / `bloom3d.py` / `gods_hand.py`) as closely as possible:
- **Character density palette:** from fine dots to dense glyphs: `` ` .,:;i1tfLCG08@# `` (or configurable sets: `ASCII Classic`, `Minimal Dots`, `Blocks/Shade ░▒▓█`, `Half-block ▀▄`).
- **24-bit TrueColor + dynamic brightness:** colors are sampled directly from album art pixels, with a slight saturation boost for rich glow against a pure black `#000000` background.
- **Pseudo-bloom (glow halo):**
  - compute a bright-pixel map from the artwork and apply a soft 2D blur (2–3 passes of Gaussian/box blur) over the cell grid;
  - empty cells around bright artwork edges are filled with sparse characters (`.`, `:`, `·`) at reduced color intensity and muted foreground/background colors, creating a soft luminous halo;
  - halo intensity **gently pulses in sync with low frequencies (bass)** from the FFT.
- **Transparency / fading (alpha):** simulated by blending RGB toward the `#000000` background and smoothly stepping down glyph "weight" (`@` → `#` → `*` → `:` → `.` → ` `), allowing edges and particles to dissolve into darkness as in the reference scripts.

### 3.2. Artwork Modes (cycled with `V`)
1. **Vinyl / CD Disc (`Disc`):**
   - circular artwork mask + dark outer rim, subtle groove highlights, and center spindle hole;
   - smooth 2D rotation (33⅓ RPM — configurable speed) that coasts down with soft inertia on pause and spins up on play.
2. **3D Axis Rotation (`Spin 3D`):**
   - square artwork rotates around the vertical Y-axis in 3D with perspective (`z`-coordinate), subtle darkening when angled sideways, and a thin glowing edge at 90°;
   - the back face (180°–360°) can display either a mirrored cover or a stylized "back side" (logo/format/duration or the same art with an inverted tint).
3. **Static + Breathing (`Static Glow`):**
   - steady colored ASCII artwork with a breathing glow halo synced to the bass.
4. **Track-Change Transition (like `butterfly.py` / `bloom3d.py`):**
   - ~0.6–0.9 s assembly animation: characters materialize from the center or random particles with glitch shimmer and settle into the new cover. (Can be disabled in settings.)

*(Note: for maximum visual fidelity in Windows Terminal, users should reduce the terminal font size to ~8–10 pt or zoom out with `Ctrl + wheel` — this makes the character grid very dense, close to the reference scripts. A short tip will be shown in the `?` help screen.)*

---

## 4. Music Visualization (cycled with `E`)

Samples are tapped directly from the playback ring buffer (zero latency relative to audio) → Hann window → FFT (`rustfft`, 2048 samples) → logarithmic band binning (20 Hz – 16 kHz) + attack/decay smoothing and falling peak caps.

Visualization modes:
1. **Spectrum Bars (EQ Bars):** vertical bars (`▁▂▃▄▅▆▇█`), colored with a gradient from the current artwork's palette (automatic extraction of dominant cover colors!) + falling peaks.
2. **Symmetric Waveform / Oscilloscope (`Wave`):** live waveform using Braille characters (`⠀-⣿`) for high sub-cell resolution (2×4 dots per cell!).
3. **Circular Spectrum around Disc (`Orbit` — in Zen mode / when space allows):** spectrum rays radiate outward from the edges of the spinning disc.
4. **Off (`Off`)** — minimal CPU usage.

---

## 5. Audio Engine and Out-of-the-Box Experience

- **Formats (built-in natively via `symphonia`, no external DLLs):**
  FLAC, WAV, ALAC, MP3, OGG Vorbis, Opus, AAC / M4A.
- **Audio output (`cpal` / WASAPI on Windows):**
  - defaults automatically to the Windows system default device (works immediately for any user without configuration);
  - true decoding to 32-bit float / native sample rate (supports 44.1 / 48 / 88.2 / 96 / 192 kHz without unnecessary quality degradation);
  - in the settings menu (`O`): select a specific audio device (e.g., DAC / IEM directly) + **WASAPI Exclusive** option (bit-perfect, with safe fallback to Shared if the device is busy).
- **Seek, pause, volume, and gapless transition** to the next track.
- **Missing artwork handling:** check embedded tag artwork (`lofty`) → nearby files (`cover.*`, `folder.*`, `front.*`) → if none found, a procedurally generated ASCII vinyl record colored from a hash of the track title.

---

## 6. Library, Sorting, Shuffle, and Streaming

### 6.1. Local Library
- Opens the folder passed via CLI argument, the current music folder, or the saved library. On first launch on Windows, offers the current folder and `%USERPROFILE%\Music` if it exists.
- Recursive scanning on a background thread (UI stays responsive), with metadata cached in `config/cache.json` for instant subsequent launches.
- **Sorting (`S`, direction `Shift+S`):**
  1. By title (A–Z)
  2. By artist → album → track number
  3. By album
  4. By date added/modified (newest first)
  5. By duration
  6. By quality (FLAC/Hi-Res first, by bitrate/bit depth)
- **Shuffle (`Z`):** true Fisher-Yates shuffle (back history works properly, current track stays in place).
- **Repeat (`R`):** `Off` → `All` → `One`.
- **Instant filter/search (`/`):** live search across title, artist, album, and filename.

### 6.2. Streaming (`YouTube` and `Radio` tabs)
- **YouTube / YouTube Music:**
  - search tracks directly from the search bar in the `YouTube` tab;
  - fetch the highest-quality direct audio stream URL (`bestaudio`, typically Opus 160 kbps / M4A) + cover art via `yt-dlp`;
  - stream audio directly into the decoder without downloading the entire file (plus an option to "Download track to local folder" via `D`).
  - **Portability:** looks for `yt-dlp.exe` next to `term-player.exe` first, then in `PATH`. If `yt-dlp.exe` is missing (e.g., only the `.exe` was shared with a friend), the YouTube tab displays an **"Auto-download yt-dlp.exe"** button (fetches the official GitHub release into the player's directory). All local music and direct streams/radio work without `yt-dlp`.
- **Internet Radio / Direct URLs:**
  - paste any direct stream URL (MP3/AAC/OGG/FLAC radio or a YouTube track/playlist URL);
  - built-in search for free radio stations via the open `radio-browser.info` API + favorite stations list.

---

## 7. Lyrics

Sources (in priority order):
1. Local `<track_name>.lrc` file alongside the audio file (with `[mm:ss.xx]` timestamps).
2. Embedded lyric tags (`USLT` / `SYLT` / `LYRICS`) via `lofty`.
3. Automatic online lookup via the open **`lrclib.net`** API by `(artist, title, album, duration)` — free, no API keys required. Fetched `.lrc` files are cached locally in the cache directory to avoid repeated network calls.
- Supports both synchronized lyrics (current line highlighted by track timestamp + auto-scroll) and plain unsynchronized lyrics (manual scroll).

---

## 8. Controls (Keyboard + Mouse)

| Action | Key | Mouse |
|---|---|---|
| Play / Pause | `Space` | Click `⏯` |
| Next / Previous track | `N` / `P` or `Shift+→` / `Shift+←` | Click `⏭` / `⏮` |
| Seek −10s / +10s | `←` / `→` | Click `-10` / `+10` or progress bar |
| Volume − / + | `-` / `+` (or `[` / `]`) | Mouse wheel over volume slider |
| Cycle artwork mode (Disc / 3D / Static) | `V` | Click mode label |
| Cycle visualizer (Bars / Wave / Orbit / Off) | `E` | Click visualizer |
| "Focus / Zen" mode (artwork + lyrics) | `Tab` or `F` | Click `[Zen]` icon |
| Lyrics layout in Zen mode | `L` | — |
| Shuffle / Repeat | `Z` / `R` | Click `🔀` / `🔁` |
| Sort / direction | `S` / `Shift+S` | Click `[Sort: ...]` |
| Search (local or YouTube) | `/` | Click search bar |
| Tabs (Local / YouTube / Radio) | `1` / `2` / `3` | Click tab |
| Settings (folders, DAC/WASAPI, glyph set) | `O` | Click `[⚙]` |
| Help / Quit | `?` / `Q` | — |

---

## 9. Project Structure (`projects/term-player/`)

```text
projects/term-player/
├── SPEC.md                 ← this specification
├── Cargo.toml
├── src/
│   ├── main.rs             ← entry point, CLI args, main 30–60 fps loop
│   ├── config.rs           ← settings, saved folders, cache
│   ├── core/
│   │   ├── audio.rs        ← symphonia decoder + cpal/WASAPI output + seek + ringbuffer
│   │   ├── fft.rs          ← real-time FFT spectrum, bands, bass detector, waveform
│   │   ├── library.rs      ← folder scanner, lofty tags, sorting, shuffle, search
│   │   ├── stream.rs       ← yt-dlp integration, yt-dlp auto-download, radio-browser
│   │   ├── lyrics.rs       ← LRC parser, tag reader, lrclib.net client
│   │   └── art.rs          ← artwork loader, ASCII buffer, 2D disc, 3D axis, pseudo-bloom, reveal
│   └── ui/
│       ├── mod.rs          ← screen manager (Split / Zen / Settings / Help)
│       ├── player_pane.rs  ← left column (artwork, visualizer, buttons, progress)
│       ├── list_pane.rs    ← right column (tabs, search, sort, track list)
│       └── zen_view.rs     ← centered artwork + karaoke lyrics
└── dist/                   ← built release .exe (and optionally yt-dlp.exe for portability)
```

---

## 10. Implementation Phases

- **Phase 1 — Audio Core and Basic TUI (MVP):**
  Rust project setup, local library scanner, FLAC/WAV/MP3/Opus decoding via `symphonia` + WASAPI output via `cpal`, main two-column screen, `-10 < || > +10` buttons, progress bar, mouse clicks, sorting, shuffle, search.
- **Phase 2 — Artwork, ASCII Engine, and Visualization:**
  `core/art.rs` module: TrueColor ASCII renderer, bass-reactive pseudo-bloom, 3 modes (Vinyl disc, 3D axis spin, Static) + track-change assembly animation; `core/fft.rs`: EQ bars, Braille wave, circular orbit spectrum.
- **Phase 3 — "Focus / Zen" Mode and Lyrics:**
  Listless screen, large centered artwork, `.lrc` parser + embedded tags + `lrclib.net` auto-lookup, karaoke line highlighting.
- **Phase 4 — Streaming and Out-of-the-Box Polish:**
  `YouTube` (search, playback, `yt-dlp.exe` auto-download) and `Radio` (`radio-browser.info` + direct URLs) tabs, audio device selection / WASAPI Exclusive, release `.exe` build (`--release` + LTO) and launch verification.
