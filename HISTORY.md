# HISTORY.md – Erledigtes & Änderungen

## 2026-12-10
- Rust-Workspace mit 4 Crates angelegt: `browser-core`, `framer`, `address-bar`, `app`.
- `browser-core`: `BrowserModule`-Trait (run mit mpsc rx/tx) + `BrowserMessage`-Enum als zentrale Schnittstelle.
- `framer`: Virtual DOM (`VNode`/`VElement`/`VText`) + HTML-Parser via html5ever/markup5ever_rcdom, Debug-Rendering als Textbaum.
- `address-bar`: `fetch_url()` lädt HTTP(S)-Inhalte via reqwest.
- `app`: iced-GUI mit Adressleiste, Statuszeile, Inhaltsanzeige.
- Toolchain-Problem gelöst: Wechsel von MSVC auf GNU (MSYS2/gcc), Projekt baut fehlerfrei.
- Code-Fix: `mut` aus Trait-Signatur in `browser-core/src/module.rs` entfernt.
- Framer und AddressBar als echte `BrowserModule` implementiert und in der App über Channels verdrahtet; VDOM wird in der GUI angezeigt.
- `MEMORY.md`, `HISTORY.md`, `TODO.md` angelegt.
- Git-Repository initialisiert, erster Commit.
- Fenstermanager **dough** als eigenes Crate: Fenster mit Anfasser (oben/links), Drag per Maus, Andocken an erlaubten Kanten (Parameter bei CreateWindow). Adressleiste läuft in einem dough-Fenster.
- History-Manager als eigenes Crate in einem zweiten dough-Fenster: alle geladenen Seiten (neueste zuerst), Klick lädt die Seite erneut.
- Ansicht-Modul (Umrisse/Baum/Graph/Webseite + Inhalts-Haken) und Tag-Filter-Modul (thematische Tag-Gruppen, 4 Haken pro Tag/Gruppe je Ansicht) als dough-Fenster; Fenster-Menü mit Modul-Switches; Klick auf dough-Fenster bringt es in den Vordergrund.
- Menü als eigenes Modul (menue) mit Overlay-Panel + Schatten; alle Module (inkl. Adressleiste/History) im Fenster-Menü; runder Close-Button; Anfasser auf voller Fensterhöhe; colorpicker-Modul (Farbrad + Helligkeits-Slider als Modal) mit dynamischer Primärfarbe im Theme.
- store-Modul: Persistenz in block-webbrowser.json (Fensterzustände, History, generische Settings); Wiederherstellung beim Start; Einstellungen um Hintergrund- und Textfarbe erweitert (Colorpicker mit Zielwahl); Menü als Leiste; H/S/L-Slider statt Farbrad.
