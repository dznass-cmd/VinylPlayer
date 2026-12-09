<div align="center">

# 🎵 VinylPlayer

**An analog-inspired, lightweight, and native music player for the Linux desktop (Wayland & X11).**

Crafted with **Rust**, **GTK4 / Libadwaita**, and **GStreamer / PipeWire**.

[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![GTK4](https://img.shields.io/badge/GUI-GTK4%20%2F%20Libadwaita-blue?logo=gnome&logoColor=white)](https://gtk.org/)
[![Audio](https://img.shields.io/badge/Audio-GStreamer%20%2F%20PipeWire-brightgreen)](https://pipewire.org/)
[![Version](https://img.shields.io/badge/Version-0.5.0-purple.svg)](Cargo.toml)
[![License](https://img.shields.io/badge/License-GPLv3-green.svg)](LICENSE)
[![Arch Linux](https://img.shields.io/badge/Arch%20Linux-PKGBUILD%20Ready-1793d1?logo=arch-linux&logoColor=white)](packaging/arch/PKGBUILD)
[![Flatpak](https://img.shields.io/badge/Flatpak-v0.4.1%20Ready-4a90d9?logo=flatpak&logoColor=white)](https://github.com/dznass-cmd/VinylPlayer/releases/tag/v0.4.1)

<br/>

![VinylPlayer Real-Time Turntable & Analog VU Meters](docs/turntable-demo.gif)

</div>

---

## ✨ Highlights & Features

### 🎛️ Hi-Fi Analog Experience & Auto-DJ Booth
- **Real-Time Cairo Turntable:** Vinyl platter and precision tonearm rendered in real-time with accurate angular physics and smooth vector graphics (VSync-locked via `FrameClock`).
- **33 ⅓ & 45 RPM Speeds:** Dynamic speed selector toggle with authentic angular velocity (3.49 rad/s and 4.71 rad/s).
- **Technics SL-1200 Aesthetics:** Brushed graphite chassis, beveled tactile buttons, rim stroboscope, quartz lock indicator, and an incandescent target light illuminating the record groove.
- **Auto-DJ Booth (`Alt+5`) & Dual-Deck Crossfader:** Live Cairo dual-deck console with an interactive mouse-draggable crossfader, selectable curves (**Equal-Power**, **Long Smooth**, **Sharp Drop**), **Random Mix Modes** (*Random Flow*, *Party Chaos*), and **Intelligent Mix Modes** (*Smart Flow*, *Seed Radio*, *Energy Journey*) powered by full-library BPM/energy profiling, Camelot harmonic key matching, `Smart Outro Cue`, `Trim Intro Silence`, `Up Next` setlist preview, and `Auto Tempo Blend`.
- **Dynamic Center Label:** Rotating album cover artwork with typographic speed & track inscriptions.
- **Smooth Needle Drop:** Authentic procedural acoustic vinyl needle drop sound effect triggered seamlessly when starting playback.
- **Analog Stereo VU Meters:** Vintage backlit meters featuring true physical ballistics (300ms attack time and natural exponential decay).
- **Floating Volume HUD:** Audiophile-grade circular volume gauge activated on mouse scroll or keyboard shortcuts.
- **6 Analog Theme Palettes:** Amber Gold, Marantz Blue, Emerald Tube, Ruby Sunset, Midnight Violet, and Obsidian Silver.
- **Dual Language Support:** Full native localization in **English** and **Brazilian Portuguese**, with auto-detection and persistent preferences.

<div align="center">
  <img src="docs/turntable-playing.png" alt="Turntable Playback" width="48%" />
  <img src="docs/dj-booth.png" alt="Auto-DJ Booth & Dual-Deck Crossfader" width="48%" />
</div>

<div align="center">
  <img src="docs/vu-meter.png" alt="Analog VU Meters" width="48%" />
  <img src="docs/volume-hud.png" alt="Volume HUD" width="48%" />
</div>

---

### ⚡ Low-Latency Audio Engine & DSP Rack
- **GStreamer (`playbin3`)** pipeline with native **PipeWire** output and automatic format negotiation.
- **10-Band Analog Graphic Equalizer (`Ctrl+e`):** Built-in `equalizer-10bands` (`30 Hz` – `15 kHz`) with **Flat**, **Vinyl Warm**, **Rock**, **Jazz**, **Club / Bass**, and **Vocal** presets plus independent EQ Preamp and bypass switch.
- **Per-Deck ReplayGain & Soft Limiter:** Track / Album ReplayGain loudness normalization (`rg_fallback_db` for untagged tracks, clipping headroom guard, and `rglimiter` anti-clipping) keeping Deck A & Deck B matched during Auto-DJ mixes.
- Native decoding for lossless and popular audio formats: **FLAC**, **WAV**, **OGG**, **MP3**, **M4A**, **OPUS**, **AAC**.
- Interactive seekbar with elapsed/total time display and instant scrubbing.
- Accepts Hi-Res sources (24-bit / 96kHz+); the final output format depends on GStreamer, PipeWire, and the selected audio device.
- Smooth volume adjustment via mouse scroll over the turntable platter and transport bar.

---

### 📂 Smart Library & Playlists
- **Album & Track Browsing:** Responsive cover grid and compact list view with high-resolution artwork extracted from embedded audio tags (FLAC/ID3v2) or local folder images (`cover.jpg`, `folder.png`).
- **Recently Added Tab (`Alt+6`):** Dedicated view sorting newly added albums and tracks newest-first by disk timestamp with relative time badges, one-click **Play recent**, inline album details, and live search filtering.
- **Jump to Playing Album:** Click the bottom player bar album cover at any time to navigate directly inside VinylPlayer to that track's album detail view with the active track highlighted.
- **On-Disk LRU Thumbnail Cache:** Automatically downscales covers to 256px JPEG, reducing memory consumption by over 63% on large libraries.
- **Native M3U8 Playlist Manager:**
  - Create, import, and export playlists adhering to the M3U/M3U8 standard.
  - Full support for `file://` URIs, percent-decoding, and Windows backslash paths (`\`).
  - Seamless track reordering with compact dedicated controls, unsaved change warnings, and quick removal.
- **Playback Queue with Real-Time Search:**
  - Instant multi-keyword search across titles, artists, and albums (case- and accent-insensitive).
  - Drag-and-drop or button reordering preserving original queue indices.
  - Automatic session and queue state persistence across launches (`~/.config/vinylplayer/state.json`).

<div align="center">
  <img src="docs/albums-grid.png" alt="Albums Grid" width="48%" />
  <img src="docs/album-detail.png" alt="Album Detail" width="48%" />
</div>

<div align="center">
  <img src="docs/playback-queue.png" alt="Playback Queue" width="48%" />
  <img src="docs/playlists.png" alt="Playlists" width="48%" />
</div>

---

### 📻 Native Last.fm Scrobbler
- **Audioscrobbler 2.0 API:** Cryptographically signed (`MD5` parameter hashing) scrobbling and real-time *Now Playing* status.
- **Web Authentication Flow:** One-click OAuth-like token handshake opening the browser for seamless authorization.
- **Audioscrobbler Compliance:** Follows official submission guidelines ($\ge \min(\text{duration} / 2, 240\text{s})$ on tracks $\ge 30\text{s}$).
- **Zero Audio Hiccup:** Threaded non-blocking HTTP dispatch without audio buffer underruns or GTK main loop freezes.
- **Bring-Your-Own Credentials:** Configure a Last.fm API key and shared secret in Settings; the repository does not embed credentials.
- **Secure Credential Storage:** Last.fm keys and sessions use Secret Service on the desktop and the encrypted Secret portal inside Flatpak. If neither is available, VinylPlayer falls back to its mode-0600 preferences file without blocking the interface.

To enable scrobbling, create an API account at [Last.fm](https://www.last.fm/api/account/create), then enter its API key and shared secret under **Settings → Last.fm**. Existing plaintext credentials are migrated out of `state.json` automatically when the desktop secret store is available.

<div align="center">
  <img src="docs/settings.png" alt="Settings & Library" width="48%" />
  <img src="docs/donate.png" alt="Support & Donation" width="48%" />
</div>

---

### 🐧 Native Linux Desktop Integration
- **D-Bus MPRIS v2:** Complete media key integration (Play/Pause, Next, Previous, Stop) with GNOME/KDE notification centers and status bars (Waybar, Polybar).
- **Desktop Notifications:** Native `notify-send` alerts when tracks are enqueued or playlists exported.
- **Drag & Drop:** Drop audio files, folders, or `.m3u`/`.m3u8` playlists directly onto the player window for instant playback.
- **Modern Theme:** Adaptive interface built on **Libadwaita** with native dark mode support.

---

## ⌨️ Keyboard & Mouse Shortcuts

| Key / Action | Action Description |
|:---|:---|
| <kbd>Space</kbd> / <kbd>k</kbd> | Toggle Play / Pause |
| <kbd>j</kbd> / <kbd>Left</kbd> | Seek backward 5 seconds |
| <kbd>Shift</kbd> + <kbd>Left</kbd> | Seek backward 10 seconds |
| <kbd>l</kbd> / <kbd>Right</kbd> | Seek forward 5 seconds |
| <kbd>Shift</kbd> + <kbd>Right</kbd> | Seek forward 10 seconds |
| <kbd>Page Down</kbd> / <kbd>n</kbd> | Next track |
| <kbd>Page Up</kbd> / <kbd>p</kbd> | Previous track |
| <kbd>Home</kbd> | Seek to beginning of track (0:00) |
| <kbd>m</kbd> | Mute / Unmute audio |
| <kbd>Alt</kbd> + <kbd>1</kbd> | Switch to Overview (Turntable) view |
| <kbd>Alt</kbd> + <kbd>2</kbd> | Switch to Tracks view |
| <kbd>Alt</kbd> + <kbd>3</kbd> | Switch to Albums collection view |
| <kbd>Alt</kbd> + <kbd>4</kbd> | Switch to Playlists view |
| <kbd>Alt</kbd> + <kbd>5</kbd> | Switch to Auto-DJ Booth view |
| <kbd>Alt</kbd> + <kbd>6</kbd> | Switch to Recently Added view |
| <kbd>Ctrl</kbd> + <kbd>j</kbd> | Toggle Playback Queue side panel |
| <kbd>Ctrl</kbd> + <kbd>e</kbd> | Toggle 10-Band EQ & ReplayGain rack |
| <kbd>Ctrl</kbd> + <kbd>f</kbd> | Focus Playback Queue search field |
| <kbd>Ctrl</kbd> + <kbd>o</kbd> | Open single audio track file dialog |
| <kbd>Ctrl</kbd> + <kbd>,</kbd> | Open Settings (Library, Themes, Last.fm, Language) |
| <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>d</kbd> | Open Support & Donation dialog |
| <kbd>Mouse Scroll</kbd> (Turntable / Transport) | Smooth volume control with floating circular HUD |

---

## 🛠️ Installation & Building

### Dependencies (Arch Linux / Manjaro)

```bash
sudo pacman -S gtk4 libadwaita gstreamer gst-plugins-base gst-plugins-good gst-plugin-pipewire cargo
```

*Optional dependencies:*
- `ffmpeg`: Enhanced metadata reading and tag extraction via `ffprobe`.
- `flac`: Fast embedded cover extraction for FLAC files via `metaflac`.

### Dependencies (Ubuntu / Debian)

```bash
sudo apt install libgtk-4-dev libadwaita-1-dev libgstreamer1.0-dev \
  libgstreamer-plugins-base1.0-dev gstreamer1.0-plugins-base \
  gstreamer1.0-plugins-good gstreamer1.0-pipewire cargo
```

### Dependencies (Fedora)

```bash
sudo dnf install gtk4-devel libadwaita-devel gstreamer1-devel \
  gstreamer1-plugins-base-devel gstreamer1-plugins-good \
  gstreamer1-plugin-pipewire cargo
```

---

### Building from Source

```bash
# Clone the repository
git clone https://github.com/dznass-cmd/VinylPlayer.git
cd VinylPlayer

# Run in development mode
cargo run

# Build optimized release binary
cargo build --release

# Install locally
install -Dm755 target/release/vinylplayer ~/.local/bin/vinylplayer
install -Dm644 vinylplayer.desktop ~/.local/share/applications/io.github.vinylplayer.desktop
install -Dm644 assets/vinylplayer.svg ~/.local/share/icons/hicolor/scalable/apps/io.github.vinylplayer.svg
install -Dm644 assets/vinylplayer.svg ~/.local/share/icons/hicolor/scalable/apps/vinylplayer.svg
install -Dm644 io.github.vinylplayer.metainfo.xml ~/.local/share/metainfo/io.github.vinylplayer.metainfo.xml
```

---

### Arch Linux Package (PKGBUILD)

The project includes an official PKGBUILD under `packaging/arch`:

```bash
cd packaging/arch
makepkg -si
```

### Flatpak Bundle

Each GitHub release includes a self-contained `VinylPlayer.flatpak` bundle:

```bash
flatpak install --user ./VinylPlayer.flatpak
flatpak run io.github.vinylplayer
```

---

## 🧪 Automated Testing

VinylPlayer features an extensive automated test suite covering Cairo rendering math, VU meter ballistics, tag decoding, M3U8 parsing, and atomic state persistence:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

GitHub Actions also runs the ignored GTK/media integration suite under Xvfb, records cold-start time and peak resident memory, and builds the Flatpak and Arch artifacts for version tags.

See [`CONTRIBUTING.md`](./CONTRIBUTING.md) for the development workflow and [`SECURITY.md`](./SECURITY.md) for responsible vulnerability reporting.

---

## 📜 Changelog

For a detailed changelog and technical release notes, see [`MODIFICACOES.md`](./MODIFICACOES.md).

---

## 📄 License

Distributed under the **GNU General Public License v3.0 or later (GPL-3.0-or-later)**. See [`LICENSE`](./LICENSE) for details.
