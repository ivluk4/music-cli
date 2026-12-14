# music-cli for Android

Native player for Android 8.0 (API 26) and newer. The "Local" tab shows Android-indexed FLAC, MP3, WAV, OGG, Opus, M4A, and AAC files with filtering by folder, title, artist, and album. In YT MUSIC you can search tracks and listen to public audio streams. Selecting a list turns it into the playback queue. The "Player" tab shows cover art, queue, and seeking when supported by the track.

YouTube Music uses the internal YouTube API and direct streams available without sign-in. Availability depends on the track, region, and service response. If YouTube requires sign-in or denies stream delivery, the player displays an error.

## App Architecture

- `library/LocalLibraryRepository.kt` queries Android MediaStore and provides file URIs, tags, and album art URIs to the player.
- `ytm/YtmClient.kt` sends requests via OkHttp. `YtmParser.kt` extracts results and picks a direct audio stream. The parser is covered by standard JVM unit tests without needing an Android device.
- `playback/PlaybackService.kt` hosts ExoPlayer and MediaSession. YouTube streams are resolved when loading a track. The queue can be controlled from the app, system notification, lock screen, and headset buttons.
- `playback/PlayerController.kt` bridges MediaSession to the Compose UI. The service keeps playing when another app is open or the screen is locked.

## Permissions

- `READ_MEDIA_AUDIO` on Android 13+ or `READ_EXTERNAL_STORAGE` on Android 8–12L grants access to the local library. Without it, the YT MUSIC tab remains usable.
- `POST_NOTIFICATIONS` is requested separately on Android 13+. System MediaSession notifications are exempt from this requirement.
- `INTERNET` is needed for YouTube Music and remote cover art. `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MEDIA_PLAYBACK`, and `WAKE_LOCK` are required for background playback.

## Local Build

Requires JDK 17, Gradle 8.11.1, and Android SDK. Set the SDK path in `ANDROID_HOME` or `android/local.properties`, accept SDK licenses via `sdkmanager --licenses`, and install the platform and build tools:

```sh
sdkmanager "platforms;android-35" "build-tools;34.0.0"
cd android
gradle testDebugUnitTest assembleRelease
```

The installable APK is written to `app/build/outputs/apk/release/app-release.apk`. To install on a connected device, run `adb install app/build/outputs/apk/release/app-release.apk`. On Windows, keep project and SDK paths free of non-ASCII characters so AAPT2 can open all files.

For persistent signing, set `ANDROID_KEYSTORE_PATH`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, and `ANDROID_KEY_PASSWORD`. If all four variables are unset, the build is signed with the debug key. To install a new version over an older one, both must be signed with the same key.

In GitHub Actions for `v*` tags, you can configure `ANDROID_KEYSTORE_BASE64` with the Base64-encoded keystore plus the three password/alias secrets with the same names. The workflow runs JVM tests and attaches the signed `music-cli-android.apk` and its SHA-256 to the release.

## What's Planned Next

Internet radio, synced lyrics, equalizer, Yandex Music, and SoundCloud.
