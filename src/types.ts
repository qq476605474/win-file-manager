export interface Entry {
  name: string;
  path: string;
  isDir: boolean;
  isSymlink: boolean;
  size: number;
  modified: number;
  created: number;
  isHidden: boolean;
  readonly: boolean;
  extension: string;
}

export interface Crumb {
  name: string;
  path: string;
}

export interface DirListing {
  path: string;
  breadcrumb: Crumb[];
  entries: Entry[];
}

export interface Place {
  name: string;
  path: string;
  icon: string;
}

export interface Volume {
  name: string;
  path: string;
  total: number;
  available: number;
  removable: boolean;
  ejectable: boolean;
}

export interface SidebarData {
  places: Place[];
  volumes: Volume[];
}

export interface FileProps {
  name: string;
  path: string;
  isDir: boolean;
  isSymlink: boolean;
  symlinkTarget: string | null;
  size: number;
  diskUsage: number;
  entries: number;
  created: number;
  modified: number;
  accessed: number;
  hidden: boolean;
  readonly: boolean;
  mode: string;
  extension: string;
  tags: string[];
  comment: string;
}

export interface TrashEntry {
  id: string;
  name: string;
  trashedPath: string;
  originalPath: string;
  size: number;
  isDir: boolean;
  deletedAt: number;
}

export interface Conflict {
  source: string;
  target: string;
  name: string;
  isDir: boolean;
  same: boolean;
}

export type ConflictPolicy = 'replace' | 'skip' | 'keepBoth';

export interface TransferFailedItem {
  source: string;
  name: string;
  error: string;
}

export interface TransferProgress {
  taskId: string;
  kind?: 'local' | 'remote';
  status: 'running' | 'paused' | 'done' | 'cancelled' | 'error';
  op: string;
  currentName: string;
  index: number;
  total: number;
  bytesDone: number;
  bytesTotal: number;
  speed: number;
  error: string | null;
  dest: string;
  doneItems: number;
  failedItems: number;
  failed?: TransferFailedItem[];
  connectionId?: string;
  connectionName?: string;
  protocol?: string;
}

export interface RemoteTransferRequest {
  id: string;
  op: 'upload' | 'download';
  paths: string[];
  dest: string;
}

export interface SearchHit {
  name: string;
  path: string;
  parent: string;
  isDir: boolean;
  size: number;
  modified: number;
}

export interface AppItem {
  name: string;
  path: string;
}

export interface HistoryStatus {
  canUndo: boolean;
  canRedo: boolean;
}

export interface HistoryResult {
  message: string;
  status: HistoryStatus;
}

export interface ClipboardFiles {
  paths: string[];
  cut: boolean;
}

export interface AppError {
  code: string;
  message: string;
}

export type SortKey = 'name' | 'modified' | 'created' | 'type' | 'size';
export type SortOrder = 'asc' | 'desc';
export type ViewMode = 'details' | 'icons';
export type IconSize = 'sm' | 'md' | 'lg' | 'xl';

export type AttrFilterKind =
  | 'folder'
  | 'document'
  | 'image'
  | 'video'
  | 'audio'
  | 'archive'
  | 'code'
  | 'app'
  | 'other';
export type AttrFilterDateMode =
  | 'any'
  | 'today'
  | '7d'
  | '30d'
  | 'year'
  | 'month'
  | 'range';
export interface DateAttrFilter {
  mode: AttrFilterDateMode;
  year: number | null;
  month: number | null;
  start: number | null;
  end: number | null;
}
export interface AttrFilter {
  kinds: AttrFilterKind[];
  nameRegex: string;
  extensions: string;
  modified: DateAttrFilter;
  created: DateAttrFilter;
  minSizeMb: number | null;
  maxSizeMb: number | null;
}

export interface ColumnVisibility {
  modified: boolean;
  type: boolean;
  size: boolean;
}

export interface ColumnWidths {
  name: number;
  modified: number;
  parent: number;
  type: number;
  size: number;
}

import type { BatchRenameOptions } from './utils/batchRename';

export interface BatchRenamePreset {
  name: string;
  options: BatchRenameOptions;
}

export interface SidebarGroup {
  id: string;
  name: string;
  paths: string[];
}

export interface Settings {
  theme: 'light' | 'dark' | 'system';
  showHidden: boolean;
  showExtensions: boolean;
  unit1024: boolean;
  deleteConfirm: boolean;
  foldersFirst: boolean;
  allowDragMove: boolean;
  showTableBorders: boolean;
  trashAutoPurge: boolean;
  viewMode: ViewMode;
  iconSize: IconSize;
  columnVisibility: ColumnVisibility;
  columnWidths: ColumnWidths;
  sidebarWidth: number;
  previewVisible: boolean;
  previewWidth: number;
  transferAutoClose: boolean;
  transferAutoCloseDelay: number;
  conflictPolicy: 'ask' | ConflictPolicy;
  recentPaths: string[];
  recentFiles: string[];
  accentColor: string;
  colorTheme: string;
  density: 'normal' | 'compact';
  fontSize: 'small' | 'medium' | 'large' | 'xlarge';
  fontFamily: 'system' | 'pingfang' | 'heiti' | 'songti' | 'kaiti' | 'yahei' | 'mono';
  recentEnabled: boolean;
  historyEnabled: boolean;
  language: 'system' | 'zh-CN' | 'en-US';
  toolbarStyle: 'command' | 'ribbon';
  keymapPreset: 'windows' | 'mac';
  customShortcuts: Record<string, string>;
  dualPane: boolean;
  paneRatio: number;
  secondaryPath: string;
  pinnedPaths: string[];
  quickAccessHidden: string[];
  sidebarShowQuickAccess: boolean;
  sidebarShowLocations: boolean;
  sidebarShowTree: boolean;
  sidebarShowDisks: boolean;
  sidebarShowRemote: boolean;
  treePinnedPaths: string[];
  sidebarGroups: SidebarGroup[];
  statusShowCount: boolean;
  statusShowSelected: boolean;
  statusShowSelectedName: boolean;
  statusShowSize: boolean;
  statusShowVolume: boolean;
  statusShowCut: boolean;
  animations: boolean;
  highContrast: boolean;
  transferSpeedLimitMb: number;
  batchRenamePresets: BatchRenamePreset[];
  sortByDir: Record<string, { key: SortKey; order: SortOrder }>;
}

export interface ConflictDialogState {
  op: 'copy' | 'move';
  sources: string[];
  dest: string;
  conflicts: Conflict[];
}

export interface SavedTab {
  path: string;
  pinned?: boolean;
}

export interface WindowState {
  tabs?: SavedTab[];
  activeIndex?: number;
  bounds?: { x: number; y: number; width: number; height: number; maximized?: boolean };
}
export interface ArchiveEntry {
  name: string;
  size: number;
  compressedSize: number;
  modified: number;
  isDir: boolean;
  encrypted: boolean;
}

export interface TextPreview {
  content: string;
  truncated: boolean;
  size: number;
  binary: boolean;
}

export interface DupProgress {
  id: string;
  phase: string;
  scanned: number;
  total: number;
  current: string;
  hashed: number;
}

export interface DupGroup {
  hash: string;
  size: number;
  files: string[];
}

export interface DupDone {
  id: string;
  groups: DupGroup[];
  totalWasted: number;
  cancelled: boolean;
}

export interface HistoryEntry {
  id: number;
  time: number;
  description: string;
  kind: string;
}

export interface HistoryLogResult {
  entries: HistoryEntry[];
  status: { canUndo: boolean; canRedo: boolean };
}

export interface HexPreview {
  size: number;
  content: string;
  truncated: boolean;
}

export interface OfficePreview {
  kind: string;
  content: string;
  truncated: boolean;
}

export interface MetaItem {
  label: string;
  value: string;
}

export interface ArchiveEntryPreview {
  kind: string;
  content: string | null;
  dataUrl: string | null;
}

export interface RemoteConnection {
  id: string;
  name: string;
  protocol: 'sftp' | 'ftp' | 'ftps' | 'smb' | 'rsync';
  host: string;
  port: number;
  username: string;
  hasPassword: boolean;
  share: string;
  root: string;
  timeoutSeconds: number;
  proxyType: string;
  proxyHost: string;
  proxyPort: number;
  proxyUsername: string;
  hasProxyPassword: boolean;
}

export interface RemoteConnectionInput {
  id?: string;
  name: string;
  protocol: string;
  host: string;
  port?: number;
  username: string;
  password?: string;
  share?: string;
  root?: string;
  timeoutSeconds?: number;
  proxyType?: string;
  proxyHost?: string;
  proxyPort?: number;
  proxyUsername?: string;
  proxyPassword?: string;
}

export interface RemoteEntry {
  name: string;
  isDir: boolean;
  isSymlink: boolean;
  size: number;
  modified: number;
  extension: string;
  readonly: boolean;
}


export interface DiskUsageChild {
  path: string;
  name: string;
  size: number;
  fileCount: number;
  isDir: boolean;
}

export interface DiskUsageDir {
  path: string;
  name: string;
  size: number;
  fileCount: number;
}

export interface DiskUsageFile {
  path: string;
  name: string;
  size: number;
  modified: number;
  extension: string;
}

export interface DiskUsageReport {
  root: string;
  name: string;
  totalSize: number;
  totalFiles: number;
  totalDirs: number;
  scanned: number;
  children: DiskUsageChild[];
  dirs: DiskUsageDir[];
  largeFiles: DiskUsageFile[];
  emptyDirs: string[];
  errors: string[];
  cancelled: boolean;
  durationMs: number;
  topLimit: number;
}

export interface IndexStatus {
  ready: boolean;
  building: boolean;
  cancelled: boolean;
  roots: string[];
  count: number;
  scanned: number;
  currentPath: string;
  updatedAt: number;
  includeHidden: boolean;
  error: string | null;
}

export interface IndexEntry {
  path: string;
  name: string;
  isDir: boolean;
  size: number;
  modified: number;
  extension: string;
  hidden: boolean;
}

export interface IndexQuery {
  query: string;
  kind?: string;
  extension?: string;
  minSize?: number | null;
  maxSize?: number | null;
  modifiedAfter?: number | null;
  includeHidden?: boolean;
  limit?: number;
  offset?: number;
  sort?: 'relevance' | 'name' | 'size' | 'modified';
}

export interface IndexSearchResult {
  total: number;
  entries: IndexEntry[];
  elapsedMs: number;
}

export type CompareStatus = 'leftOnly' | 'rightOnly' | 'different' | 'same' | 'typeDiff';
export type CompareDirection = 'toRight' | 'toLeft';

export interface CompareEntry {
  relativePath: string;
  name: string;
  status: CompareStatus;
  isDir: boolean;
  leftIsDir: boolean;
  rightIsDir: boolean;
  leftExists: boolean;
  rightExists: boolean;
  leftPath: string | null;
  rightPath: string | null;
  leftSize: number;
  rightSize: number;
  leftModified: number;
  rightModified: number;
}

export interface CompareReport {
  leftRoot: string;
  rightRoot: string;
  entries: CompareEntry[];
  leftOnly: number;
  rightOnly: number;
  different: number;
  typeDiff: number;
  same: number;
  durationMs: number;
  errors: string[];
  truncated: boolean;
}

export interface CompareProgress {
  checked?: number;
  currentPath?: string;
  done?: boolean;
}

export interface CompareSyncResult {
  copied: number;
  errors: string[];
}

export interface CleanerFile {
  path: string;
  name: string;
  size: number;
  modified: number;
}

export interface CleanerChild {
  path: string;
  name: string;
  isDir: boolean;
  size: number;
  fileCount: number;
  modified: number;
}

export interface CleanerItem {
  path: string;
  name: string;
  ruleId: string;
  ruleLabel: string;
  size: number;
  fileCount: number;
  isDir: boolean;
  files: CleanerFile[];
}

export interface CleanerCategory {
  id: string;
  name: string;
  description: string;
  items: CleanerItem[];
  totalSize: number;
  fileCount: number;
}

export interface CleanerReport {
  categories: CleanerCategory[];
  totalSize: number;
  totalFiles: number;
  scanned: number;
  cancelled: boolean;
  durationMs: number;
  errors: string[];
}

export interface CleanerCleanFailure {
  path: string;
  error: string;
}

export interface CleanerCleanResult {
  freedSize: number;
  deletedFiles: number;
  cleanedItems: number;
  trashedItems: number;
  failed: CleanerCleanFailure[];
}
