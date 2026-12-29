use crate::fs_util::{normalize_display_path, now_millis, AppError};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

const SKIP_DIRS: &[&str] = &["Library", ".Trash", "node_modules", "target"];
const INDEX_FILE: &str = "search-index.jsonl.gz";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexEntry {
    pub path: String,
    pub name: String,
    #[serde(skip)]
    pub name_lower: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: i64,
    pub extension: String,
    #[serde(default)]
    pub hidden: bool,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct PersistedHeader {
    #[serde(default)]
    roots: Vec<String>,
    #[serde(default)]
    updated_at: i64,
    #[serde(default)]
    include_hidden: bool,
}

/// 紧凑存储：只保存路径/类型/大小/修改时间，名称、扩展名、隐藏标记加载时推导
#[derive(Serialize, Deserialize, Default)]
struct PersistedEntry {
    #[serde(rename = "p")]
    path: String,
    #[serde(rename = "d", default)]
    is_dir: bool,
    #[serde(rename = "s", default)]
    size: u64,
    #[serde(rename = "m", default)]
    modified: i64,
}

/// 索引内部紧凑条目：name/extension/hidden 按需从路径推导，降低内存占用
#[derive(Clone, Debug)]
struct InnerEntry {
    path: Box<str>,
    name_lower: Box<str>,
    is_dir: bool,
    size: u64,
    modified: i64,
}

impl InnerEntry {
    fn new(path: String, name: &str, is_dir: bool, size: u64, modified: i64) -> Self {
        Self {
            path: path.into_boxed_str(),
            name_lower: name.to_lowercase().into_boxed_str(),
            is_dir,
            size,
            modified,
        }
    }

    fn name(&self) -> &str {
        let p = self.path.trim_end_matches(['/', '\\']);
        p.rsplit(['/', '\\']).next().unwrap_or("")
    }

    fn hidden(&self) -> bool {
        self.name().starts_with('.')
    }

    fn to_public(&self) -> IndexEntry {
        let name = self.name().to_string();
        let hidden = name.starts_with('.');
        let extension = if self.is_dir { String::new() } else { ext_of(&name) };
        IndexEntry {
            path: self.path.to_string(),
            name,
            name_lower: self.name_lower.to_string(),
            is_dir: self.is_dir,
            size: self.size,
            modified: self.modified,
            extension,
            hidden,
        }
    }
}

impl PersistedEntry {
    fn into_entry(self) -> InnerEntry {
        let name = self
            .path
            .trim_end_matches(['/', '\\'])
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or("")
            .to_string();
        InnerEntry::new(self.path, &name, self.is_dir, self.size, self.modified)
    }
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IndexStatus {
    pub ready: bool,
    pub building: bool,
    pub cancelled: bool,
    pub roots: Vec<String>,
    pub count: usize,
    pub scanned: u64,
    pub current_path: String,
    pub updated_at: i64,
    pub include_hidden: bool,
    pub error: Option<String>,
}

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct IndexQuery {
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub kind: String, // "" | "file" | "dir"
    #[serde(default)]
    pub extension: String,
    #[serde(default)]
    pub min_size: Option<u64>,
    #[serde(default)]
    pub max_size: Option<u64>,
    #[serde(default)]
    pub modified_after: Option<i64>,
    #[serde(default)]
    pub include_hidden: Option<bool>,
    #[serde(default)]
    pub limit: Option<usize>,
    #[serde(default)]
    pub offset: Option<usize>,
    #[serde(default)]
    pub sort: Option<String>, // relevance | name | size | modified
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IndexSearchResult {
    pub total: usize,
    pub entries: Vec<IndexEntry>,
    pub elapsed_ms: f64,
}

struct IndexInner {
    loaded: bool,
    entries: Vec<InnerEntry>,
    roots: Vec<String>,
    include_hidden: bool,
    building: bool,
    cancelled: bool,
    scanned: u64,
    current_path: String,
    updated_at: i64,
    error: Option<String>,
}

pub struct IndexState {
    data_dir: PathBuf,
    inner: Mutex<IndexInner>,
    cancel: Mutex<Arc<AtomicBool>>,
    watcher: Mutex<Option<notify::RecommendedWatcher>>,
    load_lock: Mutex<()>,
}

fn index_path(data_dir: &Path) -> PathBuf {
    data_dir.join(INDEX_FILE)
}

fn write_persisted(
    data_dir: &Path,
    header: &PersistedHeader,
    entries: &[PersistedEntry],
) -> Result<(), AppError> {
    use std::io::{BufWriter, Write};
    fs::create_dir_all(data_dir).map_err(AppError::from)?;
    let path = index_path(data_dir);
    let tmp = data_dir.join("search-index.jsonl.gz.tmp");
    {
        let file = fs::File::create(&tmp).map_err(AppError::from)?;
        let mut encoder = GzEncoder::new(BufWriter::new(file), Compression::fast());
        serde_json::to_writer(&mut encoder, header)
            .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
        encoder.write_all(b"\n").map_err(AppError::from)?;
        for e in entries {
            serde_json::to_writer(&mut encoder, e)
                .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
            encoder.write_all(b"\n").map_err(AppError::from)?;
        }
        let mut buf = encoder.finish().map_err(AppError::from)?;
        buf.flush().map_err(AppError::from)?;
    }
    fs::rename(&tmp, &path).map_err(AppError::from)
}

fn ext_of(name: &str) -> String {
    match name.rfind('.') {
        Some(i) if i > 0 => name[i + 1..].to_lowercase(),
        _ => String::new(),
    }
}

fn modified_ms(md: &fs::Metadata) -> i64 {
    md.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn make_entry(path: &Path, name: &str, is_dir: bool, size: u64, modified: i64, _hidden: bool) -> InnerEntry {
    InnerEntry::new(normalize_display_path(path), name, is_dir, size, modified)
}

fn is_ignored_path(path: &Path, roots: &[String], include_hidden: bool) -> bool {
    let root = roots
        .iter()
        .map(PathBuf::from)
        .filter(|r| path.starts_with(r))
        .max_by_key(|r| r.as_os_str().len());
    let Some(root) = root else {
        return true;
    };
    let rel = path.strip_prefix(&root).unwrap_or(path);
    for comp in rel.components() {
        if let Component::Normal(s) = comp {
            let s = s.to_string_lossy();
            if SKIP_DIRS.contains(&s.as_ref()) {
                return true;
            }
            if !include_hidden && s.starts_with('.') {
                return true;
            }
        }
    }
    false
}

fn default_roots() -> Vec<String> {
    let mut roots = Vec::new();
    if let Some(home) = dirs::home_dir() {
        roots.push(normalize_display_path(&home));
    }
    let apps = PathBuf::from("/Applications");
    if apps.is_dir() {
        roots.push("/Applications".to_string());
    }
    roots
}

impl IndexState {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            inner: Mutex::new(IndexInner {
                loaded: false,
                entries: Vec::new(),
                roots: Vec::new(),
                include_hidden: false,
                building: false,
                cancelled: false,
                scanned: 0,
                current_path: String::new(),
                updated_at: 0,
                error: None,
            }),
            cancel: Mutex::new(Arc::new(AtomicBool::new(false))),
            watcher: Mutex::new(None),
            load_lock: Mutex::new(()),
        }
    }

    fn stop_watcher(&self) {
        let mut w = self.watcher.lock().unwrap();
        *w = None;
    }

    fn new_cancel(&self) -> Arc<AtomicBool> {
        let mut guard = self.cancel.lock().unwrap();
        guard.store(true, Ordering::SeqCst);
        let next = Arc::new(AtomicBool::new(false));
        *guard = next.clone();
        next
    }

    fn save_snapshot(&self) {
        let (header, entries) = {
            let inner = self.inner.lock().unwrap();
            if !inner.loaded {
                return;
            }
            let header = PersistedHeader {
                roots: inner.roots.clone(),
                updated_at: inner.updated_at,
                include_hidden: inner.include_hidden,
            };
            let entries: Vec<PersistedEntry> = inner
                .entries
                .iter()
                .map(|e| PersistedEntry {
                    path: e.path.to_string(),
                    is_dir: e.is_dir,
                    size: e.size,
                    modified: e.modified,
                })
                .collect();
            (header, entries)
        };
        let _ = write_persisted(&self.data_dir, &header, &entries);
    }

    fn start_watcher(self: &Arc<Self>, roots: Vec<String>, include_hidden: bool) {
        use notify::{RecursiveMode, Watcher};
        self.stop_watcher();
        let (tx, rx) = channel::<notify::Result<notify::Event>>();
        let watcher = notify::recommended_watcher(move |res| {
            let _ = tx.send(res);
        });
        let Ok(mut watcher) = watcher else {
            return;
        };
        for root in &roots {
            let p = PathBuf::from(root);
            if p.is_dir() {
                let _ = watcher.watch(&p, RecursiveMode::Recursive);
            }
        }
        *self.watcher.lock().unwrap() = Some(watcher);
        let weak = Arc::downgrade(self);
        std::thread::spawn(move || {
            let mut dirty: HashSet<PathBuf> = HashSet::new();
            let mut pending_save = false;
            let mut last_change = Instant::now();
            let mut last_save = Instant::now();
            loop {
                match rx.recv_timeout(Duration::from_millis(400)) {
                    Ok(Ok(ev)) => {
                        for p in ev.paths {
                            if !paths_ignored(&p, &roots, include_hidden) {
                                dirty.insert(p);
                            }
                        }
                        while let Ok(Ok(ev2)) = rx.try_recv() {
                            for p in ev2.paths {
                                if !paths_ignored(&p, &roots, include_hidden) {
                                    dirty.insert(p);
                                }
                            }
                        }
                        if dirty.len() >= 200 {
                            if let Some(state) = weak.upgrade() {
                                let list: Vec<PathBuf> = dirty.drain().collect();
                                if state.apply_changes(&list, &roots, include_hidden) {
                                    pending_save = true;
                                    last_change = Instant::now();
                                }
                            }
                        }
                    }
                    Ok(Err(_)) => {}
                    Err(RecvTimeoutError::Timeout) => {
                        let Some(state) = weak.upgrade() else {
                            break;
                        };
                        if !dirty.is_empty() {
                            let list: Vec<PathBuf> = dirty.drain().collect();
                            if state.apply_changes(&list, &roots, include_hidden) {
                                pending_save = true;
                                last_change = Instant::now();
                            }
                        }
                        if pending_save
                            && dirty.is_empty()
                            && (last_change.elapsed() >= Duration::from_secs(8)
                                || last_save.elapsed() >= Duration::from_secs(60))
                        {
                            state.save_snapshot();
                            last_save = Instant::now();
                            pending_save = false;
                        }
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });
    }

    fn apply_changes(&self, paths: &[PathBuf], roots: &[String], include_hidden: bool) -> bool {
        let mut inner = self.inner.lock().unwrap();
        if !inner.loaded {
            return false;
        }
        let mut changed = false;
        for p in paths {
            if is_ignored_path(p, roots, include_hidden) {
                continue;
            }
            let path_str = normalize_display_path(p);
            if p.is_dir() {
                let known_dir = inner.entries.iter().any(|e| e.path.as_ref() == path_str && e.is_dir);
                if known_dir {
                    continue;
                }
                remove_under(&mut inner.entries, &path_str);
                add_subtree(
                    p,
                    roots,
                    include_hidden,
                    &mut inner.entries,
                    &AtomicBool::new(false),
                    |_, _| {},
                );
                changed = true;
            } else if p.exists() {
                if let Ok(md) = fs::symlink_metadata(p) {
                    if md.file_type().is_symlink() {
                        let before = inner.entries.len();
                        inner.entries.retain(|e| e.path.as_ref() != path_str);
                        changed = changed || inner.entries.len() != before;
                        continue;
                    }
                    let name = p
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    if name.is_empty() {
                        continue;
                    }
                    let hidden = name.starts_with('.');
                    if hidden && !include_hidden {
                        let before = inner.entries.len();
                        inner.entries.retain(|e| e.path.as_ref() != path_str);
                        changed = changed || inner.entries.len() != before;
                        continue;
                    }
                    let entry = make_entry(p, &name, false, md.len(), modified_ms(&md), hidden);
                    if let Some(existing) = inner.entries.iter_mut().find(|e| e.path.as_ref() == path_str) {
                        *existing = entry;
                        changed = true;
                    } else {
                        inner.entries.push(entry);
                        changed = true;
                    }
                }
            } else {
                let before = inner.entries.len();
                remove_under(&mut inner.entries, &path_str);
                changed = changed || inner.entries.len() != before;
            }
        }
        if changed {
            inner.updated_at = now_millis();
        }
        changed
    }

    fn ensure_loaded(self: &Arc<Self>) {
        let _guard = self.load_lock.lock().unwrap();
        {
            let inner = self.inner.lock().unwrap();
            if inner.loaded {
                return;
            }
        }
        use std::io::{BufRead, BufReader};
        let path = index_path(&self.data_dir);
        let mut loaded_entries: Vec<InnerEntry> = Vec::new();
        let mut header: Option<PersistedHeader> = None;
        if let Ok(file) = fs::File::open(&path) {
            let reader = BufReader::new(GzDecoder::new(file));
            let mut lines = reader.lines();
            if let Some(Ok(first)) = lines.next() {
                header = serde_json::from_str::<PersistedHeader>(&first).ok();
                if header.is_some() {
                    for line in lines {
                        let Ok(line) = line else { break };
                        if line.is_empty() {
                            continue;
                        }
                        if let Ok(pe) = serde_json::from_str::<PersistedEntry>(&line) {
                            loaded_entries.push(pe.into_entry());
                        }
                    }
                }
            }
        }
        let roots;
        let include_hidden;
        {
            let mut inner = self.inner.lock().unwrap();
            if let Some(h) = header {
                inner.entries = loaded_entries;
                inner.roots = h.roots;
                inner.include_hidden = h.include_hidden;
                inner.updated_at = h.updated_at;
            }
            roots = inner.roots.clone();
            include_hidden = inner.include_hidden;
            inner.loaded = true;
        }
        if !roots.is_empty() {
            self.start_watcher(roots, include_hidden);
        }
    }

    pub fn status(self: &Arc<Self>) -> IndexStatus {
        self.ensure_loaded();
        let inner = self.inner.lock().unwrap();
        IndexStatus {
            ready: !inner.entries.is_empty(),
            building: inner.building,
            cancelled: inner.cancelled,
            roots: inner.roots.clone(),
            count: inner.entries.len(),
            scanned: inner.scanned,
            current_path: inner.current_path.clone(),
            updated_at: inner.updated_at,
            include_hidden: inner.include_hidden,
            error: inner.error.clone(),
        }
    }

    pub fn rebuild(self: &Arc<Self>, root: Option<String>, include_hidden: bool) -> Result<(), AppError> {
        self.ensure_loaded();
        let roots: Vec<String> = match root {
            Some(r) if !r.trim().is_empty() => {
                let p = PathBuf::from(r.trim());
                if !p.is_dir() {
                    return Err(AppError::new("NOT_A_DIRECTORY", "索引位置不是文件夹"));
                }
                vec![normalize_display_path(&p)]
            }
            _ => default_roots(),
        };
        if roots.is_empty() {
            return Err(AppError::new("NOT_FOUND", "没有可索引的目录"));
        }
        let flag = self.new_cancel();
        self.stop_watcher();
        {
            let mut inner = self.inner.lock().unwrap();
            inner.building = true;
            inner.cancelled = false;
            inner.scanned = 0;
            inner.current_path = String::new();
            inner.error = None;
            inner.roots = roots.clone();
            inner.include_hidden = include_hidden;
        }
        let state = Arc::clone(self);
        std::thread::spawn(move || {
            let mut entries: Vec<InnerEntry> = Vec::new();
            let mut scanned = 0u64;
            let mut last_status = Instant::now();
            let mut cancelled = false;
            for root in &roots {
                if flag.load(Ordering::SeqCst) {
                    cancelled = true;
                    break;
                }
                let rp = PathBuf::from(root);
                if !rp.is_dir() {
                    continue;
                }
                add_subtree(&rp, &roots, include_hidden, &mut entries, &flag, |count, cur| {
                    scanned = count;
                    if last_status.elapsed() >= Duration::from_millis(250) {
                        last_status = Instant::now();
                        if let Ok(mut inner) = state.inner.try_lock() {
                            inner.scanned = scanned;
                            inner.current_path = cur.to_string();
                        }
                    }
                });
                if flag.load(Ordering::SeqCst) {
                    cancelled = true;
                    break;
                }
            }
            if cancelled {
                let mut inner = state.inner.lock().unwrap();
                inner.building = false;
                inner.cancelled = true;
                inner.scanned = scanned;
                inner.current_path = String::new();
                return;
            }
            let updated_at = now_millis();
            {
                let mut inner = state.inner.lock().unwrap();
                inner.entries = entries;
                inner.building = false;
                inner.cancelled = false;
                inner.scanned = scanned;
                inner.current_path = String::new();
                inner.updated_at = updated_at;
                inner.error = None;
            }
            state.save_snapshot();
            state.start_watcher(roots, include_hidden);
        });
        Ok(())
    }

    pub fn cancel(&self) {
        let guard = self.cancel.lock().unwrap();
        guard.store(true, Ordering::SeqCst);
    }

    pub fn search(self: &Arc<Self>, q: IndexQuery) -> Result<IndexSearchResult, AppError> {
        self.ensure_loaded();
        let started = Instant::now();
        let inner = self.inner.lock().unwrap();
        let query = q.query.trim().to_lowercase();
        let tokens: Vec<String> = query
            .split_whitespace()
            .filter(|t| !t.is_empty())
            .map(|t| t.to_string())
            .collect();
        let is_path_token = |t: &String| t.contains('/') || t.contains('\\');
        let name_tokens: Vec<&String> = tokens.iter().filter(|t| !is_path_token(t)).collect();
        let path_tokens: Vec<&String> = tokens.iter().filter(|t| is_path_token(t)).collect();
        let exts: Vec<String> = q
            .extension
            .split(|c| c == ',' || c == ';' || c == ' ')
            .map(|s| s.trim().trim_start_matches('.').to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        let include_hidden = q.include_hidden.unwrap_or(false);
        let kind = q.kind.to_lowercase();
        let has_filter = !exts.is_empty()
            || q.min_size.is_some()
            || q.max_size.is_some()
            || q.modified_after.is_some()
            || !kind.is_empty()
            || include_hidden;
        if tokens.is_empty() && !has_filter {
            return Ok(IndexSearchResult {
                total: 0,
                entries: Vec::new(),
                elapsed_ms: started.elapsed().as_secs_f64() * 1000.0,
            });
        }
        let mut matched: Vec<(u8, usize)> = Vec::new();
        for (idx, e) in inner.entries.iter().enumerate() {
            if !include_hidden && e.hidden() {
                continue;
            }
            if kind == "file" && e.is_dir {
                continue;
            }
            if kind == "dir" && !e.is_dir {
                continue;
            }
            if !exts.is_empty() {
                if e.is_dir {
                    continue;
                }
                let ext = ext_of(e.name());
                if !exts.iter().any(|x| x == &ext) {
                    continue;
                }
            }
            if let Some(min) = q.min_size {
                if e.is_dir || e.size < min {
                    continue;
                }
            }
            if let Some(max) = q.max_size {
                if e.is_dir || e.size > max {
                    continue;
                }
            }
            if let Some(after) = q.modified_after {
                if e.modified < after {
                    continue;
                }
            }
            if !name_tokens
                .iter()
                .all(|t| e.name_lower.contains(t.as_str()))
            {
                continue;
            }
            if !path_tokens.is_empty() {
                let pl = e.path.to_lowercase().replace('\\', "/");
                if !path_tokens
                    .iter()
                    .all(|t| pl.contains(&t.replace('\\', "/")))
                {
                    continue;
                }
            }
            let score = if name_tokens.is_empty() {
                3u8
            } else if e.name_lower.as_ref() == query {
                0
            } else if e.name_lower.starts_with(name_tokens[0].as_str()) {
                1
            } else {
                2
            };
            matched.push((score, idx));
        }
        let total = matched.len();
        let sort = q.sort.as_deref().unwrap_or("relevance");
        match sort {
            "name" => matched.sort_by(|a, b| {
                let ea = &inner.entries[a.1];
                let eb = &inner.entries[b.1];
                ea.name_lower
                    .cmp(&eb.name_lower)
                    .then_with(|| ea.path.cmp(&eb.path))
            }),
            "size" => matched.sort_by(|a, b| {
                let ea = &inner.entries[a.1];
                let eb = &inner.entries[b.1];
                eb.size
                    .cmp(&ea.size)
                    .then_with(|| ea.name_lower.cmp(&eb.name_lower))
            }),
            "modified" => matched.sort_by(|a, b| {
                let ea = &inner.entries[a.1];
                let eb = &inner.entries[b.1];
                eb.modified
                    .cmp(&ea.modified)
                    .then_with(|| ea.name_lower.cmp(&eb.name_lower))
            }),
            _ => matched.sort_by(|a, b| {
                let ea = &inner.entries[a.1];
                let eb = &inner.entries[b.1];
                a.0.cmp(&b.0)
                    .then_with(|| ea.name_lower.len().cmp(&eb.name_lower.len()))
                    .then_with(|| ea.path.cmp(&eb.path))
            }),
        }
        let offset = q.offset.unwrap_or(0).min(total);
        let limit = q.limit.unwrap_or(500).clamp(1, 2000);
        let entries: Vec<IndexEntry> = matched
            .into_iter()
            .skip(offset)
            .take(limit)
            .map(|(_, i)| inner.entries[i].to_public())
            .collect();
        Ok(IndexSearchResult {
            total,
            entries,
            elapsed_ms: started.elapsed().as_secs_f64() * 1000.0,
        })
    }
}

fn paths_ignored(path: &Path, roots: &[String], include_hidden: bool) -> bool {
    is_ignored_path(path, roots, include_hidden)
}

fn remove_under(entries: &mut Vec<InnerEntry>, prefix: &str) {
    let trimmed = prefix.trim_end_matches(['/', '\\']);
    let sep = std::path::MAIN_SEPARATOR;
    let pref_native = format!("{}{}", trimmed, sep);
    let pref_slash = format!("{}/", trimmed);
    entries.retain(|e| {
        let p = e.path.as_ref();
        p != prefix && !p.starts_with(&pref_native) && !p.starts_with(&pref_slash)
    });
}

fn add_subtree(
    root: &Path,
    roots: &[String],
    include_hidden: bool,
    entries: &mut Vec<InnerEntry>,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(u64, &str),
) {
    if let Ok(md) = fs::symlink_metadata(root) {
        if md.is_dir() {
            let name = root
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| root.to_string_lossy().to_string());
            let hidden = name.starts_with('.');
            if !hidden || include_hidden {
                entries.push(make_entry(
                    root,
                    &name,
                    true,
                    0,
                    modified_ms(&md),
                    hidden,
                ));
            }
        }
    }
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    let mut count = 0u64;
    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::SeqCst) {
            break;
        }
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for item in rd.flatten() {
            if cancel.load(Ordering::SeqCst) {
                break;
            }
            let path = item.path();
            let Ok(ft) = item.file_type() else {
                continue;
            };
            if ft.is_symlink() {
                continue;
            }
            if is_ignored_path(&path, roots, include_hidden) {
                continue;
            }
            let name = item.file_name().to_string_lossy().to_string();
            if name.is_empty() {
                continue;
            }
            let hidden = name.starts_with('.');
            count += 1;
            if count % 512 == 0 {
                on_progress(count, &normalize_display_path(&path));
            }
            if ft.is_dir() {
                let md_modified = item
                    .metadata()
                    .map(|m| modified_ms(&m))
                    .unwrap_or(0);
                entries.push(make_entry(&path, &name, true, 0, md_modified, hidden));
                stack.push(path);
            } else if ft.is_file() {
                let Ok(md) = item.metadata() else {
                    continue;
                };
                entries.push(make_entry(
                    &path,
                    &name,
                    false,
                    md.len(),
                    modified_ms(&md),
                    hidden,
                ));
            }
        }
    }
    on_progress(count, "");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_builds_watches_and_searches() {
        let base = std::env::temp_dir().join(format!("fm-index-test-{}", now_millis()));
        let data = base.join("data");
        let root = base.join("root");
        fs::create_dir_all(root.join("alpha")).unwrap();
        fs::write(root.join("alpha").join("报告.txt"), "hello").unwrap();
        fs::write(root.join("notes.md"), "world").unwrap();
        let state = Arc::new(IndexState::new(data.clone()));
        state
            .rebuild(Some(normalize_display_path(&root)), false)
            .unwrap();
        // wait for background build
        for _ in 0..100 {
            let st = state.status();
            if !st.building {
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        let res = state
            .search(IndexQuery {
                query: "报告".to_string(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(res.total, 1);
        assert!(res.entries[0].path.ends_with("报告.txt"));
        let dirs = state
            .search(IndexQuery {
                query: "alpha".to_string(),
                kind: "dir".to_string(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(dirs.total, 1);
        let paged = state
            .search(IndexQuery {
                query: "".to_string(),
                kind: "file".to_string(),
                limit: Some(1),
                offset: Some(1),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(paged.total, 2);
        assert_eq!(paged.entries.len(), 1);
        // 重新加载持久化索引
        let state2 = Arc::new(IndexState::new(data.clone()));
        let st2 = state2.status();
        assert!(st2.ready && st2.count >= 4);
        let res2 = state2
            .search(IndexQuery {
                query: "报告".to_string(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(res2.total, 1);
        let _ = fs::remove_dir_all(&base);
    }
}
