<p align="center">
  <img src="docs/images/neko-logo.png" alt="Neko cat logo" width="160">
</p>

<h1 align="center">Neko</h1>

<p align="center">Free, open source live wallpapers. Use your own videos and pictures, or find free ones inside the app.</p>

<p align="center">
  <img src="docs/images/neko-desktop.png" alt="Neko desktop app showing a wallpaper collection and player controls" width="100%">
</p>

- Plays on Mac and Android. The Android app can set still and video wallpapers using Android's wallpaper preview.
- Remembers what each display shows, and opens quietly when you log in.
- Rests when a window covers the wallpaper or the battery is low.
- Your files stay on your computer. Only the words you search for are sent, to NASA, Wikimedia Commons or Openverse.

## Install it on a Mac

You need macOS 13 or later. It works on Apple and Intel Macs.

Open Terminal, paste this and press Return. Run it again whenever you want the newest version.

```sh
curl -fsSL https://raw.githubusercontent.com/rhitverse/neko/main/install.sh | sh
```

Or do it by hand:

1. Download [Neko.dmg](https://github.com/rhitverse/neko/releases/latest/download/Neko.dmg).
2. Open it and drag Neko into Applications.
3. Open Neko. The first time, macOS says it can't check the app, because Neko isn't signed with a paid Apple developer account. Click **Done**.
4. Go to **System Settings**, then **Privacy & Security**, scroll down and click **Open Anyway** next to Neko. You only do this once for each version you download.

Neko opens when you log in and uses a still from your wallpaper as the system wallpaper. You can change both in Settings.

## Install it on Android

Download [Neko-Android.apk](https://github.com/rhitverse/Neko/releases/latest/download/Neko-Android.apk), open it on your phone, and allow installation from your browser or file manager if Android asks. This direct-download APK is signed with a development key and is not a Play Store release.

## Build it yourself


You need Node 22 and Rust.

```sh
npm install
NEKO_HOME=/tmp/neko-trial npm run app
```

`NEKO_HOME` keeps a trial copy in its own folder and leaves your login items and system wallpaper alone. The variable name is retained for compatibility with existing development workflows.

## Build it for Android

You need Android Studio with the Android SDK, NDK, and a connected device or emulator. Set `ANDROID_HOME` to your SDK folder, then initialize the Android project once:

```sh
npx tauri android init
npm run android
```

To build a release APK or Android App Bundle, run:

```sh
npm run android:build
```

Choose a wallpaper in Neko and tap **Set on your phone**. Android opens its wallpaper preview, where you confirm the home-screen wallpaper.

## Check it

```sh
npx tsc --noEmit -p tsconfig.json
cd src-tauri && cargo test
```

## Where things are

- `src` is the window, in React.
- `src-tauri/src/player` puts wallpapers on the desktop. Each system has its own file.
- `src-tauri/src/library.rs` remembers everything between restarts.
- `src-tauri/src/rest.rs` decides when a wallpaper should rest.
- `src-tauri/src/online.rs` searches and downloads.

The included photos are CC0. Their photographers are listed in `src-tauri/starters/starters.json`.

## Change it

Nobody pushes straight to `main`. Make a branch and open a pull request.

To release a version, change it in `package.json`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`, merge that, then push a tag such as `v0.2.0`. GitHub builds the download and puts it in a draft release for you to publish.
