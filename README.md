# Tony Stark's Workshop - Pixelated Menubar Animation 🔨⚡

Bring Tony Stark's genius to your macOS menu bar! Watch a pixelated Tony hammer away at his first Iron Man prototype, right from your desktop. Written in Rust: a single ~1.6 MB app using ~12 MB of memory.

## Features

- 🤖 **Pixelated Tony Stark**: a two-frame hammer-and-anvil animation
- ⚡ **CPU-reactive pace**: the busier your Mac, the faster Tony works (checked every 2 s)
- 🌓 **Adaptive theming**: switches between light/dark frames to match your menu bar
- 🔧 **Manual theme override** when auto-detection needs a hand
- 💻 **Menu bar only**: no Dock icon, no window

## Install

```bash
rust/package.sh --install
```

This builds `Cool Shit Rust.app`, installs it to `/Applications`, and also writes a drag-to-install `.dmg` to `rust/dist/`. To start it at login, add it in System Settings → General → Login Items.

Requires a Rust toolchain (`~/.cargo/bin` on your `PATH`). The script adds it to `PATH` itself.

## Develop

```bash
cd rust
cargo run --release
```

Logs CPU load and the chosen frame interval to stdout.

## Workshop pace

| System CPU load | Frame interval |
|---|---|
| > 60 % | 100 ms (urgent cave-escape mode) |
| > 30 % | 200 ms |
| > 10 % | 500 ms |
| otherwise | 1000 ms (methodical genius) |

## Workshop controls

Click the menu bar icon for:
- **Toggle Animation**: give Tony a break, or get him back to work
- **Refresh Frames (Theme)**: re-detect the theme and reload frames
- **Theme Override**
  - *Auto (System Detection)*: follow macOS light/dark mode (default)
  - *Force Light Menubar*: black frames, for light menu bars/wallpapers
  - *Force Dark Menubar*: original frames, for dark menu bars/wallpapers
- **Debug Theme Info**: prints the current detection state to stdout
- **Quit**

In Auto mode, theme changes are picked up within 2 seconds.

## Frames

```
assets/
├── frame1.png          ← dark menu bar (hammer raised)
├── frame2.png          ← dark menu bar (striking anvil)
├── frame1-blackpng.png ← light menu bar (high-contrast black)
└── frame2-black.png    ← light menu bar (high-contrast black)
```

Frames can be any square size. At build time they're scaled to 44×44 (22pt at retina) and compiled into the binary, so **rebuild after changing them**. `logo.png` is the app icon.

## Layout

```
rust/src/main.rs   the app (tray, menu, timers, theme detection)
rust/build.rs      pre-scales assets/ frames at compile time
rust/package.sh    builds the .app / .dmg, optional install
bench/             resource measurements (vs. the original Electron version)
```

**"I am Iron Man"** 🦾✨
