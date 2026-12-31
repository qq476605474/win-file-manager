# WinFile (Administrador de archivos al estilo de Windows)

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Français](README.fr.md) | [Deutsch](README.de.md) | [Italiano](README.it.md) | Español | [日本語](README.ja.md) | [한국어](README.ko.md)

Un administrador de archivos para macOS, Linux y Windows, diseñado para sentirse y funcionar como el Explorador de archivos de Windows. El backend usa Rust + Tauri 2 con una capa de abstracción de plataforma. Los paquetes para las tres plataformas se compilan en GitHub Actions.

## Funciones

### Ventanas, pestañas y paneles
- Varias pestañas, varias ventanas, restauración de sesión (pestañas, rutas, límites de la ventana)
- Menú contextual de pestaña: duplicar, actualizar, cerrar actual / otras / a la izquierda / a la derecha / todas
- Lista desplegable "Todas las pestañas" (`Ctrl+Shift+A` / `Cmd+Shift+A`) para cambiar rápidamente de pestaña
- Modo de doble panel con navegación independiente, divisor redimensionable y arrastrar para mover entre paneles
- Nueva ventana, pantalla completa, memoria del estado de la ventana

### Navegación y barra lateral
- Barra de direcciones con ruta de navegación al estilo Windows, con desplegables de carpetas hermanas/subcarpetas
- `Ctrl+L` / `Alt+D` para editar la ruta completa; admite `~`, rutas relativas y autocompletado de rutas
- Atrás / adelante / subir / actualizar (`F5`) con historial
- Acceso rápido: Inicio, Escritorio, Documentos, Descargas, Imágenes, Vídeos, Música, Aplicaciones, Compartidos, Papelera; anclar carpetas personalizadas
- Vista virtual "Compartidos": muestra las carpetas compartidas mediante Compartir archivos de macOS (`sharing -l`)
- Sección "Ubicaciones": iCloud Drive, carpetas de OneDrive / Google Drive / Dropbox detectadas automáticamente y ubicaciones de red (`/Volumes`)
- Árbol de carpetas con carga diferida; discos/volúmenes con barras de capacidad y soporte para expulsar

### Lista de archivos
- Vista de detalles (visibilidad de columnas, anchos adaptativos/redimensionables, ordenar con un clic)
- Vista de iconos (pequeño / mediano / grande / extra grande)
- Ordenar por nombre / fecha de modificación / fecha de creación / tipo / tamaño, ascendente/descendente, orden natural, carpetas primero, memoria por carpeta
- Filtros de atributos: expresión regular del nombre, extensiones de archivo, tipo de archivo, fecha de modificación/creación (hoy, 7 días, 30 días, año, año+mes específico, rango personalizado), rango de tamaño
- Filtro instantáneo y búsqueda recursiva (cancelable, muestra la ubicación superior)
- Mostrar/ocultar archivos ocultos (atenuados visualmente cuando se muestran), mostrar/ocultar extensiones
- Miniaturas de imágenes / vídeos / PDF mediante `qlmanage` con caché
- Desplazamiento virtual para carpetas grandes; elementos de la barra de estado, recuento/tamaño de la selección, información del volumen
- Monitor de directorios en tiempo real que admite varias carpetas/paneles vigilados simultáneamente

### Operaciones con archivos
- Nueva carpeta, nuevo documento de texto, cambio de nombre en línea, cambio de nombre por lotes (prefijo/sufijo/extensión/número/plantilla/reemplazo con expresión regular)
- Copiar, cortar, pegar, copiar ruta, copiar en varios formatos, copiar/mover a, enviar a, crear enlace simbólico
- Gestión de conflictos: reemplazar / omitir / conservar ambos (cambio de nombre automático), aplicar a todo
- Cola de transferencia en segundo plano con progreso, velocidad, pausar/reanudar/cancelar
- Mover a la Papelera, eliminar permanentemente, explorador de la Papelera con restaurar/purgar/vaciar
- Deshacer/rehacer y panel de historial de operaciones (la grabación se puede desactivar en Configuración)
- Buscador de duplicados (agrupación por tamaño + hash de contenido SHA-256)
- Propiedades: tamaño, uso de disco, número de elementos, etiquetas y comentarios de Finder, hora de modificación, SHA-256 / SHA-1 / MD5
- Interoperabilidad de archivos con el portapapeles del sistema mediante `NSPasteboard` nativo
- Alternar atributos oculto / solo lectura

### Archivos comprimidos
- ZIP / TAR / TAR.GZ / TGZ / GZ / 7Z / RAR / volúmenes divididos (`.001`)
- Explorar entradas (tamaño, tamaño comprimido, hora de modificación, indicador de cifrado)
- Extraer todo / seleccionados / a una carpeta elegida
- Archivos cifrados: solicitud de contraseña para ZIP (AES-256) y 7z / rar con verificación y reintento si la contraseña es incorrecta
- Comprimir a ZIP / 7Z con contraseña, tamaño de división y nombre personalizado
- Agregar/quitar archivos in situ para ZIP (solo sin cifrar)
- La compatibilidad con 7z / rar / volúmenes divididos requiere tener `7zz` (CLI de 7-Zip) instalado en la máquina

### Vista previa y Quick Look
- Panel de vista previa a la derecha: zoom/rotación de imágenes, texto/código, Markdown (sanitizado con DOMPurify), PDF, audio/vídeo
- `Space` abre Quick Look del sistema

### Herramientas y conexiones remotas
- Análisis de espacio en disco: elige una carpeta o disco, escanea bajo demanda, expande subcarpetas y revisa archivos grandes, carpetas vacías y uso por carpeta; al eliminar se actualizan los resultados actuales sin volver a escanear
- Limpieza de archivos basura: escanea archivos temporales, cachés de aplicaciones, registros e informes de fallos; opcionalmente incluye archivos basura en Escritorio, Documentos y Descargas (desactivado por defecto); expande carpetas para seleccionar archivos/carpetas concretos; mueve a la Papelera o elimina permanentemente; los resultados se actualizan localmente sin volver a escanear
- Lista blanca de limpieza: añade manualmente carpetas/archivos que ignorar; admite `~` (carpeta de usuario) y comodines `*` (un nivel de carpeta), `**` (varios niveles) y `?` (un solo carácter)
- Conexiones remotas: SFTP / FTP / FTPS / SMB / Rsync con proxy SOCKS5/HTTP opcional; las contraseñas guardadas se almacenan en el llavero del sistema y solo se leen cuando se usa realmente una conexión remota; las conexiones solo se establecen para pestañas remotas abiertas y se liberan cuando se cierran todas las pestañas asociadas

### Apariencia, idioma y atajos
- Claro / oscuro / seguir al sistema, color de acento personalizado
- Fuente y tamaño de fuente de la interfaz (pequeño / normal / grande / extra grande), densidad (normal / compacta)
- Estilo de barra de herramientas: barra de comandos moderna / Ribbon de Win10
- Idioma: Seguir al sistema (predeterminado) / 简体中文 / 繁體中文 / English / Français / Deutsch / Italiano / Español / 日本語 / 한국어, se aplica al instante
- Preajustes de mapa de teclas: Windows (Ctrl) / macOS (Cmd)
- Referencia de atajos y atajos personalizados (detección de conflictos, restablecer por elemento / todo)
- Barras de desplazamiento finas

### Integración con el sistema
- Bandeja del sistema (icono de plantilla monocromo) y atajo global `Cmd+Shift+F` para mostrar/ocultar la ventana
- Barra de menús nativa de macOS (Aplicación, Archivo, Edición, Visualización, Ventana, Ayuda), reconstruida al cambiar el idioma, incluido el submenú Servicios del sistema
- Arrastrar archivos hacia Finder / otras aplicaciones mediante `NSDraggingSession` nativo; arrastrar desde Finder y soltar entre ventanas
- Detección y guía para el Acceso total al disco; asistente para reiniciar la aplicación
- Actualización automática mediante `tauri-plugin-updater` + `tauri-plugin-process`

## Limitaciones conocidas

- Los paquetes para macOS (`.dmg` / `.app`), Linux (`.deb` / `.rpm` / AppImage) y Windows (instalador NSIS `.exe`) se compilan en GitHub Actions.
- Ver/extraer/crear archivos 7z, rar y volúmenes divididos requiere `7zz`; RAR es solo de lectura/extracción; la edición de ZIP in situ rechaza los archivos cifrados.
- El arrastre nativo hacia fuera y el soltar entre ventanas dependen de `NSDraggingSession` de macOS; actualmente, soltar en otra ventana de esta aplicación copia los archivos.
- El menú de la aplicación incluye el submenú Servicios del sistema, pero la aplicación en sí no está registrada como proveedor de servicios del menú contextual de Finder.
- La traducción se aplica a la interfaz en tiempo de ejecución; algunos mensajes de error del backend o cadenas compuestas dinámicamente pueden permanecer en chino.
- La Papelera se basa en el registro propio de la aplicación (`~/Library/Application Support/win-file-manager/trash-journal.json`) y no muestra los elementos eliminados desde Finder.
- La aplicación no está en sandbox; es posible que se requiera Acceso total al disco para carpetas protegidas como Escritorio, Documentos y Descargas.
- La aplicación está firmada de forma ad-hoc; macOS puede pedirte que vuelvas a conceder Acceso total al disco después de reinstalar.

## Notas sobre la actualización automática

`tauri-plugin-updater` + `tauri-plugin-process` están integrados:

- Comprobación silenciosa de actualizaciones al iniciar; muestra un aviso cuando hay una nueva versión disponible (más tarde / ignorar versión / actualizar ahora)
- Acerca de WinFile → Actualización de software admite comprobaciones manuales, progreso de descarga, instalación y reinicio

Flujo de publicación y actualización:

- Punto de conexión de actualización: `https://github.com/qq476605474/win-file-manager/releases/latest/download/latest.json`
- Se ha configurado un par de claves de firma dedicado: la clave pública se almacena en `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`); la clave privada se guarda localmente en `internal/win-file-manager.key` (no se confirma) y se almacena como secreto del repositorio `TAURI_SIGNING_PRIVATE_KEY`
- Al subir etiquetas `v*`, GitHub Actions compila con `--config src-tauri/tauri.updater.conf.json`, genera artefactos del actualizador, firmas `.sig` y `latest.json`, y luego los sube a la Release
- Para publicar una nueva versión: incrementa `version` en `package.json` / `src-tauri/tauri.conf.json`, haz commit y sube una nueva etiqueta `vX.Y.Z`; las versiones antiguas instaladas descubrirán la actualización mediante el punto de conexión del actualizador

## Pila tecnológica

- **Shell / backend**: Tauri 2 + Rust (`notify`, `sysinfo`, `walkdir`, `zip` / `tar` / `flate2`)
- **Frontend**: Vue 3 + TypeScript + Vite + Pinia
- **UI**: Naive UI + iconos `@vicons/fluent`
- **Pruebas**: pruebas unitarias de Rust + Vitest

## Desarrollo y compilación

```bash
npm install
npm run desktop:dev        # inicia el modo de desarrollo de Tauri + Vite
npm run desktop:build      # compila .app / .dmg para macOS
npm test                   # Vitest del frontend
npm run build              # comprobación de tipos + compilación del frontend
cd src-tauri && cargo test # pruebas unitarias de Rust
```

Abrir `http://localhost:1420` en un navegador durante el desarrollo activa el mock de vista previa de la interfaz (`src/services/mockTauri.ts`, cargado dinámicamente solo en desarrollo y excluido de las compilaciones de producción).

## Estructura del proyecto

```
src/                       Frontend de Vue 3
  components/              Componentes de interfaz
  stores/                  Almacenes de Pinia (settings / fs / transfer / ui / pane)
  services/                Envoltorios de invocación de Tauri, notificaciones, mock de desarrollo
  utils/                   ordenación, formato, rutas, fuentes, atajos, i18n, cambio de nombre por lotes
  styles/main.css          Variables de tema y estilos de diseño
src-tauri/src/             Backend de Rust
  fs_util.rs               Listado de directorios, ruta de navegación, validación, propiedades de archivos
  platform.rs              Abstracción de plataforma (macOS + stubs de Windows/Linux)
  transfer.rs              Copiar/mover, política de conflictos, progreso, pausa/cancelar
  archive.rs               Exploración de archivos comprimidos, extracción, compresión, cifrado, edición de ZIP
  tools.rs                 Hash, duplicados, oculto/solo lectura, etiquetas/comentarios de Finder, horas
  trash.rs                 Registro de la Papelera y restauración
  history.rs               Deshacer / rehacer / historial de operaciones
  search.rs                Búsqueda recursiva
  disk_usage.rs            análisis de espacio en disco
  cleaner.rs               escaneo de archivos basura, reglas de limpieza y lista blanca
  remote.rs                conexiones y transferencias SFTP/FTP/FTPS/SMB/Rsync
  compare.rs               comparación de carpetas y textos
  menu.rs                  Barra de menús nativa y localización
  commands.rs              Comandos de Tauri
  lib.rs / state.rs        Configuración de la aplicación, bandeja, atajo global, estado compartido
tests/                     Pruebas unitarias de Vitest
```

## Autor

- Autor: qq476605474
- GitHub: <https://github.com/qq476605474>
- Bilibili: <https://space.bilibili.com/29222259>