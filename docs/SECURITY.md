# Trusting the Windows Build

The official `music.exe` is built in GitHub Actions from open-source code and released without an Authenticode signature. SmartScreen evaluates publisher reputation and the specific file hash, so a newly released binary may trigger a warning. Antivirus heuristics may also flag launching child `yt-dlp`, HTTPS requests, and Windows DPAPI calls—used by the player to fetch media and protect its session file. The exact reason for any antivirus detection is determined by that engine's report. [How SmartScreen evaluates reputation](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation)

## When Browser Data Is Read

The player runs `yt-dlp --cookies-from-browser` only after you explicitly choose browser import, specify a profile, and separately confirm access. `yt-dlp` reads cookies from the selected profile and writes a temporary export. The player extracts only valid secure cookies for allowed YouTube and Google domains and paths, then deletes the temporary export. When importing `cookies.txt`, only the file you selected is read. Device-code login and restoring a saved session do not read any browser profile. On Windows, the player session is stored encrypted with the current user's DPAPI.

## How to Verify the File

Download `music.exe` and `SHA256SUMS` from the same release page. In PowerShell inside your downloads folder, run:

```powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\music.exe
Select-String -LiteralPath .\SHA256SUMS -Pattern '\s+music\.exe$'
```

Compare all 64 SHA-256 characters. A match confirms the file is identical to the published artifact.

To build from source yourself, download the source archive for the release, run `cargo build --release --locked` in a Rust MSVC environment, and take `target\release\term-player.exe`.
