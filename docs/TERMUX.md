# music-cli on Termux

The experimental terminal version builds directly inside Termux from source. For an app with system media notifications and lock-screen controls, download the [Android APK](../README.md#android).

## Installation

In a regular Termux session, install the build tools and PulseAudio:

```sh
pkg update
pkg install git rust clang pkg-config coreutils pulseaudio
cd "$HOME"
git clone https://github.com/ivluk4/music-cli.git
cd music-cli
sh scripts/build-termux.sh
```

The script uses the installed Rust Android target (e.g., `aarch64-linux-android` on ARM64 or `armv7-linux-androideabi` on 32-bit ARM). It builds with `cargo build --release --locked` and installs the `music` command into `$PREFIX/bin` alongside the `music.music-cli.sha256` marker. Run `music --version` to verify.

- Build without installing: `sh scripts/build-termux.sh --no-install`.
- Install under a different name: `sh scripts/build-termux.sh --name music-cli`.
- To access your internal storage "Music" folder, run `termux-setup-storage`, grant Android storage permission, and launch `music "$HOME/storage/music"`. Keep the source code and `target` inside Termux `$HOME`, where executing binaries is permitted.

## Audio & Background Playback

```sh
pulseaudio --start
pactl info
termux-wake-lock
music "$HOME/storage/music"
# After exiting the player
termux-wake-unlock
```

The CLI streams 48 kHz stereo PCM via `pacat` to the PulseAudio system output. The Termux PulseAudio package uses OpenSL ES by default. If you get silence on Android 8.0+, disable `load-module module-sles-sink` and enable `load-module module-aaudio-sink` in `$PREFIX/etc/pulse/default.pa`, then restart PulseAudio with `pulseaudio --kill` and `pulseaudio --start`. [Termux PulseAudio package config](https://github.com/termux/termux-packages/blob/master/packages/pulseaudio/build.sh)

Keep the Termux session open. `termux-wake-lock` keeps the CPU awake when the screen is off. If Android still kills Termux, check system background restrictions and battery optimization settings.

## YouTube Music

For playback and downloading, install `yt-dlp` and a supported JS runtime in Termux:

```sh
pkg install python python-pip nodejs
python -m pip install -U 'yt-dlp[default]'
yt-dlp --version
```

The player detects `yt-dlp` and Node.js 22+ on `PATH`. The built-in helper install button in Termux suggests the Python install command. Chrome and other Android app data are isolated in their sandboxes; to sign in, you can import a prepared `cookies.txt`.

## Limitations

- Only the shared PulseAudio output and Android-managed audio routing are available in the terminal build. CPAL AAudio requires a Java application context. Linux MPRIS, Windows WASAPI Exclusive, and Discord Rich Presence are not available in a standard Termux session.
- Android may terminate Termux under memory pressure or battery-saving policies. Use the native APK for system media buttons and lock-screen controls.
- YouTube Music stream availability depends on the track, session, and service response.
