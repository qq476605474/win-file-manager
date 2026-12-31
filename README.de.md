# WinFile (Dateimanager im Windows-Stil)

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Français](README.fr.md) | Deutsch | [Italiano](README.it.md) | [Español](README.es.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

Ein Dateimanager für macOS, Linux und Windows, der sich wie der Windows-Datei-Explorer anfühlt und arbeitet. Das Backend verwendet Rust + Tauri 2 mit einer Plattform-Abstraktionsschicht. Pakete für alle drei Plattformen werden in GitHub Actions gebaut.

## Funktionen

### Fenster, Tabs & Bereiche
- Mehrere Tabs, mehrere Fenster, Sitzungswiederherstellung (Tabs, Pfade, Fensterpositionen und -größen)
- Tab-Kontextmenü: duplizieren, aktualisieren, aktuellen / andere / linke / rechte / alle schließen
- „Alle Tabs“-Dropdown (`Ctrl+Shift+A` / `Cmd+Shift+A`) zum schnellen Wechseln
- Dual-Pane-Modus mit unabhängiger Navigation, größenveränderbarem Trenner und Drag-and-Drop zum Verschieben zwischen den Bereichen
- Neues Fenster, Vollbild, Fensterzustand wird gespeichert

### Navigation & Seitenleiste
- Adressleiste mit Breadcrumbs im Windows-Stil mit Dropdowns für Geschwister-/Unterordner
- `Ctrl+L` / `Alt+D` zum Bearbeiten des vollständigen Pfads; unterstützt `~`, relative Pfade und Pfadvervollständigung
- Zurück / Vorwärts / Übergeordneter Ordner / Aktualisieren (`F5`) mit Verlauf
- Schnellzugriff: Home, Schreibtisch, Dokumente, Downloads, Bilder, Videos, Musik, Programme, Freigaben, Papierkorb; eigene Ordner anheften
- „Freigaben“-Ansicht (virtuell): listet Ordner auf, die über die macOS-Dateifreigabe (`sharing -l`) freigegeben sind
- „Orte“-Bereich: iCloud Drive, automatisch erkannte OneDrive-/Google-Drive-/Dropbox-Ordner und Netzwerkorte (`/Volumes`)
- Lazy-Loading-Ordnerbaum; Datenträger/Volumes mit Kapazitätsbalken und Auswerfen-Unterstützung

### Dateiliste
- Detailansicht (Spaltensichtbarkeit, adaptive/größenänderbare Spaltenbreiten, Klick zum Sortieren)
- Symbolansicht (klein / mittel / groß / sehr groß)
- Sortierung nach Name / Geändert / Erstellt / Typ / Größe, auf- und absteigend, natürliche Sortierung, Ordner zuerst, Erinnerung pro Ordner
- Attributfilter: Namens-Regex, Dateiendungen, Dateiart, Änderungs-/Erstellungsdatum (heute, 7 Tage, 30 Tage, Jahr, bestimmtes Jahr+Monat, benutzerdefinierter Zeitraum), Größenbereich
- Sofortfilter und rekursive Suche (abbrechbar, zeigt den übergeordneten Ort an)
- Ausblenden/Einblenden versteckter Dateien (wenn sichtbar, optisch abgedimmt), Ausblenden/Einblenden von Dateiendungen
- Miniaturansichten für Bilder / Videos / PDF über `qlmanage` mit Cache
- Virtuelles Scrollen für große Ordner; Statusleisten-Einträge, Anzahl/Größe der Auswahl, Volume-Informationen
- Live-Verzeichnisüberwachung mit Unterstützung für mehrere gleichzeitig überwachte Ordner/Bereiche

### Dateioperationen
- Neuer Ordner, neues Textdokument, direktes Umbenennen, Batch-Umbenennen (Präfix/Suffix/Endung/Nummer/Vorlage/Regex-Ersetzung)
- Kopieren, Ausschneiden, Einfügen, Pfad kopieren, in mehrere Formate kopieren, Kopieren/Verschieben nach, Senden an, symbolischen Link erstellen
- Konfliktbehandlung: Ersetzen / Überspringen / Beide behalten (automatisches Umbenennen), auf alle anwenden
- Hintergrund-Übertragungswarteschlange mit Fortschritt, Geschwindigkeit, Pausieren/Fortsetzen/Abbrechen
- In den Papierkorb verschieben, endgültig löschen, Papierkorb-Browser mit Wiederherstellen/Bereinigen/Leeren
- Rückgängig/Wiederholen und Betriebsverlaufs-Bereich (Aufzeichnung kann in den Einstellungen deaktiviert werden)
- Duplikatfinder (Größen-Gruppierung + SHA-256-Inhalts-Hash)
- Eigenschaften: Größe, Speicherbelegung, Elementanzahl, Finder-Tags & Kommentare, Änderungszeit, SHA-256 / SHA-1 / MD5
- Interoperabilität mit der System-Zwischenablage über natives `NSPasteboard`
- Schalter für versteckte / schreibgeschützte Attribute

### Archive
- ZIP / TAR / TAR.GZ / TGZ / GZ / 7Z / RAR / Split-Volumes (`.001`)
- Einträge durchsuchen (Größe, komprimierte Größe, Änderungszeit, Verschlüsselungs-Badge)
- Alles / Auswahl / in einen gewählten Ordner entpacken
- Verschlüsselte Archive: Passwortabfrage für ZIP (AES-256) und 7z / rar mit Prüfung und erneutem Versuch bei falschem Passwort
- Als ZIP / 7Z komprimieren mit Passwort, Split-Größe und eigenem Namen
- Dateien für ZIP direkt hinzufügen/entfernen (nur unverschlüsselt)
- 7z-/rar-/Split-Unterstützung erfordert auf dem Rechner installiertes `7zz` (7-Zip-CLI)

### Vorschau & Quick Look
- Vorschaubereich rechts: Bild-Zoom/Rotation, Text/Code, Markdown (mit DOMPurify bereinigt), PDF, Audio/Video
- `Leertaste` öffnet die systemeigene Quick Look

### Werkzeuge & Remote-Verbindungen
- Speicherplatzanalyse: Ordner oder Laufwerk auswählen und bei Bedarf scannen, Unterordner schrittweise aufklappen sowie große Dateien, leere Ordner und Ordnergrößen prüfen; nach dem Löschen werden die aktuellen Ergebnisse ohne erneuten Scan aktualisiert
- Speicherbereinigung: scannt temporäre Dateien, App-Caches, Protokolle und Absturzberichte; optional werden Junk-Dateien in Desktop, Dokumente und Downloads einbezogen (standardmäßig deaktiviert); Ordner lassen sich zum gezielten Auswählen einzelner Dateien/Ordner aufklappen; Verschieben in den Papierkorb oder endgültiges Löschen; Ergebnisse werden nach der Bereinigung ohne erneuten Scan lokal aktualisiert
- Bereinigungs-Whitelist: Ordner/Dateien manuell zum Ignorieren hinzufügen; unterstützt `~` (Benutzerordner) sowie die Platzhalter `*` (eine Ordnerebene), `**` (mehrere Ebenen) und `?` (ein einzelnes Zeichen)
- Remote-Verbindungen: SFTP / FTP / FTPS / SMB / Rsync mit optionalem SOCKS5/HTTP-Proxy; gespeicherte Passwörter liegen im Systemschlüsselbund und werden nur geladen, wenn eine Remote-Verbindung tatsächlich verwendet wird; Verbindungen werden nur für geöffnete Remote-Tabs aufgebaut und freigegeben, sobald alle zugehörigen Tabs geschlossen sind

### Darstellung, Sprache & Tastenkürzel
- Hell / Dunkel / Systemeinstellung folgen, benutzerdefinierte Akzentfarbe
- UI-Schriftart und Schriftgröße (klein / normal / groß / sehr groß), Dichte (normal / kompakt)
- Toolbar-Stil: moderne Befehlsleiste / Windows-10-Ribbon
- Sprache: System folgen (Standard) / 简体中文 / 繁體中文 / English / Français / Deutsch / Italiano / Español / 日本語 / 한국어, sofort angewendet
- Tastaturbelegungs-Presets: Windows (Ctrl) / macOS (Cmd)
- Tastenkürzel-Übersicht und benutzerdefinierte Kürzel (Konflikterkennung, Zurücksetzen pro Eintrag / alle)
- Dünne Scrollbars

### Systemintegration
- Systemleiste (monochromes Template-Symbol) und globales Tastenkürzel `Cmd+Shift+F` zum Ein-/Ausblenden des Fensters
- Native macOS-Menüleiste (App, Datei, Bearbeiten, Anzeigen, Fenster, Hilfe), wird bei Sprachwechsel neu aufgebaut, einschließlich des System-Untermenüs „Dienste“
- Dateien per nativem `NSDraggingSession` aus Finder / anderen Apps herausziehen; aus Finder hineinziehen und zwischen Fenstern ablegen
- Erkennung und Anleitung für Vollzugriff auf die Festplatte; App neu starten
- Automatische Updates über `tauri-plugin-updater` + `tauri-plugin-process`

## Bekannte Einschränkungen

- macOS (`.dmg` / `.app`), Linux (`.deb` / `.rpm` / AppImage) und Windows (NSIS-`.exe`-Installer) werden in GitHub Actions gebaut.
- Anzeigen/Entpacken/Erstellen von 7z-, rar- und Split-Archiven erfordert `7zz`; RAR ist nur zum Lesen/Entpacken geeignet; direktes Bearbeiten von ZIP lehnt verschlüsselte Archive ab.
- Natives Herausziehen und Ablegen zwischen Fenstern basiert auf macOS `NSDraggingSession`; das Ablegen in einem anderen Fenster dieser App kopiert derzeit.
- Das App-Menü enthält das System-Untermenü Dienste, die App selbst ist jedoch nicht als Anbieter von Finder-Kontextmenü-Diensten registriert.
- Übersetzungen werden zur Laufzeit auf die UI angewendet; einige wenige Backend-Fehlermeldungen oder dynamisch zusammengesetzte Zeichenketten können auf Chinesisch bleiben.
- Der Papierkorb basiert auf einem eigenen Journal der App (`~/Library/Application Support/win-file-manager/trash-journal.json`) und listet keine mit Finder gelöschten Elemente auf.
- Die App ist nicht sandboxed; für geschützte Ordner wie Schreibtisch, Dokumente und Downloads kann Vollzugriff auf die Festplatte erforderlich sein.
- Die App ist ad-hoc-signiert; macOS kann nach einer Neuinstallation erneut zur Erteilung des Vollzugriffs auf die Festplatte auffordern.

## Hinweise zu automatischen Updates

`tauri-plugin-updater` + `tauri-plugin-process` sind integriert:

- Stille Update-Prüfung beim Start; bei neuer Version wird ein Hinweis angezeigt (später / Version ignorieren / jetzt aktualisieren)
- Über WinFile → Softwareaktualisierung werden manuelle Prüfung, Downloadfortschritt, Installation und Neustart unterstützt

Release- und Update-Pipeline:

- Update-Endpunkt: `https://github.com/qq476605474/win-file-manager/releases/latest/download/latest.json`
- Ein dediziertes Signatur-Schlüsselpaar ist konfiguriert: Der öffentliche Schlüssel ist in `src-tauri/tauri.conf.json` gespeichert (`plugins.updater.pubkey`); der private Schlüssel wird lokal unter `internal/win-file-manager.key` aufbewahrt (nicht committet) und als Repository-Secret `TAURI_SIGNING_PRIVATE_KEY` hinterlegt
- Bei Pushes von `v*`-Tags baut GitHub Actions mit `--config src-tauri/tauri.updater.conf.json`, erzeugt Updater-Artefakte, `.sig`-Signaturen und `latest.json` und lädt sie in das Release hoch
- Neue Version veröffentlichen: `version` in `package.json` / `src-tauri/tauri.conf.json` erhöhen, committen und ein neues `vX.Y.Z`-Tag pushen; installierte ältere Versionen finden das Update über den Updater-Endpunkt

## Technologie-Stack

- **Shell / Backend**: Tauri 2 + Rust (`notify`, `sysinfo`, `walkdir`, `zip` / `tar` / `flate2`)
- **Frontend**: Vue 3 + TypeScript + Vite + Pinia
- **UI**: Naive UI + `@vicons/fluent`-Icons
- **Tests**: Rust-Unit-Tests + Vitest

## Entwicklung & Build

```bash
npm install
npm run desktop:dev        # start Tauri + Vite dev mode
npm run desktop:build      # build macOS .app / .dmg
npm test                   # frontend Vitest
npm run build              # frontend type check + build
cd src-tauri && cargo test # Rust unit tests
```

Wenn während der Entwicklung `http://localhost:1420` im Browser geöffnet wird, wird der UI-Vorschau-Mock aktiviert (`src/services/mockTauri.ts`, nur im Dev-Modus dynamisch geladen und von Produktions-Builds ausgeschlossen).

## Projektstruktur

```
src/                       Vue 3 frontend
  components/              UI components
  stores/                  Pinia stores (settings / fs / transfer / ui / pane)
  services/                Tauri invoke wrappers, feedback, dev mock
  utils/                   sorting, formatting, paths, fonts, shortcuts, i18n, batch rename
  styles/main.css          theme variables and layout styles
src-tauri/src/             Rust backend
  fs_util.rs               directory listing, breadcrumbs, validation, file properties
  platform.rs              platform abstraction (macOS + Windows/Linux stubs)
  transfer.rs              copy/move, conflict policy, progress, pause/cancel
  archive.rs               archive browsing, extraction, compression, encryption, ZIP editing
  tools.rs                 hashes, duplicates, hidden/read-only, Finder tags/comments, times
  trash.rs                 Trash journal and restore
  history.rs               undo / redo / operation history
  search.rs                recursive search
  disk_usage.rs            Speicherplatzanalyse
  cleaner.rs               Junk-Scan, Bereinigungsregeln und Whitelist
  remote.rs                SFTP/FTP/FTPS/SMB/Rsync-Verbindungen und -Übertragungen
  compare.rs               Ordner- und Textvergleich
  menu.rs                  native menu bar and localization
  commands.rs              Tauri commands
  lib.rs / state.rs        app setup, tray, global hotkey, shared state
tests/                     Vitest unit tests
```

## Autor

- Autor: qq476605474
- GitHub: <https://github.com/qq476605474>
- Bilibili: <https://space.bilibili.com/29222259>