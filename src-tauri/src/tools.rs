use crate::fs_util::*;
use serde::Serialize;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};
use walkdir::WalkDir;

/* ---------------- MD5 (pure Rust, incremental) ---------------- */

pub struct Md5 {
    state: [u32; 4],
    buffer: [u8; 64],
    buf_len: usize,
    total_len: u64,
}

impl Md5 {
    pub fn new() -> Self {
        Self {
            state: [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476],
            buffer: [0u8; 64],
            buf_len: 0,
            total_len: 0,
        }
    }

    pub fn update(&mut self, data: &[u8]) {
        self.total_len = self.total_len.wrapping_add(data.len() as u64);
        let mut idx = 0usize;
        if self.buf_len > 0 {
            let need = 64 - self.buf_len;
            let take = need.min(data.len());
            self.buffer[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            idx += take;
            if self.buf_len == 64 {
                let block = self.buffer;
                self.process(&block);
                self.buf_len = 0;
            }
        }
        while idx + 64 <= data.len() {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[idx..idx + 64]);
            self.process(&block);
            idx += 64;
        }
        if idx < data.len() {
            let rest = data.len() - idx;
            self.buffer[..rest].copy_from_slice(&data[idx..]);
            self.buf_len = rest;
        }
    }

    fn process(&mut self, block: &[u8; 64]) {
        let mut m = [0u32; 16];
        for i in 0..16 {
            m[i] = u32::from_le_bytes([
                block[4 * i],
                block[4 * i + 1],
                block[4 * i + 2],
                block[4 * i + 3],
            ]);
        }
        const S: [u32; 64] = [
            7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20,
            5, 9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
            6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
        ];
        let mut k = [0u32; 64];
        for i in 0..64 {
            k[i] = (((i as f64 + 1.0).sin().abs()) * 4294967296.0) as u32;
        }
        let (mut a, mut b, mut c, mut d) = (self.state[0], self.state[1], self.state[2], self.state[3]);
        for i in 0..64 {
            let (f, g) = match i {
                0..=15 => ((b & c) | (!b & d), i),
                16..=31 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let f = f
                .wrapping_add(a)
                .wrapping_add(k[i])
                .wrapping_add(m[g]);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(f.rotate_left(S[i]));
        }
        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
    }

    pub fn finalize(mut self) -> [u8; 16] {
        let bit_len = self.total_len.wrapping_mul(8);
        let mut block = [0u8; 64];
        block[..self.buf_len].copy_from_slice(&self.buffer[..self.buf_len]);
        let mut idx = self.buf_len;
        block[idx] = 0x80;
        idx += 1;
        if idx > 56 {
            self.process(&block);
            block = [0u8; 64];
        }
        block[56..64].copy_from_slice(&bit_len.to_le_bytes());
        self.process(&block);
        let mut out = [0u8; 16];
        for i in 0..4 {
            out[4 * i..4 * i + 4].copy_from_slice(&self.state[i].to_le_bytes());
        }
        out
    }
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn compute_hash(path: &Path, algo: &str) -> Result<String, AppError> {
    let algo_l = algo.to_lowercase();
    let mut file = File::open(path).map_err(AppError::from)?;
    let mut buf = vec![0u8; 256 * 1024];
    match algo_l.as_str() {
        "md5" => {
            let mut h = Md5::new();
            loop {
                let n = file.read(&mut buf).map_err(AppError::from)?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(to_hex(&h.finalize()))
        }
        "sha1" => {
            let mut h = Sha1::new();
            loop {
                let n = file.read(&mut buf).map_err(AppError::from)?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(format!("{:x}", h.finalize()))
        }
        "sha256" => {
            let mut h = Sha256::new();
            loop {
                let n = file.read(&mut buf).map_err(AppError::from)?;
                if n == 0 {
                    break;
                }
                h.update(&buf[..n]);
            }
            Ok(format!("{:x}", h.finalize()))
        }
        _ => Err(AppError::new("INVALID_ARGS", "不支持的哈希算法")),
    }
}

/* ---------------- Duplicate finder ---------------- */

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DupProgress {
    pub id: String,
    pub phase: String,
    pub scanned: u64,
    pub total: u64,
    pub current: String,
    pub hashed: u64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DupGroup {
    pub hash: String,
    pub size: u64,
    pub files: Vec<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DupDone {
    pub id: String,
    pub groups: Vec<DupGroup>,
    pub total_wasted: u64,
    pub cancelled: bool,
}

fn file_sha256(path: &Path, cancel: &AtomicBool) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        if cancel.load(Ordering::SeqCst) {
            return None;
        }
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Some(format!("{:x}", h.finalize()))
}

pub fn start_duplicates(
    app: AppHandle,
    searches: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    root: String,
) -> Result<String, AppError> {
    let root_path = resolve_input(&root);
    if !root_path.is_dir() {
        return Err(AppError::new("NOT_A_DIRECTORY", "不是文件夹"));
    }
    let id = format!("d{}", now_millis());
    let cancel = Arc::new(AtomicBool::new(false));
    searches.lock().unwrap().insert(id.clone(), cancel.clone());
    let id_clone = id.clone();

    std::thread::spawn(move || {
        let mut size_map: HashMap<u64, Vec<std::path::PathBuf>> = HashMap::new();
        let mut scanned = 0u64;

        for entry in WalkDir::new(&root_path)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| {
                e.depth() == 0 || !e.file_name().to_string_lossy().starts_with('.')
            })
        {
            if cancel.load(Ordering::SeqCst) {
                let _ = app.emit(
                    "dup-done",
                    DupDone {
                        id: id_clone.clone(),
                        groups: vec![],
                        total_wasted: 0,
                        cancelled: true,
                    },
                );
                searches.lock().unwrap().remove(&id_clone);
                return;
            }
            let Ok(entry) = entry else { continue };
            if !entry.file_type().is_file() {
                continue;
            }
            scanned += 1;
            if let Ok(md) = entry.metadata() {
                let size = md.len();
                if size > 0 {
                    size_map.entry(size).or_default().push(entry.path().to_path_buf());
                }
            }
            if scanned % 200 == 0 {
                let _ = app.emit(
                    "dup-progress",
                    DupProgress {
                        id: id_clone.clone(),
                        phase: "scan".to_string(),
                        scanned,
                        total: 0,
                        current: entry.path().to_string_lossy().to_string(),
                        hashed: 0,
                    },
                );
            }
        }

        let candidates: Vec<(u64, Vec<std::path::PathBuf>)> = size_map
            .into_iter()
            .filter(|(_, v)| v.len() > 1)
            .collect();
        let total: u64 = candidates.iter().map(|(_, v)| v.len() as u64).sum();
        let mut hashed = 0u64;
        let mut hash_map: HashMap<(u64, String), Vec<String>> = HashMap::new();

        for (size, paths) in candidates {
            for p in paths {
                if cancel.load(Ordering::SeqCst) {
                    let _ = app.emit(
                        "dup-done",
                        DupDone {
                            id: id_clone.clone(),
                            groups: vec![],
                            total_wasted: 0,
                            cancelled: true,
                        },
                    );
                    searches.lock().unwrap().remove(&id_clone);
                    return;
                }
                if let Some(h) = file_sha256(&p, &cancel) {
                    hash_map
                        .entry((size, h))
                        .or_default()
                        .push(p.to_string_lossy().to_string());
                }
                hashed += 1;
                if hashed % 10 == 0 || hashed == total {
                    let _ = app.emit(
                        "dup-progress",
                        DupProgress {
                            id: id_clone.clone(),
                            phase: "hash".to_string(),
                            scanned,
                            total,
                            current: p.to_string_lossy().to_string(),
                            hashed,
                        },
                    );
                }
            }
        }

        let mut groups: Vec<DupGroup> = hash_map
            .into_iter()
            .filter(|(_, files)| files.len() > 1)
            .map(|((size, hash), files)| DupGroup { hash, size, files })
            .collect();
        groups.sort_by(|a, b| b.size.cmp(&a.size).then(a.hash.cmp(&b.hash)));
        let total_wasted: u64 = groups
            .iter()
            .map(|g| g.size * (g.files.len() as u64 - 1))
            .sum();
        let _ = app.emit(
            "dup-done",
            DupDone {
                id: id_clone.clone(),
                groups,
                total_wasted,
                cancelled: false,
            },
        );
        searches.lock().unwrap().remove(&id_clone);
    });

    Ok(id)
}

/* ---------------- File attributes ---------------- */

pub fn set_attributes(
    raw_path: &str,
    hidden: Option<bool>,
    readonly: Option<bool>,
) -> Result<(), AppError> {
    let p = resolve_input(raw_path);
    #[cfg(target_os = "windows")]
    {
        return crate::win::set_file_attributes(&p, hidden, readonly);
    }
    #[cfg(not(target_os = "windows"))]
    {
    let _ = hidden;
    let md = fs::symlink_metadata(&p).map_err(AppError::from)?;
    let _ = hidden;
    if let Some(ro) = readonly {
        let mut perms = md.permissions();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = perms.mode();
            let new_mode = if ro { mode & !0o222 } else { mode | 0o200 };
            perms.set_mode(new_mode);
        }
        #[cfg(not(unix))]
        {
            perms.set_readonly(ro);
        }
        fs::set_permissions(&p, perms).map_err(AppError::from)?;
    }
    if let Some(h) = hidden {
        #[cfg(target_os = "macos")]
        {
            let flag = if h { "hidden" } else { "nohidden" };
            let _ = std::process::Command::new("chflags")
                .arg(flag)
                .arg(&p)
                .status();
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = h;
        }
    }
    Ok(())
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TextPreview {
    pub content: String,
    pub truncated: bool,
    pub size: u64,
    pub binary: bool,
}

pub fn read_text_preview(raw_path: &str, max_bytes: Option<u32>) -> Result<TextPreview, AppError> {
    let p = resolve_input(raw_path);
    let md = fs::metadata(&p).map_err(AppError::from)?;
    if md.is_dir() {
        return Err(AppError::new("IS_DIRECTORY", "文件夹不支持文本预览"));
    }
    let limit = max_bytes.unwrap_or(200_000).min(5_000_000) as usize;
    let mut file = File::open(&p).map_err(AppError::from)?;
    let mut buf = vec![0u8; limit + 1];
    let mut read_total = 0usize;
    while read_total < buf.len() {
        let n = file
            .read(&mut buf[read_total..])
            .map_err(AppError::from)?;
        if n == 0 {
            break;
        }
        read_total += n;
    }
    let truncated = read_total > limit;
    if read_total > limit {
        read_total = limit;
    }
    let bytes = &buf[..read_total];
    let binary = bytes.iter().take(4096).any(|b| *b == 0);
    let content = if binary {
        String::new()
    } else {
        String::from_utf8_lossy(bytes).to_string()
    };
    Ok(TextPreview {
        content,
        truncated,
        size: md.len(),
        binary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_known_vectors() {
        let mut h = Md5::new();
        h.update(b"abc");
        assert_eq!(to_hex(&h.finalize()), "900150983cd24fb0d6963f7d28e17f72");
        let h2 = Md5::new();
        assert_eq!(to_hex(&h2.finalize()), "d41d8cd98f00b204e9800998ecf8427e");
        let mut h3 = Md5::new();
        h3.update(b"a");
        h3.update(b"bc");
        assert_eq!(to_hex(&h3.finalize()), "900150983cd24fb0d6963f7d28e17f72");
    }

    #[test]
    fn compute_hash_algorithms() {
        let dir = std::env::temp_dir().join(format!("fm-hash-test-{}", now_millis()));
        fs::create_dir_all(&dir).unwrap();
        let f = dir.join("a.txt");
        fs::write(&f, b"abc").unwrap();
        assert_eq!(
            compute_hash(&f, "sha256").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            compute_hash(&f, "sha1").unwrap(),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            compute_hash(&f, "md5").unwrap(),
            "900150983cd24fb0d6963f7d28e17f72"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn text_preview_truncates() {
        let dir = std::env::temp_dir().join(format!("fm-preview-test-{}", now_millis()));
        fs::create_dir_all(&dir).unwrap();
        let f = dir.join("a.txt");
        fs::write(&f, "hello world").unwrap();
        let p = read_text_preview(&f.to_string_lossy(), Some(5)).unwrap();
        assert_eq!(p.content, "hello");
        assert!(p.truncated);
        assert!(!p.binary);
        fs::remove_dir_all(&dir).unwrap();
    }
}
/* ---------------- Finder tags / comment / times ---------------- */

#[cfg(target_os = "macos")]
const TAG_XATTR: &str = "com.apple.metadata:_kMDItemUserTags";
#[cfg(target_os = "macos")]
const COMMENT_XATTR: &str = "com.apple.metadata:kMDItemFinderComment";

// Linux 没有 Finder 元数据，使用标准的 user.* 扩展属性保存，跨文件系统通用
#[cfg(target_os = "linux")]
const TAG_XATTR_LINUX: &str = "user.winfile.tags";
#[cfg(target_os = "linux")]
const COMMENT_XATTR_LINUX: &str = "user.winfile.comment";

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn canonical_tag(raw: &str) -> Option<&'static str> {
    let name = raw.trim().split('\n').next().unwrap_or("").trim().to_lowercase();
    match name.as_str() {
        "red" | "红色" => Some("Red"),
        "orange" | "橙色" => Some("Orange"),
        "yellow" | "黄色" => Some("Yellow"),
        "green" | "绿色" => Some("Green"),
        "blue" | "蓝色" => Some("Blue"),
        "purple" | "紫色" => Some("Purple"),
        "gray" | "grey" | "灰色" => Some("Gray"),
        _ => None,
    }
}

#[cfg(target_os = "linux")]
pub fn read_tags(path: &Path) -> Vec<String> {
    let Some(bytes) = xattr::get(path, TAG_XATTR_LINUX).ok().flatten() else {
        return vec![];
    };
    let text = String::from_utf8_lossy(&bytes);
    let mut out: Vec<String> = Vec::new();
    for raw in text.split(',') {
        let Some(canon) = canonical_tag(raw) else {
            continue;
        };
        if !out.iter().any(|x| x == canon) {
            out.push(canon.to_string());
        }
    }
    out
}

#[cfg(target_os = "macos")]
pub fn read_tags(path: &Path) -> Vec<String> {
    let Some(bytes) = xattr::get(path, TAG_XATTR).ok().flatten() else {
        return vec![];
    };
    let Ok(val) = plist::Value::from_reader(std::io::Cursor::new(bytes)) else {
        return vec![];
    };
    let Some(arr) = val.into_array() else {
        return vec![];
    };
    let mut out: Vec<String> = Vec::new();
    for item in arr {
        let Some(s) = item.as_string() else { continue };
        let name = s.split('\n').next().unwrap_or("").trim().to_lowercase();
        let canon = match name.as_str() {
            "red" | "红色" => "Red",
            "orange" | "橙色" => "Orange",
            "yellow" | "黄色" => "Yellow",
            "green" | "绿色" => "Green",
            "blue" | "蓝色" => "Blue",
            "purple" | "紫色" => "Purple",
            "gray" | "grey" | "灰色" => "Gray",
            _ => continue,
        };
        if !out.iter().any(|x| x == canon) {
            out.push(canon.to_string());
        }
    }
    out
}

#[cfg(target_os = "linux")]
pub fn write_tags(raw_path: &str, tags: &[String]) -> Result<(), AppError> {
    let p = resolve_input(raw_path);
    let mut valid: Vec<&'static str> = Vec::new();
    for t in tags {
        if let Some(canon) = canonical_tag(t) {
            if !valid.contains(&canon) {
                valid.push(canon);
            }
        }
    }
    if valid.is_empty() {
        let _ = xattr::remove(&p, TAG_XATTR_LINUX);
        return Ok(());
    }
    xattr::set(&p, TAG_XATTR_LINUX, valid.join(",").as_bytes()).map_err(AppError::from)
}

#[cfg(target_os = "macos")]
pub fn write_tags(raw_path: &str, tags: &[String]) -> Result<(), AppError> {
    let p = resolve_input(raw_path);
    if tags.is_empty() {
        let _ = xattr::remove(&p, TAG_XATTR);
        return Ok(());
    }
    let mut arr: Vec<plist::Value> = Vec::new();
    for t in tags {
        let (name, idx) = match t.as_str() {
            "Red" => ("Red", 6),
            "Orange" => ("Orange", 7),
            "Yellow" => ("Yellow", 5),
            "Green" => ("Green", 2),
            "Blue" => ("Blue", 4),
            "Purple" => ("Purple", 3),
            "Gray" => ("Gray", 1),
            _ => continue,
        };
        arr.push(plist::Value::String(format!("{}\n{}", name, idx)));
    }
    let mut buf = Vec::new();
    plist::Value::Array(arr)
        .to_writer_binary(&mut buf)
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
    xattr::set(&p, TAG_XATTR, &buf).map_err(AppError::from)
}

#[cfg(target_os = "linux")]
pub fn read_comment(path: &Path) -> String {
    xattr::get(path, COMMENT_XATTR_LINUX)
        .ok()
        .flatten()
        .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
        .unwrap_or_default()
}

#[cfg(target_os = "windows")]
fn ads_path(raw_path: &str, stream: &str) -> std::path::PathBuf {
    let p = resolve_input(raw_path);
    std::path::PathBuf::from(format!("{}:{}", p.to_string_lossy(), stream))
}

#[cfg(target_os = "windows")]
fn read_ads(raw_path: &str, stream: &str) -> String {
    fs::read(ads_path(raw_path, stream))
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
        .unwrap_or_default()
}

#[cfg(target_os = "windows")]
fn write_ads(raw_path: &str, stream: &str, text: &str) -> Result<(), AppError> {
    let path = ads_path(raw_path, stream);
    fs::write(&path, text.as_bytes()).map_err(AppError::from)
}

#[cfg(target_os = "windows")]
pub fn read_tags(raw_path: &Path) -> Vec<String> {
    let text = read_ads(&raw_path.to_string_lossy(), "winfile.tags");
    let mut out: Vec<String> = Vec::new();
    for raw in text.split(',') {
        let Some(canon) = canonical_tag(raw) else {
            continue;
        };
        if !out.iter().any(|x| x == canon) {
            out.push(canon.to_string());
        }
    }
    out
}

#[cfg(target_os = "windows")]
pub fn write_tags(raw_path: &str, tags: &[String]) -> Result<(), AppError> {
    let mut valid: Vec<&'static str> = Vec::new();
    for t in tags {
        if let Some(canon) = canonical_tag(t) {
            if !valid.contains(&canon) {
                valid.push(canon);
            }
        }
    }
    write_ads(raw_path, "winfile.tags", &valid.join(","))
}

#[cfg(target_os = "windows")]
pub fn read_comment(path: &Path) -> String {
    read_ads(&path.to_string_lossy(), "winfile.comment")
}

#[cfg(target_os = "windows")]
pub fn write_comment(raw_path: &str, comment: &str) -> Result<(), AppError> {
    let trimmed = if comment.trim().is_empty() { "" } else { comment };
    write_ads(raw_path, "winfile.comment", trimmed)
}

#[cfg(target_os = "macos")]
pub fn read_comment(path: &Path) -> String {
    let Some(bytes) = xattr::get(path, COMMENT_XATTR).ok().flatten() else {
        return String::new();
    };
    plist::Value::from_reader(std::io::Cursor::new(bytes))
        .ok()
        .and_then(|v| v.as_string().map(|s| s.to_string()))
        .unwrap_or_default()
}

#[cfg(target_os = "linux")]
pub fn write_comment(raw_path: &str, comment: &str) -> Result<(), AppError> {
    let p = resolve_input(raw_path);
    if comment.trim().is_empty() {
        let _ = xattr::remove(&p, COMMENT_XATTR_LINUX);
        return Ok(());
    }
    xattr::set(&p, COMMENT_XATTR_LINUX, comment.as_bytes()).map_err(AppError::from)
}

#[cfg(target_os = "macos")]
pub fn write_comment(raw_path: &str, comment: &str) -> Result<(), AppError> {
    let p = resolve_input(raw_path);
    if comment.trim().is_empty() {
        let _ = xattr::remove(&p, COMMENT_XATTR);
        return Ok(());
    }
    let mut buf = Vec::new();
    plist::Value::String(comment.to_string())
        .to_writer_binary(&mut buf)
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
    xattr::set(&p, COMMENT_XATTR, &buf).map_err(AppError::from)
}

pub fn set_times(
    raw_path: &str,
    modified_ms: Option<i64>,
    accessed_ms: Option<i64>,
) -> Result<(), AppError> {
    let p = resolve_input(raw_path);
    let md = fs::metadata(&p).map_err(AppError::from)?;
    let cur_mtime = filetime::FileTime::from_last_modification_time(&md);
    let cur_atime = filetime::FileTime::from_last_access_time(&md);
    let to_ft = |ms: i64| {
        let secs = ms.div_euclid(1000);
        let nanos = (ms.rem_euclid(1000) * 1_000_000) as u32;
        filetime::FileTime::from_unix_time(secs, nanos)
    };
    let mtime = modified_ms.map(to_ft).unwrap_or(cur_mtime);
    let atime = accessed_ms.map(to_ft).unwrap_or(cur_atime);
    filetime::set_file_times(&p, atime, mtime).map_err(AppError::from)
}
