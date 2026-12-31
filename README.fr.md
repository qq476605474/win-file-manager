# WinFile (Gestionnaire de fichiers de style Windows)

[English](README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | Français | [Deutsch](README.de.md) | [Italiano](README.it.md) | [Español](README.es.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

Un gestionnaire de fichiers pour macOS, Linux et Windows, dont l'apparence et le fonctionnement rappellent l'Explorateur de fichiers Windows. Le backend repose sur Rust + Tauri 2, avec une couche d'abstraction de plateforme. Les paquets pour les trois plateformes sont construits dans GitHub Actions.

## Fonctionnalités

### Fenêtres, onglets et volets
- Onglets multiples, fenêtres multiples, restauration de session (onglets, chemins, position et taille de la fenêtre)
- Menu contextuel des onglets : dupliquer, actualiser, fermer l'onglet courant / les autres / ceux de gauche / ceux de droite / tous
- Liste déroulante « Tous les onglets » (`Ctrl+Shift+A` / `Cmd+Shift+A`) pour passer rapidement d'un onglet à l'autre
- Mode double volet avec navigation indépendante, séparateur redimensionnable et déplacement par glisser-déposer entre les volets
- Nouvelle fenêtre, plein écran, mémorisation de l'état de la fenêtre

### Navigation et barre latérale
- Barre d'adresse en fil d'Ariane de style Windows, avec listes déroulantes des répertoires frères/sous-répertoires
- `Ctrl+L` / `Alt+D` pour modifier le chemin complet ; prend en charge `~`, les chemins relatifs et l'autocomplétion des chemins
- Précédent / suivant / niveau supérieur / actualiser (`F5`), avec historique
- Accès rapide : dossier personnel, Bureau, Documents, Téléchargements, Images, Vidéos, Musique, Applications, Partagé, Corbeille ; épinglage de dossiers personnalisés
- Vue virtuelle « Partagé » : liste les dossiers partagés via le partage de fichiers macOS (`sharing -l`)
- Section « Emplacements » : iCloud Drive, dossiers OneDrive / Google Drive / Dropbox détectés automatiquement, et emplacements réseau (`/Volumes`)
- Arborescence de dossiers à chargement différé ; disques/volumes avec barres de capacité et prise en charge de l'éjection

### Liste des fichiers
- Vue Détails (visibilité des colonnes, largeurs adaptatives/redimensionnables, tri par clic)
- Vue Icônes (petites / moyennes / grandes / très grandes)
- Tri par nom / date de modification / date de création / type / taille, croissant/décroissant, tri naturel, dossiers en premier, mémorisation par dossier
- Filtres d'attributs : regex sur le nom, extensions de fichier, type de fichier, date de modification/création (aujourd'hui, 7 jours, 30 jours, année, année+mois spécifiques, plage personnalisée), plage de taille
- Filtrage instantané et recherche récursive (annulable, affiche l'emplacement parent)
- Afficher/masquer les fichiers cachés (affichés en estompé), afficher/masquer les extensions
- Miniatures pour images / vidéos / PDF via `qlmanage` avec cache
- Défilement virtuel pour les grands dossiers ; barre d'état avec nombre d'éléments, nombre/taille sélectionnés, informations sur le volume
- Surveillance en direct des répertoires, prenant en charge plusieurs dossiers/volets simultanément

### Opérations sur les fichiers
- Nouveau dossier, nouveau document texte, renommage sur place, renommage par lot (préfixe/suffixe/extension/numéro/modèle/remplacement par regex)
- Copier, couper, coller, copier le chemin, copier dans plusieurs formats, copier/déplacer vers, envoyer vers, créer un lien symbolique
- Gestion des conflits : remplacer / ignorer / conserver les deux (renommage automatique), appliquer à tous
- File de transfert en arrière-plan avec progression, vitesse, pause/reprise/annulation
- Mettre à la corbeille, suppression définitive, navigateur de corbeille avec restauration/purge/vidage
- Annuler/rétablir et panneau d'historique des opérations (l'enregistrement peut être désactivé dans les Paramètres)
- Recherche de doublons (regroupement par taille + hachage SHA-256 du contenu)
- Propriétés : taille, espace disque utilisé, nombre d'éléments, étiquettes et commentaires Finder, date de modification, SHA-256 / SHA-1 / MD5
- Interopérabilité avec le presse-papiers système pour les fichiers via `NSPasteboard` natif
- Bascule des attributs caché / lecture seule

### Archives
- ZIP / TAR / TAR.GZ / TGZ / GZ / 7Z / RAR / volumes fractionnés (`.001`)
- Parcourir les entrées (taille, taille compressée, date de modification, badge de chiffrement)
- Extraire tout / la sélection / vers un dossier choisi
- Archives chiffrées : invite de mot de passe pour ZIP (AES-256) et 7z / rar, avec vérification et nouvelle tentative en cas de mauvais mot de passe
- Compresser en ZIP / 7Z avec mot de passe, taille de fragmentation et nom personnalisé
- Ajouter/supprimer des fichiers sur place pour ZIP (non chiffré uniquement)
- La prise en charge de 7z / rar / volumes fractionnés nécessite `7zz` (7-Zip CLI) installé sur la machine

### Aperçu et Quick Look
- Volet d'aperçu à droite : zoom/rotation d'image, texte/code, Markdown (assaini avec DOMPurify), PDF, audio/vidéo
- `Space` ouvre Quick Look du système

### Outils et connexions distantes
- Analyse de l'espace disque : choisissez un dossier ou un disque, lancez l'analyse à la demande, explorez les sous-dossiers, les fichiers volumineux, les dossiers vides et l'espace utilisé ; après suppression, les résultats sont mis à jour localement sans relancer l'analyse
- Nettoyage des fichiers inutiles : analyse les fichiers temporaires, les caches d'applications, les journaux et les rapports de plantage ; possibilité d'inclure les fichiers inutiles du Bureau, des Documents et des Téléchargements (désactivé par défaut) ; développez les dossiers pour sélectionner des fichiers/dossiers précis ; déplacez vers la Corbeille ou supprimez définitivement ; les résultats sont mis à jour localement sans relancer l'analyse
- Liste blanche du nettoyage : ajoutez manuellement des dossiers/fichiers à ignorer ; prend en charge `~` (dossier personnel) et les jokers `*` (un niveau de dossier), `**` (plusieurs niveaux) et `?` (un seul caractère)
- Connexions distantes : SFTP / FTP / FTPS / SMB / Rsync avec proxy SOCKS5/HTTP facultatif ; les mots de passe enregistrés sont conservés dans le trousseau système et ne sont lus que lorsqu'une connexion distante est réellement utilisée ; une connexion n'est établie que pour les onglets distants ouverts et est libérée une fois tous les onglets associés fermés

### Apparence, langue et raccourcis
- Clair / sombre / suivre le système, couleur d'accentuation personnalisée
- Police et taille de police de l'interface (petite / normale / grande / très grande), densité (normale / compacte)
- Style de barre d'outils : barre de commandes moderne / Ruban Win10
- Langue : suivre le système (par défaut) / 简体中文 / 繁體中文 / English / Français / Deutsch / Italiano / Español / 日本語 / 한국어, appliquée immédiatement
- Préréglages de mappage clavier : Windows (Ctrl) / macOS (Cmd)
- Référence des raccourcis et raccourcis personnalisés (détection des conflits, réinitialisation par élément / globale)
- Barres de défilement fines

### Intégration système
- Zone de notification (icône monochrome de type template) et raccourci global `Cmd+Shift+F` pour afficher/masquer la fenêtre
- Barre de menus macOS native (Application, Fichier, Édition, Affichage, Fenêtre, Aide), reconstruite lors du changement de langue, y compris le sous-menu Services du système
- Glisser des fichiers vers le Finder / d'autres applications via `NSDraggingSession` natif ; glisser depuis le Finder et déposer entre fenêtres
- Détection et assistance pour l'accès complet au disque ; redémarrage de l'application
- Mise à jour automatique via `tauri-plugin-updater` + `tauri-plugin-process`

## Limitations connues

- Les paquets macOS (`.dmg` / `.app`), Linux (`.deb` / `.rpm` / AppImage) et Windows (installateur NSIS `.exe`) sont construits dans GitHub Actions.
- La consultation/l'extraction/la création d'archives 7z, rar et fractionnées nécessite `7zz` ; RAR est en lecture/extraction uniquement ; l'édition ZIP sur place refuse les archives chiffrées.
- Le glisser natif et les dépôts entre fenêtres reposent sur `NSDraggingSession` de macOS ; les dépôts dans une autre fenêtre de cette application effectuent actuellement une copie.
- Le menu de l'application inclut le sous-menu Services du système, mais l'application elle-même n'est pas enregistrée comme fournisseur de services de menu contextuel du Finder.
- La traduction est appliquée à l'interface à l'exécution ; quelques messages d'erreur du backend ou chaînes composées dynamiquement peuvent rester en chinois.
- La corbeille repose sur un journal propre à l'application (`~/Library/Application Support/win-file-manager/trash-journal.json`) et ne liste pas les éléments supprimés par le Finder.
- L'application n'est pas sandboxée ; l'accès complet au disque peut être requis pour les dossiers protégés comme le Bureau, Documents et Téléchargements.
- L'application est signée ad hoc ; macOS peut vous demander de réaccorder l'accès complet au disque après une réinstallation.

## Notes sur la mise à jour automatique

`tauri-plugin-updater` + `tauri-plugin-process` sont intégrés :

- Vérification silencieuse des mises à jour au lancement ; invite lorsqu'une nouvelle version est disponible (plus tard / ignorer cette version / mettre à jour maintenant)
- À propos de WinFile → Mise à jour logicielle prend en charge les vérifications manuelles, la progression du téléchargement, l'installation et le redémarrage

Processus de publication et de mise à jour :

- Point de terminaison de mise à jour : `https://github.com/qq476605474/win-file-manager/releases/latest/download/latest.json`
- Une paire de clés de signature dédiée est configurée : la clé publique est stockée dans `src-tauri/tauri.conf.json` (`plugins.updater.pubkey`) ; la clé privée est conservée localement dans `internal/win-file-manager.key` (non commitée) et stockée comme secret de dépôt `TAURI_SIGNING_PRIVATE_KEY`
- Lors du push d'un tag `v*`, GitHub Actions construit avec `--config src-tauri/tauri.updater.conf.json`, générant les artefacts de mise à jour, les signatures `.sig` et `latest.json`, puis les téléverse dans la Release
- Pour publier une nouvelle version : incrémentez `version` dans `package.json` / `src-tauri/tauri.conf.json`, commitez et poussez un nouveau tag `vX.Y.Z` ; les anciennes versions installées découvriront la mise à jour via le point de terminaison

## Pile technologique

- **Shell / backend** : Tauri 2 + Rust (`notify`, `sysinfo`, `walkdir`, `zip` / `tar` / `flate2`)
- **Frontend** : Vue 3 + TypeScript + Vite + Pinia
- **UI** : Naive UI + icônes `@vicons/fluent`
- **Tests** : tests unitaires Rust + Vitest

## Développement et build

```bash
npm install
npm run desktop:dev        # démarre le mode développement Tauri + Vite
npm run desktop:build      # construit le .app / .dmg macOS
npm test                   # Vitest côté frontend
npm run build              # vérification de types + build du frontend
cd src-tauri && cargo test # tests unitaires Rust
```

Ouvrir `http://localhost:1420` dans un navigateur pendant le développement active le mock d'aperçu de l'interface (`src/services/mockTauri.ts`, chargé dynamiquement uniquement en développement et exclu des builds de production).

## Organisation du projet

```
src/                       Frontend Vue 3
  components/              Composants de l'interface
  stores/                  Stores Pinia (settings / fs / transfer / ui / pane)
  services/                Wrappers d'invocation Tauri, retours utilisateur, mock de développement
  utils/                   tri, formatage, chemins, polices, raccourcis, i18n, renommage par lot
  styles/main.css          variables de thème et styles de mise en page
src-tauri/src/             Backend Rust
  fs_util.rs               liste des répertoires, fil d'Ariane, validation, propriétés des fichiers
  platform.rs              abstraction de plateforme (macOS + stubs Windows/Linux)
  transfer.rs              copie/déplacement, politique de conflit, progression, pause/annulation
  archive.rs               parcours, extraction, compression, chiffrement, édition ZIP
  tools.rs                 hachages, doublons, caché/lecture seule, étiquettes/commentaires Finder, dates
  trash.rs                 journal de la corbeille et restauration
  history.rs               annuler / rétablir / historique des opérations
  search.rs                recherche récursive
  disk_usage.rs            analyse de l'espace disque
  cleaner.rs               analyse des fichiers inutiles, règles de nettoyage et liste blanche
  remote.rs                connexions et transferts SFTP / FTP / FTPS / SMB / Rsync
  compare.rs               comparaison de dossiers et de textes
  menu.rs                  barre de menus native et localisation
  commands.rs              commandes Tauri
  lib.rs / state.rs        initialisation de l'app, zone de notification, raccourci global, état partagé
tests/                     Tests unitaires Vitest
```

## Auteur

- Auteur : qq476605474
- GitHub : <https://github.com/qq476605474>
- Bilibili : <https://space.bilibili.com/29222259>