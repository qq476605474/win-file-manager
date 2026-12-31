use crate::fs_util::{home_dir, normalize_display_path, AppError};
use crate::trash::TrashEntry;
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const PREVIEW_LIMIT: usize = 60;
const MAX_ERRORS: usize = 80;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CleanerFile {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub modified: i64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CleanerChild {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub file_count: u64,
    pub modified: i64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CleanerItem {
    pub path: String,
    pub name: String,
    pub rule_id: String,
    pub rule_label: String,
    pub size: u64,
    pub file_count: u64,
    pub is_dir: bool,
    pub files: Vec<CleanerFile>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CleanerCategory {
    pub id: String,
    pub name: String,
    pub description: String,
    pub items: Vec<CleanerItem>,
    pub total_size: u64,
    pub file_count: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CleanerReport {
    pub categories: Vec<CleanerCategory>,
    pub total_size: u64,
    pub total_files: u64,
    pub scanned: u64,
    pub cancelled: bool,
    pub duration_ms: u64,
    pub errors: Vec<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CleanerFailure {
    pub path: String,
    pub error: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CleanerCleanResult {
    pub freed_size: u64,
    pub deleted_files: u64,
    pub cleaned_items: u64,
    pub trashed_items: u64,
    pub failed: Vec<CleanerFailure>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RuleMode {
    /// 规则根目录下的直接子项各作为一个清理项
    Children,
    /// 规则根目录本身作为清理项（目录则清空其内容但保留根目录）
    Item,
}

struct CleanerRule {
    id: &'static str,
    category: &'static str,
    label: &'static str,
    root: PathBuf,
    mode: RuleMode,
    min_age_secs: u64,
}

fn add_rule(
    rules: &mut Vec<CleanerRule>,
    id: &'static str,
    category: &'static str,
    label: &'static str,
    root: PathBuf,
    mode: RuleMode,
    min_age_secs: u64,
) {
    if root.as_os_str().is_empty() || !root.exists() {
        return;
    }
    if rules.iter().any(|r| r.root == root && r.mode == mode) {
        return;
    }
    rules.push(CleanerRule {
        id,
        category,
        label,
        root,
        mode,
        min_age_secs,
    });
}

fn category_meta(id: &str) -> (&'static str, &'static str) {
    match id {
        "temp" => ("临时文件", "超过 24 小时的临时文件，清理后不影响正常使用"),
        "cache" => ("应用缓存", "应用与浏览器缓存，清理后会自动重建"),
        "logs" => ("日志与崩溃报告", "应用日志、崩溃转储与诊断报告"),
        "personal" => (
            "个人文档",
            "桌面、文档、下载中超过 24 小时的临时/备份文件与系统残留文件",
        ),
        _ => ("其他", ""),
    }
}

#[cfg(target_os = "windows")]
fn add_windows_browser_rules(rules: &mut Vec<CleanerRule>) {
    let Some(local) = dirs::data_local_dir() else {
        return;
    };
    for (base, browser) in [
        (local.join("Google").join("Chrome").join("User Data"), "Chrome"),
        (local.join("Microsoft").join("Edge").join("User Data"), "Edge"),
    ] {
        if let Ok(rd) = fs::read_dir(&base) {
            for ent in rd.flatten() {
                if !ent.path().is_dir() {
                    continue;
                }
                let name = ent.file_name().to_string_lossy().to_string();
                if name == "Default" || name == "Guest Profile" || name.starts_with("Profile ") {
                    let cache_label = if browser == "Chrome" {
                        "Chrome 缓存"
                    } else {
                        "Edge 缓存"
                    };
                    let code_label = if browser == "Chrome" {
                        "Chrome 代码缓存"
                    } else {
                        "Edge 代码缓存"
                    };
                    add_rule(
                        rules,
                        "cache",
                        "cache",
                        cache_label,
                        ent.path().join("Cache"),
                        RuleMode::Item,
                        0,
                    );
                    add_rule(
                        rules,
                        "cache",
                        "cache",
                        code_label,
                        ent.path().join("Code Cache"),
                        RuleMode::Item,
                        0,
                    );
                }
            }
        }
    }
    let firefox = local.join("Mozilla").join("Firefox").join("Profiles");
    if let Ok(rd) = fs::read_dir(&firefox) {
        for ent in rd.flatten() {
            add_rule(
                rules,
                "cache",
                "cache",
                "Firefox 缓存",
                ent.path().join("cache2"),
                RuleMode::Item,
                0,
            );
        }
    }
}

#[cfg(target_os = "windows")]
fn platform_rules() -> Vec<CleanerRule> {
    let mut rules = Vec::new();
    add_rule(
        &mut rules,
        "temp",
        "temp",
        "用户临时文件",
        std::env::temp_dir(),
        RuleMode::Children,
        86_400,
    );
    if let Some(local) = dirs::data_local_dir() {
        add_rule(
            &mut rules,
            "temp",
            "temp",
            "本地临时文件",
            local.join("Temp"),
            RuleMode::Children,
            86_400,
        );
        add_rule(
            &mut rules,
            "cache",
            "cache",
            "Direct3D 着色器缓存",
            local.join("D3DSCache"),
            RuleMode::Item,
            0,
        );
        add_rule(
            &mut rules,
            "cache",
            "cache",
            "Windows INetCache",
            local.join("Microsoft").join("Windows").join("INetCache"),
            RuleMode::Item,
            0,
        );
        add_rule(
            &mut rules,
            "cache",
            "cache",
            "NVIDIA DXCache",
            local.join("NVIDIA").join("DXCache"),
            RuleMode::Item,
            0,
        );
        add_rule(
            &mut rules,
            "logs",
            "logs",
            "崩溃转储",
            local.join("CrashDumps"),
            RuleMode::Item,
            0,
        );
        add_rule(
            &mut rules,
            "logs",
            "logs",
            "Windows 错误报告存档",
            local
                .join("Microsoft")
                .join("Windows")
                .join("WER")
                .join("ReportArchive"),
            RuleMode::Item,
            0,
        );
        add_rule(
            &mut rules,
            "logs",
            "logs",
            "Windows 错误报告队列",
            local
                .join("Microsoft")
                .join("Windows")
                .join("WER")
                .join("ReportQueue"),
            RuleMode::Item,
            0,
        );
    }
    add_windows_browser_rules(&mut rules);
    rules
}

#[cfg(target_os = "macos")]
fn platform_rules() -> Vec<CleanerRule> {
    let mut rules = Vec::new();
    let home = home_dir();
    add_rule(
        &mut rules,
        "temp",
        "temp",
        "用户临时文件",
        std::env::temp_dir(),
        RuleMode::Children,
        86_400,
    );
    add_rule(
        &mut rules,
        "cache",
        "cache",
        "用户应用缓存",
        home.join("Library").join("Caches"),
        RuleMode::Children,
        0,
    );
    add_rule(
        &mut rules,
        "logs",
        "logs",
        "用户日志与诊断报告",
        home.join("Library").join("Logs"),
        RuleMode::Children,
        0,
    );
    add_rule(
        &mut rules,
        "logs",
        "logs",
        "崩溃报告",
        home.join("Library")
            .join("Application Support")
            .join("CrashReporter"),
        RuleMode::Item,
        0,
    );
    rules
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn platform_rules() -> Vec<CleanerRule> {
    let mut rules = Vec::new();
    let home = home_dir();
    add_rule(
        &mut rules,
        "cache",
        "cache",
        "用户应用缓存",
        home.join(".cache"),
        RuleMode::Children,
        0,
    );
    add_rule(
        &mut rules,
        "logs",
        "logs",
        "X 会话错误日志",
        home.join(".xsession-errors"),
        RuleMode::Item,
        0,
    );
    add_rule(
        &mut rules,
        "logs",
        "logs",
        "X 会话错误日志（旧）",
        home.join(".xsession-errors.old"),
        RuleMode::Item,
        0,
    );
    rules
}

fn whitelist_path(data_dir: &Path) -> PathBuf {
    data_dir.join("cleaner-whitelist.json")
}

const WHITELIST_VERSION: &str = "2";

/// 0.6.0 早期版本自动写入的默认白名单；后续版本不再预置，仅用于迁移清理
const LEGACY_DEFAULT_WHITELIST: &[&str] = &[
    "~/.claude",
    "~/.claude.json",
    "~/.codex",
    "~/.gemini",
    "~/.cursor",
    "~/.aider",
    "~/.continue",
    "~/.cline",
    "~/.windsurf",
    "~/.opencode",
    "~/CLAUDE.md",
    "~/AGENTS.md",
    "~/MEMORY.md",
];

pub fn load_whitelist(data_dir: &Path) -> Vec<String> {
    let file = whitelist_path(data_dir);
    let mut list: Vec<String> = fs::read_to_string(&file)
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_default();
    let marker = data_dir.join("cleaner-whitelist.version");
    let version = fs::read_to_string(&marker)
        .ok()
        .map(|v| v.trim().to_string());
    if version.as_deref() == Some("1") {
        // 移除旧版本自动预置的 Agent 记忆/配置文件白名单，保留用户手动添加的项
        let before = list.len();
        list.retain(|item| !LEGACY_DEFAULT_WHITELIST.contains(&item.as_str()));
        let _ = fs::create_dir_all(data_dir);
        if list.len() != before {
            save_whitelist(data_dir, &list);
        }
        let _ = fs::write(&marker, WHITELIST_VERSION);
    } else if version.as_deref() != Some(WHITELIST_VERSION) {
        let _ = fs::create_dir_all(data_dir);
        let _ = fs::write(&marker, WHITELIST_VERSION);
    }
    list
}

pub fn save_whitelist(data_dir: &Path, list: &[String]) {
    let _ = fs::create_dir_all(data_dir);
    if let Ok(s) = serde_json::to_string_pretty(list) {
        let _ = fs::write(whitelist_path(data_dir), s);
    }
}

pub fn add_whitelist(data_dir: &Path, path: &str) -> Vec<String> {
    let mut list = load_whitelist(data_dir);
    let value = path.trim().to_string();
    if !value.is_empty() && !list.contains(&value) {
        list.push(value);
        save_whitelist(data_dir, &list);
    }
    list
}

pub fn remove_whitelist(data_dir: &Path, path: &str) -> Vec<String> {
    let mut list = load_whitelist(data_dir);
    list.retain(|p| p != path);
    save_whitelist(data_dir, &list);
    list
}

fn expand_whitelist_entry(entry: &str) -> String {
    let trimmed = entry.trim().trim_matches('"').trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed == "~" {
        return normalize_display_path(&home_dir());
    }
    if let Some(rest) = trimmed.strip_prefix("~/").or_else(|| trimmed.strip_prefix("~\\")) {
        return normalize_display_path(&home_dir().join(rest));
    }
    trimmed.to_string()
}

fn normalize_for_match(s: &str) -> String {
    let replaced = s.replace('\\', "/");
    let mut trimmed = replaced.trim_end_matches('/').to_string();
    if trimmed.is_empty() && replaced.starts_with('/') {
        trimmed.push('/');
    }
    #[cfg(target_os = "windows")]
    {
        return trimmed.to_lowercase();
    }
    #[cfg(not(target_os = "windows"))]
    {
        trimmed
    }
}

/// 单个路径段内的通配符匹配：* 匹配 0 个或多个非分隔符字符，? 匹配恰好 1 个非分隔符字符
fn wildcard_segment_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let mut dp = vec![vec![false; t.len() + 1]; p.len() + 1];
    dp[0][0] = true;
    for i in 1..=p.len() {
        if p[i - 1] == '*' {
            dp[i][0] = dp[i - 1][0];
        }
    }
    for i in 1..=p.len() {
        for j in 1..=t.len() {
            if p[i - 1] == '*' {
                dp[i][j] = dp[i - 1][j] || dp[i][j - 1];
            } else if p[i - 1] == '?' || p[i - 1] == t[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            }
        }
    }
    dp[p.len()][t.len()]
}

/// 路径通配符匹配：
/// - `*` 匹配同一层内的任意字符（不跨 `/`）
/// - `**` 作为完整路径段时匹配零个或多个目录层级
/// - `?` 匹配同一层内的单个字符（不跨 `/`）
fn wildcard_match(pattern: &str, text: &str) -> bool {
    let pseg: Vec<&str> = pattern.split('/').collect();
    let tseg: Vec<&str> = text.split('/').collect();
    let n = pseg.len();
    let m = tseg.len();
    let mut dp = vec![vec![false; m + 1]; n + 1];
    dp[0][0] = true;
    for i in 1..=n {
        if pseg[i - 1] == "**" {
            dp[i][0] = dp[i - 1][0];
        }
    }
    for i in 1..=n {
        for j in 1..=m {
            if pseg[i - 1] == "**" {
                dp[i][j] = dp[i - 1][j] || dp[i][j - 1];
            } else if wildcard_segment_match(pseg[i - 1], tseg[j - 1]) {
                dp[i][j] = dp[i - 1][j - 1];
            }
        }
    }
    dp[n][m]
}

fn whitelist_entry_matches(path_norm: &str, entry: &str) -> bool {
    let pat = normalize_for_match(&expand_whitelist_entry(entry));
    if pat.is_empty() {
        return false;
    }
    if pat.contains('*') || pat.contains('?') {
        if wildcard_match(&pat, path_norm) {
            return true;
        }
        // 通配符匹配到祖先目录时，其下内容也视为命中
        let mut idx = 0usize;
        while let Some(pos) = path_norm[idx..].find('/') {
            let cut = idx + pos;
            if cut > 0 && wildcard_match(&pat, &path_norm[..cut]) {
                return true;
            }
            idx = cut + 1;
        }
        false
    } else {
        path_norm == pat || path_norm.starts_with(&format!("{}/", pat))
    }
}

fn is_ignored(path: &Path, whitelist: &[String]) -> bool {
    if whitelist.is_empty() {
        return false;
    }
    let path_norm = normalize_for_match(&normalize_display_path(path));
    whitelist
        .iter()
        .any(|entry| whitelist_entry_matches(&path_norm, entry))
}

fn is_protected(path: &Path, data_dir: &Path) -> bool {
    if path == data_dir || path.starts_with(data_dir) || data_dir.starts_with(path) {
        return true;
    }
    if path.parent().is_none() {
        return true;
    }
    if path == home_dir() {
        return true;
    }
    false
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn modified_ms(md: &fs::Metadata) -> i64 {
    md.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| normalize_display_path(path))
}

struct WalkOutcome {
    size: u64,
    files: u64,
    newest: i64,
    top: Vec<CleanerFile>,
    cancelled: bool,
}

fn walk_entries(
    root: &Path,
    data_dir: &Path,
    whitelist: &[String],
    cancel: &AtomicBool,
    scanned: &mut u64,
    on_progress: &mut impl FnMut(u64, &str),
    errors: &mut Vec<String>,
    top_limit: usize,
) -> WalkOutcome {
    let mut out = WalkOutcome {
        size: 0,
        files: 0,
        newest: 0,
        top: Vec::new(),
        cancelled: false,
    };
    let md = match fs::symlink_metadata(root) {
        Ok(m) => m,
        Err(_) => return out,
    };
    if md.file_type().is_symlink() {
        return out;
    }
    if md.is_file() {
        let size = md.len();
        let modified = modified_ms(&md);
        out.size = size;
        out.files = 1;
        out.newest = modified;
        if top_limit > 0 {
            out.top.push(CleanerFile {
                path: normalize_display_path(root),
                name: file_name_of(root),
                size,
                modified,
            });
        }
        return out;
    }
    if !md.is_dir() {
        return out;
    }

    let mut heap: BinaryHeap<Reverse<(u64, String, i64)>> = BinaryHeap::new();
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::SeqCst) {
            out.cancelled = true;
            break;
        }
        let rd = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(e) => {
                if errors.len() < MAX_ERRORS {
                    errors.push(format!("{}: {}", dir.display(), e));
                }
                continue;
            }
        };
        for ent in rd {
            if cancel.load(Ordering::SeqCst) {
                out.cancelled = true;
                break;
            }
            let Ok(ent) = ent else { continue };
            let path = ent.path();
            *scanned += 1;
            if *scanned % 128 == 0 {
                on_progress(*scanned, &normalize_display_path(&path));
            }
            if is_protected(&path, data_dir) || is_ignored(&path, whitelist) {
                continue;
            }
            let md = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(_) => continue,
            };
            if md.file_type().is_symlink() {
                continue;
            }
            if md.is_dir() {
                stack.push(path);
                continue;
            }
            if !md.is_file() {
                continue;
            }
            let size = md.len();
            let modified = modified_ms(&md);
            out.size += size;
            out.files += 1;
            if modified > out.newest {
                out.newest = modified;
            }
            if top_limit > 0 {
                let display = normalize_display_path(&path);
                if heap.len() < top_limit {
                    heap.push(Reverse((size, display, modified)));
                } else if let Some(Reverse((min_size, _, _))) = heap.peek() {
                    if size > *min_size {
                        heap.pop();
                        heap.push(Reverse((size, display, modified)));
                    }
                }
            }
        }
        if out.cancelled {
            break;
        }
    }
    let mut items: Vec<(u64, String, i64)> = heap.into_iter().map(|Reverse(x)| x).collect();
    items.sort_by(|a, b| b.0.cmp(&a.0));
    out.top = items
        .into_iter()
        .map(|(size, path, modified)| {
            let name = Path::new(&path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.clone());
            CleanerFile {
                path,
                name,
                size,
                modified,
            }
        })
        .collect();
    out
}

fn newest_mtime(path: &Path) -> i64 {
    let md = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    if md.file_type().is_symlink() {
        return 0;
    }
    if md.is_file() {
        return modified_ms(&md);
    }
    if !md.is_dir() {
        return 0;
    }
    let mut newest = modified_ms(&md);
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for ent in rd.flatten() {
            let p = ent.path();
            let Ok(m) = fs::symlink_metadata(&p) else { continue };
            if m.file_type().is_symlink() {
                continue;
            }
            if m.is_dir() {
                stack.push(p);
            } else if m.is_file() {
                let t = modified_ms(&m);
                if t > newest {
                    newest = t;
                }
            }
        }
    }
    newest
}

fn measure_target(path: &Path) -> (u64, u64) {
    let md = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return (0, 0),
    };
    if md.file_type().is_symlink() {
        return (0, 0);
    }
    if md.is_file() {
        return (md.len(), 1);
    }
    if !md.is_dir() {
        return (0, 0);
    }
    let mut size = 0u64;
    let mut files = 0u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for ent in rd.flatten() {
            let p = ent.path();
            let Ok(m) = fs::symlink_metadata(&p) else { continue };
            if m.file_type().is_symlink() {
                continue;
            }
            if m.is_dir() {
                stack.push(p);
            } else if m.is_file() {
                size += m.len();
                files += 1;
            }
        }
    }
    (size, files)
}

const PERSONAL_MIN_AGE_SECS: u64 = 86_400;

fn personal_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    for dir in [
        dirs::desktop_dir(),
        dirs::document_dir(),
        dirs::download_dir(),
    ]
    .into_iter()
    .flatten()
    {
        if dir.is_dir() && !roots.iter().any(|r| r == &dir) {
            roots.push(dir);
        }
    }
    roots
}

fn is_personal_junk_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    if matches!(
        lower.as_str(),
        ".ds_store" | "thumbs.db" | "ehthumbs.db" | "desktop.ini"
    ) {
        return true;
    }
    if lower.starts_with("~$") || name.ends_with('~') {
        return true;
    }
    for ext in [
        "tmp",
        "temp",
        "bak",
        "old",
        "part",
        "crdownload",
        "download",
        "dmp",
        "swp",
        "swo",
    ] {
        if lower.ends_with(&format!(".{}", ext)) {
            return true;
        }
    }
    false
}

fn is_personal_junk_target(path: &Path, roots: &[PathBuf]) -> bool {
    let md = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return false,
    };
    if !md.is_file() || md.file_type().is_symlink() {
        return false;
    }
    let name = match path.file_name() {
        Some(n) => n.to_string_lossy().to_string(),
        None => return false,
    };
    if !is_personal_junk_name(&name) {
        return false;
    }
    roots.iter().any(|root| path.starts_with(root))
}

fn scan_personal_roots(
    roots: &[PathBuf],
    data_dir: &Path,
    whitelist: &[String],
    cancel: &AtomicBool,
    scanned: &mut u64,
    on_progress: &mut impl FnMut(u64, &str),
    errors: &mut Vec<String>,
) -> Vec<CleanerItem> {
    let mut items: Vec<CleanerItem> = Vec::new();
    if roots.is_empty() {
        return items;
    }
    let cutoff = now_ms() - (PERSONAL_MIN_AGE_SECS as i64) * 1000;
    for root in roots {
        let root_label = file_name_of(root);
        let mut stack: Vec<PathBuf> = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            if cancel.load(Ordering::SeqCst) {
                return items;
            }
            let rd = match fs::read_dir(&dir) {
                Ok(r) => r,
                Err(e) => {
                    if errors.len() < MAX_ERRORS {
                        errors.push(format!("{}: {}", dir.display(), e));
                    }
                    continue;
                }
            };
            for ent in rd.flatten() {
                if cancel.load(Ordering::SeqCst) {
                    return items;
                }
                let path = ent.path();
                *scanned += 1;
                if *scanned % 128 == 0 {
                    on_progress(*scanned, &normalize_display_path(&path));
                }
                let md = match fs::symlink_metadata(&path) {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                if md.file_type().is_symlink() {
                    continue;
                }
                if is_protected(&path, data_dir) || is_ignored(&path, whitelist) {
                    continue;
                }
                if md.is_dir() {
                    stack.push(path);
                    continue;
                }
                if !md.is_file() {
                    continue;
                }
                let name = match path.file_name() {
                    Some(n) => n.to_string_lossy().to_string(),
                    None => continue,
                };
                if !is_personal_junk_name(&name) {
                    continue;
                }
                let modified = modified_ms(&md);
                if modified > cutoff {
                    continue;
                }
                let size = md.len();
                let display = normalize_display_path(&path);
                items.push(CleanerItem {
                    path: display.clone(),
                    name,
                    rule_id: "personal".into(),
                    rule_label: format!("{} · 个人文档", root_label),
                    size,
                    file_count: 1,
                    is_dir: false,
                    files: vec![CleanerFile {
                        path: display,
                        name: file_name_of(&path),
                        size,
                        modified,
                    }],
                });
            }
        }
    }
    items
}

pub fn scan(
    data_dir: &Path,
    include_personal: bool,
    categories: &[String],
    cancel: std::sync::Arc<AtomicBool>,
    on_progress: impl FnMut(u64, &str),
) -> CleanerReport {
    let rules = platform_rules();
    scan_with_rules(data_dir, &rules, include_personal, categories, cancel, on_progress)
}

fn scan_with_rules(
    data_dir: &Path,
    rules: &[CleanerRule],
    include_personal: bool,
    categories: &[String],
    cancel: std::sync::Arc<AtomicBool>,
    mut on_progress: impl FnMut(u64, &str),
) -> CleanerReport {
    let started = Instant::now();
    let whitelist = load_whitelist(data_dir);
    let mut scanned: u64 = 0;
    let mut errors: Vec<String> = Vec::new();
    let mut cancelled = false;
    let mut category_items: Vec<(String, Vec<CleanerItem>)> = Vec::new();
    let now = now_ms();

    for rule in rules {
        if cancelled {
            break;
        }
        if !categories.is_empty() && !categories.iter().any(|c| c == rule.category) {
            continue;
        }
        let cutoff_ms = if rule.min_age_secs > 0 {
            now - (rule.min_age_secs as i64) * 1000
        } else {
            i64::MAX
        };
        let slot = match category_items.iter().position(|(id, _)| id == rule.category) {
            Some(i) => i,
            None => {
                category_items.push((rule.category.to_string(), Vec::new()));
                category_items.len() - 1
            }
        };
        match rule.mode {
            RuleMode::Children => {
                let Ok(rd) = fs::read_dir(&rule.root) else {
                    continue;
                };
                for ent in rd.flatten() {
                    if cancel.load(Ordering::SeqCst) {
                        cancelled = true;
                        break;
                    }
                    let path = ent.path();
                    let md = match fs::symlink_metadata(&path) {
                        Ok(m) => m,
                        Err(_) => continue,
                    };
                    if md.file_type().is_symlink() {
                        continue;
                    }
                    if is_protected(&path, data_dir) || is_ignored(&path, &whitelist) {
                        continue;
                    }
                    if !md.is_dir() && !md.is_file() {
                        continue;
                    }
                    let outcome = if md.is_file() {
                        scanned += 1;
                        let size = md.len();
                        let modified = modified_ms(&md);
                        let mut top = Vec::new();
                        if size > 0 {
                            top.push(CleanerFile {
                                path: normalize_display_path(&path),
                                name: file_name_of(&path),
                                size,
                                modified,
                            });
                        }
                        WalkOutcome {
                            size,
                            files: 1,
                            newest: modified,
                            top,
                            cancelled: false,
                        }
                    } else {
                        walk_entries(
                            &path,
                            data_dir,
                            &whitelist,
                            &cancel,
                            &mut scanned,
                            &mut on_progress,
                            &mut errors,
                            PREVIEW_LIMIT,
                        )
                    };
                    if outcome.cancelled {
                        cancelled = true;
                        break;
                    }
                    if rule.min_age_secs > 0 && outcome.newest > cutoff_ms {
                        continue;
                    }
                    if outcome.files == 0 {
                        continue;
                    }
                    category_items[slot].1.push(CleanerItem {
                        path: normalize_display_path(&path),
                        name: file_name_of(&path),
                        rule_id: rule.id.to_string(),
                        rule_label: rule.label.to_string(),
                        size: outcome.size,
                        file_count: outcome.files,
                        is_dir: md.is_dir(),
                        files: outcome.top,
                    });
                }
            }
            RuleMode::Item => {
                let md = match fs::symlink_metadata(&rule.root) {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                if md.file_type().is_symlink() {
                    continue;
                }
                if is_protected(&rule.root, data_dir) || is_ignored(&rule.root, &whitelist) {
                    continue;
                }
                let outcome = if md.is_file() {
                    scanned += 1;
                    let size = md.len();
                    let modified = modified_ms(&md);
                    WalkOutcome {
                        size,
                        files: 1,
                        newest: modified,
                        top: vec![CleanerFile {
                            path: normalize_display_path(&rule.root),
                            name: file_name_of(&rule.root),
                            size,
                            modified,
                        }],
                        cancelled: false,
                    }
                } else if md.is_dir() {
                    walk_entries(
                        &rule.root,
                        data_dir,
                        &whitelist,
                        &cancel,
                        &mut scanned,
                        &mut on_progress,
                        &mut errors,
                        PREVIEW_LIMIT,
                    )
                } else {
                    continue;
                };
                if outcome.cancelled {
                    cancelled = true;
                    break;
                }
                if rule.min_age_secs > 0 && outcome.newest > cutoff_ms {
                    continue;
                }
                if outcome.files == 0 {
                    continue;
                }
                category_items[slot].1.push(CleanerItem {
                    path: normalize_display_path(&rule.root),
                    name: file_name_of(&rule.root),
                    rule_id: rule.id.to_string(),
                    rule_label: rule.label.to_string(),
                    size: outcome.size,
                    file_count: outcome.files,
                    is_dir: md.is_dir(),
                    files: outcome.top,
                });
            }
        }
    }

    let personal_enabled =
        include_personal && (categories.is_empty() || categories.iter().any(|c| c == "personal"));
    if personal_enabled && !cancelled {
        let roots = personal_roots();
        let items = scan_personal_roots(
            &roots,
            data_dir,
            &whitelist,
            &cancel,
            &mut scanned,
            &mut on_progress,
            &mut errors,
        );
        if cancel.load(Ordering::SeqCst) {
            cancelled = true;
        }
        if !items.is_empty() {
            category_items.push(("personal".to_string(), items));
        }
    }

    let mut categories = Vec::new();
    let mut total_size = 0u64;
    let mut total_files = 0u64;
    for (id, mut items) in category_items {
        if items.is_empty() {
            continue;
        }
        items.sort_by(|a, b| b.size.cmp(&a.size));
        let cat_size: u64 = items.iter().map(|i| i.size).sum();
        let cat_files: u64 = items.iter().map(|i| i.file_count).sum();
        let (name, description) = category_meta(&id);
        total_size += cat_size;
        total_files += cat_files;
        categories.push(CleanerCategory {
            id,
            name: name.to_string(),
            description: description.to_string(),
            items,
            total_size: cat_size,
            file_count: cat_files,
        });
    }
    CleanerReport {
        categories,
        total_size,
        total_files,
        scanned,
        cancelled,
        duration_ms: started.elapsed().as_millis() as u64,
        errors,
    }
}

/// 列出清理项内某个目录的直接子项（文件与文件夹），用于逐层展开勾选
pub fn list_children(path_input: &str, data_dir: &Path) -> Result<Vec<CleanerChild>, AppError> {
    use crate::fs_util::friendly_io_error;
    let path = PathBuf::from(path_input);
    let md = fs::symlink_metadata(&path).map_err(|e| {
        AppError::new(
            "NOT_FOUND",
            format!("无法访问 {}：{}", path.display(), friendly_io_error(&e)),
        )
    })?;
    if md.file_type().is_symlink() || !md.is_dir() {
        return Err(AppError::new("NOT_A_DIRECTORY", "不是文件夹"));
    }
    let rules = platform_rules();
    let allowed = rules.iter().any(|r| match r.mode {
        RuleMode::Item => path == r.root || path.starts_with(&r.root),
        RuleMode::Children => path != r.root && path.starts_with(&r.root),
    });
    let whitelist = load_whitelist(data_dir);
    if !allowed || is_protected(&path, data_dir) || is_ignored(&path, &whitelist) {
        return Err(AppError::new("INVALID_ARGS", "不在允许清理的范围内"));
    }
    let rd = fs::read_dir(&path).map_err(|e| {
        AppError::new(
            "IO_ERROR",
            format!("无法读取目录 {}：{}", path.display(), friendly_io_error(&e)),
        )
    })?;
    let cancel = AtomicBool::new(false);
    let mut scanned = 0u64;
    let mut errors: Vec<String> = Vec::new();
    let mut dirs: Vec<CleanerChild> = Vec::new();
    let mut files: Vec<CleanerChild> = Vec::new();
    for ent in rd.flatten() {
        let p = ent.path();
        let m = match fs::symlink_metadata(&p) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if m.file_type().is_symlink() {
            continue;
        }
        if is_protected(&p, data_dir) || is_ignored(&p, &whitelist) {
            continue;
        }
        if m.is_dir() {
            let outcome = walk_entries(
                &p,
                data_dir,
                &whitelist,
                &cancel,
                &mut scanned,
                &mut |_, _| {},
                &mut errors,
                0,
            );
            dirs.push(CleanerChild {
                path: normalize_display_path(&p),
                name: file_name_of(&p),
                is_dir: true,
                size: outcome.size,
                file_count: outcome.files,
                modified: modified_ms(&m),
            });
        } else if m.is_file() {
            files.push(CleanerChild {
                path: normalize_display_path(&p),
                name: file_name_of(&p),
                is_dir: false,
                size: m.len(),
                file_count: 1,
                modified: modified_ms(&m),
            });
        }
    }
    dirs.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    files.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    dirs.extend(files);
    Ok(dirs)
}

fn contains_restricted_descendant(path: &Path, data_dir: &Path, whitelist: &[String]) -> Option<String> {
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        for ent in rd.flatten() {
            let p = ent.path();
            let Ok(md) = fs::symlink_metadata(&p) else { continue };
            if md.file_type().is_symlink() {
                continue;
            }
            if is_protected(&p, data_dir) {
                return Some("包含受保护的系统路径，已跳过".into());
            }
            if is_ignored(&p, whitelist) {
                return Some("包含白名单中的路径，已跳过".into());
            }
            if md.is_dir() {
                stack.push(p);
            }
        }
    }
    None
}

fn remove_tree_safe(
    dir: &Path,
    data_dir: &Path,
    whitelist: &[String],
    freed: &mut u64,
    files: &mut u64,
    skipped: &mut usize,
) -> Result<(), AppError> {
    let rd = fs::read_dir(dir).map_err(AppError::from)?;
    for ent in rd.flatten() {
        let p = ent.path();
        let md = match fs::symlink_metadata(&p) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if md.file_type().is_symlink() {
            continue;
        }
        if is_protected(&p, data_dir) || is_ignored(&p, whitelist) {
            *skipped += 1;
            continue;
        }
        if md.is_dir() {
            remove_tree_safe(&p, data_dir, whitelist, freed, files, skipped)?;
            if fs::remove_dir(&p).is_err() {
                *skipped += 1;
            }
        } else if md.is_file() {
            let len = md.len();
            match crate::fs_util::remove_any(&p) {
                Ok(()) => {
                    *freed += len;
                    *files += 1;
                }
                Err(_) => *skipped += 1,
            }
        }
    }
    Ok(())
}

/// 安全删除文件或目录：递归时跳过受保护/白名单路径；有部分内容无法删除时返回错误
fn remove_checked(
    path: &Path,
    data_dir: &Path,
    whitelist: &[String],
) -> Result<(u64, u64), AppError> {
    let md = fs::symlink_metadata(path).map_err(AppError::from)?;
    if md.file_type().is_symlink() {
        return Err(AppError::new("INVALID_ARGS", "跳过符号链接"));
    }
    if md.is_file() {
        let size = md.len();
        crate::fs_util::remove_any(path)?;
        return Ok((size, 1));
    }
    if !md.is_dir() {
        return Err(AppError::new("INVALID_ARGS", "不是可删除的文件或文件夹"));
    }
    let mut freed = 0u64;
    let mut files = 0u64;
    let mut skipped = 0usize;
    remove_tree_safe(path, data_dir, whitelist, &mut freed, &mut files, &mut skipped)?;
    let removed = fs::remove_dir(path).is_ok();
    if skipped > 0 || !removed {
        return Err(AppError::new(
            "PARTIAL_DELETE",
            format!(
                "部分内容无法删除（{} 项受保护、在白名单中或被占用），请关闭占用程序后重试",
                skipped.max(1)
            ),
        ));
    }
    Ok((freed, files))
}

pub fn clean(
    data_dir: &Path,
    journal: &mut Vec<TrashEntry>,
    requested: &[String],
    use_trash: bool,
) -> CleanerCleanResult {
    let rules = platform_rules();
    clean_with_rules(data_dir, journal, &rules, requested, use_trash)
}

fn clean_with_rules(
    data_dir: &Path,
    journal: &mut Vec<TrashEntry>,
    rules: &[CleanerRule],
    requested: &[String],
    use_trash: bool,
) -> CleanerCleanResult {
    let whitelist = load_whitelist(data_dir);
    let mut failures: Vec<CleanerFailure> = Vec::new();
    let mut targets: Vec<PathBuf> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();

    for raw in requested {
        let path = PathBuf::from(raw);
        let md = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(_) => {
                failures.push(CleanerFailure {
                    path: raw.clone(),
                    error: "路径不存在".into(),
                });
                continue;
            }
        };
        let rule = rules.iter().find(|r| match r.mode {
            RuleMode::Item => path == r.root || path.starts_with(&r.root),
            RuleMode::Children => path != r.root && path.starts_with(&r.root),
        });
        let personal_roots_cached = personal_roots();
        let is_personal = rule.is_none()
            && is_personal_junk_target(&path, &personal_roots_cached);
        let Some(rule) = rule else {
            if !is_personal {
                failures.push(CleanerFailure {
                    path: raw.clone(),
                    error: "不在允许清理的范围内".into(),
                });
                continue;
            }
            if md.file_type().is_symlink() {
                failures.push(CleanerFailure {
                    path: raw.clone(),
                    error: "跳过符号链接".into(),
                });
                continue;
            }
            if is_protected(&path, data_dir) || is_ignored(&path, &whitelist) {
                continue;
            }
            let cutoff = now_ms() - (PERSONAL_MIN_AGE_SECS as i64) * 1000;
            if modified_ms(&md) > cutoff {
                failures.push(CleanerFailure {
                    path: raw.clone(),
                    error: "最近修改的文件，已跳过".into(),
                });
                continue;
            }
            if seen.insert(path.clone()) {
                targets.push(path);
            }
            continue;
        };
        if md.file_type().is_symlink() {
            failures.push(CleanerFailure {
                path: raw.clone(),
                error: "跳过符号链接".into(),
            });
            continue;
        }
        if is_protected(&path, data_dir) || is_ignored(&path, &whitelist) {
            continue;
        }
        if rule.min_age_secs > 0 {
            let cutoff = now_ms() - (rule.min_age_secs as i64) * 1000;
            if newest_mtime(&path) > cutoff {
                failures.push(CleanerFailure {
                    path: raw.clone(),
                    error: "包含最近修改的文件，已跳过".into(),
                });
                continue;
            }
        }
        match rule.mode {
            RuleMode::Item if md.is_dir() => {
                let rd = match fs::read_dir(&path) {
                    Ok(r) => r,
                    Err(e) => {
                        failures.push(CleanerFailure {
                            path: raw.clone(),
                            error: e.to_string(),
                        });
                        continue;
                    }
                };
                for ent in rd.flatten() {
                    let child = ent.path();
                    let cm = match fs::symlink_metadata(&child) {
                        Ok(m) => m,
                        Err(_) => continue,
                    };
                    if cm.file_type().is_symlink()
                        || is_protected(&child, data_dir)
                        || is_ignored(&child, &whitelist)
                    {
                        continue;
                    }
                    if cm.is_dir()
                        && contains_restricted_descendant(&child, data_dir, &whitelist).is_some()
                    {
                        continue;
                    }
                    if seen.insert(child.clone()) {
                        targets.push(child);
                    }
                }
            }
            _ => {
                if md.is_dir() {
                    if let Some(reason) =
                        contains_restricted_descendant(&path, data_dir, &whitelist)
                    {
                        failures.push(CleanerFailure {
                            path: raw.clone(),
                            error: reason,
                        });
                        continue;
                    }
                }
                if seen.insert(path.clone()) {
                    targets.push(path);
                }
            }
        }
    }

    let mut result = CleanerCleanResult {
        freed_size: 0,
        deleted_files: 0,
        cleaned_items: 0,
        trashed_items: 0,
        failed: failures,
    };

    if use_trash {
        let strs: Vec<String> = targets
            .iter()
            .map(|p| normalize_display_path(p))
            .collect();
        let done = crate::trash::do_trash(&strs, journal, data_dir);
        result.trashed_items = done.len() as u64;
        result.cleaned_items = done.len() as u64;
        let moved: HashSet<String> = done.iter().map(|e| e.original_path.clone()).collect();
        for s in strs {
            if !moved.contains(&s) {
                result.failed.push(CleanerFailure {
                    path: s,
                    error: "无法移入回收站（可能仍被占用）".into(),
                });
            }
        }
        return result;
    }

    for target in targets {
        match remove_checked(&target, data_dir, &whitelist) {
            Ok((size, files)) => {
                result.freed_size += size;
                result.deleted_files += files;
                result.cleaned_items += 1;
            }
            Err(e) => result.failed.push(CleanerFailure {
                path: normalize_display_path(&target),
                error: e.message,
            }),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn temp_root(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fm-cleaner-test-{}-{}",
            tag,
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn set_age(path: &Path, secs_ago: u64) {
        let when = SystemTime::now() - Duration::from_secs(secs_ago);
        let ft = filetime::FileTime::from_system_time(when);
        if path.is_dir() {
            filetime::set_file_mtime(path, ft).unwrap();
        } else {
            filetime::set_file_mtime(path, ft).unwrap();
        }
    }

    #[test]
    fn children_rule_scans_old_items_and_clean_deletes_selected() {
        let root = temp_root("children");
        let data_dir = root.join("data");
        fs::create_dir_all(&data_dir).unwrap();
        let scan_root = root.join("junk");
        fs::create_dir_all(scan_root.join("old-dir")).unwrap();
        fs::write(scan_root.join("old-dir").join("a.log"), vec![b'x'; 100]).unwrap();
        fs::write(scan_root.join("old.txt"), vec![b'y'; 50]).unwrap();
        fs::write(scan_root.join("new.txt"), b"new").unwrap();
        // 所有项都设为 2 天前，除了 new.txt
        set_age(&scan_root.join("old-dir").join("a.log"), 2 * 86400);
        set_age(&scan_root.join("old-dir"), 2 * 86400);
        set_age(&scan_root.join("old.txt"), 2 * 86400);
        let rules = vec![CleanerRule {
            id: "temp",
            category: "temp",
            label: "测试临时文件",
            root: scan_root.clone(),
            mode: RuleMode::Children,
            min_age_secs: 86400,
        }];
        let report = scan_with_rules(&data_dir, &rules, false, &[], std::sync::Arc::new(AtomicBool::new(false)), |_, _| {});
        assert_eq!(report.categories.len(), 1);
        let items = &report.categories[0].items;
        // new.txt 因为太新被排除；old-dir 与 old.txt 被列出
        let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
        assert!(names.contains(&"old-dir"));
        assert!(names.contains(&"old.txt"));
        assert!(!names.contains(&"new.txt"));
        assert_eq!(report.total_size, 150);
        assert_eq!(report.total_files, 2);

        // 清理选中项
        let mut journal = Vec::new();
        let selected = vec![
            normalize_display_path(&scan_root.join("old-dir")),
            normalize_display_path(&scan_root.join("old.txt")),
            normalize_display_path(&root.join("outside.txt")),
        ];
        let res = clean_with_rules(&data_dir, &mut journal, &rules, &selected, false);
        assert_eq!(res.freed_size, 150);
        assert_eq!(res.deleted_files, 2);
        assert_eq!(res.failed.len(), 1); // outside.txt 被拒绝
        assert!(!scan_root.join("old-dir").exists());
        assert!(!scan_root.join("old.txt").exists());
        assert!(scan_root.join("new.txt").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn item_rule_keeps_root_and_respects_whitelist() {
        let root = temp_root("item");
        let data_dir = root.join("data");
        fs::create_dir_all(&data_dir).unwrap();
        let cache_root = root.join("cache");
        fs::create_dir_all(cache_root.join("sub")).unwrap();
        fs::write(cache_root.join("sub").join("c.bin"), vec![b'z'; 300]).unwrap();
        let keep = cache_root.join("keep");
        fs::create_dir_all(&keep).unwrap();
        fs::write(keep.join("k.bin"), vec![b'k'; 40]).unwrap();
        add_whitelist(&data_dir, &normalize_display_path(&keep));
        let rules = vec![CleanerRule {
            id: "cache",
            category: "cache",
            label: "测试缓存",
            root: cache_root.clone(),
            mode: RuleMode::Item,
            min_age_secs: 0,
        }];
        let report = scan_with_rules(&data_dir, &rules, false, &[], std::sync::Arc::new(AtomicBool::new(false)), |_, _| {});
        assert_eq!(report.total_size, 300);
        assert_eq!(report.total_files, 1);
        let item = &report.categories[0].items[0];
        assert_eq!(item.file_count, 1);
        assert!(item.files.len() == 1 && item.files[0].name == "c.bin");

        let mut journal = Vec::new();
        let res = clean_with_rules(
            &data_dir,
            &mut journal,
            &rules,
            &[normalize_display_path(&cache_root)],
            false,
        );
        assert_eq!(res.freed_size, 300);
        assert!(res.failed.is_empty());
        // 根目录保留，白名单目录保留
        assert!(cache_root.exists());
        assert!(keep.join("k.bin").exists());
        assert!(!cache_root.join("sub").exists());
        let after = remove_whitelist(&data_dir, &normalize_display_path(&keep));
        assert!(!after.contains(&normalize_display_path(&keep)));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn personal_junk_names_and_roots_are_limited() {
        assert!(is_personal_junk_name("a.tmp"));
        assert!(is_personal_junk_name("A.TEMP"));
        assert!(is_personal_junk_name("backup.bak"));
        assert!(is_personal_junk_name("~$report.docx"));
        assert!(is_personal_junk_name("draft~"));
        assert!(is_personal_junk_name(".DS_Store"));
        assert!(is_personal_junk_name("Thumbs.db"));
        assert!(is_personal_junk_name("desktop.ini"));
        assert!(!is_personal_junk_name("report.docx"));
        assert!(!is_personal_junk_name("photo.jpg"));
        let root = temp_root("personal");
        let data_dir = root.join("data");
        let docs = root.join("Documents");
        fs::create_dir_all(&data_dir).unwrap();
        fs::create_dir_all(&docs).unwrap();
        // 默认不预置任何白名单项（用户可自行添加）
        let wl = load_whitelist(&data_dir);
        assert!(wl.is_empty());
        // 手动添加后移除可持久化
        let added = add_whitelist(&data_dir, "~/.claude");
        assert!(added.iter().any(|w| w == "~/.claude"));
        let after_rm = remove_whitelist(&data_dir, "~/.claude");
        assert!(!after_rm.iter().any(|w| w == "~/.claude"));
        let reloaded = load_whitelist(&data_dir);
        assert!(!reloaded.iter().any(|w| w == "~/.claude"));

        // 通配符语义：* 不跨目录，** 可跨多级目录，? 匹配单个字符
        assert!(wildcard_match("/A/*/B", "/A/x/B"));
        assert!(!wildcard_match("/A/*/B", "/A/x/y/B"));
        assert!(!wildcard_match("/A/*/B", "/A/B"));
        assert!(wildcard_match("/A/**/B", "/A/B"));
        assert!(wildcard_match("/A/**/B", "/A/x/B"));
        assert!(wildcard_match("/A/**/B", "/A/x/y/B"));
        assert!(!wildcard_match("/A/**/B", "/A/x/C"));
        assert!(wildcard_match("/A/?.txt", "/A/a.txt"));
        assert!(!wildcard_match("/A/?.txt", "/A/ab.txt"));
        assert!(!wildcard_match("/A/?.txt", "/A//.txt"));
        assert!(wildcard_match("/A/*", "/A/file"));
        assert!(!wildcard_match("/A/*", "/A/sub/file"));

        // 通配符白名单（~ 展开为用户主目录）
        let wl2 = add_whitelist(&data_dir, "~/Documents/*.tmp");
        assert!(is_ignored(&home_dir().join("Documents").join("a.tmp"), &wl2));
        assert!(!is_ignored(&home_dir().join("Documents").join("sub").join("b.tmp"), &wl2));
        assert!(!is_ignored(&home_dir().join("Documents").join("keep.txt"), &wl2));
        let _ = add_whitelist(&data_dir, "~/Documents/**/*.tmp");
        let wl2b = load_whitelist(&data_dir);
        assert!(is_ignored(&home_dir().join("Documents").join("a.tmp"), &wl2b));
        assert!(is_ignored(&home_dir().join("Documents").join("sub").join("b.tmp"), &wl2b));
        assert!(!is_ignored(&home_dir().join("Documents").join("keep.txt"), &wl2b));
        let wl3 = add_whitelist(&data_dir, "~/Downloads/cache*");
        assert!(is_ignored(&home_dir().join("Downloads").join("cache").join("x"), &wl3));
        assert!(!is_ignored(&home_dir().join("Downloads").join("other"), &wl3));
        let wl4 = add_whitelist(&data_dir, "/A/*/B");
        assert!(is_ignored(Path::new("/A/x/B/file.txt"), &wl4));
        assert!(!is_ignored(Path::new("/A/x/y/B/file.txt"), &wl4));
        fs::write(docs.join("a.tmp"), b"tmp").unwrap();
        fs::write(docs.join("keep.txt"), b"keep").unwrap();
        let rules: Vec<CleanerRule> = vec![];
        let report = scan_with_rules(
            &data_dir,
            &rules,
            false,
            &[],
            std::sync::Arc::new(AtomicBool::new(false)),
            |_, _| {},
        );
        assert!(report.categories.is_empty());
        // 直接测试个人垃圾目标判定
        assert!(is_personal_junk_target(&docs.join("a.tmp"), &[docs.clone()]));
        assert!(!is_personal_junk_target(&docs.join("keep.txt"), &[docs.clone()]));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn legacy_default_whitelist_is_removed_once_and_manual_entries_kept() {
        let root = temp_root("wl-migrate");
        let data_dir = root.join("data");
        fs::create_dir_all(&data_dir).unwrap();
        save_whitelist(&data_dir, &["~/.claude".to_string(), "/manual/*.tmp".to_string()]);
        fs::write(data_dir.join("cleaner-whitelist.version"), "1").unwrap();
        let migrated = load_whitelist(&data_dir);
        assert!(!migrated.iter().any(|w| w == "~/.claude"));
        assert!(migrated.iter().any(|w| w == "/manual/*.tmp"));
        // 迁移后用户手动重新添加的项不会被再次移除
        let added = add_whitelist(&data_dir, "~/.claude");
        assert!(added.iter().any(|w| w == "~/.claude"));
        let reloaded = load_whitelist(&data_dir);
        assert!(reloaded.iter().any(|w| w == "~/.claude"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_paths_outside_rules_and_protects_data_dir() {
        let root = temp_root("reject");
        let data_dir = root.join("data");
        fs::create_dir_all(data_dir.join("inner")).unwrap();
        fs::write(data_dir.join("inner").join("x"), b"x").unwrap();
        let rules = vec![CleanerRule {
            id: "cache",
            category: "cache",
            label: "测试缓存",
            root: data_dir.clone(),
            mode: RuleMode::Item,
            min_age_secs: 0,
        }];
        let report = scan_with_rules(&data_dir, &rules, false, &[], std::sync::Arc::new(AtomicBool::new(false)), |_, _| {});
        assert!(report.categories.is_empty());
        let mut journal = Vec::new();
        let res = clean_with_rules(
            &data_dir,
            &mut journal,
            &rules,
            &[normalize_display_path(&data_dir.join("inner").join("x"))],
            false,
        );
        assert_eq!(res.cleaned_items, 0);
        assert!(data_dir.join("inner").join("x").exists());
        let _ = fs::remove_dir_all(&root);
    }
}
