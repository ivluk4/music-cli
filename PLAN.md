# `term-player` — Windows Engineering Implementation Plan

**Decision:** Ship `x86_64-pc-windows-msvc.exe`, outputting audio via `cpal` in WASAPI Shared mode and via `wasapi-rs` in Exclusive mode. Decode local and network sources via Symphonia with a separate Rust Opus decoder. Read YouTube VOD over HTTP Range after extracting the URL via `yt-dlp`, and radio via a sequential source. Decouple the audio engine, playback clock, and visual scene model from the terminal UI.

This plan is based on [SPEC.md](./SPEC.md). Builds and DAC verification are to be executed against the criteria below. `butterfly.py`, `bloom3d.py`, and `gods_hand.py` were not found in the accessible part of the project. Visual parameters are taken from the spec, and comparison with the originals is deferred to Phase 2 acceptance.

## 1. Toolchain, Dependencies, and Compatibility Boundaries

### Toolchain

| | MSVC — Release | GNU — Verifiable Alternative |
|---|---|---|
| Target | `x86_64-pc-windows-msvc` | `x86_64-pc-windows-gnu` |
| Build machine | Rust `1.95.0`, Visual Studio Build Tools with MSVC x64 and Windows SDK | Same Rust, matching WinLibs/MinGW-w64 x64, GCC, and Binutils. For the first run, target rustc baselines: GCC 14.2, Binutils 2.44, mingw-w64 12.0.0 |
| `cpal` / WASAPI | Shared uses Win32/COM. Exclusive is implemented as a separate backend | Same system APIs. Linker and runtime compatibility verified by building and playing audio |
| Symphonia, Opus, Rubato, FFT, Image, Lofty | Pure Rust code with selected features; audio and images without system codecs on the primary path | No known limitations for x64 GNU per upstream sources |
| Crossterm and Ratatui | Crossterm with `windows`, Ratatui with the adapter for the same Crossterm version | Same Win32 bindings and same TUI |
| `ureq` or `reqwest` + Rustls | TLS via Rustls; `ring` cryptography includes C/assembly at build time | For the selected `ring`, verify GCC build and HTTPS execution on a clean Windows machine |

MSVC reduces risk at the boundary of Win32, the SDK, and native cryptography. GNU is worth keeping as a smoke build if WinLibs is needed. Having the Rust target and Windows bindings confirms source-level buildability. GNU support criteria are successful linking, HTTPS, real audio output, and PE import inspection. In `cpal 0.18.2` sources, Windows output opens with `AUDCLNT_SHAREMODE_SHARED`; switching toolchains does not alter this behavior. [Rust MSVC](https://doc.rust-lang.org/rustc/platform-support/windows-msvc.html), [Rust GNU](https://doc.rust-lang.org/rustc/platform-support/windows-gnu.html), [CPAL 0.18.2 WASAPI source](https://github.com/RustAudio/cpal/blob/v0.18.2/src/host/wasapi/device.rs), [`ring` build script](https://docs.rs/crate/ring/latest/source/build.rs)

### Pinning `Cargo.toml`

Pin direct dependencies with `=`, commit `Cargo.lock` to the repository, and build with `--locked`. An empty features column in the table means `default-features = false` and no extra features enabled. The `release` profile uses thin LTO and `codegen-units = 1`. For distribution, verify an MSVC build with a static CRT and test launching it on clean Windows 10/11 x64.

| Dependency | Exact Version | Features |
|---|---:|---|
| `cpal` | `=0.18.2` | Empty. WASAPI is available natively on Windows |
| `wasapi` | `=0.27.0` | Empty. Windows-only, Phase 4 |
| `symphonia` | `=0.6.1` | `flac`, `wav`, `pcm`, `mp3`, `ogg`, `vorbis`, `aac`, `alac`, `isomp4`, `mkv`, `id3v2` |
| `symphonia-opus` | `=0.1.3` | Empty. Register `OpusDecoder` in the shared `CodecRegistry` |
| `rubato`, `audioadapter-buffers` | `=1.0.1`, `=2.0.0` | Rubato without default-features; sinc is available without `fft_resampler`. Defaults for adapters |
| `ringbuf`, `crossbeam-channel` | `=0.4.8`, `=0.5.15` | Defaults. SPSC for PCM and analysis, bounded channels outside the callback |
| `rustfft` | `=6.4.1` | `avx`, `sse` with runtime CPU feature detection |
| `ratatui`, `crossterm` | `=0.30.2`, `=0.29.0` | `crossterm_0_29` on Ratatui. `events`, `windows`, `bracketed-paste` on Crossterm |
| `image` | `=0.25.10` | `jpeg`, `png`, `webp` |
| `lofty` | `=0.25.5` | `id3v2_compression_support` |
| `ureq` | `=3.5.2` | `rustls`, `json`. Sole HTTP client in the main build |
| `serde`, `serde_json`, `rand` | `=1.0.228`, `=1.0.145`, `=0.9.2` | Defaults and `derive` on Serde. Defaults on others |
| `unicode-segmentation`, `unicode-width`, `url` | `=1.13.3`, `=0.2.2`, `=2.5.8` | Defaults |
| `sha2`, `zip` | `=0.10.9`, `=8.6.0` | Defaults on `sha2`. Only `deflate-flate2-zlib-rs` on `zip`, for the Deno archive |
| `windows` | `=0.62.2` | Windows-only. `Win32_Foundation`, `Win32_Media_Audio`, `Win32_Media_MediaFoundation`, `Win32_Security`, `Win32_Storage_FileSystem`, `Win32_System_Com`, `Win32_System_JobObjects`, `Win32_System_LibraryLoader`, `Win32_System_Threading` for direct Win32 calls |

Symphonia 0.6.1 separates containers and decoders. `isomp4` opens M4A, `aac` provides AAC-LC and an ADTS reader, and `alac` decodes ALAC. `ogg` and `mkv` read Opus containers, while `symphonia-opus` adds Opus itself. In the initial codec check, separately test Ogg Opus with `pre-skip` and WebM Opus with `CodecDelay` and preroll. [Symphonia features](https://docs.rs/crate/symphonia/0.6.1/features), [ADTS reader](https://docs.rs/crate/symphonia-codec-aac/latest/symphonia_codec_aac/struct.AdtsReader.html), [Opus for Symphonia](https://docs.rs/crate/symphonia-opus/latest), [Rubato 1.0.1](https://docs.rs/crate/rubato/1.0.1), [Ratatui features](https://docs.rs/crate/ratatui/0.30.2/features), [Crossterm features](https://docs.rs/crate/crossterm/0.29.0/features), [Image features](https://docs.rs/crate/image/0.25.10/features), [Lofty features](https://docs.rs/crate/lofty/latest/features)

`ureq` was chosen for its synchronous API suited to dedicated workers and `timeout_per_read`, which keeps a live stream open for hours while detecting stalled individual reads. Add an overall deadline for finite requests. If async cancellation of many connections becomes necessary, the alternative profile is `reqwest =0.13.5` without defaults with `rustls-no-provider`, `json`, `query`, and `rustls =0.23.46` without defaults with `std`, `ring`, `tls12`. Install the `ring` provider before creating the client. Reqwest's standard `rustls` feature uses a different provider, so inspect the resolved feature graph. Keep a single HTTP stack in release builds. [Ureq and TLS features](https://docs.rs/crate/ureq/3.5.2/features), [Ureq timeouts](https://docs.rs/crate/ureq/3.5.2/ureq/config/struct.ConfigBuilder.html), [TLS in Reqwest](https://docs.rs/reqwest/0.13.5/reqwest/tls/index.html)

## 2. Threads, Audio, and Synchronization

### Thread Ownership

| Thread | Responsibilities | Communication with Other Threads |
|---|---|---|
| **UI** | Owns the terminal and `AppState`. Reads keyboard and mouse input, applies events, renders at 30–60 fps during animation and on change when idle | `poll` with frame deadline, then `read` only when an event is ready. `try_send` / `try_recv`. Terminal output may block on the OS, so it is isolated from audio |
| **Audio control** | Owns the audio device, transport state, and playback generation. Accepts commands, starts/cancels decoding, recovers the device | Bounded channels with UI and workers. Passes compact atomic parameters and fixed messages to the callback |
| **Decoder** | Owns `MediaSource`, demuxer, decoder, and resampler. Produces PCM and primes the next track | Sole producer of the PCM SPSC. Network reads wait with cancellation and bounded timeouts |
| **Output** | Shared buffer-fill function for the `cpal` callback and event-driven WASAPI Exclusive. Reads PCM, applies gain, writes timing and analysis data | SPSC and atomics. Memory is pre-allocated before start. No file I/O, waiting, logging, FFT, allocations, or heap drops inside the fill function |
| **Analyzer** | Reads the signal sent to the device, computes FFT, bass, and waveform, and publishes the latest complete frame | Separate SPSC from output. On overload, analysis data is dropped while PCM continues uninterrupted |
| **Background workers** | Scanning, cache, artwork, LRC, catalog queries, network transport, and child processes | Bounded queues. Playback, cancellation, and stop take priority over search, images, and downloads |

Initial PCM configuration: 256-frame blocks, ring capacity around 250–350 ms, local prefill before start of 50–100 ms. A frame contains samples for all channels. Each block carries `generation`, `track_id`, position, and valid frame count. For network sources, raise the start threshold to 300–600 ms via a compressed-data buffer or extra decoder reserve. The callback always fills the entire device-format buffer. On starvation, it fills the remainder with silence, increments the underrun counter, and transitions transport to `Buffering` via control. Recovery after an underrun uses a short ramp.

**Commands and telemetry.** `Open`, stop, and device changes receive acknowledgments. Bursts of seek and volume commands coalesce to the latest value. The UI retains an unacknowledged transport command locally if the queue is temporarily full and retries on the next tick. High-frequency position/FFT/scan-progress updates are replaced by the latest snapshots. Stale artwork, search, LRC, and network results are discarded by request key. Callback errors are reduced to a compact code and counter; decoding and display happen in control and UI.

### Output Format and Quality

- **Shared.** Query the configuration of the system or selected endpoint. Match channels and sample rate in the decoder to avoid unnecessary Windows resampling. Bypass the resampler when rates match. Support mono → stereo, stereo, and explicit multichannel downmix/mapping only for known channel layouts. When the default endpoint changes or a device disconnects, re-query configuration, invalidate stale-format PCM, and resume from the last confirmed position. Display source format and output format separately to the user. [CPAL StreamConfig](https://docs.rs/cpal/0.18.2/cpal/struct.StreamConfig.html), [CPAL WASAPI changes](https://github.com/RustAudio/cpal/blob/v0.18.2/CHANGELOG.md)
- **Resampling.** `rubato::Async` with sinc, fixed input chunk size, and pre-allocated buffers. Starting parameters for testing: 256 taps, oversampling 128, Blackman-Harris window, and cutoff per Rubato's recommendation for that window. Account for `output_delay()`, drain the tail, and clamp output to the expected frame count. Linear interpolation is acceptable for the visual waveform where it cannot affect audio quality. [Rubato docs](https://docs.rs/rubato/1.0.1/rubato/)
- **Volume.** Display 0–100%, with a logarithmic curve below maximum. Smooth target gain over 5–15 ms. For integer output, saturate to range and pack 24 valid bits into a 32-bit container correctly. For 24-bit PCM, power-of-two normalization to `f32` is reversible when converted properly. Verify boundary samples and least-significant bits with unit tests.
- **Exclusive.** Use event-driven output via `wasapi-rs` on a dedicated thread with COM initialized. Check `IsFormatSupported` for the source sample rate and valid bit depth. Open event-driven render, set the event handle, prefill the initial buffer, and start the client. On `AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED`, reopen a new client with the aligned buffer size. If the endpoint is busy, Exclusive is disallowed, or the format is unsupported, fall back to Shared and display the reason. Store `[requested mode, actual mode]` separately. [WASAPI Exclusive](https://learn.microsoft.com/en-us/windows/win32/coreaudio/exclusive-mode-streams), [IAudioClient::Initialize](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-iaudioclient-initialize), [wasapi-rs StreamMode](https://docs.rs/wasapi/latest/wasapi/enum.StreamMode.html)
- **Quality indicator.** Show `Exclusive · native` when sample rate, channels, and exact sample packing match. Passing source PCM unaltered requires unity gain and no mixing, SRC, or DSP on the tested path. Ramped transitions modify samples. A `Bit-perfect` indicator is only allowed after verifying this path, and claiming it for a specific DAC requires verification beyond the application buffer.

### Seek, Pause, Gapless, and Clock

1. **Seek** — a transaction keyed by `request_id`. Fade out the old signal with a short ramp. The decoder stops pushing the old generation, and the consumer flushes it upon acknowledgment. Execute `SeekMode::Accurate` with required preroll, then reset the decoder and SRC. Decode from the actual landed position to the target sample using timestamp and time base. For MP3, verify bit reservoir warm-up; for Opus, verify post-seek preroll. Push new PCM and ramp gain up. On seek while paused, prepare the PCM and remain paused. If the operation fails, restore the confirmed position or explicitly transition the source to a recoverable error. Repeated seeks supersede earlier results. [`FormatReader::seek` contract](https://docs.rs/symphonia-core/0.6.1/symphonia_core/formats/trait.FormatReader.html)
2. **Pause** — after the fade-out ramp, stop advancing the content cursor. For local sources, retain a short prepared buffer. For live radio, close the stream and reconnect to the live broadcast on resume. In the UI, track user intent separately from the actual `Buffering` / `Playing` / `Paused` state.
3. **Gapless** — pre-open the next local track and prepare its start while the previous track is playing. Apply encoder delay and padding exactly once. In Symphonia 0.6, gapless is enabled by default in `AudioDecoderOptions`; for an external decoder, reconcile actual PCM length against `Packet::dur` and trim fields. When output formats match, the next track starts in the same output stream immediately after the last valid frame. When source sample rates differ in Shared mode, resample both segments to the fixed output format and measure the boundary accounting for SRC delay. Reopening Exclusive for a new sample rate may introduce a hardware pause. For MP4/AAC without reliable priming metadata, guarantee a splice without application-added silence while respecting container constraints. [Gapless in Symphonia 0.6.1](https://github.com/pdeljanov/Symphonia/blob/v0.6.1/GETTING_STARTED.md), [`Packet` semantics](https://docs.rs/symphonia-core/0.6.1/symphonia_core/packet/struct.Packet.html)
4. **Unified clock.** The callback publishes the mapping `track_id + media_frame → playback timestamp`. Progress, metadata transitions, and LRC use it, accounting for device queue depth and SRC delay. Clamp monotonic-time extrapolation to the end of actually submitted audio. Silence during underrun does not advance track position. Tie `TrackChanged` and `Ended` to the expected playout of the corresponding frame rather than decoder read time.

### FFT and Waveform

Tap the post-gain signal from frames submitted to output, prior to integer packing. Send blocks to the analyzer tagged with `generation`, playback timestamp, and sample rate. On overflow, the producer drops the block; the consumer detects the sequence gap and resets its window. The PCM ring has exactly one consumer.

In the analyzer, resample to 48 kHz with anti-aliasing. For the spectrum, compute two L/R windows and sum powers so out-of-phase stereo does not cancel out. Use Hann window, `N=2048`, hop 512, precomputed window, logarithmic band edges from 20 Hz–16 kHz, and a scratch buffer for `process_with_scratch`. Merge low-frequency bands where FFT yields a single independent bin. Derive bass for glow from 45–150 Hz energy with an adaptive floor, ~25 ms attack, and 180–250 ms decay. For the waveform, store min/max or short samples per column and render them in 2×4 Braille. In `Off` mode, disable FFT and waveform data; if artwork reactivity is enabled, keep a lightweight bass meter in the analyzer.

A 2048-sample window at 48 kHz spans 42.7 ms, with its center 21.3 ms behind the newest sample. Therefore, the visualization contract is **no decoder queue and no audio-path interference**, with measurable offset relative to the output clock. Acceptance target: p95 ≤ 80 ms on a local signal in Windows Terminal.

## 3. Streaming via Symphonia

`MediaSource` requires `Read + Seek + Send + Sync`, while actual seekability is reported by `is_seekable()`. `Read` may block only on the network or decoder thread. A temporary shortage of bytes must not return `Ok(0)`, or the demuxer will treat it as EOF. `MediaSourceStream` provides its own buffering, which does not replace random access to the container. [MediaSource contract](https://docs.rs/symphonia-core/0.6.1/symphonia_core/io/trait.MediaSource.html)

### YouTube and Finite HTTP Files

1. **Extraction.** Launch `yt-dlp` without a shell, using discrete arguments and `--ignore-config`. Search returns a bounded list via `ytsearchN`; playlists are expanded page-by-page or with a hard limit. For a selected track, fetch structured JSON, metadata, and audio-only candidates ordered by quality. The direct path allows HTTP(S) WebM/Opus and M4A/AAC with standalone URLs and required `http_headers`. YouTube Music URLs go through the same resolver. Text search targets the YouTube catalog; separate YouTube Music search results are out of scope for this plan. [yt-dlp formats and extractors docs](https://github.com/yt-dlp/yt-dlp)
2. **HTTP Range.** Probe with a small initial range request using `Accept-Encoding: identity`. Verify `206`, `Content-Range` bounds, and total object length. Implement `RangeMediaSource` with byte cursor, `SeekFrom::{Start, Current, End}`, ~256–512 KiB pages, a 16–32 MiB LRU cache, and read-ahead of the adjacent page. `seek` updates the cursor; fetching occurs on `read`. Validate object identity via strong ETag (when present) and length, resetting the cache if the object changes. On `200` for a non-zero Range, disable random access. On `416`, re-verify length. For a `403` expired CDN URL, re-run extraction once, rebind the demuxer to the same entry, and seek back to the confirmed timestamp. Never stitch caches across old and new URLs without identity verification. [RFC 9110 — Range](https://www.rfc-editor.org/rfc/rfc9110.html#name-range-requests)
3. **Containers.** M4A with trailing `moov` is opened by reading the tail and seeking back to `mdat`. WebM can play sequentially if headers appear up front, though seeking depends on file structure and cues. For a non-Range source, first try a verified sequential container such as WebM with early headers. If M4A requires random access, try another format from the listing. If only such an M4A is available, offer a separate action to download into a bounded temporary file. This lets streaming start without downloading the entire object.
4. **Pipes.** Use `yt-dlp -o -` as a fallback for a selected stream that passes sequential demuxing. Collect exit code and stderr separately, otherwise a full stderr pipe can deadlock the process. A pipe does not support random seeking and does not fix MP4 with a late `moov`. Optional `ffmpeg.exe` serves as a fallback for HLS/DASH and unsupported containers; its known-format PCM output can feed directly into the standard PCM pipeline without re-running Symphonia. In the base release, direct URLs and supported radio stations work without FFmpeg.

**Out-of-the-box YouTube setup.** Look for `yt-dlp.exe` next to the player binary, then in `PATH`. An installer triggered by an explicit click in the YouTube tab downloads the official `yt-dlp.exe` and, if needed, `deno.exe`. Each player release pins a verified version bundle and SHA-256 hashes. Download to a temp file, verify the hash, extract only the expected `deno.exe` from the ZIP, test-launch it, and then install. If the player directory is read-only, use a managed directory under `%LOCALAPPDATA%`. A portable ZIP distribution can bundle both helpers. Cancellation terminates the entire child process tree, including the JS Runtime. For `D` (download), save the selected original audio format via a temporary file, sanitizing the filename and never overwriting an existing track. The player displays distinct statuses for missing Runtime, access restrictions, and extractor failures. Availability of any specific video depends on YouTube and the extractor version. [Official EJS Setup Guide](https://github.com/yt-dlp/yt-dlp/wiki/ejs), [External JS Runtime announcement](https://github.com/yt-dlp/yt-dlp/issues/15012), [YouTube extraction limits](https://github.com/yt-dlp/yt-dlp/wiki/PO-Token-Guide)

### Radio and Live HTTP Streams

- **Primary path:** HTTP(S) → HTTP body with chunked framing handled → ICY filter → bounded byte buffer → sequential `MediaSource` → Symphonia → PCM. The sequential source reports `is_seekable = false`, unknown length, and `Unsupported` on random seek. MP3, ADTS AAC-LC, Ogg Vorbis/Opus, and native FLAC are probed by content; MIME type and extension are hints only.
- **ICY:** Request `Icy-MetaData: 1`. After every `icy-metaint` audio bytes, read the 1-byte length, then `16 × length` metadata bytes. A block may be split across arbitrary network reads. Strip it before the demuxer and emit `StreamTitle` as a separate event. For legacy `ICY 200 OK` status lines, provide a Ureq transport adapter that normalizes the first line before the HTTP parser. Test fragmentation of that status line and verify zero loss of initial audio bytes. [Ureq Transport interface](https://docs.rs/ureq/latest/ureq/unversioned/transport/index.html)
- **AAC:** Symphonia's built-in decoder supports LC. For ADTS HE-AAC v1/v2 on standard Windows 10/11, provide a system Media Foundation AAC MFT path. For radio streams with unknown profiles, test this path from the first frame on samples with implicit SBR/PS. Handle MFT output format changes and recreate the SRC if sample rate or channel count changes. Lazy-load Media Foundation so Windows editions without media components still run the base player (retaining AAC-LC via Symphonia and a clear message for unsupported profiles). [Symphonia AAC profiles](https://docs.rs/crate/symphonia-codec-aac/latest), [Media Foundation AAC Decoder](https://learn.microsoft.com/en-us/windows/win32/medfound/aac-decoder)
- **Reliability:** Enforce limits on initial probing, HTTP headers, and playlists, with a bounded ~1 MiB buffer for compressed bytes and a separate cap on accumulated PCM. In live mode, set a per-read timeout and no overall session deadline. On disconnect, reconnect with backoff, a new PCM generation, and a gain ramp. A single listener disconnects on `Stop`; timeouts and cancellation release the decoder even if the server hangs. For `.pls`/`.m3u`, allow bounded link parsing and redirect depth. Detect HLS via `#EXT-X-*` and route to the optional backend.
- **Radio Browser:** Perform server discovery per API guidelines, rotate on timeout, use paginated `/json/stations/search`, and play `url_resolved`. Store favorites by `stationuuid`. When selecting a station, send `/json/url/{stationuuid}` per the service protocol. Search, catalog, and favorites operate independently of the active station connection. [Radio Browser API](https://api.radio-browser.info/)

## 4. ASCII Engine and Visualization

### Contract and Texture Preparation

`core/art.rs` accepts `CoverScene` and `GridMetrics` and writes into a reusable `AsciiFrame`. `CoverScene` holds the texture, palette, mode, angle, transition phase, bass, and spectrum. `GridMetrics` holds visible cell counts, cell aspect ratio, and artwork bounds. `AsciiCell` contains a single-cell glyph, foreground/background RGB, and coverage. Blending and luminance calculations run in linear RGB, converting to sRGB before output. The terminal adapter copies finished characters and colors into `ratatui::Buffer`.

Worker loading order: `front cover` from tags → `cover.*` → `folder.*` → `front.*` → procedural vinyl with a deterministic seed. Cap byte size, pixel count, and decode dimensions. Normalize the image to a texture up to 512×512 and pre-generate mip levels for downsampling under heavy compression. Preserve aspect crop and 2–4 stable dominant colors. If cover loading lags, display the procedural disc immediately and assemble the real cover upon arrival for the same `track_id`.

### Frame Math

1. **Aspect ratio.** With `a = cell_w / cell_h ≈ 0.5`, map cell centers to scene space as `x = (col + 0.5 − cx) × a / s`, `y = (cy − row − 0.5) / s`, where `s` is scale in cell-height units. Radius, perspective, and particle distances are computed in this space. A circle spans roughly twice as many columns as rows. `a` is configurable because cell dimensions depend on font and zoom. A similar transform already exists in `ascii_engine.py` (line 263).
2. **Vinyl / CD.** Mask the circle by `r² = x² + y²`, defining the spindle hole, artwork zone, and outer rim separately. Rotate coordinates by `−θ` to sample the cover. Render fine grooves as a function of radius, attenuating frequencies above grid Nyquist. Apply a broad specular highlight using an angular mask in scene coordinates so the disc rotates beneath a fixed light. Target angular velocity `ω₀ = 2π × 33⅓ / 60` rad/s. On each tick, update `ω ← ω_target + (ω − ω_target) exp(−Δt/τ)` and integrate angle, with `τ` around 0.25–0.45 s. On pause, `ω_target = 0`. A long UI frame drop must not cause a jump in transition phase.
3. **3D around Y.** Model: a thin square box of size `2 × 2 × 0.06`. Camera at `z = D` (e.g., `D = 3.5`) looking at the origin. Point projection `X = Dx/(D−z)`, `Y = Dy/(D−z)`. For each cell, cast a ray through `(x, y, 0)`, rotate the ray by `−θ` around Y, and find the nearest box intersection via the slab method. This yields perspective-correct UVs, visible face, and a crisp edge at 90°. Front face is the cover; back face is tinted artwork. Face lighting: `ambient + diffuse × max(0, n·l)`, plus a thin emissive edge. Sample multiple fixed sub-points on boundary cells to keep a steady silhouette.
4. **Bloom and alpha.** From linear luminance `Y = 0.2126R + 0.7152G + 0.0722B`, extract a bright mask using a soft threshold. Blur it with a separable box blur using sliding sums (2–3 pass pairs, `O(width × height)` per pair). For a physically isotropic radius, set horizontal cell radius to roughly `ry/a`. Add scattered light tinted by the local palette, modulated by smoothed bass. Use sparse glyphs and a black background on the outer halo. Fading coverage steps down glyph density and color contribution. Select the density table from the user's palette with slight hysteresis at level boundaries. For half-blocks, take two vertical samples (top and bottom) as foreground and background colors.
5. **Track-change assembly.** Fix the RNG seed from track ID and transition ID. At start, initialize a bounded set of particles targeting visible cells. Targets reveal with a delay based on radius and deterministic noise. Position interpolates to target via `smoothstep`, while color and coverage ramp in separately. On collision, pick the brighter particle with deterministic tie-breaking. Duration: 0.6–0.9 s. On rapid `Next`, cancel the old transition; on resize, recompute bindings from normalized coordinates. Under reduced motion, show the new art immediately or with a brief crossfade.
6. **Bars / Wave / Orbit.** Bars use spectrum data and falling peaks, colored from the cover palette. Wave maps samples to Braille dots with min/max sampling so transients are preserved. Orbit places ray origins on a circle in physical cell coordinates, reserving margin for glow and clipping excess rays in compact layouts.

### Windows Terminal Budget

Enable alternate screen, raw mode, and mouse capture once per TUI session. Restore the terminal on exit, error, and panic. On normal frames, use Ratatui's diff, a single buffered write, and one flush. Full redraws are allowed on resize and session recovery. Eliminate per-cell string formatting and random noise that mutates every cell's color each frame. Reuse `Grid`, blur maps, particles, and scratch strings. Verify artwork glyphs are single-cell width. Measure metadata by grapheme clusters and display width, stripping control sequences from tags and network strings.

When idle on a static frame, render only on state changes. During animation, measure grid build time, diff/write time, changed cell count, and bytes per frame separately. Under overload, progressively drop cover rate to 30 fps, shrink the bloom region, and simplify Orbit. Acceptance below requires measurement in a real terminal, as fast CPU rendering alone does not prove smooth ConPTY throughput.

## 5. Modules and Contracts

| Contract | Fields and Semantics |
|---|---|
| `AudioCommand` | `Open { playable, autoplay, request_id }`, `SetPaused(bool)`, `Seek { target, request_id }`, `SetVolume`, `SetDevice { endpoint_id, requested_mode }`, `PrimeNext { playable, queue_revision }`, `Stop`, `Shutdown`. Next/Prev/Repeat logic in `app` chooses which track to open or prime |
| `AudioEvent` | `Opened { meta, capabilities, generation }`, `TransportChanged`, `SeekCompleted { request_id, actual }`, `TrackChanged`, `Ended`, `DeviceChanged { actual_format, actual_mode }`, `Error { source, kind, recoverable }`. High-frequency position and counters travel in a separate `PlaybackSnapshot` |
| `TrackMeta` | Stable ID, source identifier, title, artist, album, disc/track number, duration?, container, codec, source rate, channels, bit depth?, bitrate?, artwork key. Temporary CDN URLs and signed headers stay encapsulated inside `stream` |
| `AppState` | Layout, active tab, input focus, selected IDs, source, queue and history, sort/filter, transport snapshot, settings, `LyricsState`, and artwork key. Mutated by the UI thread via a single reducer returning effects |
| `LyricsState` | `Idle`, `Loading { track_id, request_id }`, `Synced { lines, source }`, `Plain { text, source }`, `Instrumental`, `Unavailable`. Active line is computed from the playback clock via binary search |
| `AsciiFrame` | `Grid<AsciiCell>`, dimensions and aspect, frame ID. `CoverScene` is accessible to an alternate frontend and holds everything needed for pixel rendering, including the texture and glow parameters |
| `Playable` / `SourceCapabilities` | Source to open, `seekable`, `is_live`, duration?, reconnectability. Capabilities are refined after probing. Progress bar and seek commands share the exact same capability set |

**Library.** Root precedence: CLI arguments, current music folder, saved library. If roots are empty, prompt the user to pick a folder. Scan in batches, skipping junction/reparse points by default. Cache `config/cache.json` under the app state directory, defaulting to `%LOCALAPPDATA%\term-player`. Entry key is path plus a fingerprint of size and mtime; version the cache file format. Write via a sibling temp file and atomic replace on Windows. An access error on an entire root must not be treated as deleting the whole library; retain existing entries until a successful pass completes. Sorting is stable, using ID as the tie-breaker and placing unknown values last. "Date added" records first-seen time; mtime is stored separately. Search uses precomputed strings and a catalog snapshot. Fisher–Yates shuffles the queue tail, Prev history is stored separately, and changing sort order does not switch the playing track.

**Lyrics.** Priority: `.lrc` → tags → LRCLIB cache → network. For LRC, support BOM, `[mm:ss.xx]` and milliseconds, multiple timestamps per line, `[offset:±ms]`, and repeated or out-of-order timestamps. For `SYLT`, use Lofty's typed ID3v2 API and `SynchronizedTextFrame::parse` for binary payloads. Convert MPEG-frame timestamps only when frame duration is known. `USLT`/`LYRICS` are treated as plain text, or as LRC if valid timestamps are present. For LRCLIB, call `/api/get` with encoded artist/title/album/duration, verifying metadata and duration within roughly two seconds. Cache hits and short-lived confirmed misses. Timeouts and `429/503` are treated as transient states. Karaoke follows seek and freezes on pause. [SYLT reading in Lofty](https://docs.rs/lofty/latest/src/lofty/id3/v2/tag.rs.html), [LRCLIB contract and matching](https://github.com/tranxuanthang/lrclib/blob/main/ARCHITECTURE.md)

## 6. Four Phases and Definition of Done

### Phase 1 — Local MVP

**Files:** `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.cargo/config.toml`, `src/main.rs`, `src/app.rs`, `src/config.rs`, `src/core/{mod,types,audio,library}.rs`, `src/core/audio/{decode,output,shared}.rs`, `src/ui/{mod,input,player_pane,list_pane}.rs`.

Implementation order: decode into a test PCM sink, then Shared output and clock, then transport controls, queue, and library. Run a minimal link check for both targets. On MSVC, test the 44.1 / 48 / 88.2 / 96 / 192 kHz ladder on fixtures even if the endpoint only accepts one rate. Phase minimum: FLAC, WAV, MP3, and Ogg Opus. Before advancing, also open ALAC, AAC-LC, Ogg Vorbis, and WebM Opus over the same interfaces.

**Done when:**

- `cargo check --locked`, Clippy, and tests pass on MSVC. GNU has a recorded build-and-run result.
- Synthetic PCM/FLAC fixtures pass the seek test within one source frame. MP3/Opus match reference decodes after preroll. Fifty rapid seeks, pauses, and track switches emit zero stale-generation PCM after a confirmed transition.
- Two adjacent PCM tracks concatenate bit-exactly in the test sink. MP3 and Opus pass encoder-delay, padding, and zero-added-gap checks at the splice.
- 42/58 split, keyboard, mouse, progress-bar clicks, six sort modes, shuffle history, and three repeat modes pass manual testing. Scanning a large catalog and reopening the cache do not stall input or audio. A 30-minute local playback run produces zero software underruns under normal background load.

### Phase 2 — ASCII, Artwork, and FFT

**Files:** `src/core/{art,fft}.rs`, `src/core/art/{texture,geometry,particles}.rs`, `src/ui/art_widget.rs`, additions to `output.rs` and `player_pane.rs`.

Build static golden frames first, then disc and 3D, then blur and particles, then output-clock-synced analysis. Test frames: 0°, 45°, 89°, 90°, 91°, 180°, plus resize and mid-reveal track changes.

**Done when:**

- Disc, Spin 3D, Static Glow, four glyph palettes, toggleable assembly animation, and Bars/Wave/Orbit/Off are implemented. The circle is geometrically round, the 90° edge is visible, and back-face texture orientation is predictable.
- An impulse produces the expected waveform, 60 Hz excites bass and bloom, and 1 kHz lands in its target bin. Analysis drops never interrupt audio. Local playback desync p95 is ≤ 80 ms.
- On a saved Windows Terminal profile (e.g., 140×45 cells in Split and 160×55 in Zen), p95 frame time including terminal write is ≤ 33 ms at 30 fps target. Enable 60 fps if p95 ≤ 16.7 ms on the same test. Screen recording confirms no visible flicker during animation, resize, or cover changes.
- For final visual acceptance, compare silhouette, glowing edge, particle transition, color, and motion against the three original reference scripts (requires the files themselves or recordings of their output).

### Phase 3 — Zen and Lyrics

**Files:** `src/core/lyrics.rs`, `src/core/lyrics/{lrc,tags,lrclib}.rs`, `src/ui/zen_view.rs`, additions to `app.rs` and `config.rs`.

**Done when:** `Tab`/`F` toggles Split and Zen, `L` cycles through the three layouts. 3–5 line karaoke, fullscreen art with visualizer, and side-by-side lyrics are verified. Fixtures pass for LRC with offset, USLT, SYLT, Vorbis/MP4 tags, instrumental, mismatched duration, and offline cache. Two consecutive track switches do not apply a stale lookup result. Pause, rapid backward seek, and natural gapless transitions update the active line and artwork via the shared clock. On a small window, text and progress remain legible without overlap.

### Phase 4 — Streaming, Exclusive, and `.exe`

**Files:** `src/core/stream.rs`, `src/core/stream/{http_source,icy,youtube,radio_browser,helpers}.rs`, `src/core/audio/{exclusive,mf_aac}.rs`, `src/ui/{source_tabs,settings,help}.rs`, `dist/`.

Start with a local HTTP test harness, then wire up catalogs and live sources. Verify Exclusive on the system endpoint and a separate USB DAC. The release archive includes the main `.exe`, instructions, and dependency license notices. Bundle verified `yt-dlp.exe` and `deno.exe` in the YouTube helper kit.

**Done when:**

- The test harness passes MP4 with leading and trailing `moov`, WebM with and without index, HTTP `206/200/416`, short range responses, expired URLs, redirects, and body truncation. Large ranged files play to completion. Long-running sessions stay within the target memory budget.
- Radio passes MP3, AAC-LC, HE-AAC on Windows with Media Foundation, Ogg Vorbis/Opus, and FLAC. Verified: chunked transfer, ICY metadata across block boundaries, `ICY 200 OK`, reconnect, pause, and disabled seek on live streams.
- YouTube is verified from scratch on a clean system: search, YouTube Music URL, playlist, playback, VOD seek when supported, helper installation, and `D` download. Cancellation leaves no orphan child processes or partial files masquerading as complete tracks.
- Exclusive is verified at a supported rate and with a genuinely busy or disconnected device. On fallback, audio recovers and the UI shows Shared with the reason. On a verified native 24-bit path, samples up to WASAPI submission match source PCM.
- Clean Win10/11 x64 machines run `.exe` without Rust, Build Tools, OpenSSL, FFmpeg, or third-party audio DLLs for local music. PE imports are checked via `dumpbin /DEPENDENTS` or equivalent. Release is built from the committed lockfile.

## 7. Risks and Transition to Option A

| Risk | Verification and Mitigation |
|---|---|
| Terminal grid loses texture, depth, and halo | In Phase 2, compare in motion against the original references across three different covers, including dark and fine-detailed art. If 30 fps is only achievable by noticeably degrading silhouette or glow, switch to the GPU prototype |
| DACs and drivers vary in Exclusive and valid bits | One shared output contract, a matrix of real devices, and explicit fallback. Do not equate format support confirmation with merely opening the device |
| Gapless depends on container, trim, and device rate | Exact fixtures and separate metrics for software gap, source padding, and endpoint reopening |
| YouTube changes responses, CDNs, and JS requirements | Versioned resolver and updatable helper bundle. Test real videos before release; cover the network core with the local HTTP test harness |
| Media Foundation is missing or a device changes format mid-stream | Lazy loading, testing on Windows without media components, and testing dynamic MFT output format changes |

**Option A.** Add a windowed frontend as a separate build target. It reuses `AppState`, reducer, commands, clock, `CoverScene`, and the same spectrum and lyrics models. `egui` handles layout, input, and settings; `wgpu` renders the scene. For ASCII aesthetics, use a glyph atlas and instanced batch rendering. For true bloom, render the scene to a linear HDR texture, run bright-pass, multi-resolution downsample and blur, additive composite, then tone mapping and sRGB. Control text is drawn over the final lit scene. Because `CoverScene` carries the original texture and 3D parameters, the GPU can render a high-detail scene with the exact same angle, phase, and bass.

The first GPU prototype must play the same track, render Disc, 3D, and assembly animations, hit a p95 measurement at 60 fps, and pass the same seek, Zen, and device-switching scenarios. Base the transition decision on side-by-side recordings of identical material in TUI and GPU.
