# MEMORY.md – Erinnerungen & Entscheidungen

## Toolchain (2026-12-10)
- **GNU statt MSVC**: Visual Studio wurde als zu groß empfunden. Stattdessen MSYS2 (via winget) + `mingw-w64-ucrt-x86_64-gcc` installiert.
- Rust-Default auf `stable-x86_64-pc-windows-gnu` umgestellt (`rustup default stable-x86_64-pc-windows-gnu`).
- **Build-Befehl** (immer so, gcc muss im PATH sein):
  ```bash
  export PATH="/c/msys64/ucrt64/bin:$PATH"
  cd "/c/Users/alfa/Desktop/eigen/Block webbrowser" && cargo build
  ```

## Architektur-Entscheidungen
- **Modulare Struktur**: Jedes Feature ist ein eigenes Crate unter `crates/` und implementiert das `BrowserModule`-Trait aus `browser-core`.
- **Kommunikation**: Module laufen in eigenen tokio-Tasks und tauschen `BrowserMessage`-Enums über `tokio::sync::mpsc`-Channels aus (kein HTTP, schneller).
- **Framer arbeitet mit ObjectDOM** (früher "virtuelles DOM"): HTML wird via html5ever in ein `ObjectDocument` geparst. Jedes Element ist ein Objekt mit einmaliger ID, `ElementKind` (head, body, title, div, p, header, footer, main, nav, generic) und Kindern. Anzeige als Baum (├── └──) in der GUI.
- **GUI**: iced 0.13; externe Modul-Antworten gelangen über `Task::stream` (tokio-stream ReceiverStream) in die App.
- **dough (Fenstermanager)**: eigenes Crate, verwaltet Fenster-Zustand (`WindowState`: Position, angedockte Kante, erlaubte Kanten, Anfasser-Seite). Drag/Dock läuft in der App: Cursor-Tracking per `event::listen_with`, Andocken bei Loslassen nahe einer erlaubten Kante (30 px Snap).
