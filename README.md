# Block Webbrowser

Ein experimenteller Webbrowser, gebaut in **Rust** – unabhängig von Chrome/Chromium, Firefox/Gecko oder Safari.

## Vision

Die meisten Browser basieren auf wenigen Engines. Dieses Projekt erforscht, wie ein eigener Browser von Grund auf aussehen kann – modular, erweiterbar und mit Fokus auf Webentwickler-Features.

## Architektur

Das Projekt ist als **Rust Workspace** mit stark modularisierter Struktur aufgebaut. Jedes Feature ist ein eigenes Crate unter `crates/` und kommuniziert über eine gemeinsame Schnittstelle (`BrowserModule`-Trait + `BrowserMessage`-Enum via tokio mpsc-Channels).

```
crates/
├── browser-core/    # Zentrale Schnittstellen (BrowserModule, BrowserMessage, WindowState, Persist)
├── app/             # iced-GUI, Hauptanwendung
├── framer/          # ObjectDOM (virtuelles DOM) + HTML-Parser (html5ever)
├── address-bar/     # Adressleiste, lädt HTTP(S)-Inhalte (reqwest)
├── dough/           # Fenstermanager (floating Fenster, Drag, Docking, Z-Order)
├── history/         # Browserverlauf als dough-Fenster
├── ansicht/         # Ansichts-Modus (Umrisse/Baum/Graph/Webseite)
├── tagfilter/       # Tag-Filter (thematische HTML-Tag-Gruppen pro Ansicht)
├── menue/           # Menüleiste oben mit Fenster- und Ansicht-Menü
├── colorpicker/     # HSL-Farbwähler als Modal
└── store/           # Persistenz in block-webbrowser.json
```

## Module im Überblick

| Modul | Beschreibung |
|-------|-------------|
| **Framer** | Rendert DOM als ObjectDOM (jedes Element = Objekt mit ID, Typ, Kindern) |
| **Adressleiste** | Eingabefeld für URLs, lädt Inhalte und übergibt sie an den Framer |
| **dough** | Fenstermanager: floating Fenster mit Anfasser, Drag, Docking an Rändern, Resize |
| **Ansicht** | Umschaltung: Umrisse, Baum, Graph, Webseite + "Inhalte anzeigen"-Toggle |
| **Tag-Filter** | Auswahl sichtbarer HTML-Tags gruppiert nach Thema, mit 4 Haken pro Tag |
| **Menü** | Menüleiste oben mit Fenster-Switches und Ansicht-Einstellungen |
| **Colorpicker** | HSL-Slider zur Auswahl von Primär-/Hintergrund-/Textfarbe |
| **store** | Persistenz: Fensterzustände, History, Settings in `block-webbrowser.json` |

## Tech-Stack

- **Sprache:** Rust (stable, GNU-Toolchain via MSYS2)
- **GUI:** [iced](https://iced.rs) 0.13
- **HTML-Parser:** html5ever / markup5ever_rcdom
- **HTTP:** reqwest
- **Async:** tokio (full)
- **Serialisierung:** serde / serde_json

## Build & Start

```bash
# MSYS2/gcc muss im PATH sein
export PATH="/c/msys64/ucrt64/bin:$PATH"

cd "Block webbrowser"
cargo build
cargo run -p app
```

## Projekt-Dokumentation

- `AGENTS.md` – Projektanweisungen & Modul-Spezifikationen
- `MEMORY.md` – Architektur-Entscheidungen & Toolchain-Notizen
- `HISTORY.md` – Erledigte Arbeiten & Änderungen
- `TODO.md` – Offene Aufgaben (kurz-/mittel-/langfristig)
