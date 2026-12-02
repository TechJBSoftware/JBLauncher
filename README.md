# JB Launcher

**A contextual command bar for your files.** Select a file in Windows Explorer, press `Alt+C`, and run the action you actually need — convert, compress, extract, hash, clean metadata — without opening another program.

[![Version](https://img.shields.io/badge/version-0.2.0-0ea5e9?style=flat-square)](RELEASE_NOTES.md)
[![License](https://img.shields.io/badge/license-MIT-green?style=flat-square)](LICENSE)
[![Tauri](https://img.shields.io/badge/Tauri_2-FFC131?style=flat-square&logo=tauri&logoColor=black)](https://tauri.app)
[![React](https://img.shields.io/badge/React_18-61DAFB?style=flat-square&logo=react&logoColor=black)](https://react.dev)
[![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![Platform](https://img.shields.io/badge/platform-Windows_10_%2F_11-0078D4?style=flat-square&logo=windows&logoColor=white)](#requirements)

<p align="center">
  <img src="screenshots/home.png" width="49%" alt="JB Launcher home view" />
  <img src="screenshots/image.png" width="49%" alt="Image Studio view" />
</p>

## What it is

File operations are usually scattered across a dozen utilities. JB Launcher centralises them in a single native application built around context: it reads the file you have selected in Explorer, detects its type, and offers only the actions that make sense for it.

It runs as a tray application with a global shortcut and a native window, so the workflow is one keystroke instead of opening a program, dragging a file and configuring a tool.

## Features

**Context-aware actions**

- Action matrix by file type: images, archives, video, audio, PDF, documents, executables and generic files
- Detects the current Explorer selection natively (Windows Shell / COM)
- Instant search across actions by name, description and id

**File operations**

| Operation | Details |
|---|---|
| SHA-256 | Streaming hash of large files, no full load into memory |
| Archives | Create and extract ZIP, extract 7Z |
| Images | Convert, compress and resize PNG / JPG / WEBP |
| Metadata | Remove EXIF data |
| Text and data | Format and minify JSON, word count, convert to UTF-8, clean file names |
| Inspection | File information and properties |

**Application**

- Persistent operation history (last 200 entries) with status, duration and output
- Global progress plus per-file progress, with cancellation of running operations
- Safe writes: unique output names, existing files are never overwritten
- Hardened CSP, streaming pipeline for large files
- Light and dark theme, Image Studio, category-based views
- Single-instance behaviour: launching again focuses the running instance

## Requirements

- Windows 10 or 11 (x64)
- [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) — preinstalled on Windows 11
- To build from source: Node.js 20+, Rust 1.90+ and the Tauri CLI
- Optional, for the C++ core: CMake 3.20+ and a C++20 compiler

## Install

Builds are distributed from the JB Software website: **[getjbsoftware.com/es/downloads](https://www.getjbsoftware.com/es/downloads)**

### Build from source

```bash
git clone https://github.com/TechJBSoftware/JBLauncher
cd JBLauncher

npm install
npm run tauri build
```

The installers are generated under `src-tauri/target/release/bundle`.

### Development

```bash
npm install
npm run tauri dev
```

This opens the application with hot reload for the React frontend, so interface changes appear immediately.

## Architecture

```mermaid
flowchart LR
    UI["React 18 + TypeScript<br/>Vite + Tailwind"] -->|invoke| CMD["Rust commands<br/>actions · context · history"]
    CMD --> PIPE["Operation pipeline<br/>streaming, cancellation"]
    PIPE --> OS["Filesystem · Windows Shell"]
    CMD --> DB[(Local history)]
```

The frontend never touches the filesystem directly: every operation is a command exposed by the Rust core, which owns the pipeline, the progress events and the history.

A standalone **C++20 core library** (`core/`) is being introduced as the long-term home for portable, high-performance file operations, starting with a typed `Result<T>` error model. It is not wired into the desktop pipeline yet.

```text
src/            React application (views, components, API bindings, types)
src-tauri/      Rust core — commands, detector, pipeline, platform integration
core/           C++20 core library (in progress) — CMake project
screenshots/    Product screenshots used in this README
```

## Roadmap

- [ ] Video and audio conversion (FFmpeg)
- [ ] PDF tools and OCR
- [ ] HEIC / AVIF support
- [ ] Batch processing queue with per-item cancellation
- [ ] Integrate the C++ core (`core/`) into the desktop pipeline
- [ ] Plugin system for custom actions
- [ ] Code-signed releases and automatic updates

See [RELEASE_NOTES.md](RELEASE_NOTES.md) for what shipped in v0.2.0.

## Contributing

```bash
git clone https://github.com/TechJBSoftware/JBLauncher
cd JBLauncher
git checkout -b feature/your-idea
npm install
npm run tauri dev
```

Open an issue describing the use case before starting a large change, and keep pull requests focused on a single feature.

## License

MIT — see [LICENSE](LICENSE). © 2026 JB Software.

---

**JB Launcher** · by [JB Software](https://getjbsoftware.com) · [Download](https://www.getjbsoftware.com/es/downloads)

## Español

**JB Launcher** es una barra de comandos contextual para archivos en Windows: seleccionas un archivo en el Explorador, pulsas `Alt+C` y ejecutas la acción adecuada sin abrir otro programa. Convierte, comprime y redimensiona imágenes, crea y extrae ZIP, extrae 7Z, calcula SHA-256, elimina metadatos EXIF, formatea JSON y limpia nombres de archivo. Construido con Tauri 2 (Rust) y React + TypeScript, con historial persistente, cancelación de operaciones y procesamiento en streaming para archivos grandes. Requiere Windows 10/11 y WebView2; descargas en [getjbsoftware.com/es/downloads](https://www.getjbsoftware.com/es/downloads).
