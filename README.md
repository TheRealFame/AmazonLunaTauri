# Amazon Luna Desktop (Clean-Room MIT)

An unofficial, clean-room Linux desktop client for **Amazon Luna** built under the **MIT License** with full Chromium WebRTC + VA-API hardware video decoding support.

![Amazon Luna Home](docs/screenshots/luna-home.png)

## Features

- **Full WebRTC & Hardware Video Decoding**: Uses Chromium's native `RTCPeerConnection` and VA-API hardware video decode (`VaapiVideoDecodeLinuxGL`, `VaapiVideoDecoder`) for smooth cloud game streaming on Linux.
- **Wayland & X11 Support**: Auto-detects Wayland/X11 (`--ozone-platform-hint=auto`), with Steam Deck / Gamescope auto-detection and automatic fullscreen during gameplay.
- **Right-Click + Left-Click Mouse Shift Fix**: Neutralizes the Linux Pointer Lock bug where holding Right-Click and pressing Left-Click causes a sudden downward `movementY` jump, and falls back gracefully if `unadjustedMovement` is unsupported.
- **Camera Privacy Guard**: Denies unexpected camera (`video`) permission requests while allowing microphone (`Ctrl + M`), pointer lock, fullscreen, and HID gamepads.
- **Discord Rich Presence (RPC)**: Clean-room Unix socket IPC client displaying your active Amazon Luna session in Discord (supports native, Flatpak, and Snap Discord sockets).
- **Direct Game Launch & Desktop Shortcuts**: Launch directly into any game with `--direct-start <gameId>`, or press `Ctrl + Shift + P` while on a game page to generate an XDG `.desktop` launcher in `~/.local/share/applications/`.
- **GPU Crash Recovery**: Automatically falls back to safe GPU flags on subsequent launches if a GPU initialization crash occurs.

## Installation

### Pre-built Releases
Download the latest release from [GitHub Releases](../../releases):
- **Debian / Ubuntu (`.deb`)**: `sudo dpkg -i amazon-luna-tauri_*.deb`
- **Fedora / RHEL (`.rpm`)**: `sudo rpm -i amazon-luna-tauri-*.rpm`
- **AppImage**: `chmod +x Amazon-Luna-*.AppImage && ./Amazon-Luna-*.AppImage`
- **Tarball (`.tar.gz`)**: Extract and run `./amazon-luna-tauri`.

### Building from Source

```bash
npm ci
npm test
npm start        # Run in windowed mode
npm run build    # Build .AppImage, .deb, .rpm, and .tar.gz in dist/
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
| `--safe-gpu` | `LUNA_SAFE_GPU=1` | Disable hardware GPU acceleration fallback |
| — | `LUNA_ENABLE_EXPERIMENTAL_GPU_FLAGS=1` | Enable experimental GPU features (Vulkan/WebGPU) |
| — | `LUNA_RESOLUTION_WIDTH=<px>` | Override reported screen width |
| — | `LUNA_RESOLUTION_HEIGHT=<px>` | Override reported screen height |
| — | `LUNA_REFRESH_RATE=<hz>` | Override reported refresh rate |

## Privacy & Session Storage

All browser cookies, login sessions, and cache are stored locally in your user config/cache directory and are never included in this repository.

## License

MIT — see [LICENSE](LICENSE).
