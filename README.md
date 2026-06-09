# Henkan 変換

**osu!mania ↔ Etterna / StepMania beatmap converter.**

Drag, drop, convert. Clean, fast, cross-platform.

## Features

- **osu!mania (.osu) → Etterna (.sm)** — Full conversion including timing, holds, SV, metadata
- **Etterna (.sm) → osu!mania (.osu)** — Round-trip conversion
- **Metadata mapping** — Title, artist, creator, difficulty, preview point
- **BPM changes** — Multiple tempo changes fully supported
- **Hold/Long notes** — Accurate start/end translation
- **SV (Scroll Velocity)** — Green line conversion
- **Background references** — Preserved across formats
- **Modern UI** — Smooth animations, dark theme, drag-and-drop

## Prerequisites

- **Rust** 1.78+ (`rustup install stable`)
- **Node.js** 20+ (includes `npm`)
- **Platform dependencies**:
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`)
  - **Windows**: [Microsoft Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
  - **Linux**: WebKit2GTK, libsoup, etc. (see Tauri docs)

## Development

```bash
# Clone and install
git clone https://github.com/YOUR_USER/henkan.git
cd henkan
npm install

# Run in dev mode (hot-reload)
npm run tauri dev

# Build for production
npm run tauri build
```

## Project Structure

```
henkan/
├── src/                    # Frontend (React + TypeScript + Vite)
│   ├── components/         # UI components
│   ├── stores/             # Zustand state
│   └── types/              # TypeScript types
├── src-tauri/              # Backend (Rust)
│   ├── src/
│   │   ├── parsers/        # .osu / .sm parsers
│   │   ├── converters/     # Format converters
│   │   └── models/         # Shared data models
│   ├── Cargo.toml
│   └── tauri.conf.json
├── .github/workflows/      # CI/CD
└── package.json
```

## Release

Tag a commit to trigger the release pipeline:

```bash
git tag v0.1.0
git push origin v0.1.0
```

This builds and uploads:
- **Windows** — `.msi`
- **macOS** — `.dmg` (Apple Silicon)
- **Linux** — `.AppImage`

---

Built with [Tauri](https://tauri.app) + [React](https://react.dev) + [Rust](https://rust-lang.org).
