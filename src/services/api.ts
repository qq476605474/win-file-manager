import { invoke } from '@tauri-apps/api/core';
import { convertFileSrc } from '@tauri-apps/api/core';
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog';
import { translateText } from '../utils/i18n';
import type {
  AppItem,
  ArchiveEntry,
  HistoryLogResult,
  TextPreview,
  ClipboardFiles,
  Conflict,
  DirListing,
  FileProps,
  HistoryResult,
  HistoryStatus,
  SidebarData,
  TrashEntry,
} from '../types';

export const api = {
  logClient: (message: string) => invoke<void>('client_log', { message }),
  setAppLanguage: (language: string) => invoke<void>('set_app_language', { language }),
  beginFileDrag: (paths: string[]) => invoke<void>('begin_file_drag', { paths }),
  getHome: () => invoke<string>('get_home'),
  takeOpenPaths: () => invoke<string[]>('take_open_paths'),
  listDir: (path: string) => invoke<DirListing>('list_dir', { path }),
  getSidebar: () => invoke<SidebarData>('get_sidebar'),
  listShared: () => invoke<import('../types').Entry[]>('list_shared'),
  ejectVolume: (path: string) => invoke<void>('eject_volume', { path }),
  completePath: (input: string) => invoke<string[]>('complete_path', { input }),
  getProperties: (path: string) => invoke<FileProps>('get_properties', { path }),
  createFolder: (parent: string, name: string) => invoke<string>('create_folder', { parent, name }),
  createFile: (parent: string, name: string) => invoke<string>('create_file', { parent, name }),
  renamePath: (path: string, newName: string) =>
    invoke<string>('rename_path', { path, newName }),
  createSymlink: (target: string, dir: string) =>
    invoke<string>('create_symlink', { target, dir }),
  planTransfer: (sources: string[], dest: string, op: 'copy' | 'move') =>
    invoke<Conflict[]>('plan_transfer', { sources, dest, op }),
  startTransfer: (req: {
    op: string;
    sources: string[];
    dest: string;
    decisions: Record<string, string>;
    speedLimitMb?: number;
  }) => invoke<string>('start_transfer', { req }),
  pauseTask: (taskId: string, pause: boolean) =>
    invoke<void>('pause_task', { taskId, pause }),
  cancelTask: (taskId: string) => invoke<void>('cancel_task', { taskId }),
  trashDelete: (paths: string[]) => invoke<TrashEntry[]>('trash_delete', { paths }),
  trashList: () => invoke<TrashEntry[]>('trash_list'),
  trashRestore: (ids: string[]) => invoke<string[]>('trash_restore', { ids }),
  trashPurge: (ids: string[]) => invoke<void>('trash_purge', { ids }),
  trashPurgeOld: (days: number) => invoke<number>('trash_purge_old', { days }),
  trashEmpty: () => invoke<void>('trash_empty'),
  permanentDelete: (paths: string[]) => invoke<void>('permanent_delete', { paths }),
  undo: () => invoke<HistoryResult>('undo'),
  redo: () => invoke<HistoryResult>('redo'),
  historyStatus: () => invoke<HistoryStatus>('history_status'),
  historyList: () => invoke<HistoryLogResult>('history_list'),
  setHistoryRecording: (enabled: boolean) =>
    invoke<void>('set_history_recording', { enabled }),
  searchStart: (root: string, query: string) =>
    invoke<string>('search_start', { root, query }),
  searchCancel: (searchId: string) => invoke<void>('search_cancel', { searchId }),
  watchDir: (path: string) => invoke<void>('watch_dir', { path }),
  clipboardSetFiles: (paths: string[], cut: boolean) =>
    invoke<void>('clipboard_set_files', { paths, cut }),
  clipboardGetFiles: () => invoke<ClipboardFiles>('clipboard_get_files'),
  clipboardMarkCutDone: () => invoke<void>('clipboard_mark_cut_done'),
  clipboardWriteText: (text: string) => invoke<void>('clipboard_write_text', { text }),
  clipboardReadText: () => invoke<string>('clipboard_read_text'),
  openPath: (path: string) => invoke<void>('open_path', { path }),
  openWith: (path: string, appPath: string) =>
    invoke<void>('open_with', { path, appPath }),
  openPaths: (paths: string[]) => invoke<void>('open_paths', { paths }),
  openWithMany: (paths: string[], appPath: string) =>
    invoke<void>('open_with_many', { paths, appPath }),
  renameMany: (items: { from: string; toName: string }[]) =>
    invoke<string[]>('rename_many', { items }),
  archiveList: (path: string, password?: string) =>
    invoke<ArchiveEntry[]>('archive_list', { path, password: password || null }),
  archiveExtract: (path: string, dest: string, entries?: string[], password?: string) =>
    invoke<number>('archive_extract', {
      path,
      dest,
      entries: entries ?? null,
      password: password || null,
    }),
  archiveVerifyPassword: (path: string, password: string) =>
    invoke<boolean>('archive_verify_password', { path, password }),
  archiveCompress: (sources: string[], destDir: string) =>
    invoke<string>('archive_compress', { sources, destDir }),
  archiveCompressAdvanced: (
    sources: string[],
    destDir: string,
    options: { format: string; password?: string; splitMb?: number; name?: string }
  ) =>
    invoke<string>('archive_compress_advanced', {
      sources,
      destDir,
      options: {
        format: options.format,
        password: options.password || null,
        splitMb: options.splitMb || 0,
        name: options.name || null,
      },
    }),
  archiveAddFiles: (path: string, files: string[], password?: string) =>
    invoke<void>('archive_add_files', { path, files, password: password || null }),
  archiveRemoveEntries: (path: string, names: string[], password?: string) =>
    invoke<void>('archive_remove_entries', { path, names, password: password || null }),
  archivePreviewEntry: (path: string, entry: string, password?: string) =>
    invoke<import('../types').ArchiveEntryPreview>('archive_preview_entry', {
      path,
      entry,
      password: password || null,
    }),
  openUrl: (url: string) => invoke<void>('open_url', { url }),
  setFileTags: (path: string, tags: string[]) =>
    invoke<void>('set_file_tags', { path, tags }),
  setFileComment: (path: string, comment: string) =>
    invoke<void>('set_file_comment', { path, comment }),
  setFileTime: (path: string, modifiedMs: number | null, accessedMs: number | null) =>
    invoke<void>('set_file_time', { path, modifiedMs, accessedMs }),
  dupStart: (root: string) => invoke<string>('dup_start', { root }),
  dupCancel: (id: string) => invoke<void>('dup_cancel', { id }),
  computeFileHash: (path: string, algo: string) =>
    invoke<string>('compute_file_hash', { path, algo }),
  setFileAttr: (path: string, hidden?: boolean | null, readonly?: boolean | null) =>
    invoke<void>('set_file_attr', {
      path,
      hidden: hidden ?? null,
      readonly: readonly ?? null,
    }),
  readTextPreview: (path: string, maxBytes?: number) =>
    invoke<TextPreview>('read_text_preview', { path, maxBytes: maxBytes ?? null }),
  listApps: () => invoke<AppItem[]>('list_apps'),
  revealInFinder: (path: string) => invoke<void>('reveal_in_finder', { path }),
  openTerminal: (path: string) => invoke<void>('open_terminal', { path }),
  quickLookToggle: (path: string) => invoke<boolean>('quick_look_toggle', { path }),
  closeQuickLook: () => invoke<void>('close_quick_look'),
  hasFullDiskAccess: () => invoke<boolean>('has_full_disk_access'),
  openFullDiskAccessSettings: () => invoke<void>('open_full_disk_access_settings'),
  loadSettings: () => invoke<unknown>('load_settings'),
  saveSettings: (settings: unknown) => invoke<void>('save_settings', { settings }),
  loadWindowStates: () => invoke<Record<string, unknown>>('load_window_states'),
  saveWindowState: (label: string, value: unknown) =>
    invoke<void>('save_window_state', { label, value }),
  removeWindowState: (label: string) => invoke<void>('remove_window_state', { label }),
  pathsSameVolume: (sources: string[], dest: string) =>
    invoke<boolean>('paths_same_volume', { sources, dest }),
  readHexPreview: (path: string, maxBytes?: number) =>
    invoke<import('../types').HexPreview>('read_hex_preview', { path, maxBytes: maxBytes ?? null }),
  readOfficePreview: (path: string) =>
    invoke<import('../types').OfficePreview>('read_office_preview', { path }),
  mediaMetadata: (path: string) =>
    invoke<import('../types').MetaItem[]>('media_metadata', { path }),
  writeTextFile: (path: string, content: string) =>
    invoke<void>('write_text_file', { path, content }),
  listShareServices: (paths: string[]) =>
    invoke<string[]>('list_share_services', { paths }),
  shareWithService: (paths: string[], index: number) =>
    invoke<void>('share_with_service', { paths, index }),
  setDefaultApp: (file: string, appPath: string) =>
    invoke<void>('set_default_app', { file, appPath }),
  takeServicePaths: () => invoke<string[]>('take_service_paths'),
  setRecentFiles: (language: string, files: string[]) =>
    invoke<void>('set_recent_files', { language, files }),
  remoteListConnections: () =>
    invoke<import('../types').RemoteConnection[]>('remote_list_connections'),
  remoteSaveConnection: (input: import('../types').RemoteConnectionInput) =>
    invoke<import('../types').RemoteConnection>('remote_save_connection', { input }),
  remoteDeleteConnection: (id: string) =>
    invoke<void>('remote_delete_connection', { id }),
  remoteDuplicateConnection: (id: string) =>
    invoke<import('../types').RemoteConnection>('remote_duplicate_connection', { id }),
  remoteTestConnection: (id: string) => invoke<string>('remote_test_connection', { id }),
  remoteListDir: (id: string, path: string) =>
    invoke<import('../types').RemoteEntry[]>('remote_list_dir', { id, path }),
  remoteCreateDir: (id: string, parent: string, name: string) =>
    invoke<void>('remote_create_dir', { id, parent, name }),
  remoteRename: (id: string, path: string, newName: string) =>
    invoke<void>('remote_rename', { id, path, newName }),
  remoteDelete: (id: string, paths: string[]) =>
    invoke<void>('remote_delete', { id, paths }),
  remoteUpload: (id: string, localPaths: string[], destPath: string) =>
    invoke<void>('remote_upload', { id, localPaths, destPath }),
  remoteDownload: (id: string, remotePaths: string[], localDir: string) =>
    invoke<void>('remote_download', { id, remotePaths, localDir }),
  remoteFetchTemp: (id: string, path: string) =>
    invoke<string>('remote_fetch_temp', { id, path }),
  remoteStartTransfer: (req: import('../types').RemoteTransferRequest) =>
    invoke<string>('remote_start_transfer', { req }),
  remotePingConnection: (id: string) => invoke<number>('remote_ping_connection', { id }),
  diskUsageScan: (root: string, topLimit?: number) =>
    invoke<import('../types').DiskUsageReport>('disk_usage_scan', {
      root,
      topLimit: topLimit ?? null,
    }),
  diskUsageCancel: () => invoke<void>('disk_usage_cancel'),
  diskUsageChildren: (path: string) =>
    invoke<import('../types').DiskUsageChild[]>('disk_usage_children', { path }),
  diskUsageChildrenCancel: () => invoke<void>('disk_usage_children_cancel'),
  cleanerScan: (includePersonal = false, categories: string[] = []) =>
    invoke<import('../types').CleanerReport>('cleaner_scan', {
      includePersonal,
      categories,
    }),
  cleanerCancel: () => invoke<void>('cleaner_cancel'),
  cleanerListChildren: (path: string) =>
    invoke<import('../types').CleanerChild[]>('cleaner_list_children', { path }),
  cleanerClean: (paths: string[], useTrash: boolean) =>
    invoke<import('../types').CleanerCleanResult>('cleaner_clean', { paths, useTrash }),
  cleanerGetWhitelist: () => invoke<string[]>('cleaner_get_whitelist'),
  cleanerAddWhitelist: (path: string) => invoke<string[]>('cleaner_add_whitelist', { path }),
  cleanerRemoveWhitelist: (path: string) =>
    invoke<string[]>('cleaner_remove_whitelist', { path }),
  indexStatus: () => invoke<import('../types').IndexStatus>('index_status'),
  indexRebuild: (root?: string | null, includeHidden?: boolean) =>
    invoke<void>('index_rebuild', {
      root: root ?? null,
      includeHidden: includeHidden ?? false,
    }),
  indexCancel: () => invoke<void>('index_cancel'),
  indexSearch: (query: import('../types').IndexQuery) =>
    invoke<import('../types').IndexSearchResult>('index_search', { query }),
  folderSize: (path: string) =>
    invoke<{ size: number; files: number; dirs: number }>('folder_size', { path }),
  folderSizeCancel: () => invoke<void>('folder_size_cancel'),
  compareFolders: (left: string, right: string, includeHidden = false, recursive = true) =>
    invoke<import('../types').CompareReport>('compare_folders', {
      left,
      right,
      includeHidden,
      recursive,
    }),
  compareCancel: () => invoke<void>('compare_cancel'),
  compareSync: (
    left: string,
    right: string,
    relativePaths: string[],
    direction: import('../types').CompareDirection
  ) =>
    invoke<import('../types').CompareSyncResult>('compare_sync', {
      left,
      right,
      relativePaths,
      direction,
    }),
};

export async function pickDirectory(title = '选择文件夹'): Promise<string | null> {
  try {
    const res = await openDialog({ directory: true, multiple: false, title: translateText(title) });
    return typeof res === 'string' ? res : null;
  } catch {
    return null;
  }
}

export function extractError(e: unknown): string {
  if (typeof e === 'string') return e;
  if (e && typeof e === 'object' && 'message' in e) {
    return String((e as { message: unknown }).message);
  }
  return String(e ?? '未知错误');
}

export function errorCode(e: unknown): string {
  if (e && typeof e === 'object' && 'code' in e) {
    return String((e as { code: unknown }).code);
  }
  return '';
}
export async function pickApplication(): Promise<string | null> {
  try {
    const res = await openDialog({
      multiple: false,
      directory: false,
      title: translateText('选择应用程序'),
      defaultPath: '/Applications',
      filters: [{ name: translateText('应用程序'), extensions: ['app'] }],
    });
    return typeof res === 'string' ? res : null;
  } catch {
    return null;
  }
}

export async function pickFiles(title = '选择文件'): Promise<string[]> {
  try {
    const res = await openDialog({ directory: false, multiple: true, title: translateText(title) });
    if (Array.isArray(res)) return res.filter((x): x is string => typeof x === 'string');
    return typeof res === 'string' ? [res] : [];
  } catch {
    return [];
  }
}

export function fileAssetUrl(path: string): string {
  return convertFileSrc(path);
}

export async function pickSavePath(
  title: string,
  defaultPath: string,
  filters?: { name: string; extensions: string[] }[]
): Promise<string | null> {
  try {
    const res = await saveDialog({
      title: translateText(title),
      defaultPath,
      filters: filters?.map((f) => ({ ...f, name: translateText(f.name) })),
    });
    return typeof res === 'string' ? res : null;
  } catch {
    return null;
  }
}
