# Amazon Luna Tauri

An unofficial, clean-room Linux desktop client for **Amazon Luna** built with **Tauri v2** (Rust + WebKitGTK), designed for feature parity with desktop cloud-gaming wrappers under the **MIT License**.

![Amazon Luna Tauri Home](docs/screenshots/luna-home.png)

## Features

- **Native Linux Desktop Window**: Dedicated desktop wrapper for `https://luna.amazon.com` with single-instance handling, dark startup background, and in-app OAuth/account linking.
- **Wayland & X11 Support**: Works natively on Wayland and X11, with Steam Deck / Gamescope auto-detection and automatic fullscreen during gameplay.
- **Browser & WebRTC Compatibility**: Enables WebRTC, MediaStream, MediaSource, and WebGL in WebKitGTK with clean browser-surface handling so Amazon Luna loads and runs smoothly.
- **Right-Click + Left-Click Mouse Shift Fix**: Neutralizes the Linux/WebKitGTK Pointer Lock bug where holding Right-Click and pressing Left-Click causes a sudden downward `movementY` jump, and falls back gracefully if `unadjustedMovement` is unsupported.
- **Discord Rich Presence (RPC)**: Clean-room Rust Unix socket IPC client displaying your active Amazon Luna session in Discord (supports native, Flatpak, and Snap Discord sockets).
- **Direct Game Launch & Desktop Shortcuts**: Launch directly into any game with `--direct-start <gameId>`, or press `Ctrl + Shift + P` while on a game page to generate an XDG `.desktop` launcher in `~/.local/share/applications/`.
- **GPU Crash Recovery**: Automatically falls back to `WEBKIT_DISABLE_DMABUF_RENDERER=1` on subsequent launches if a GPU initialization crash occurs.

## Installation

### Pre-built Releases
Download the latest release from [GitHub Releases](../../releases):
- **Debian / Ubuntu (`.deb`)**: `sudo dpkg -i amazon-luna-tauri_*.deb`
- **Fedora / RHEL (`.rpm`)**: `sudo rpm -i amazon-luna-tauri-*.rpm`
- **AppImage**: `chmod +x Amazon-Luna-*.AppImage && ./Amazon-Luna-*.AppImage`
- **Tarball (`.tar.gz`)**: Extract `amazon-luna-tauri` to `~/.local/bin/` and copy `amazon-luna-tauri.desktop` to `~/.local/share/applications/`.

### Building from Source

#### Prerequisites (Debian/Ubuntu)
```bash
sudo apt-get install -y \
  libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

#### Build & Run
```bash
# Run unit tests
cargo test --manifest-path src-tauri/Cargo.toml

# Run in development mode
npm run dev

# Build release binary & bundles
npm run build
```

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `F11` / `Super + F` | Toggle fullscreen mode *(auto-enabled while streaming)* |
| `Alt + Home` | Navigate back to Amazon Luna home |
| `Alt + F4` / `F4` | Exit the application |
| `Ctrl + M` | Toggle microphone mute/unmute |
| `Ctrl + Shift + I` / `F12` | Toggle Developer Tools |
| `Ctrl + Shift + P` | Create a `.desktop` shortcut for the active game |

## Command-Line Arguments & Environment Variables

| CLI Flag | Environment Variable | Description |
| :--- | :--- | :--- |
| `--direct-start <id>` | `LUNA_DIRECT_START_ID=<id>` | Launch directly into a game by Luna ID or URL |
| `--disable-rpc` | `LUNA_DISABLE_RPC=1` | Disable Discord Rich Presence |
| `--spoof-chromeos` | — | Use a ChromeOS User-Agent |
| `--spoof-windows` | — | Use a Windows User-Agent *(default)* |
| `--user-agent <ua>` | `LUNA_USER_AGENT=<ua>` | Use a custom User-Agent string |
| `--fullscreen` | — | Start in fullscreen mode |
| `--windowed` | — | Start in windowed mode |
| `--safe-gpu` | `LUNA_SAFE_GPU=1` | Disable DMA-BUF renderer |
| — | `LUNA_ENABLE_EXPERIMENTAL_GPU_FLAGS=1` | Enable experimental WebKit GPU features |
| — | `LUNA_RESOLUTION_WIDTH=<px>` | Override reported screen width |
| — | `LUNA_RESOLUTION_HEIGHT=<px>` | Override reported screen height |
| — | `LUNA_REFRESH_RATE=<hz>` | Override reported refresh rate |

## Privacy & Session Storage

All browser cookies, login sessions, and cache are stored locally by WebKitGTK in your user data directory (`~/.local/share/com.github.amazonlunatauri.app` / `~/.cache/amazon-luna-tauri`) and are never included in this repository.

## License

MIT — see [LICENSE](LICENSE).
