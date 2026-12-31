use crate::fs_util::*;
use crate::history::{self, HistoryStatus, UndoOp};
use crate::platform;
use crate::search;
use crate::state::AppState;
use crate::transfer::{self, Conflict, TransferRequest};
use crate::trash::{self, TrashEntry};
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HistoryResult {
    pub message: String,
    pub status: HistoryStatus,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardFiles {
    pub paths: Vec<String>,
    pub cut: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppItem {
    pub name: String,
    pub path: String,
}

#[tauri::command]
pub fn client_log(state: State<'_, AppState>, message: String) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(state.data_dir.join("client.log"))
    {
        let _ = writeln!(f, "[{}] {}", now_millis(), message);
    }
}

#[tauri::command]
pub fn set_app_language(app: AppHandle, language: String) -> Result<(), AppError> {
    crate::menu::apply_language(&app, &language)
        .map_err(|e| AppError::new("IO_ERROR", e))
}

#[tauri::command]
pub fn get_home() -> String {
    normalize_display_path(&home_dir())
}

/// 把路径规范化为可打开的目录：目录原样使用，文件取其所在目录，不存在则返回 None
pub fn normalize_open_path(path: &Path) -> Option<String> {
    let target = if path.is_dir() {
        Some(path.to_path_buf())
    } else if path.is_file() {
        path.parent().map(|p| p.to_path_buf())
    } else {
        None
    }?;
    Some(normalize_display_path(&target))
}

/// 从命令行参数中解析要打开的路径（目录直接使用；文件则打开其所在目录）。
/// 忽略以 `-` 开头的参数（如 macOS 的 `-psn_...`）和不存在的路径。
pub fn extract_open_paths<I>(args: I, cwd: Option<&Path>) -> Vec<String>
where
    I: IntoIterator<Item = std::ffi::OsString>,
{
    let mut out: Vec<String> = Vec::new();
    for raw in args {
        let text = raw.to_string_lossy();
        let text = text.trim().trim_matches('"').trim();
        if text.is_empty() || text.starts_with('-') {
            continue;
        }
        let path = std::path::PathBuf::from(text);
        let path = if path.is_absolute() {
            path
        } else if let Some(dir) = cwd {
            dir.join(path)
        } else {
            path
        };
        if let Some(display) = normalize_open_path(&path) {
            if !out.contains(&display) {
                out.push(display);
            }
        }
    }
    out
}

#[tauri::command]
pub fn take_open_paths(state: State<'_, AppState>) -> Vec<String> {
    let mut queue = state.open_paths.lock().unwrap();
    std::mem::take(&mut *queue)
}

#[tauri::command]
pub fn list_dir(path: String) -> Result<DirListing, AppError> {
    crate::fs_util::list_dir(&path)
}

#[tauri::command]
pub fn list_shared() -> Result<Vec<Entry>, AppError> {
    let mut out = Vec::new();
    for (name, path) in platform::list_shared_dirs() {
        let p = Path::new(&path);
        let md = match fs::metadata(p) {
            Ok(m) if m.is_dir() => m,
            _ => continue,
        };
        out.push(Entry {
            name,
            path: normalize_display_path(p),
            is_dir: true,
            is_symlink: false,
            size: 0,
            modified: millis(md.modified()),
            created: millis(md.created()),
            is_hidden: false,
            readonly: false,
            extension: String::new(),
        });
    }
    Ok(out)
}

#[tauri::command]
pub fn get_sidebar() -> Result<SidebarData, AppError> {
    Ok(platform::sidebar())
}

#[tauri::command]
pub fn complete_path(input: String) -> Result<Vec<String>, AppError> {
    let raw = input.trim().to_string();
    let sep = std::path::MAIN_SEPARATOR;
    if raw.is_empty() || raw == "~" {
        let home = home_dir();
        return Ok(vec![format!("{}{}", home.to_string_lossy(), sep)]);
    }
    let path = resolve_input(&raw);
    let is_drive_only = raw.len() == 2
        && raw.as_bytes()[0].is_ascii_alphabetic()
        && raw.as_bytes()[1] == b':';
    let (dir, prefix) = if raw.ends_with('/') || raw.ends_with('\\') || is_drive_only {
        (path.clone(), String::new())
    } else {
        (
            path.parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(home_dir),
            path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
        )
    };
    let prefix_lower = prefix.to_lowercase();
    let mut out: Vec<String> = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for item in rd.flatten() {
            let p = item.path();
            if !p.is_dir() {
                continue;
            }
            let name = item.file_name().to_string_lossy().to_string();
            if name.starts_with('.') && !prefix.starts_with('.') {
                continue;
            }
            if prefix.is_empty() || name.to_lowercase().starts_with(&prefix_lower) {
                out.push(format!("{}{}", p.to_string_lossy(), sep));
            }
        }
    }
    out.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    out.truncate(50);
    Ok(out)
}

#[tauri::command]
pub fn get_properties(path: String) -> Result<FileProps, AppError> {
    file_props(&resolve_input(&path))
}

#[tauri::command]
pub fn create_folder(
    state: State<'_, AppState>,
    parent: String,
    name: String,
) -> Result<String, AppError> {
    validate_name(&name)?;
    let dir = resolve_input(&parent);
    if !dir.is_dir() {
        return Err(AppError::new("NOT_A_DIRECTORY", "当前不是文件夹"));
    }
    let target = dir.join(&name);
    if path_exists(&target) {
        return Err(AppError::new("ALREADY_EXISTS", format!("“{}”已存在", name)));
    }
    fs::create_dir(&target).map_err(AppError::from)?;
    let s = normalize_display_path(&target);
    history::record(&state, UndoOp::CreateDir { path: s.clone() });
    Ok(s)
}

#[tauri::command]
pub fn create_file(
    state: State<'_, AppState>,
    parent: String,
    name: String,
) -> Result<String, AppError> {
    validate_name(&name)?;
    let dir = resolve_input(&parent);
    if !dir.is_dir() {
        return Err(AppError::new("NOT_A_DIRECTORY", "当前不是文件夹"));
    }
    let target = dir.join(&name);
    if path_exists(&target) {
        return Err(AppError::new("ALREADY_EXISTS", format!("“{}”已存在", name)));
    }
    fs::File::create(&target).map_err(AppError::from)?;
    let s = normalize_display_path(&target);
    history::record(&state, UndoOp::NewFile { path: s.clone() });
    Ok(s)
}

#[tauri::command]
pub fn rename_path(
    state: State<'_, AppState>,
    path: String,
    new_name: String,
) -> Result<String, AppError> {
    validate_name(&new_name)?;
    let src = resolve_input(&path);
    let parent = src
        .parent()
        .ok_or_else(|| AppError::new("INVALID_NAME", "无法重命名根目录"))?;
    let target = parent.join(&new_name);
    let src_s = normalize_display_path(&src);
    let target_s = normalize_display_path(&target);
    if src_s == target_s {
        return Ok(target_s);
    }
    if path_exists(&target) {
        return Err(AppError::new(
            "ALREADY_EXISTS",
            format!("“{}”已存在", new_name),
        ));
    }
    fs::rename(&src, &target).map_err(AppError::from)?;
    history::record(
        &state,
        UndoOp::Rename {
            from: src_s,
            to: target_s.clone(),
        },
    );
    Ok(target_s)
}

#[tauri::command]
pub fn create_symlink(target: String, dir: String) -> Result<String, AppError> {
    let src = resolve_input(&target);
    if !path_exists(&src) {
        return Err(AppError::new("NOT_FOUND", "目标不存在"));
    }
    let parent = resolve_input(&dir);
    if !parent.is_dir() {
        return Err(AppError::new("NOT_A_DIRECTORY", "当前不是文件夹"));
    }
    let name = src
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "链接".to_string());
    let link_path = unique_path(&parent.join(format!("{} - 快捷方式", name)));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&src, &link_path).map_err(AppError::from)?;
    }
    #[cfg(windows)]
    {
        if src.is_dir() {
            std::os::windows::fs::symlink_dir(&src, &link_path).map_err(AppError::from)?;
        } else {
            std::os::windows::fs::symlink_file(&src, &link_path).map_err(AppError::from)?;
        }
    }
    Ok(normalize_display_path(&link_path))
}

#[tauri::command]
pub fn plan_transfer(
    sources: Vec<String>,
    dest: String,
    op: String,
) -> Result<Vec<Conflict>, AppError> {
    transfer::plan_transfer(&sources, &dest, &op)
}

#[tauri::command]
pub fn start_transfer(
    app: AppHandle,
    state: State<'_, AppState>,
    req: TransferRequest,
) -> Result<String, AppError> {
    transfer::start_transfer(app, state.history.clone(), state.tasks.clone(), req)
}

#[tauri::command]
pub fn pause_task(state: State<'_, AppState>, task_id: String, pause: bool) {
    let tasks = state.tasks.lock().unwrap();
    if let Some(ctrl) = tasks.get(&task_id) {
        let cur = ctrl.load(Ordering::SeqCst);
        if cur != 2 {
            ctrl.store(if pause { 1 } else { 0 }, Ordering::SeqCst);
        }
    }
}

#[tauri::command]
pub fn cancel_task(state: State<'_, AppState>, task_id: String) {
    let tasks = state.tasks.lock().unwrap();
    if let Some(ctrl) = tasks.get(&task_id) {
        ctrl.store(2, Ordering::SeqCst);
    }
}

#[tauri::command]
pub fn trash_delete(
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<Vec<TrashEntry>, AppError> {
    let mut journal = state.journal.lock().unwrap();
    let done = trash::do_trash(&paths, &mut journal, &state.data_dir);
    drop(journal);
    if !done.is_empty() {
        history::record(
            &state,
            UndoOp::Trash {
                originals: done.iter().map(|e| e.original_path.clone()).collect(),
            },
        );
    }
    Ok(done)
}

#[tauri::command]
pub fn trash_list(state: State<'_, AppState>) -> Result<Vec<TrashEntry>, AppError> {
    let journal = state.journal.lock().unwrap();
    Ok(journal
        .iter()
        .filter(|e| path_exists(Path::new(&e.trashed_path)))
        .cloned()
        .collect())
}

#[tauri::command]
pub fn trash_restore(state: State<'_, AppState>, ids: Vec<String>) -> Result<Vec<String>, AppError> {
    let mut journal = state.journal.lock().unwrap();
    Ok(trash::restore_entries(&ids, &mut journal, &state.data_dir))
}

#[tauri::command]
pub fn trash_purge(state: State<'_, AppState>, ids: Vec<String>) -> Result<(), AppError> {
    let mut journal = state.journal.lock().unwrap();
    trash::purge_entries(&ids, &mut journal, &state.data_dir);
    Ok(())
}

#[tauri::command]
pub fn trash_purge_old(state: State<'_, AppState>, days: u64) -> Result<usize, AppError> {
    let mut journal = state.journal.lock().unwrap();
    let removed = trash::purge_older_than(&mut journal, &state.data_dir, days);
    Ok(removed)
}

#[tauri::command]
pub fn trash_empty(state: State<'_, AppState>) -> Result<(), AppError> {
    let mut journal = state.journal.lock().unwrap();
    trash::empty(&mut journal, &state.data_dir);
    Ok(())
}

#[tauri::command]
pub fn permanent_delete(paths: Vec<String>) -> Result<(), AppError> {
    let mut first_err: Option<AppError> = None;
    for p in paths {
        let path = resolve_input(&p);
        if let Err(e) = remove_any(&path) {
            if first_err.is_none() {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| normalize_display_path(&path));
                first_err = Some(AppError::new(
                    e.code.clone(),
                    format!("无法删除「{}」：{}", name, e.message),
                ));
            }
        }
    }
    match first_err {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

#[tauri::command]
pub fn undo(state: State<'_, AppState>) -> Result<HistoryResult, AppError> {
    let message = history::undo(&state)?;
    Ok(HistoryResult {
        message,
        status: history::status(&state),
    })
}

#[tauri::command]
pub fn redo(state: State<'_, AppState>) -> Result<HistoryResult, AppError> {
    let message = history::redo(&state)?;
    Ok(HistoryResult {
        message,
        status: history::status(&state),
    })
}

#[tauri::command]
pub fn history_status(state: State<'_, AppState>) -> HistoryStatus {
    history::status(&state)
}

#[tauri::command]
pub fn search_start(
    app: AppHandle,
    state: State<'_, AppState>,
    root: String,
    query: String,
) -> Result<String, AppError> {
    if query.trim().is_empty() {
        return Err(AppError::new("INVALID_ARGS", "搜索内容不能为空"));
    }
    search::start(app, state.searches.clone(), root, query)
}

#[tauri::command]
pub fn search_cancel(state: State<'_, AppState>, search_id: String) {
    search::cancel(&state.searches, &search_id);
}

#[tauri::command]
pub fn watch_dir(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<(), AppError> {
    use notify::Watcher;
    if path == "trash://" || path.is_empty() {
        return Ok(());
    }
    let p = resolve_input(&path);
    if !p.is_dir() {
        return Ok(());
    }
    // 支持同时监听多个目录（双栏、多标签、多窗口），而不是只监听最后一个
    let mut watcher_guard = state.watcher.lock().unwrap();
    let mut watched = state.watched_paths.lock().unwrap();
    if watcher_guard.is_none() {
        let (tx, rx) = std::sync::mpsc::channel::<std::path::PathBuf>();
        let watcher =
            notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
                if let Ok(ev) = res {
                    for p in ev.paths {
                        let _ = tx.send(p);
                    }
                }
            })
            .map_err(|e| AppError::new("IO_ERROR", format!("无法监听目录: {}", e)))?;
        // 先保持 watcher 存活，再启动事件分发线程
        let watched_for_thread = state.watched_paths.clone();
        let app_handle = app.clone();
        std::thread::spawn(move || {
            use tauri::Emitter;
            while let Ok(first) = rx.recv() {
                let mut changed = vec![first];
                while let Ok(p) =
                    rx.recv_timeout(std::time::Duration::from_millis(160))
                {
                    changed.push(p);
                }
                let roots: Vec<(std::path::PathBuf, String)> = {
                    let map = watched_for_thread.lock().unwrap();
                    map.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
                };
                let mut emitted: HashSet<String> = HashSet::new();
                for (root, disp) in roots {
                    let touched = changed
                        .iter()
                        .any(|c| c == &root || c.starts_with(&root));
                    if touched && emitted.insert(disp.clone()) {
                        let _ = app_handle.emit(
                            "fs-changed",
                            serde_json::json!({ "path": disp }),
                        );
                    }
                }
            }
        });
        *watcher_guard = Some(watcher);
    }
    if !watched.contains_key(&p) {
        watcher_guard
            .as_mut()
            .unwrap()
            .watch(&p, notify::RecursiveMode::NonRecursive)
            .map_err(|e| AppError::new("IO_ERROR", format!("无法监听目录: {}", e)))?;
        let display = normalize_display_path(&p);
        watched.insert(p, display);
    }
    Ok(())
}

#[tauri::command]
pub fn clipboard_set_files(
    state: State<'_, AppState>,
    paths: Vec<String>,
    cut: bool,
) -> Result<(), AppError> {
    platform::clipboard_set_files(&paths)?;
    let mut c = state.clipboard.lock().unwrap();
    c.paths = paths;
    c.cut = cut;
    Ok(())
}

#[tauri::command]
pub fn clipboard_get_files(state: State<'_, AppState>) -> Result<ClipboardFiles, AppError> {
    let mut paths: Vec<String> = platform::clipboard_get_files()?
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect();
    let (state_paths, state_cut) = {
        let c = state.clipboard.lock().unwrap();
        (c.paths.clone(), c.cut)
    };
    #[cfg(target_os = "linux")]
    if paths.is_empty() && !state_paths.is_empty() {
        // 没有 xclip / 系统剪贴板不含文件 URI 时，回退到应用内剪贴板；
        // 但如果系统剪贴板里是外部复制来的普通文本，则不复用旧的文件列表。
        let has_plain_text = platform::clipboard_read_text()
            .map(|t| !t.trim().is_empty())
            .unwrap_or(false);
        if !has_plain_text {
            paths = state_paths.clone();
        }
    }
    let cut = state_cut
        && !state_paths.is_empty()
        && {
            let mut a = state_paths.clone();
            let mut b = paths.clone();
            a.sort();
            b.sort();
            a == b
        };
    Ok(ClipboardFiles { paths, cut })
}

#[tauri::command]
pub fn clipboard_mark_cut_done(state: State<'_, AppState>) {
    let mut c = state.clipboard.lock().unwrap();
    c.cut = false;
    c.paths.clear();
    drop(c);
    platform::clear_clipboard();
}

#[tauri::command]
pub fn open_path(path: String) -> Result<(), AppError> {
    platform::open_path(&resolve_input(&path).to_string_lossy())
}

#[tauri::command]
pub fn open_with(path: String, app_path: String) -> Result<(), AppError> {
    platform::open_with(&resolve_input(&path).to_string_lossy(), &app_path)
}

#[tauri::command]
pub fn open_paths(paths: Vec<String>) -> Result<(), AppError> {
    let mut first_err: Option<AppError> = None;
    for p in paths {
        if let Err(e) = platform::open_path(&resolve_input(&p).to_string_lossy()) {
            if first_err.is_none() {
                first_err = Some(e);
            }
        }
    }
    match first_err {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

#[tauri::command]
pub fn open_with_many(paths: Vec<String>, app_path: String) -> Result<(), AppError> {
    let mut first_err: Option<AppError> = None;
    for p in paths {
        if let Err(e) = platform::open_with(&resolve_input(&p).to_string_lossy(), &app_path) {
            if first_err.is_none() {
                first_err = Some(e);
            }
        }
    }
    match first_err {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

fn thumb_hash(input: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in input {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn generate_thumbnail(data_dir: &Path, raw_path: &str, size: u32) -> Result<String, AppError> {
    let path = resolve_input(raw_path);
    let md = fs::metadata(&path).map_err(AppError::from)?;
    if !md.is_file() {
        return Err(AppError::new("INVALID_ARGS", "仅支持文件缩略图"));
    }
    let modified = millis(md.modified());
    let len = md.len();
    let size = size.clamp(32, 512);
    let key = format!("{}|{}|{}|{}", path.to_string_lossy(), modified, len, size);
    let hash = thumb_hash(key.as_bytes());
    let cache_dir = data_dir.join("thumbnails");
    let _ = fs::create_dir_all(&cache_dir);
    let cache_path = cache_dir.join(format!("{:016x}.png", hash));

    let bytes = if cache_path.exists() {
        fs::read(&cache_path).map_err(AppError::from)?
    } else {
        #[cfg(target_os = "macos")]
        {
            let tmp_dir = cache_dir.join(format!(".tmp-{}-{}", hash, now_millis()));
            fs::create_dir_all(&tmp_dir).map_err(AppError::from)?;
            let status = std::process::Command::new("qlmanage")
                .arg("-t")
                .arg("-s")
                .arg(size.to_string())
                .arg("-o")
                .arg(&tmp_dir)
                .arg(&path)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
            let mut produced: Option<std::path::PathBuf> = None;
            if status.map(|s| s.success()).unwrap_or(false) {
                if let Ok(rd) = fs::read_dir(&tmp_dir) {
                    for item in rd.flatten() {
                        let p = item.path();
                        if p.extension()
                            .map(|e| e.eq_ignore_ascii_case("png"))
                            .unwrap_or(false)
                        {
                            produced = Some(p);
                            break;
                        }
                    }
                }
            }
            let Some(produced_path) = produced else {
                let _ = fs::remove_dir_all(&tmp_dir);
                return Err(AppError::new("THUMBNAIL_FAILED", "无法生成缩略图"));
            };
            let out = fs::read(&produced_path).map_err(AppError::from)?;
            let _ = fs::remove_dir_all(&tmp_dir);
            let _ = fs::write(&cache_path, &out);
            out
        }
        #[cfg(target_os = "linux")]
        {
            // Linux 下使用 ffmpeg 生成图片 / 视频首帧缩略图；图片处理失败时再尝试 gdk-pixbuf-thumbnailer
            let tmp = cache_dir.join(format!(".tmp-{}-{}.png", hash, now_millis()));
            let usable = |p: &std::path::Path| {
                p.metadata().map(|m| m.len() > 0).unwrap_or(false)
            };
            let mut ok = false;
            if let Ok(status) = std::process::Command::new("ffmpeg")
                .args(["-y", "-loglevel", "error", "-i"])
                .arg(&path)
                .arg("-vf")
                .arg(format!(
                    "scale={s}:{s}:force_original_aspect_ratio=decrease",
                    s = size
                ))
                .args(["-frames:v", "1"])
                .arg(&tmp)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
            {
                if status.success() && usable(&tmp) {
                    ok = true;
                }
            }
            if !ok {
                let _ = fs::remove_file(&tmp);
                if let Ok(status) = std::process::Command::new("gdk-pixbuf-thumbnailer")
                    .arg("-s")
                    .arg(size.to_string())
                    .arg(&path)
                    .arg(&tmp)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status()
                {
                    if status.success() && usable(&tmp) {
                        ok = true;
                    }
                }
            }
            if !ok {
                let _ = fs::remove_file(&tmp);
                return Err(AppError::new("THUMBNAIL_FAILED", "无法生成缩略图"));
            }
            let out = fs::read(&tmp).map_err(AppError::from)?;
            let _ = fs::remove_file(&tmp);
            let _ = fs::write(&cache_path, &out);
            out
        }
        #[cfg(target_os = "windows")]
        {
            // Windows 下通过 WinRT StorageFile.GetThumbnailAsync 调用系统缩略图提供程序
            // （支持图片、视频以及已安装编解码器/处理程序的文件），再由 System.Drawing 转存为 PNG。
            const THUMB_PS: &str = r#"param([string]$Path, [int]$Size, [string]$Out)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
Add-Type -AssemblyName System.Drawing
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
function Await($WinRtTask, $ResultType) {
  $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
  $netTask = $asTask.Invoke($null, @($WinRtTask))
  $netTask.Wait(-1) | Out-Null
  $netTask.Result
}
[void][Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime]
$file = Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync($Path)) ([Windows.Storage.StorageFile])
$thumb = Await ($file.GetThumbnailAsync([Windows.Storage.FileProperties.ThumbnailMode]::PicturesView, [uint32]$Size, [Windows.Storage.FileProperties.ThumbnailOptions]::UseCurrentScale)) ([Windows.Storage.FileProperties.StorageItemThumbnail])
if ($null -eq $thumb) { exit 2 }
$stream = [System.IO.WindowsRuntimeStreamExtensions]::AsStreamForRead($thumb)
$ms = New-Object System.IO.MemoryStream
$stream.CopyTo($ms)
$ms.Position = 0
$img = [System.Drawing.Image]::FromStream($ms)
$img.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$img.Dispose()
$ms.Dispose()
$stream.Dispose()
"#;
            let helper = data_dir.join("windows-thumb.ps1");
            let _ = fs::write(&helper, THUMB_PS);
            let tmp = cache_dir.join(format!(".tmp-{}-{}.png", hash, now_millis()));
            let _ = fs::remove_file(&tmp);
            let size_s = size.to_string();
            let helper_s = helper.to_string_lossy().to_string();
            let path_s = path.to_string_lossy().to_string();
            let tmp_s = tmp.to_string_lossy().to_string();
            let ok = crate::win::hidden_output(
                "powershell.exe",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                    &helper_s,
                    "-Path",
                    &path_s,
                    "-Size",
                    &size_s,
                    "-Out",
                    &tmp_s,
                ],
            )
            .map(|_| tmp.metadata().map(|m| m.len() > 0).unwrap_or(false))
            .unwrap_or(false);
            if !ok {
                let _ = fs::remove_file(&tmp);
                return Err(AppError::new("THUMBNAIL_FAILED", "无法生成缩略图"));
            }
            let out = fs::read(&tmp).map_err(AppError::from)?;
            let _ = fs::remove_file(&tmp);
            let _ = fs::write(&cache_path, &out);
            out
        }
        #[cfg(all(
            not(target_os = "macos"),
            not(target_os = "linux"),
            not(target_os = "windows")
        ))]
        {
            return Err(AppError::new("UNSUPPORTED", "当前平台暂不支持缩略图"));
        }
    };

    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok(format!("data:image/png;base64,{}", b64))
}

#[tauri::command]
pub async fn get_thumbnail(
    state: State<'_, AppState>,
    path: String,
    size: u32,
) -> Result<String, AppError> {
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || generate_thumbnail(&data_dir, &path, size))
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn list_apps() -> Vec<AppItem> {
    platform::list_apps()
        .into_iter()
        .map(|(name, path)| AppItem { name, path })
        .collect()
}

#[tauri::command]
pub fn reveal_in_finder(path: String) -> Result<(), AppError> {
    platform::reveal(&resolve_input(&path).to_string_lossy())
}

#[tauri::command]
pub fn open_terminal(path: String) -> Result<(), AppError> {
    platform::open_terminal(&resolve_input(&path).to_string_lossy())
}

#[tauri::command]
pub fn quick_look_toggle(state: State<'_, AppState>, path: String) -> Result<bool, AppError> {
    platform::quick_look_toggle(&state, &resolve_input(&path).to_string_lossy())
}

#[tauri::command]
pub fn close_quick_look(state: State<'_, AppState>) {
    platform::close_quick_look(&state);
}

#[tauri::command]
pub fn eject_volume(path: String) -> Result<(), AppError> {
    platform::eject_volume(&path)
}

#[tauri::command]
pub fn has_full_disk_access() -> bool {
    platform::has_full_disk_access()
}

#[tauri::command]
pub fn open_full_disk_access_settings() -> Result<(), AppError> {
    platform::open_full_disk_access_settings()
}

fn settings_path(state: &AppState) -> std::path::PathBuf {
    state.data_dir.join("settings.json")
}

#[tauri::command]
pub fn load_settings(state: State<'_, AppState>) -> Result<Value, AppError> {
    let _guard = state.settings_lock.lock().unwrap();
    match fs::read_to_string(settings_path(&state)) {
        Ok(s) => Ok(serde_json::from_str(&s).unwrap_or(Value::Null)),
        Err(_) => Ok(Value::Null),
    }
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: Value) -> Result<(), AppError> {
    let _guard = state.settings_lock.lock().unwrap();
    let s = serde_json::to_string_pretty(&settings).unwrap_or_else(|_| "{}".to_string());
    fs::write(settings_path(&state), s).map_err(AppError::from)
}

fn state_file_path(state: &AppState) -> std::path::PathBuf {
    state.data_dir.join("state.json")
}

fn read_state_file(state: &AppState) -> Value {
    fs::read_to_string(state_file_path(state))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .unwrap_or_else(|| serde_json::json!({ "windows": {} }))
}

#[tauri::command]
pub fn load_window_states(state: State<'_, AppState>) -> Result<HashMap<String, Value>, AppError> {
    let _guard = state.state_file_lock.lock().unwrap();
    let v = read_state_file(&state);
    let mut out = HashMap::new();
    if let Some(obj) = v.get("windows").and_then(|w| w.as_object()) {
        for (k, val) in obj {
            out.insert(k.clone(), val.clone());
        }
    }
    Ok(out)
}

#[tauri::command]
pub fn save_window_state(
    state: State<'_, AppState>,
    label: String,
    value: Value,
) -> Result<(), AppError> {
    let _guard = state.state_file_lock.lock().unwrap();
    let mut v = read_state_file(&state);
    if !v.is_object() {
        v = serde_json::json!({ "windows": {} });
    }
    let windows = v
        .as_object_mut()
        .unwrap()
        .entry("windows".to_string())
        .or_insert_with(|| serde_json::json!({}));
    if let Some(map) = windows.as_object_mut() {
        map.insert(label, value);
    }
    let s = serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".to_string());
    fs::write(state_file_path(&state), s).map_err(AppError::from)
}

#[tauri::command]
pub fn remove_window_state(state: State<'_, AppState>, label: String) -> Result<(), AppError> {
    let _guard = state.state_file_lock.lock().unwrap();
    let mut v = read_state_file(&state);
    if let Some(map) = v
        .get_mut("windows")
        .and_then(|w| w.as_object_mut())
    {
        map.remove(&label);
    }
    let s = serde_json::to_string_pretty(&v).unwrap_or_else(|_| "{}".to_string());
    fs::write(state_file_path(&state), s).map_err(AppError::from)
}

#[cfg(test)]
mod thumbnail_tests {
    use super::*;

    #[test]
    fn generate_thumbnail_creates_data_url() {
        let dir = std::env::temp_dir().join(format!("fm-thumb-test-{}", now_millis()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("app-icon.png");
        let url = generate_thumbnail(&dir, &src.to_string_lossy(), 128).unwrap();
        assert!(url.starts_with("data:image/png;base64,"));
        assert!(url.len() > 1000);
        // 第二次应命中缓存
        let url2 = generate_thumbnail(&dir, &src.to_string_lossy(), 128).unwrap();
        assert_eq!(url, url2);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/* ---------------- 第二批命令：压缩包 / 批量重命名 / 重复文件 / 哈希 / 属性 ---------------- */

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameItem {
    pub from: String,
    pub to_name: String,
}

#[tauri::command]
pub fn rename_many(
    state: State<'_, AppState>,
    items: Vec<RenameItem>,
) -> Result<Vec<String>, AppError> {
    if items.is_empty() {
        return Ok(vec![]);
    }
    let mut source_set = std::collections::HashSet::new();
    for it in &items {
        source_set.insert(resolve_input(&it.from));
    }
    let mut pairs: Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::new();
    let mut target_set = std::collections::HashSet::new();
    for it in &items {
        validate_name(&it.to_name)?;
        let src = resolve_input(&it.from);
        if !path_exists(&src) {
            return Err(AppError::new("NOT_FOUND", format!("{} 不存在", it.from)));
        }
        let parent = src
            .parent()
            .ok_or_else(|| AppError::new("INVALID_NAME", "无法重命名根目录"))?;
        let target = parent.join(&it.to_name);
        if src == target {
            continue;
        }
        if !source_set.contains(&target) && path_exists(&target) {
            return Err(AppError::new(
                "ALREADY_EXISTS",
                format!("“{}”已存在", it.to_name),
            ));
        }
        if !target_set.insert(target.clone()) {
            return Err(AppError::new("ALREADY_EXISTS", "存在重复的目标名称"));
        }
        pairs.push((src, target));
    }
    if pairs.is_empty() {
        return Ok(vec![]);
    }

    // 第一阶段：全部改到临时名，避免名称互换/链式改名冲突
    let mut temps: Vec<std::path::PathBuf> = Vec::new();
    for (i, (src, _)) in pairs.iter().enumerate() {
        let parent = src.parent().unwrap();
        let temp = parent.join(format!(".fm-rename-tmp-{}-{}", now_millis(), i));
        if let Err(e) = fs::rename(src, &temp) {
            for (j, (orig, _)) in pairs.iter().enumerate().take(i) {
                let _ = fs::rename(&temps[j], orig);
            }
            return Err(AppError::from(e));
        }
        temps.push(temp);
    }

    // 第二阶段：临时名改为目标名，失败则回滚
    for (i, (_, target)) in pairs.iter().enumerate() {
        if let Err(e) = fs::rename(&temps[i], target) {
            for j in i..pairs.len() {
                let _ = fs::rename(&temps[j], &pairs[j].0);
            }
            for j in 0..i {
                let _ = fs::rename(&pairs[j].1, &pairs[j].0);
            }
            return Err(AppError::from(e));
        }
    }

    let recorded: Vec<(String, String)> = pairs
        .iter()
        .map(|(s, t)| (normalize_display_path(s), normalize_display_path(t)))
        .collect();
    history::record(&state, UndoOp::BatchRename { pairs: recorded });
    Ok(pairs
        .iter()
        .map(|(_, t)| normalize_display_path(t))
        .collect())
}

#[tauri::command]
pub fn begin_file_drag(window: tauri::WebviewWindow, paths: Vec<String>) -> Result<(), AppError> {
    let w = window.clone();
    window
        .run_on_main_thread(move || {
            let _ = platform::start_drag(&w, paths);
        })
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))
}

#[tauri::command]
pub async fn archive_list(
    path: String,
    password: Option<String>,
) -> Result<Vec<crate::archive::ArchiveEntry>, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::archive::list(&path, password.as_deref())
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn archive_extract(
    app: AppHandle,
    path: String,
    dest: String,
    entries: Option<Vec<String>>,
    password: Option<String>,
) -> Result<usize, AppError> {
    let task_id = format!("a{}", now_millis());
    tauri::async_runtime::spawn_blocking(move || {
        crate::archive::extract(&app, &task_id, &path, &dest, entries, password.as_deref())
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn archive_verify_password(path: String, password: String) -> Result<bool, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::archive::verify_password(&path, &password)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn archive_compress(
    app: AppHandle,
    sources: Vec<String>,
    dest_dir: String,
) -> Result<String, AppError> {
    let task_id = format!("a{}", now_millis());
    tauri::async_runtime::spawn_blocking(move || {
        crate::archive::compress(&app, &task_id, &sources, &dest_dir)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn archive_compress_advanced(
    app: AppHandle,
    sources: Vec<String>,
    dest_dir: String,
    options: crate::archive::CompressOptions,
) -> Result<String, AppError> {
    let task_id = format!("a{}", now_millis());
    tauri::async_runtime::spawn_blocking(move || {
        crate::archive::compress_advanced(&app, &task_id, &sources, &dest_dir, &options)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn archive_add_files(
    path: String,
    files: Vec<String>,
    password: Option<String>,
) -> Result<(), AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        let lower = path.to_lowercase();
        if lower.ends_with(".7z") {
            crate::archive::add_files_to_7z(&path, &files, password.as_deref())
        } else {
            crate::archive::add_files_to_zip(&path, &files)
        }
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn archive_remove_entries(
    path: String,
    names: Vec<String>,
    password: Option<String>,
) -> Result<(), AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        let lower = path.to_lowercase();
        if lower.ends_with(".7z") {
            crate::archive::remove_entries_from_7z(&path, &names, password.as_deref())
        } else {
            crate::archive::remove_entries_from_zip(&path, &names)
        }
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn dup_start(
    app: AppHandle,
    state: State<'_, AppState>,
    root: String,
) -> Result<String, AppError> {
    crate::tools::start_duplicates(app, state.searches.clone(), root)
}

#[tauri::command]
pub fn dup_cancel(state: State<'_, AppState>, id: String) {
    search::cancel(&state.searches, &id);
}

#[tauri::command]
pub async fn compute_file_hash(path: String, algo: String) -> Result<String, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::tools::compute_hash(&resolve_input(&path), &algo)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn set_file_attr(
    path: String,
    hidden: Option<bool>,
    readonly: Option<bool>,
) -> Result<(), AppError> {
    crate::tools::set_attributes(&path, hidden, readonly)
}

#[tauri::command]
pub fn read_text_preview(
    path: String,
    max_bytes: Option<u32>,
) -> Result<crate::tools::TextPreview, AppError> {
    crate::tools::read_text_preview(&path, max_bytes)
}


#[tauri::command]
pub fn history_list(state: State<'_, AppState>) -> history::HistoryLogResult {
    history::list(&state)
}

#[tauri::command]
pub fn set_history_recording(state: State<'_, AppState>, enabled: bool) {
    history::set_recording(&state, enabled);
}

#[tauri::command]
pub fn open_url(url: String) -> Result<(), AppError> {
    platform::open_url(&url)
}

#[tauri::command]
pub fn set_file_tags(path: String, tags: Vec<String>) -> Result<(), AppError> {
    crate::tools::write_tags(&path, &tags)
}

#[tauri::command]
pub fn set_file_comment(path: String, comment: String) -> Result<(), AppError> {
    crate::tools::write_comment(&path, &comment)
}

#[tauri::command]
pub fn set_file_time(
    path: String,
    modified_ms: Option<i64>,
    accessed_ms: Option<i64>,
) -> Result<(), AppError> {
    crate::tools::set_times(&path, modified_ms, accessed_ms)
}

#[tauri::command]
pub fn paths_same_volume(sources: Vec<String>, dest: String) -> bool {
    crate::extras::paths_same_volume(&sources, &dest)
}

#[tauri::command]
pub fn read_hex_preview(
    path: String,
    max_bytes: Option<u32>,
) -> Result<crate::extras::HexPreview, AppError> {
    crate::extras::read_hex_preview(&path, max_bytes)
}

#[tauri::command]
pub async fn read_office_preview(path: String) -> Result<crate::extras::OfficePreview, AppError> {
    tauri::async_runtime::spawn_blocking(move || crate::extras::read_office_preview(&path))
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn media_metadata(path: String) -> Result<Vec<crate::extras::MetaItem>, AppError> {
    crate::extras::media_metadata(&path)
}

#[tauri::command]
pub fn write_text_file(path: String, content: String) -> Result<(), AppError> {
    crate::extras::write_text_file(&path, &content)
}

#[tauri::command]
pub async fn archive_preview_entry(
    path: String,
    entry: String,
    password: Option<String>,
) -> Result<crate::extras::ArchiveEntryPreview, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::extras::archive_preview_entry(&path, &entry, password.as_deref())
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn list_share_services(paths: Vec<String>) -> Result<Vec<String>, AppError> {
    platform::list_share_services(&paths)
}

#[tauri::command]
pub fn share_with_service(paths: Vec<String>, index: usize) -> Result<(), AppError> {
    platform::share_with_service(&paths, index)
}

#[tauri::command]
pub async fn set_default_app(file: String, app_path: String) -> Result<(), AppError> {
    tauri::async_runtime::spawn_blocking(move || platform::set_default_app(&file, &app_path))
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn take_service_paths() -> Vec<String> {
    platform::take_service_paths()
}

#[tauri::command]
pub fn set_recent_files(
    app: AppHandle,
    language: String,
    files: Vec<String>,
) -> Result<(), AppError> {
    crate::menu::set_recent_files(&app, &language, &files)
        .map_err(|e| AppError::new("IO_ERROR", e))
}

/* ---------------- 远程文件管理 ---------------- */

#[tauri::command]
pub fn remote_list_connections(
    state: State<'_, AppState>,
) -> Vec<crate::remote::RemoteConnectionPublic> {
    crate::remote::list_connections(&state.data_dir)
}

#[tauri::command]
pub fn remote_save_connection(
    state: State<'_, AppState>,
    input: crate::remote::RemoteConnectionInput,
) -> Result<crate::remote::RemoteConnectionPublic, AppError> {
    crate::remote::save_connection(&state.data_dir, input)
}

#[tauri::command]
pub fn remote_delete_connection(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    crate::remote::delete_connection(&state.data_dir, &id)
}

#[tauri::command]
pub fn remote_duplicate_connection(
    state: State<'_, AppState>,
    id: String,
) -> Result<crate::remote::RemoteConnectionPublic, AppError> {
    crate::remote::duplicate_connection(&state.data_dir, &id)
}

#[tauri::command]
pub async fn remote_test_connection(
    state: State<'_, AppState>,
    id: String,
) -> Result<String, AppError> {
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || crate::remote::test_connection(&data_dir, &id))
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn remote_list_dir(
    state: State<'_, AppState>,
    id: String,
    path: String,
) -> Result<Vec<crate::remote::RemoteEntry>, AppError> {
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || crate::remote::list_dir(&data_dir, &id, &path))
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn remote_create_dir(
    state: State<'_, AppState>,
    id: String,
    parent: String,
    name: String,
) -> Result<(), AppError> {
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::remote::create_dir(&data_dir, &id, &parent, &name)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn remote_rename(
    state: State<'_, AppState>,
    id: String,
    path: String,
    new_name: String,
) -> Result<(), AppError> {
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::remote::rename(&data_dir, &id, &path, &new_name)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn remote_delete(
    state: State<'_, AppState>,
    id: String,
    paths: Vec<String>,
) -> Result<(), AppError> {
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || crate::remote::delete(&data_dir, &id, &paths))
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn remote_upload(
    state: State<'_, AppState>,
    id: String,
    local_paths: Vec<String>,
    dest_path: String,
) -> Result<(), AppError> {
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::remote::upload(&data_dir, &id, &local_paths, &dest_path)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn remote_download(
    state: State<'_, AppState>,
    id: String,
    remote_paths: Vec<String>,
    local_dir: String,
) -> Result<(), AppError> {
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::remote::download(&data_dir, &id, &remote_paths, &local_dir)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn remote_fetch_temp(
    state: State<'_, AppState>,
    id: String,
    path: String,
) -> Result<String, AppError> {
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::remote::fetch_temp(&data_dir, &id, &path)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}


/* ---------------- 远程传输任务 / 连接保活 ---------------- */

#[tauri::command]
pub async fn remote_start_transfer(
    app: AppHandle,
    state: State<'_, AppState>,
    req: crate::remote::RemoteTransferRequest,
) -> Result<String, AppError> {
    let data_dir = state.data_dir.clone();
    let tasks = state.tasks.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::remote::start_remote_transfer(app, tasks, &data_dir, req)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub async fn remote_ping_connection(
    state: State<'_, AppState>,
    id: String,
) -> Result<u64, AppError> {
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || crate::remote::ping_connection(&data_dir, &id))
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

/* ---------------- 文件夹对比 ---------------- */

#[tauri::command]
pub async fn compare_folders(
    app: AppHandle,
    state: State<'_, AppState>,
    left: String,
    right: String,
    include_hidden: Option<bool>,
    recursive: Option<bool>,
) -> Result<crate::compare::CompareReport, AppError> {
    let flag = Arc::new(AtomicBool::new(false));
    {
        let mut guard = state.compare_cancel.lock().unwrap();
        if let Some(prev) = guard.as_ref() {
            prev.store(true, Ordering::SeqCst);
        }
        *guard = Some(flag.clone());
    }
    let app_progress = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut last_emit = std::time::Instant::now();
        let emit_app = app_progress.clone();
        let report = crate::compare::compare_folders(
            &left,
            &right,
            include_hidden.unwrap_or(false),
            recursive.unwrap_or(true),
            flag.as_ref(),
            move |checked, current_path| {
                if last_emit.elapsed().as_millis() >= 140 {
                    last_emit = std::time::Instant::now();
                    let _ = emit_app.emit(
                        "compare-progress",
                        serde_json::json!({
                            "checked": checked,
                            "currentPath": current_path,
                            "done": false
                        }),
                    );
                }
            },
        );
        let _ = app_progress.emit(
            "compare-progress",
            serde_json::json!({ "done": true }),
        );
        report
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn compare_cancel(state: State<'_, AppState>) {
    if let Some(flag) = state.compare_cancel.lock().unwrap().as_ref() {
        flag.store(true, Ordering::SeqCst);
    }
}

#[tauri::command]
pub async fn compare_sync(
    left: String,
    right: String,
    relative_paths: Vec<String>,
    direction: String,
) -> Result<crate::compare::CompareSyncResult, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::compare::sync_entries(&left, &right, &relative_paths, &direction)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

/* ---------------- 磁盘空间分析 ---------------- */

#[tauri::command]
pub async fn disk_usage_scan(
    app: AppHandle,
    state: State<'_, AppState>,
    root: String,
    top_limit: Option<usize>,
) -> Result<crate::disk_usage::DiskUsageReport, AppError> {
    let flag = Arc::new(AtomicBool::new(false));
    {
        *state.disk_cancel.lock().unwrap() = Some(flag.clone());
    }
    let app_progress = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut last_emit = std::time::Instant::now();
        let emit_app = app_progress.clone();
        let report = crate::disk_usage::scan(
            &root,
            top_limit.unwrap_or(100),
            flag,
            move |scanned, cur| {
                if last_emit.elapsed().as_millis() >= 180 {
                    last_emit = std::time::Instant::now();
                    let _ = emit_app.emit(
                        "disk-scan-progress",
                        serde_json::json!({
                            "scanned": scanned,
                            "currentPath": cur,
                            "done": false
                        }),
                    );
                }
            },
        );
        let _ = app_progress.emit(
            "disk-scan-progress",
            serde_json::json!({ "done": true }),
        );
        report
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn disk_usage_cancel(state: State<'_, AppState>) {
    if let Some(flag) = state.disk_cancel.lock().unwrap().as_ref() {
        flag.store(true, Ordering::SeqCst);
    }
}

#[tauri::command]
pub async fn disk_usage_children(
    state: State<'_, AppState>,
    path: String,
) -> Result<Vec<crate::disk_usage::DiskUsageChild>, AppError> {
    let flag = Arc::new(AtomicBool::new(false));
    {
        let mut guard = state.disk_children_cancel.lock().unwrap();
        if let Some(prev) = guard.as_ref() {
            prev.store(true, Ordering::SeqCst);
        }
        *guard = Some(flag.clone());
    }
    tauri::async_runtime::spawn_blocking(move || crate::disk_usage::list_children(&path, flag))
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn disk_usage_children_cancel(state: State<'_, AppState>) {
    if let Some(flag) = state.disk_children_cancel.lock().unwrap().as_ref() {
        flag.store(true, Ordering::SeqCst);
    }
}

/* ---------------- 全局文件名搜索索引 ---------------- */

#[tauri::command]
pub async fn index_status(
    state: State<'_, AppState>,
) -> Result<crate::index::IndexStatus, AppError> {
    let idx = state.index.clone();
    tauri::async_runtime::spawn_blocking(move || idx.status())
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))
}

#[tauri::command]
pub async fn index_rebuild(
    state: State<'_, AppState>,
    root: Option<String>,
    include_hidden: Option<bool>,
) -> Result<(), AppError> {
    let idx = state.index.clone();
    tauri::async_runtime::spawn_blocking(move || {
        idx.rebuild(root, include_hidden.unwrap_or(false))
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn index_cancel(state: State<'_, AppState>) {
    state.index.cancel();
}

#[tauri::command]
pub async fn index_search(
    state: State<'_, AppState>,
    query: crate::index::IndexQuery,
) -> Result<crate::index::IndexSearchResult, AppError> {
    let idx = state.index.clone();
    tauri::async_runtime::spawn_blocking(move || idx.search(query))
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}


/* ---------------- 文件夹大小异步计算 ---------------- */

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FolderSizeInfo {
    pub size: u64,
    pub files: u64,
    pub dirs: u64,
}

fn compute_folder_size(path: &Path, cancel: &Arc<AtomicBool>) -> Result<FolderSizeInfo, AppError> {
    let mut stack: Vec<std::path::PathBuf> = vec![path.to_path_buf()];
    let mut size = 0u64;
    let mut files = 0u64;
    let mut dirs = 0u64;
    let mut seen_inodes: HashSet<(u64, u64)> = HashSet::new();
    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::SeqCst) {
            return Err(AppError::new("CANCELLED", "已取消"));
        }
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for item in rd.flatten() {
            if cancel.load(Ordering::SeqCst) {
                return Err(AppError::new("CANCELLED", "已取消"));
            }
            let Ok(ft) = item.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                dirs += 1;
                stack.push(item.path());
            } else if ft.is_file() {
                if let Ok(md) = item.metadata() {
                    let duplicate = match crate::fs_util::hardlink_key(&item.path(), &md) {
                        Some(key) => !seen_inodes.insert(key),
                        None => false,
                    };
                    if !duplicate {
                        size = size.saturating_add(md.len());
                    }
                    files += 1;
                }
            }
        }
    }
    Ok(FolderSizeInfo { size, files, dirs })
}

#[tauri::command]
pub async fn folder_size(state: State<'_, AppState>, path: String) -> Result<FolderSizeInfo, AppError> {
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut guard = state.folder_size_cancel.lock().unwrap();
        if let Some(prev) = guard.as_ref() {
            prev.store(true, Ordering::SeqCst);
        }
        *guard = Some(cancel.clone());
    }
    tauri::async_runtime::spawn_blocking(move || compute_folder_size(Path::new(&path), &cancel))
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn folder_size_cancel(state: State<'_, AppState>) {
    if let Some(flag) = state.folder_size_cancel.lock().unwrap().as_ref() {
        flag.store(true, Ordering::SeqCst);
    }
}


#[cfg(test)]
mod folder_size_tests {
    use super::*;

    #[test]
    fn compute_folder_size_counts_files_and_subdirs() {
        let base = std::env::temp_dir().join(format!(
            "fm-folder-size-test-{}",
            crate::fs_util::now_millis()
        ));
        fs::create_dir_all(base.join("sub")).unwrap();
        fs::write(base.join("a.txt"), vec![1u8; 100]).unwrap();
        fs::write(base.join("sub").join("b.txt"), vec![2u8; 50]).unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        let info = compute_folder_size(&base, &cancel).unwrap();
        assert_eq!(info.size, 150);
        assert_eq!(info.files, 2);
        assert_eq!(info.dirs, 1);
        let _ = fs::remove_dir_all(&base);
    }
}


#[tauri::command]
pub fn clipboard_write_text(text: String) -> Result<(), AppError> {
    platform::clipboard_write_text(&text)
}

#[tauri::command]
pub fn clipboard_read_text() -> Result<String, AppError> {
    platform::clipboard_read_text()
}

#[cfg(test)]
mod open_path_tests {
    use super::*;

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fm-open-paths-{}-{}",
            tag,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn extracts_existing_directory_and_file_parent() {
        let dir = temp_dir("basic");
        let sub = dir.join("sub");
        fs::create_dir_all(&sub).unwrap();
        let file = dir.join("a.txt");
        fs::write(&file, "x").unwrap();
        let args = vec![
            std::ffi::OsString::from("WinFile.exe"),
            std::ffi::OsString::from(sub.to_string_lossy().to_string()),
            std::ffi::OsString::from("--flag"),
            std::ffi::OsString::from(dir.join("missing").to_string_lossy().to_string()),
            std::ffi::OsString::from(file.to_string_lossy().to_string()),
        ];
        let out = extract_open_paths(args.into_iter().skip(1), None);
        assert_eq!(
            out,
            vec![
                normalize_display_path(&sub),
                normalize_display_path(&dir)
            ]
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolves_relative_path_against_cwd() {
        let dir = temp_dir("rel");
        let sub = dir.join("rel-sub");
        fs::create_dir_all(&sub).unwrap();
        let args = vec![std::ffi::OsString::from("rel-sub")];
        let out = extract_open_paths(args.into_iter(), Some(&dir));
        assert_eq!(out, vec![normalize_display_path(&sub)]);
        let _ = fs::remove_dir_all(&dir);
    }
}

/* ---------------- 垃圾清理 ---------------- */

#[tauri::command]
pub async fn cleaner_scan(
    app: AppHandle,
    state: State<'_, AppState>,
    include_personal: Option<bool>,
    categories: Option<Vec<String>>,
) -> Result<crate::cleaner::CleanerReport, AppError> {
    let include_personal = include_personal.unwrap_or(false);
    let categories = categories.unwrap_or_default();
    let flag = Arc::new(AtomicBool::new(false));
    {
        *state.cleaner_cancel.lock().unwrap() = Some(flag.clone());
    }
    let data_dir = state.data_dir.clone();
    let app_progress = app.clone();
    let report = tauri::async_runtime::spawn_blocking(move || {
        let mut last_emit = std::time::Instant::now();
        let emit_app = app_progress.clone();
        let report =
            crate::cleaner::scan(&data_dir, include_personal, &categories, flag, move |scanned, cur| {
            if last_emit.elapsed().as_millis() >= 180 {
                last_emit = std::time::Instant::now();
                let _ = emit_app.emit(
                    "cleaner-progress",
                    serde_json::json!({
                        "scanned": scanned,
                        "currentPath": cur,
                        "done": false
                    }),
                );
            }
        });
        let _ = app_progress.emit(
            "cleaner-progress",
            serde_json::json!({ "done": true }),
        );
        report
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
    Ok(report)
}

#[tauri::command]
pub fn cleaner_cancel(state: State<'_, AppState>) {
    if let Some(flag) = state.cleaner_cancel.lock().unwrap().as_ref() {
        flag.store(true, Ordering::SeqCst);
    }
}

#[tauri::command]
pub async fn cleaner_clean(
    app: AppHandle,
    paths: Vec<String>,
    use_trash: bool,
) -> Result<crate::cleaner::CleanerCleanResult, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        use tauri::Manager;
        let state = app.state::<AppState>();
        let mut journal = state.journal.lock().unwrap();
        crate::cleaner::clean(&state.data_dir, &mut journal, &paths, use_trash)
    })
    .await
    .map_err(|e| AppError::new("IO_ERROR", e.to_string()))
}

#[tauri::command]
pub async fn cleaner_list_children(
    state: State<'_, AppState>,
    path: String,
) -> Result<Vec<crate::cleaner::CleanerChild>, AppError> {
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || crate::cleaner::list_children(&path, &data_dir))
        .await
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?
}

#[tauri::command]
pub fn cleaner_get_whitelist(state: State<'_, AppState>) -> Vec<String> {
    crate::cleaner::load_whitelist(&state.data_dir)
}

#[tauri::command]
pub fn cleaner_add_whitelist(state: State<'_, AppState>, path: String) -> Vec<String> {
    crate::cleaner::add_whitelist(&state.data_dir, &path)
}

#[tauri::command]
pub fn cleaner_remove_whitelist(state: State<'_, AppState>, path: String) -> Vec<String> {
    crate::cleaner::remove_whitelist(&state.data_dir, &path)
}
