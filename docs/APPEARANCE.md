# Appearance Like in the Demo Video

1. **Transparency.** Start with 85–90% opacity and a dark background. Configure your terminal:

   | Terminal | Where to configure |
   | --- | --- |
   | Windows Terminal | Settings → Profile → Appearance → Transparency. In profile JSON: `"opacity": 85`, and for blur: `"useAcrylic": true`. [Docs](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/profile-appearance) |
   | Alacritty | In `alacritty.toml`, add `opacity = 0.85` under the `[window]` section. [Docs](https://alacritty.org/config-alacritty.html) |
   | Kitty | In `kitty.conf`, add `background_opacity 0.85`. [Docs](https://sw.kovidgoyal.net/kitty/conf/#opt-kitty.background_opacity) |
   | WezTerm | In your `.wezterm.lua` config table, add `window_background_opacity = 0.85`. [Docs](https://wezterm.org/config/appearance.html#window-background-opacity) |

2. **HD Cover Art.** Run `music` and press `G` until `g:hd`. For your first run, try Kitty or WezTerm. The player uses Kitty, Sixel, or iTerm2 if the terminal supports the protocol and reports cell dimensions. If `g:hd>pixel` appears, details are shown in the bottom bar and in `O` settings. `V` toggles between disc, 3D axis rotation, and static modes.
3. **Zen & Visualizer.** Press `Tab` or `F` to select "Cover + Karaoke" or "Clean Cover". Press `H` to toggle the hands around the central cover. If space is tight, widen the window or decrease font size. `E` cycles the visualizer between ring-around-cover, bars, and off.
4. **Synced Lyrics.** For a local track, place a `.lrc` file with the same base name next to it (e.g., `song.flac` and `song.lrc`). Lines with timestamps like `[00:32.50]` highlight during playback. The player also reads embedded lyrics and searches LRCLIB.

## If You See Boxes Instead of Characters

Choose a font that supports the required languages and emojis. Transport icons can be switched with `A`. Run `music --ascii` for ASCII borders, bars, and monochrome covers. To enable this permanently, add `"compatibility_mode": true` to your settings JSON (find the exact path with `music --cache-info`). The player also enables compatibility mode automatically in legacy Windows Console Host, Linux TTY (`TERM=linux`), constrained terminals, and when `NO_COLOR` is set. Track titles and lyrics still require a terminal font with the appropriate glyphs.
