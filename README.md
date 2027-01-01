<p align="center">
  <img src="docs/images/docking.svg" alt="" width="120">
</p>

<h1 align="center">Docking</h1>

<p align="center">A macOS app for changing Dock settings.</p>

Built with [gpui](https://www.gpui.rs).

## Screenshot

Hide the Dock until you need it, and choose how quickly it appears. With auto-hide enabled, choose **Instant** for Speed to skip the animation, Delay to skip the wait, or both. Choose **Default** to restore macOS timing.

<img src="docs/images/screenshot.png" alt="The Docking window, with settings for visibility, position, speed and delay" width="532">

## Installation

1. Download the latest `Docking-<version>-universal.zip` from [Releases](https://github.com/johnwaghorn/docking/releases/latest).
2. Unzip it and move `Docking.app` to your Applications folder.
3. Open it, following the steps below the first time.

> [!WARNING]
> Docking isn't notarised by Apple yet, so macOS will block it the first time you open it. If you trust the app:
>
> 1. Try to open Docking, then dismiss the warning.
> 2. Go to **System Settings → Privacy & Security**.
> 3. Scroll down to the message about Docking and click **Open Anyway**.

> [!NOTE]
> Changing a setting restarts the Dock, so it will disappear for a moment.

## Development

You need Rust and Xcode:

```sh
cargo run
```

To build a universal `dist/Docking.app` and a zip of it:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
scripts/bundle.sh
```
