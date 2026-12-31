# WinFile (Windows-style File Manager)

English | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Français](README.fr.md) | [Deutsch](README.de.md) | [Italiano](README.it.md) | [Español](README.es.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

A file manager for macOS, Linux, and Windows designed to feel and work like Windows File Explorer. The backend uses Rust + Tauri 2 with a platform abstraction layer. Packages for all three platforms are built in GitHub Actions.

## Features

### Windows, tabs & panes
- Multiple tabs, multiple windows, session restore (tabs, paths, window bounds)
- Tab context menu: duplicate, refresh, close current / others / left / right / all
- "All tabs" dropdown (`Ctrl+Shift+A` / `Cmd+Shift+A`) for quick switching
- Dual-pane mode with independent navigation, resizable splitter, and drag-to-move between panes
- New window, full screen, window state memory

### Navigation & sidebar
- Windows-style breadcrumb address bar with sibling/subfolder dropdowns
- `Ctrl+L` / `Alt+D` to edit the full path; supports `~`, relative paths, and path completion
- Back / forward / up / refresh (`F5`) with history
- Quick access: Home, Desktop, Documents, Downloads, Pictures, Videos, Music, Applications, Shared, Trash; pin custom folders
- "Shared" virtual view: lists folders shared via macOS File Sharing (`sharing -l`)
- "Locations" section: iCloud Drive, OneDrive / Google Drive / Dropbox folders discovered automatically, and Network Locations (`/Volumes`)
- Lazy-loaded folder tree; disks/volumes with capacity bars and eject support

### File listing
- Details view (column visibility, adaptive/resizable widths, click-to-sort)
- Icon view (small / medium / large / extra large)
- Sort by name / modified / created / type / size, ascending/descending, natural sort, folders first, per-folder memory
- Attribute filters: name regex, file extensions, file kind, modified/created date (today, 7 days, 30 days, year, specific year+month, custom range), size range
- Instant filter and recursive search (cancellable, shows parent location)
- Show/hide hidden files (visually dimmed when shown), show/hide extensions
- Thumbnails for images / videos / PDF via `qlmanage` with cache
- Virtual scrolling for large folders; status bar items, selection count/size, volume info
- Live directory watcher supporting multiple watched folders/panes simultaneously

### File operations
- New folder, new text document, inline rename, batch rename (prefix/suffix/extension/number/template/regex replace)
- Copy, cut, paste, copy path, copy as multiple formats, copy/move to, send to, create symlink
- Conflict handling: replace / skip / keep both (auto rename), apply to all
- Background transfer queue with progress, speed, pause/resume/cancel
- Move to Trash, permanent delete, Trash browser with restore/purge/empty
- Undo/redo and operation history panel (recording can be disabled in Settings)
- Duplicate finder (size grouping + SHA-256 content hash)
- Properties: size, disk usage, item count, Finder tags & comments, modified time, SHA-256 / SHA-1 / MD5
- System clipboard file interoperability via native `NSPasteboard`
- Toggle hidden / read-only attributes

### Archives
- ZIP / TAR / TAR.GZ / TGZ / GZ / 7Z / RAR / split volumes (`.001`)
- Browse entries (size, compressed size, modified time, encryption badge)
- Extract all / selected / to a chosen folder
- Encrypted archives: ZIP (AES-256) and 7z / rar password prompt with verification and retry on wrong password
- Compress to ZIP / 7Z with password, split size, and custom name
- Add/remove files in-place for ZIP (unencrypted only)
- 7z / rar / split support requires `7zz` (7-Zip CLI) installed on the machine

### Preview & Quick Look
- Right-side preview pane: image zoom/rotate, text/code, Markdown (sanitized with DOMPurify), PDF, audio/video
- `Space` opens system Quick Look

### Tools & remote connections
- Disk space analysis: choose a folder or disk, scan on demand, expand subfolders step by step, and inspect large files, empty folders and folder usage; deleting updates the current results without rescanning
- Junk cleanup: scan temporary files, app caches, logs and crash reports; optionally include junk files in Desktop, Documents and Downloads (off by default); expand folders to select individual files/folders; move to Trash or delete permanently; cleanup updates results locally without rescanning
- Cleanup whitelist: manually add folders/files to ignore; supports `~` (home folder) and wildcards `*` (one folder level), `**` (multiple levels) and `?` (single character)
- Remote connections: SFTP / FTP / FTPS / SMB / Rsync with optional SOCKS5/HTTP proxy; saved passwords are stored in the system keychain and only loaded when a remote connection is actually used; connections are established only for open remote tabs and released after all related tabs are closed

### Appearance, language & shortcuts
- Light / dark / follow system, custom accent color
- UI font and font size (small / normal / large / extra large), density (normal / compact)
- Toolbar style: modern command bar / Win10 Ribbon
- Language: Follow System (default) / 简体中文 / 繁體中文 / English / Français / Deutsch / Italiano / Español / 日本語 / 한국어, applied instantly
- Keymap presets: Windows (Ctrl) / macOS (Cmd)
- Shortcut reference and custom shortcuts (conflict detection, reset per item / all)
- Thin scrollbars

### System integration
- System tray (monochrome template icon) and global hotkey `Cmd+Shift+F` to show/hide the window
- Native macOS menu bar (App, File, Edit, View, Window, Help), rebuilt on language change, including the system Services submenu
- Drag files out to Finder / other apps via native `NSDraggingSession`; drag in from Finder and drop between windows
- Full Disk Access detection and guidance; restart app helper
- Auto-update via `tauri-plugin-updater` + `tauri-plugin-process`

## Known limitations

- macOS (`.dmg` / `.app`), Linux (`.deb` / `.rpm` / AppImage) and Windows (NSIS `.exe` installer) packages are built in GitHub Actions.
- Viewing/extracting/creating 7z, rar, and split archives requires `7zz`; RAR is read/extract-only; in-place ZIP editing rejects encrypted archives.
- Native drag-out and cross-window drops rely on macOS `NSDraggingSession`; drops into another window of this app currently copy.
- The app menu includes the system Services submenu, but the app itself is not registered as a Finder context-menu service provider.
- Translation is applied at runtime to the UI; a few backend error messages or dynamically composed strings may remain in Chinese.
- Trash is backed by the app's own journal (`~/Library/Application Support/win-file-manager/trash-journal.json`) and does not list items deleted by Finder.
- The app is not sandboxed; Full Disk Access may be required for protected folders such as Desktop, Documents, and Downloads.
- The app is ad-hoc signed; macOS may ask you to re-grant Full Disk Access after reinstalling.

## Auto-update notes

`tauri-plugin-updater` + `tauri-plugin-process` are integrated:

- Silent update check on launch; prompts when a new version is available (later / ignore version / update now)
- About WinFile → Software Update supports manual checks, download progress, install, and restart

Release & update pipeline:

- Update endpoint: `https://github.com/qq476605474/win-file-manager/releases/latest/download/latest.json`
- A dedicated signing key pair is configured: the public key is stored in `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`); the private key is kept locally at `internal/win-file-manager.key` (not committed) and stored as the repository secret `TAURI_SIGNING_PRIVATE_KEY`
- On `v*` tag pushes, GitHub Actions builds with `--config src-tauri/tauri.updater.conf.json`, generating updater artifacts, `.sig` signatures and `latest.json`, then uploads them to the Release
- To publish a new version: bump `version` in `package.json` / `src-tauri/tauri.conf.json`, commit, and push a new `vX.Y.Z` tag; installed older versions will discover the update via the updater endpoint

## Tech stack

- **Shell / backend**: Tauri 2 + Rust (`notify`, `sysinfo`, `walkdir`, `zip` / `tar` / `flate2`)
- **Frontend**: Vue 3 + TypeScript + Vite + Pinia
- **UI**: Naive UI + `@vicons/fluent` icons
- **Tests**: Rust unit tests + Vitest

## Development & build

```bash
npm install
npm run desktop:dev        # start Tauri + Vite dev mode
npm run desktop:build      # build macOS .app / .dmg
npm test                   # frontend Vitest
npm run build              # frontend type check + build
cd src-tauri && cargo test # Rust unit tests
```

Opening `http://localhost:1420` in a browser during development enables the UI preview mock (`src/services/mockTauri.ts`, dynamically loaded in dev only and excluded from production builds).

## Project layout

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
  disk_usage.rs            disk space analysis
  cleaner.rs               junk scanning, cleanup rules and whitelist
  remote.rs                SFTP/FTP/FTPS/SMB/Rsync connections and transfers
  compare.rs               folder and text comparison
  menu.rs                  native menu bar and localization
  commands.rs              Tauri commands
  lib.rs / state.rs        app setup, tray, global hotkey, shared state
tests/                     Vitest unit tests
```

## Author

- Author: qq476605474
- GitHub: <https://github.com/qq476605474>
- Bilibili: <https://space.bilibili.com/29222259>