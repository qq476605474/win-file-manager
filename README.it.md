# WinFile (Gestore di file in stile Windows)

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Français](README.fr.md) | [Deutsch](README.de.md) | Italiano | [Español](README.es.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

Un gestore di file per macOS, Linux e Windows, con un aspetto e un funzionamento simili a Esplora file di Windows. Il backend utilizza Rust + Tauri 2, con un livello di astrazione della piattaforma. I pacchetti per le tre piattaforme vengono compilati in GitHub Actions.

## Funzionalità

### Finestre, schede e riquadri
- Più schede, più finestre, ripristino della sessione (schede, percorsi, posizione e dimensioni della finestra)
- Menu contestuale delle schede: duplica, aggiorna, chiudi la scheda corrente / le altre / quelle a sinistra / a destra / tutte
- Elenco a discesa "Tutte le schede" (`Ctrl+Shift+A` / `Cmd+Shift+A`) per passare rapidamente tra le schede
- Modalità a doppio riquadro con navigazione indipendente, separatore ridimensionabile e spostamento tramite trascinamento tra i riquadri
- Nuova finestra, schermo intero, memorizzazione dello stato della finestra

### Navigazione e barra laterale
- Barra degli indirizzi a breadcrumb in stile Windows, con menu a discesa per cartelle sorelle/sottocartelle
- `Ctrl+L` / `Alt+D` per modificare il percorso completo; supporta `~`, percorsi relativi e completamento del percorso
- Indietro / avanti / su / aggiorna (`F5`) con cronologia
- Accesso rapido: Home, Desktop, Documenti, Download, Immagini, Video, Musica, Applicazioni, Condivisi, Cestino; aggiunta ai preferiti di cartelle personalizzate
- Vista virtuale "Condivisi": elenca le cartelle condivise tramite la condivisione file di macOS (`sharing -l`)
- Sezione "Posizioni": iCloud Drive, cartelle OneDrive / Google Drive / Dropbox rilevate automaticamente e posizioni di rete (`/Volumes`)
- Albero delle cartelle caricato in modo differito; dischi/volumi con barre di capacità e supporto all'espulsione

### Elenco dei file
- Vista Dettagli (visibilità delle colonne, larghezze adattive/ridimensionabili, ordinamento con un clic)
- Vista Icone (piccole / medie / grandi / molto grandi)
- Ordinamento per nome / data di modifica / data di creazione / tipo / dimensione, crescente/decrescente, ordinamento naturale, cartelle prima, memorizzazione per cartella
- Filtri per attributi: regex sul nome, estensioni dei file, tipo di file, data di modifica/creazione (oggi, 7 giorni, 30 giorni, anno, anno+mese specifici, intervallo personalizzato), intervallo di dimensioni
- Filtro istantaneo e ricerca ricorsiva (annullabile, mostra la posizione superiore)
- Mostra/nascondi file nascosti (attenuati quando mostrati), mostra/nascondi estensioni
- Anteprime per immagini / video / PDF tramite `qlmanage` con cache
- Scorrimento virtuale per cartelle grandi; barra di stato con numero di elementi, numero/dimensione selezionati, informazioni sul volume
- Monitoraggio in tempo reale delle directory, con supporto a più cartelle/riquadri contemporaneamente

### Operazioni sui file
- Nuova cartella, nuovo documento di testo, rinomina in linea, rinomina in blocco (prefisso/suffisso/estensione/numero/modello/sostituzione con regex)
- Copia, taglia, incolla, copia percorso, copia in più formati, copia/sposta in, invia a, crea collegamento simbolico
- Gestione dei conflitti: sostituisci / salta / mantieni entrambi (rinomina automatica), applica a tutti
- Coda di trasferimento in background con avanzamento, velocità, pausa/ripresa/annullamento
- Sposta nel Cestino, eliminazione permanente, browser del Cestino con ripristino/pulizia/svuotamento
- Annulla/ripeti e pannello della cronologia operazioni (la registrazione può essere disattivata nelle Impostazioni)
- Ricerca dei duplicati (raggruppamento per dimensione + hash del contenuto SHA-256)
- Proprietà: dimensione, utilizzo del disco, numero di elementi, tag e commenti di Finder, data di modifica, SHA-256 / SHA-1 / MD5
- Interoperabilità degli appunti di sistema per i file tramite `NSPasteboard` nativo
- Attivazione/disattivazione degli attributi nascosto / sola lettura

### Archivi
- ZIP / TAR / TAR.GZ / TGZ / GZ / 7Z / RAR / volumi suddivisi (`.001`)
- Sfoglia le voci (dimensione, dimensione compressa, data di modifica, indicatore di crittografia)
- Estrai tutto / i selezionati / in una cartella a scelta
- Archivi crittografati: richiesta della password per ZIP (AES-256) e 7z / rar, con verifica e nuovo tentativo in caso di password errata
- Comprimi in ZIP / 7Z con password, dimensione dei volumi e nome personalizzato
- Aggiungi/rimuovi file sul posto per ZIP (solo non crittografati)
- Il supporto per 7z / rar / volumi suddivisi richiede `7zz` (7-Zip CLI) installato sulla macchina

### Anteprima e Quick Look
- Riquadro di anteprima a destra: zoom/rotazione immagini, testo/codice, Markdown (sanificato con DOMPurify), PDF, audio/video
- `Space` apre Quick Look di sistema

### Strumenti e connessioni remote
- Analisi dello spazio su disco: scegli una cartella o un disco, avvia la scansione su richiesta, espandi le sottocartelle e controlla file di grandi dimensioni, cartelle vuote e utilizzo delle cartelle; dopo l'eliminazione i risultati correnti vengono aggiornati senza ripetere la scansione
- Pulizia file inutili: analizza file temporanei, cache delle app, log e report di arresto anomalo; facoltativamente include i file inutili in Desktop, Documenti e Download (disattivato per impostazione predefinita); espandi le cartelle per selezionare singoli file/cartelle; sposta nel Cestino o elimina definitivamente; i risultati vengono aggiornati localmente senza ripetere la scansione
- Lista bianca di pulizia: aggiungi manualmente cartelle/file da ignorare; supporta `~` (cartella home) e i caratteri jolly `*` (un livello di cartella), `**` (più livelli) e `?` (un singolo carattere)
- Connessioni remote: SFTP / FTP / FTPS / SMB / Rsync con proxy SOCKS5/HTTP opzionale; le password salvate sono archiviate nel portachiavi di sistema e vengono lette solo quando una connessione remota è realmente utilizzata; le connessioni vengono stabilite solo per le schede remote aperte e rilasciate quando tutte le schede associate sono chiuse

### Aspetto, lingua e scorciatoie
- Chiaro / scuro / segui il sistema, colore d'accento personalizzato
- Carattere e dimensione del carattere dell'interfaccia (piccola / normale / grande / molto grande), densità (normale / compatta)
- Stile della barra degli strumenti: barra dei comandi moderna / Ribbon di Win10
- Lingua: segui il sistema (predefinita) / 简体中文 / 繁體中文 / English / Français / Deutsch / Italiano / Español / 日本語 / 한국어, applicata immediatamente
- Preset di mappatura dei tasti: Windows (Ctrl) / macOS (Cmd)
- Riferimento delle scorciatoie e scorciatoie personalizzate (rilevamento dei conflitti, ripristino per singola voce / totale)
- Barre di scorrimento sottili

### Integrazione con il sistema
- Area di notifica di sistema (icona monocromatica di tipo template) e scorciatoia globale `Cmd+Shift+F` per mostrare/nascondere la finestra
- Barra dei menu nativa di macOS (Applicazione, File, Modifica, Visualizza, Finestra, Aiuto), ricostruita al cambio di lingua, incluso il sottomenu Servizi di sistema
- Trascina i file verso Finder / altre app tramite `NSDraggingSession` nativo; trascina da Finder e rilascia tra finestre
- Rilevamento e guida per Accesso completo al disco; helper per riavviare l'app
- Aggiornamento automatico tramite `tauri-plugin-updater` + `tauri-plugin-process`

## Limitazioni note

- I pacchetti per macOS (`.dmg` / `.app`), Linux (`.deb` / `.rpm` / AppImage) e Windows (installer NSIS `.exe`) vengono compilati in GitHub Actions.
- Visualizzare/estrarre/creare archivi 7z, rar e suddivisi richiede `7zz`; RAR supporta solo lettura/estrazione; la modifica ZIP sul posto rifiuta gli archivi crittografati.
- Il trascinamento nativo e il rilascio tra finestre si basano su `NSDraggingSession` di macOS; il rilascio in un'altra finestra di questa app attualmente esegue una copia.
- Il menu dell'app include il sottomenu Servizi di sistema, ma l'app stessa non è registrata come provider di servizi nel menu contestuale di Finder.
- La traduzione viene applicata all'interfaccia a runtime; alcuni messaggi di errore del backend o stringhe composte dinamicamente possono rimanere in cinese.
- Il Cestino si basa su un giornale interno dell'app (`~/Library/Application Support/win-file-manager/trash-journal.json`) e non elenca gli elementi eliminati da Finder.
- L'app non è in sandbox; per cartelle protette come Desktop, Documenti e Download potrebbe essere necessario Accesso completo al disco.
- L'app è firmata ad-hoc; macOS potrebbe chiedere di autorizzare nuovamente l'Accesso completo al disco dopo una reinstallazione.

## Note sull'aggiornamento automatico

`tauri-plugin-updater` + `tauri-plugin-process` sono integrati:

- Controllo silenzioso degli aggiornamenti all'avvio; richiesta quando è disponibile una nuova versione (più tardi / ignora questa versione / aggiorna ora)
- Informazioni su WinFile → Aggiornamento software supporta controlli manuali, avanzamento del download, installazione e riavvio

Pipeline di rilascio e aggiornamento:

- Endpoint di aggiornamento: `https://github.com/qq476605474/win-file-manager/releases/latest/download/latest.json`
- È configurata una coppia di chiavi di firma dedicata: la chiave pubblica è memorizzata in `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`); la chiave privata è conservata localmente in `internal/win-file-manager.key` (non commitata) e memorizzata come secret del repository `TAURI_SIGNING_PRIVATE_KEY`
- Quando viene inviato un push con tag `v*`, GitHub Actions compila con `--config src-tauri/tauri.updater.conf.json`, generando gli artefatti dell'updater, le firme `.sig` e `latest.json`, quindi li carica nella Release
- Per pubblicare una nuova versione: incrementa `version` in `package.json` / `src-tauri/tauri.conf.json`, esegui il commit e invia un nuovo tag `vX.Y.Z`; le versioni precedenti installate scopriranno l'aggiornamento tramite l'endpoint

## Stack tecnologico

- **Shell / backend**: Tauri 2 + Rust (`notify`, `sysinfo`, `walkdir`, `zip` / `tar` / `flate2`)
- **Frontend**: Vue 3 + TypeScript + Vite + Pinia
- **UI**: Naive UI + icone `@vicons/fluent`
- **Test**: test unitari Rust + Vitest

## Sviluppo e build

```bash
npm install
npm run desktop:dev        # avvia la modalità sviluppo Tauri + Vite
npm run desktop:build      # compila .app / .dmg per macOS
npm test                   # Vitest del frontend
npm run build              # controllo dei tipi + build del frontend
cd src-tauri && cargo test # test unitari Rust
```

Aprire `http://localhost:1420` in un browser durante lo sviluppo abilita il mock di anteprima dell'interfaccia (`src/services/mockTauri.ts`, caricato dinamicamente solo in sviluppo ed escluso dalle build di produzione).

## Struttura del progetto

```
src/                       Frontend Vue 3
  components/              Componenti dell'interfaccia
  stores/                  Store Pinia (settings / fs / transfer / ui / pane)
  services/                Wrapper di invocazione Tauri, feedback, mock di sviluppo
  utils/                   ordinamento, formattazione, percorsi, font, scorciatoie, i18n, rinomina in blocco
  styles/main.css          variabili del tema e stili di layout
src-tauri/src/             Backend Rust
  fs_util.rs               elenco directory, breadcrumb, validazione, proprietà dei file
  platform.rs              astrazione della piattaforma (macOS + stub Windows/Linux)
  transfer.rs              copia/spostamento, policy dei conflitti, avanzamento, pausa/annullamento
  archive.rs               sfogliatura, estrazione, compressione, crittografia, modifica ZIP
  tools.rs                 hash, duplicati, nascosto/sola lettura, tag/commenti Finder, date
  trash.rs                 giornale del Cestino e ripristino
  history.rs               annulla / ripeti / cronologia operazioni
  search.rs                ricerca ricorsiva
  disk_usage.rs            analisi dello spazio su disco
  cleaner.rs               scansione file inutili, regole di pulizia e lista bianca
  remote.rs                connessioni e trasferimenti SFTP/FTP/FTPS/SMB/Rsync
  compare.rs               confronto di cartelle e testi
  menu.rs                  barra dei menu nativa e localizzazione
  commands.rs              comandi Tauri
  lib.rs / state.rs        inizializzazione app, area di notifica, scorciatoia globale, stato condiviso
tests/                     Test unitari Vitest
```

## Autore

- Autore: qq476605474
- GitHub: <https://github.com/qq476605474>
- Bilibili: <https://space.bilibili.com/29222259>