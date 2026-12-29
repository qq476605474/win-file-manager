use crate::fs_util::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// 在 Windows 上以隐藏控制台窗口方式运行外部命令（如 7-Zip 控制台程序）
fn hidden_cmd(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(crate::win::CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
}
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveEntry {
    pub name: String,
    pub size: u64,
    pub compressed_size: u64,
    pub modified: i64,
    pub is_dir: bool,
    pub encrypted: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveProgress {
    pub task_id: String,
    pub status: String,
    pub current_name: String,
    pub done: u64,
    pub total: u64,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CompressOptions {
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub split_mb: u64,
    #[serde(default)]
    pub name: Option<String>,
}

fn default_format() -> String {
    "zip".to_string()
}

fn emit_progress(app: &AppHandle, task_id: &str, status: &str, name: &str, done: u64, total: u64) {
    let _ = app.emit(
        "archive-progress",
        ArchiveProgress {
            task_id: task_id.to_string(),
            status: status.to_string(),
            current_name: name.to_string(),
            done,
            total,
        },
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    Zip,
    Tar,
    TarGz,
    Gz,
    External,
}

pub fn kind_of(path: &Path) -> Result<ArchiveKind, AppError> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if name.ends_with(".zip") {
        Ok(ArchiveKind::Zip)
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        Ok(ArchiveKind::TarGz)
    } else if name.ends_with(".tar") {
        Ok(ArchiveKind::Tar)
    } else if name.ends_with(".gz") {
        Ok(ArchiveKind::Gz)
    } else if name.ends_with(".7z")
        || name.ends_with(".rar")
        || name.ends_with(".001")
        || name.ends_with(".zipx")
    {
        Ok(ArchiveKind::External)
    } else {
        Err(AppError::new(
            "UNSUPPORTED_ARCHIVE",
            "暂不支持该压缩格式（支持 zip / tar / tar.gz / tgz / gz / 7z / rar / 分卷）",
        ))
    }
}

#[allow(dead_code)]
pub fn is_archive_name(name: &str) -> bool {
    let n = name.to_lowercase();
    n.ends_with(".zip")
        || n.ends_with(".tar")
        || n.ends_with(".tar.gz")
        || n.ends_with(".tgz")
        || n.ends_with(".gz")
        || n.ends_with(".7z")
        || n.ends_with(".rar")
        || n.ends_with(".001")
        || n.ends_with(".zipx")
}

fn zip_datetime_millis(dt: Option<zip::DateTime>) -> i64 {
    let Some(dt) = dt else { return 0 };
    let y = dt.year() as i64;
    let m = dt.month() as i64;
    let d = dt.day() as i64;
    let h = dt.hour() as i64;
    let mi = dt.minute() as i64;
    let s = dt.second() as i64;
    let y2 = y - if m <= 2 { 1 } else { 0 };
    let era = if y2 >= 0 { y2 } else { y2 - 399 } / 400;
    let yoe = y2 - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    (days * 86400 + h * 3600 + mi * 60 + s) * 1000
}

fn parse_7zz_time(s: &str) -> i64 {
    let s = s.trim();
    let (date, rest) = match s.split_once(' ') {
        Some(v) => v,
        None => return 0,
    };
    let time = rest.split('.').next().unwrap_or(rest);
    let dp: Vec<i64> = date.split('-').filter_map(|x| x.parse().ok()).collect();
    let tp: Vec<i64> = time.split(':').filter_map(|x| x.parse().ok()).collect();
    if dp.len() < 3 || tp.len() < 3 {
        return 0;
    }
    let (y, m, d) = (dp[0], dp[1], dp[2]);
    let y2 = y - if m <= 2 { 1 } else { 0 };
    let era = if y2 >= 0 { y2 } else { y2 - 399 } / 400;
    let yoe = y2 - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    (days * 86400 + tp[0] * 3600 + tp[1] * 60 + tp[2]) * 1000
}

pub fn find_7zz() -> Option<String> {
    let candidates = [
        "/opt/homebrew/bin/7zz",
        "/usr/local/bin/7zz",
        "/opt/homebrew/bin/7z",
        "/usr/local/bin/7z",
        "/usr/bin/7z",
        "/usr/bin/7zz",
    ];
    for c in candidates {
        if Path::new(c).exists() {
            return Some(c.to_string());
        }
    }
    #[cfg(target_os = "windows")]
    {
        let win_candidates = [
            "C:\\Program Files\\7-Zip\\7zz.exe",
            "C:\\Program Files\\7-Zip\\7z.exe",
            "C:\\Program Files (x86)\\7-Zip\\7zz.exe",
            "C:\\Program Files (x86)\\7-Zip\\7z.exe",
        ];
        for c in win_candidates {
            if Path::new(c).exists() {
                return Some(c.to_string());
            }
        }
        for name in ["7zz", "7z"] {
            if let Ok(out) = crate::win::hidden_output("where", &[name]) {
                if let Some(first) = String::from_utf8_lossy(&out).lines().next() {
                    let p = first.trim();
                    if !p.is_empty() && Path::new(p).exists() {
                        return Some(p.to_string());
                    }
                }
            }
        }
    }
    None
}

fn map_7zz_error(stderr: &str) -> AppError {
    let lower = stderr.to_lowercase();
    if lower.contains("wrong password")
        || lower.contains("can not open encrypted")
        || lower.contains("data error in encrypted")
    {
        AppError::new("PASSWORD_REQUIRED", "密码错误或需要密码")
    } else if lower.contains("can not open the file as archive")
        || lower.contains("is not archive")
        || lower.contains("unexpected end")
    {
        AppError::new(
            "ARCHIVE_ERROR",
            "无法读取压缩包，文件可能已损坏或格式不受支持",
        )
    } else if stderr.trim().is_empty() {
        AppError::new("ARCHIVE_ERROR", "7-Zip 处理失败")
    } else {
        AppError::new("ARCHIVE_ERROR", stderr.trim().to_string())
    }
}

fn parse_7zz_list(output: &str, path: &Path) -> Vec<ArchiveEntry> {
    let sep = "\n----------\n";
    let body = match output.find(sep) {
        Some(idx) => &output[idx + sep.len()..],
        None => return vec![],
    };
    let path_str = path.to_string_lossy().to_string();
    let mut out = Vec::new();
    for block in body.split("\n\n") {
        let mut name = String::new();
        let mut size = 0u64;
        let mut packed = 0u64;
        let mut modified = 0i64;
        let mut is_dir = false;
        let mut encrypted = false;
        let mut is_archive_info = false;
        for line in block.lines() {
            if let Some((k, v)) = line.split_once(" = ") {
                let k = k.trim();
                let v = v.trim();
                match k {
                    "Path" => name = v.to_string(),
                    "Size" => size = v.parse().unwrap_or(0),
                    "Packed Size" => packed = v.parse().unwrap_or(0),
                    "Modified" => modified = parse_7zz_time(v),
                    "Attributes" => {
                        if v.starts_with('D') || v.contains(" D") {
                            is_dir = true;
                        }
                    }
                    "Encrypted" => encrypted = v == "+",
                    "Type" => is_archive_info = true,
                    "Physical Size" => is_archive_info = true,
                    _ => {}
                }
            }
        }
        if name.is_empty() || is_archive_info {
            continue;
        }
        if name == path_str {
            continue;
        }
        let is_dir = is_dir || name.ends_with('/');
        out.push(ArchiveEntry {
            name,
            size,
            compressed_size: packed,
            modified,
            is_dir,
            encrypted,
        });
    }
    out
}

fn list_external(path: &Path, password: Option<&str>) -> Result<Vec<ArchiveEntry>, AppError> {
    let Some(bin) = find_7zz() else {
        return Err(AppError::new(
            "UNSUPPORTED_ARCHIVE",
            "处理 7z / rar / 分卷压缩包需要安装 7-Zip（7zz）",
        ));
    };
    let mut cmd = Command::new(&bin);
    hidden_cmd(&mut cmd);
    cmd.env("LC_ALL", "C");
    cmd.stdin(Stdio::null());
    cmd.arg("l").arg("-slt");
    // 始终显式传入密码参数（没有密码时传空密码），防止 7zz 在加密包上等待终端输入而卡住
    cmd.arg(format!("-p{}", password.unwrap_or("")));
    cmd.arg(path);
    let output = cmd
        .output()
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        return Err(map_7zz_error(&format!("{}\n{}", stderr, stdout)));
    }
    let text = String::from_utf8_lossy(&output.stdout).to_string();
    Ok(parse_7zz_list(&text, path))
}

pub fn list(raw_path: &str, password: Option<&str>) -> Result<Vec<ArchiveEntry>, AppError> {
    let p = resolve_input(raw_path);
    let kind = kind_of(&p)?;
    match kind {
        ArchiveKind::Zip => {
            let file = File::open(&p).map_err(AppError::from)?;
            let mut ar = zip::ZipArchive::new(file)
                .map_err(|e| AppError::new("ARCHIVE_ERROR", format!("无法读取压缩包: {}", e)))?;
            let mut out = Vec::new();
            for i in 0..ar.len() {
                let f = ar.by_index_raw(i).map_err(|e| {
                    AppError::new("ARCHIVE_ERROR", format!("无法读取压缩包: {}", e))
                })?;
                out.push(ArchiveEntry {
                    name: f.name().to_string(),
                    size: f.size(),
                    compressed_size: f.compressed_size(),
                    modified: zip_datetime_millis(f.last_modified()),
                    is_dir: f.is_dir(),
                    encrypted: f.encrypted(),
                });
            }
            Ok(out)
        }
        ArchiveKind::Tar => {
            let file = File::open(&p).map_err(AppError::from)?;
            read_tar(tar::Archive::new(file))
        }
        ArchiveKind::TarGz => {
            let file = File::open(&p).map_err(AppError::from)?;
            let dec = flate2::read::GzDecoder::new(file);
            read_tar(tar::Archive::new(dec))
        }
        ArchiveKind::Gz => {
            let md = fs::metadata(&p).map_err(AppError::from)?;
            let name = p
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "未命名".to_string());
            Ok(vec![ArchiveEntry {
                name,
                size: 0,
                compressed_size: md.len(),
                modified: millis(md.modified()),
                is_dir: false,
                encrypted: false,
            }])
        }
        ArchiveKind::External => list_external(&p, password),
    }
}

fn read_tar<R: Read>(mut ar: tar::Archive<R>) -> Result<Vec<ArchiveEntry>, AppError> {
    let mut out = Vec::new();
    let entries = ar
        .entries()
        .map_err(|e| AppError::new("ARCHIVE_ERROR", format!("无法读取压缩包: {}", e)))?;
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let header = entry.header();
        let name = entry
            .path()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let is_dir = header.entry_type().is_dir();
        out.push(ArchiveEntry {
            name,
            size: header.size().unwrap_or(0),
            compressed_size: 0,
            modified: header.mtime().map(|s| s as i64 * 1000).unwrap_or(0),
            is_dir,
            encrypted: false,
        });
    }
    Ok(out)
}

fn safe_relative(name: &str) -> Option<PathBuf> {
    let normalized = name.replace('\\', "/");
    let mut out = PathBuf::new();
    for comp in normalized.split('/') {
        if comp.is_empty() || comp == "." {
            continue;
        }
        if comp == ".." {
            return None;
        }
        out.push(comp);
    }
    if out.as_os_str().is_empty() {
        None
    } else {
        Some(out)
    }
}

pub fn extract(
    app: &AppHandle,
    task_id: &str,
    raw_path: &str,
    raw_dest: &str,
    selected: Option<Vec<String>>,
    password: Option<&str>,
) -> Result<usize, AppError> {
    extract_impl(Some(app), task_id, raw_path, raw_dest, selected, password)
}

pub fn extract_silent(
    raw_path: &str,
    raw_dest: &str,
    selected: Option<Vec<String>>,
    password: Option<&str>,
) -> Result<usize, AppError> {
    extract_impl(None, "", raw_path, raw_dest, selected, password)
}

pub fn human_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / 1024.0 / 1024.0)
    } else {
        format!("{:.2} GB", bytes as f64 / 1024.0 / 1024.0 / 1024.0)
    }
}

fn maybe_emit(
    app: Option<&AppHandle>,
    task_id: &str,
    status: &str,
    name: &str,
    done: u64,
    total: u64,
) {
    if let Some(a) = app {
        emit_progress(a, task_id, status, name, done, total);
    }
}

fn extract_impl(
    app: Option<&AppHandle>,
    task_id: &str,
    raw_path: &str,
    raw_dest: &str,
    selected: Option<Vec<String>>,
    password: Option<&str>,
) -> Result<usize, AppError> {
    let p = resolve_input(raw_path);
    let dest_dir = resolve_input(raw_dest);
    fs::create_dir_all(&dest_dir).map_err(AppError::from)?;
    let kind = kind_of(&p)?;
    let pwd = password.unwrap_or("").to_string();
    let set: Option<HashSet<String>> = selected.map(|v| v.into_iter().collect());
    let want = |name: &str| -> bool {
        match &set {
            None => true,
            Some(s) => {
                s.contains(name)
                    || s.iter()
                        .any(|sel| sel.ends_with('/') && name.starts_with(sel.as_str()))
            }
        }
    };
    let mut done = 0u64;
    let mut extracted = 0usize;

    match kind {
        ArchiveKind::Zip => {
            let file = File::open(&p).map_err(AppError::from)?;
            let mut ar = zip::ZipArchive::new(file)
                .map_err(|e| AppError::new("ARCHIVE_ERROR", format!("无法读取压缩包: {}", e)))?;
            let total = ar.len() as u64;
            for i in 0..ar.len() {
                let is_encrypted;
                let name;
                let is_dir;
                {
                    let f = ar.by_index_raw(i).map_err(|e| {
                        AppError::new("ARCHIVE_ERROR", format!("无法读取压缩包: {}", e))
                    })?;
                    name = f.name().to_string();
                    is_dir = f.is_dir();
                    is_encrypted = f.encrypted();
                }
                if !want(&name) {
                    continue;
                }
                let Some(rel) = safe_relative(&name) else { continue };
                let out_path = dest_dir.join(&rel);
                if is_dir || name.ends_with('/') {
                    let _ = fs::create_dir_all(&out_path);
                } else {
                    if let Some(parent) = out_path.parent() {
                        fs::create_dir_all(parent).map_err(AppError::from)?;
                    }
                    let mut out = File::create(&out_path).map_err(AppError::from)?;
                    if is_encrypted {
                        if pwd.is_empty() {
                            return Err(AppError::new(
                                "PASSWORD_REQUIRED",
                                "该压缩包已加密，请输入密码",
                            ));
                        }
                        let mut f = ar.by_index_decrypt(i, pwd.as_bytes()).map_err(|e| {
                            AppError::new("PASSWORD_REQUIRED", format!("密码错误或无法解密: {}", e))
                        })?;
                        io::copy(&mut f, &mut out).map_err(|e| {
                            AppError::new("PASSWORD_REQUIRED", format!("解密失败: {}", e))
                        })?;
                    } else {
                        let mut f = ar.by_index(i).map_err(|e| {
                            AppError::new("ARCHIVE_ERROR", format!("无法读取压缩包: {}", e))
                        })?;
                        io::copy(&mut f, &mut out)
                            .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
                    }
                    extracted += 1;
                }
                done += 1;
                maybe_emit(app, task_id, "running", &name, done, total);
            }
        }
        ArchiveKind::Tar | ArchiveKind::TarGz => {
            let file = File::open(&p).map_err(AppError::from)?;
            let reader: Box<dyn Read> = if kind == ArchiveKind::TarGz {
                Box::new(flate2::read::GzDecoder::new(file))
            } else {
                Box::new(file)
            };
            let mut ar = tar::Archive::new(reader);
            let entries = ar
                .entries()
                .map_err(|e| AppError::new("ARCHIVE_ERROR", format!("无法读取压缩包: {}", e)))?;
            for entry in entries {
                let mut entry = match entry {
                    Ok(e) => e,
                    Err(_) => continue,
                };
                let raw_name = entry
                    .path()
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                if raw_name.is_empty() || !want(&raw_name) {
                    continue;
                }
                let Some(rel) = safe_relative(&raw_name) else { continue };
                let out_path = dest_dir.join(&rel);
                let etype = entry.header().entry_type();
                if etype.is_dir() {
                    let _ = fs::create_dir_all(&out_path);
                } else if etype.is_file() || etype == tar::EntryType::Continuous {
                    if let Some(parent) = out_path.parent() {
                        fs::create_dir_all(parent).map_err(AppError::from)?;
                    }
                    let mut out = File::create(&out_path).map_err(AppError::from)?;
                    io::copy(&mut entry, &mut out)
                        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
                    extracted += 1;
                }
                done += 1;
                maybe_emit(app, task_id, "running", &raw_name, done, 0);
            }
        }
        ArchiveKind::Gz => {
            let file = File::open(&p).map_err(AppError::from)?;
            let mut dec = flate2::read::GzDecoder::new(file);
            let stem = p
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "未命名".to_string());
            let out_path = unique_path(&dest_dir.join(&stem));
            let mut out = File::create(&out_path).map_err(AppError::from)?;
            io::copy(&mut dec, &mut out).map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
            extracted = 1;
            done = 1;
            maybe_emit(app, task_id, "running", &stem, 1, 1);
        }
        ArchiveKind::External => {
            let Some(bin) = find_7zz() else {
                return Err(AppError::new(
                    "UNSUPPORTED_ARCHIVE",
                    "处理 7z / rar / 分卷压缩包需要安装 7-Zip（7zz）",
                ));
            };
            let mut cmd = Command::new(&bin);
    hidden_cmd(&mut cmd);
            cmd.env("LC_ALL", "C");
            cmd.stdin(Stdio::null());
            cmd.arg("x").arg("-y").arg("-bd");
            cmd.arg(format!("-p{}", pwd));
            cmd.arg(format!("-o{}", dest_dir.to_string_lossy()));
            cmd.arg(&p);
            if let Some(set) = &set {
                for name in set {
                    cmd.arg(name);
                }
            }
            let output = cmd
                .output()
                .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                return Err(map_7zz_error(&format!("{}\n{}", stderr, stdout)));
            }
            extracted = 1;
            done = 1;
            maybe_emit(app, task_id, "done", "", 1, 1);
        }
    }

    maybe_emit(app, task_id, "done", "", done, done);
    Ok(extracted)
}

/// 真正验证密码是否正确（用于加密压缩包“解锁 / 验证”按钮）
pub fn verify_password(raw_path: &str, password: &str) -> Result<bool, AppError> {
    let p = resolve_input(raw_path);
    let kind = kind_of(&p)?;
    match kind {
        ArchiveKind::Zip => {
            let file = File::open(&p).map_err(AppError::from)?;
            let mut ar = zip::ZipArchive::new(file)
                .map_err(|e| AppError::new("ARCHIVE_ERROR", format!("无法读取压缩包: {}", e)))?;
            let mut enc_idx: Option<usize> = None;
            for i in 0..ar.len() {
                if let Ok(f) = ar.by_index_raw(i) {
                    if f.encrypted() {
                        enc_idx = Some(i);
                        break;
                    }
                }
            }
            let Some(i) = enc_idx else { return Ok(true) };
            if password.is_empty() {
                return Err(AppError::new("PASSWORD_REQUIRED", "该压缩包已加密，请输入密码"));
            }
            let mut f = ar.by_index_decrypt(i, password.as_bytes()).map_err(|e| {
                AppError::new("PASSWORD_REQUIRED", format!("密码错误: {}", e))
            })?;
            io::copy(&mut f, &mut io::sink())
                .map_err(|e| AppError::new("PASSWORD_REQUIRED", format!("密码错误或解密失败: {}", e)))?;
            Ok(true)
        }
        ArchiveKind::Tar | ArchiveKind::TarGz | ArchiveKind::Gz => Ok(true),
        ArchiveKind::External => {
            let Some(bin) = find_7zz() else {
                return Err(AppError::new(
                    "UNSUPPORTED_ARCHIVE",
                    "处理 7z / rar / 分卷压缩包需要安装 7-Zip（7zz）",
                ));
            };
            let mut cmd = Command::new(&bin);
    hidden_cmd(&mut cmd);
            cmd.env("LC_ALL", "C");
            cmd.stdin(Stdio::null());
            cmd.arg("t").arg("-y").arg("-bd");
            cmd.arg(format!("-p{}", password));
            cmd.arg(&p);
            let output = cmd
                .output()
                .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
            if output.status.success() {
                Ok(true)
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                Err(map_7zz_error(&format!("{}\n{}", stderr, stdout)))
            }
        }
    }
}

fn count_files(p: &Path) -> u64 {
    if p.is_dir() {
        fs::read_dir(p)
            .map(|rd| rd.flatten().map(|e| count_files(&e.path())).sum())
            .unwrap_or(0)
    } else {
        1
    }
}

#[allow(clippy::too_many_arguments)]
fn add_to_zip<'a>(
    writer: &mut zip::ZipWriter<File>,
    p: &Path,
    rel: &str,
    options: zip::write::FileOptions<'a, ()>,
    app: &AppHandle,
    task_id: &str,
    done: &mut u64,
    total: u64,
) -> Result<(), AppError> {
    let md = fs::symlink_metadata(p).map_err(AppError::from)?;
    if md.is_dir() && !md.file_type().is_symlink() {
        let dir_name = format!("{}/", rel.trim_end_matches('/'));
        let _ = writer.add_directory(dir_name, options.clone());
        let mut items: Vec<_> = fs::read_dir(p)
            .map_err(AppError::from)?
            .flatten()
            .collect();
        items.sort_by_key(|e| e.file_name());
        for item in items {
            let name = item.file_name().to_string_lossy().to_string();
            let child_rel = format!("{}/{}", rel.trim_end_matches('/'), name);
            add_to_zip(
                writer,
                &item.path(),
                &child_rel,
                options.clone(),
                app,
                task_id,
                done,
                total,
            )?;
        }
    } else if md.file_type().is_symlink() {
        // 跳过符号链接
    } else if md.is_file() {
        writer
            .start_file(rel.to_string(), options)
            .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
        let mut src = File::open(p).map_err(AppError::from)?;
        io::copy(&mut src, writer).map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
        *done += 1;
        emit_progress(app, task_id, "running", rel, *done, total);
    }
    Ok(())
}

fn default_archive_name(paths: &[PathBuf], custom: Option<&str>, format: &str) -> String {
    if let Some(n) = custom {
        let trimmed = n.trim();
        if !trimmed.is_empty() {
            if trimmed.to_lowercase().ends_with(&format!(".{}", format)) {
                return trimmed.to_string();
            }
            return format!("{}.{}", trimmed, format);
        }
    }
    let stem = if paths.len() == 1 {
        let p = &paths[0];
        if p.is_dir() {
            p.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "压缩文件".to_string())
        } else {
            p.file_stem()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "压缩文件".to_string())
        }
    } else {
        "压缩文件".to_string()
    };
    format!("{}.{}", stem, format)
}

pub fn compress(
    app: &AppHandle,
    task_id: &str,
    sources: &[String],
    raw_dest_dir: &str,
) -> Result<String, AppError> {
    compress_advanced(
        app,
        task_id,
        sources,
        raw_dest_dir,
        &CompressOptions {
            format: "zip".to_string(),
            password: None,
            split_mb: 0,
            name: None,
        },
    )
}

pub fn compress_advanced(
    app: &AppHandle,
    task_id: &str,
    sources: &[String],
    raw_dest_dir: &str,
    opts: &CompressOptions,
) -> Result<String, AppError> {
    let dest_dir = resolve_input(raw_dest_dir);
    if !dest_dir.is_dir() {
        return Err(AppError::new("NOT_A_DIRECTORY", "目标不是文件夹"));
    }
    let paths: Vec<PathBuf> = sources
        .iter()
        .map(|s| resolve_input(s))
        .filter(|p| path_exists(p))
        .collect();
    if paths.is_empty() {
        return Err(AppError::new("INVALID_ARGS", "没有可压缩的项目"));
    }
    let format = if opts.format.eq_ignore_ascii_case("7z") {
        "7z"
    } else {
        "zip"
    };
    let password = opts
        .password
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());
    let split_mb = opts.split_mb;
    let total: u64 = paths.iter().map(|p| count_files(p)).sum();

    if opts.format.eq_ignore_ascii_case("tar.gz") || opts.format.eq_ignore_ascii_case("tgz") {
        let name = default_archive_name(&paths, opts.name.as_deref(), "tar.gz");
        let target = unique_path(&dest_dir.join(name));
        let file = File::create(&target).map_err(AppError::from)?;
        let enc = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        let mut builder = tar::Builder::new(enc);
        for p in &paths {
            let base = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "item".to_string());
            if p.is_dir() {
                builder
                    .append_dir_all(&base, p)
                    .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
            } else {
                builder
                    .append_path_with_name(p, &base)
                    .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
            }
        }
        let enc = builder
            .into_inner()
            .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
        enc.finish()
            .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
        emit_progress(app, task_id, "done", "", total, total);
        return Ok(normalize_display_path(&target));
    }

    if format == "7z" || split_mb > 0 {
        let Some(bin) = find_7zz() else {
            return Err(AppError::new(
                "UNSUPPORTED_ARCHIVE",
                "创建 7z / 分卷压缩包需要安装 7-Zip（7zz）",
            ));
        };
        let name = default_archive_name(&paths, opts.name.as_deref(), format);
        let target = unique_path(&dest_dir.join(name));
        let mut cmd = Command::new(&bin);
    hidden_cmd(&mut cmd);
        cmd.env("LC_ALL", "C");
        cmd.stdin(Stdio::null());
        cmd.arg("a").arg("-y").arg("-bd");
        cmd.arg(format!("-t{}", format));
        if let Some(pwd) = password {
            cmd.arg(format!("-p{}", pwd));
            if format == "7z" {
                // 7z 同时加密文件名（头部），避免标题/文件名泄露
                cmd.arg("-mhe=on");
            }
        }
        if split_mb > 0 {
            cmd.arg(format!("-v{}m", split_mb));
        }
        cmd.arg(&target);
        for p in &paths {
            cmd.arg(p);
        }
        let output = cmd
            .output()
            .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            return Err(map_7zz_error(&format!("{}\n{}", stderr, stdout)));
        }
        let final_path = if split_mb > 0 {
            let first = PathBuf::from(format!("{}.001", target.to_string_lossy()));
            if first.exists() {
                first
            } else {
                target
            }
        } else {
            target
        };
        emit_progress(app, task_id, "done", "", total, total);
        return Ok(normalize_display_path(&final_path));
    }

    let zip_name = default_archive_name(&paths, opts.name.as_deref(), "zip");
    let zip_path = unique_path(&dest_dir.join(zip_name));
    let mut done = 0u64;

    let file = File::create(&zip_path).map_err(AppError::from)?;
    let mut writer = zip::ZipWriter::new(file);
    let base_options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let options = match password {
        Some(pwd) => base_options.with_aes_encryption(zip::AesMode::Aes256, pwd),
        None => base_options,
    };

    let result: Result<(), AppError> = (|| {
        for p in &paths {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .ok_or_else(|| AppError::new("INVALID_ARGS", "无效的源路径"))?;
            add_to_zip(
                &mut writer,
                p,
                &name,
                options.clone(),
                app,
                task_id,
                &mut done,
                total,
            )?;
        }
        Ok(())
    })();

    if let Err(e) = result {
        drop(writer);
        let _ = fs::remove_file(&zip_path);
        return Err(e);
    }
    writer
        .finish()
        .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
    emit_progress(app, task_id, "done", "", done, total);
    Ok(normalize_display_path(&zip_path))
}

pub fn add_files_to_zip(raw_archive: &str, files: &[String]) -> Result<(), AppError> {
    let archive_path = resolve_input(raw_archive);
    let mut ar = zip::ZipArchive::new(File::open(&archive_path).map_err(AppError::from)?)
        .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
    for i in 0..ar.len() {
        if let Ok(f) = ar.by_index_raw(i) {
            if f.encrypted() {
                return Err(AppError::new(
                    "UNSUPPORTED_ARCHIVE",
                    "加密压缩包暂不支持直接添加文件，请重新压缩",
                ));
            }
        }
    }
    let tmp = archive_path.with_extension("zip.fm-tmp");
    {
        let out_file = File::create(&tmp).map_err(AppError::from)?;
        let mut writer = zip::ZipWriter::new(out_file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for i in 0..ar.len() {
            let mut f = ar
                .by_index(i)
                .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
            let name = f.name().to_string();
            writer
                .start_file(name, options)
                .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
            io::copy(&mut f, &mut writer)
                .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
        }
        for src in files {
            let p = resolve_input(src);
            if !p.is_file() {
                continue;
            }
            let Some(name) = p.file_name().map(|n| n.to_string_lossy().to_string()) else {
                continue;
            };
            writer
                .start_file(name, options)
                .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
            let mut src_file = File::open(&p).map_err(AppError::from)?;
            io::copy(&mut src_file, &mut writer)
                .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
        }
        writer
            .finish()
            .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
    }
    fs::rename(&tmp, &archive_path).map_err(AppError::from)?;
    Ok(())
}

pub fn remove_entries_from_zip(raw_archive: &str, names: &[String]) -> Result<(), AppError> {
    let archive_path = resolve_input(raw_archive);
    let mut ar = zip::ZipArchive::new(File::open(&archive_path).map_err(AppError::from)?)
        .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
    for i in 0..ar.len() {
        if let Ok(f) = ar.by_index_raw(i) {
            if f.encrypted() {
                return Err(AppError::new(
                    "UNSUPPORTED_ARCHIVE",
                    "加密压缩包暂不支持直接删除条目",
                ));
            }
        }
    }
    let remove1: HashSet<&str> = names.iter().map(|s| s.as_str()).collect();
    let tmp = archive_path.with_extension("zip.fm-tmp");
    {
        let out_file = File::create(&tmp).map_err(AppError::from)?;
        let mut writer = zip::ZipWriter::new(out_file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for i in 0..ar.len() {
            let name;
            {
                let f = ar
                    .by_index_raw(i)
                    .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
                name = f.name().to_string();
            }
            if remove1.contains(name.as_str())
                || remove1
                    .iter()
                    .any(|sel| sel.ends_with('/') && name.starts_with(*sel))
            {
                continue;
            }
            let mut f = ar
                .by_index(i)
                .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
            if f.is_dir() {
                writer
                    .add_directory(name, options)
                    .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
            } else {
                writer
                    .start_file(name, options)
                    .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
                io::copy(&mut f, &mut writer)
                    .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
            }
        }
        writer
            .finish()
            .map_err(|e| AppError::new("ARCHIVE_ERROR", e.to_string()))?;
    }
    fs::rename(&tmp, &archive_path).map_err(AppError::from)?;
    Ok(())
}

fn run_7zz_update(
    raw_archive: &str,
    op: &str,
    items: &[String],
    password: Option<&str>,
    is_add: bool,
) -> Result<(), AppError> {
    let Some(bin) = find_7zz() else {
        return Err(AppError::new(
            "UNSUPPORTED_ARCHIVE",
            "处理 7z 压缩包需要安装 7-Zip（7zz）",
        ));
    };
    let archive = resolve_input(raw_archive);
    let mut cmd = Command::new(&bin);
    hidden_cmd(&mut cmd);
    cmd.env("LC_ALL", "C");
    cmd.stdin(Stdio::null());
    cmd.arg(op).arg("-y").arg("-bd");
    let pwd = password.unwrap_or("").trim().to_string();
    cmd.arg(format!("-p{}", pwd));
    if is_add && !pwd.is_empty() {
        cmd.arg("-mhe=on");
    }
    cmd.arg(&archive);
    for item in items {
        let p = if is_add { resolve_input(item) } else { PathBuf::from(item) };
        if is_add && !path_exists(&p) {
            continue;
        }
        cmd.arg(&p);
    }
    let output = cmd
        .output()
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        return Err(map_7zz_error(&format!("{}\n{}", stderr, stdout)));
    }
    Ok(())
}

/// 原地向 7z 压缩包添加文件（支持加密 7z；需要本机 7zz）
pub fn add_files_to_7z(
    raw_archive: &str,
    files: &[String],
    password: Option<&str>,
) -> Result<(), AppError> {
    run_7zz_update(raw_archive, "u", files, password, true)
}

/// 原地从 7z 压缩包删除条目（支持加密 7z；需要本机 7zz）
pub fn remove_entries_from_7z(
    raw_archive: &str,
    names: &[String],
    password: Option<&str>,
) -> Result<(), AppError> {
    run_7zz_update(raw_archive, "d", names, password, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn safe_relative_blocks_traversal() {
        assert!(safe_relative("../etc/passwd").is_none());
        assert!(safe_relative("/etc/passwd").is_some());
        assert_eq!(safe_relative("a/./b/c.txt"), Some(PathBuf::from("a/b/c.txt")));
    }

    #[test]
    fn zip_list_roundtrip() {
        let dir = std::env::temp_dir().join(format!("fm-arch-test-{}", now_millis()));
        fs::create_dir_all(dir.join("src")).unwrap();
        let zip_path = dir.join("t.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut w = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            w.start_file("b.txt", opts).unwrap();
            w.write_all(b"world").unwrap();
            w.finish().unwrap();
        }
        let list = list(&zip_path.to_string_lossy(), None).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "b.txt");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn archive_extensions_detected() {
        assert!(is_archive_name("a.zip"));
        assert!(is_archive_name("a.tar.gz"));
        assert!(is_archive_name("a.TGZ"));
        assert!(is_archive_name("a.7z"));
        assert!(is_archive_name("a.rar"));
        assert!(!is_archive_name("a.txt"));
    }

    #[test]
    fn zip_encrypted_roundtrip() {
        let dir = std::env::temp_dir().join(format!("fm-arch-enc-{}", now_millis()));
        fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("secret.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut w = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default()
                .with_aes_encryption(zip::AesMode::Aes256, "pw123");
            w.start_file("secret.txt", opts).unwrap();
            w.write_all(b"top-secret").unwrap();
            w.finish().unwrap();
        }
        let listed = list(&zip_path.to_string_lossy(), None).unwrap();
        assert_eq!(listed.len(), 1);
        assert!(listed[0].encrypted);
        let file = File::open(&zip_path).unwrap();
        let mut ar = zip::ZipArchive::new(file).unwrap();
        assert!(ar.by_index_decrypt(0, b"wrong").is_err());
        let mut f = ar.by_index_decrypt(0, b"pw123").unwrap();
        let mut buf = String::new();
        f.read_to_string(&mut buf).unwrap();
        assert_eq!(buf, "top-secret");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn extract_encrypted_zip_roundtrip() {
        let dir = std::env::temp_dir().join(format!("fm-arch-xzip-{}", now_millis()));
        fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("secret.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut w = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default()
                .with_aes_encryption(zip::AesMode::Aes256, "pw123");
            w.start_file("secret.txt", opts).unwrap();
            w.write_all(b"top-secret").unwrap();
            w.finish().unwrap();
        }
        let out = dir.join("out");
        let no_pass = extract_impl(
            None,
            "t",
            &zip_path.to_string_lossy(),
            &out.to_string_lossy(),
            None,
            None,
        );
        assert_eq!(no_pass.err().unwrap().code, "PASSWORD_REQUIRED");
        let n = extract_impl(
            None,
            "t",
            &zip_path.to_string_lossy(),
            &out.to_string_lossy(),
            None,
            Some("pw123"),
        )
        .unwrap();
        assert_eq!(n, 1);
        assert_eq!(fs::read_to_string(out.join("secret.txt")).unwrap(), "top-secret");
        assert!(verify_password(&zip_path.to_string_lossy(), "pw123").unwrap());
        assert_eq!(
            verify_password(&zip_path.to_string_lossy(), "bad")
                .err()
                .unwrap()
                .code,
            "PASSWORD_REQUIRED"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn extract_encrypted_7z_roundtrip_via_7zz() {
        let Some(bin) = find_7zz() else { return };
        let dir = std::env::temp_dir().join(format!("fm-arch-x7z-{}", now_millis()));
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("a.txt");
        fs::write(&src, "hello-7z").unwrap();
        let archive = dir.join("secret.7z");
        let status = Command::new(&bin)
            .env("LC_ALL", "C")
            .args(["a", "-y", "-bd", "-t7z", "-ppw123"])
            .arg(&archive)
            .arg(&src)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success());
        let out = dir.join("out");
        let no_pass = extract_impl(
            None,
            "t",
            &archive.to_string_lossy(),
            &out.to_string_lossy(),
            None,
            None,
        );
        assert_eq!(no_pass.err().unwrap().code, "PASSWORD_REQUIRED");
        let n = extract_impl(
            None,
            "t",
            &archive.to_string_lossy(),
            &out.to_string_lossy(),
            None,
            Some("pw123"),
        )
        .unwrap();
        assert_eq!(n, 1);
        assert_eq!(fs::read_to_string(out.join("a.txt")).unwrap(), "hello-7z");
        assert!(verify_password(&archive.to_string_lossy(), "pw123").unwrap());
        assert_eq!(
            verify_password(&archive.to_string_lossy(), "bad")
                .err()
                .unwrap()
                .code,
            "PASSWORD_REQUIRED"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn encrypted_7z_list_with_7zz() {
        let Some(bin) = find_7zz() else { return };
        let dir = std::env::temp_dir().join(format!("fm-arch-7zen-{}", now_millis()));
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("a.txt");
        fs::write(&src, "hello").unwrap();
        let archive = dir.join("secret.7z");
        let status = Command::new(&bin)
            .env("LC_ALL", "C")
            .args(["a", "-y", "-bd", "-t7z", "-ppw123", "-mhe=on"])
            .arg(&archive)
            .arg(&src)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert!(status.success());
        let no_pass = list(&archive.to_string_lossy(), None);
        assert!(no_pass.is_err());
        assert_eq!(no_pass.err().unwrap().code, "PASSWORD_REQUIRED");
        let with_pass = list(&archive.to_string_lossy(), Some("pw123")).unwrap();
        assert_eq!(with_pass.len(), 1);
        assert_eq!(with_pass[0].name, "a.txt");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn zip_add_and_remove_entries() {
        let dir = std::env::temp_dir().join(format!("fm-arch-edit-{}", now_millis()));
        fs::create_dir_all(&dir).unwrap();
        let zip_path = dir.join("edit.zip");
        let src2 = dir.join("b.txt");
        fs::write(&src2, "bbb").unwrap();
        {
            let file = File::create(&zip_path).unwrap();
            let mut w = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default();
            w.start_file("a.txt", opts).unwrap();
            w.write_all(b"aaa").unwrap();
            w.finish().unwrap();
        }
        add_files_to_zip(
            &zip_path.to_string_lossy(),
            &[src2.to_string_lossy().to_string()],
        )
        .unwrap();
        let names: Vec<String> = list(&zip_path.to_string_lossy(), None)
            .unwrap()
            .into_iter()
            .map(|e| e.name)
            .collect();
        assert!(names.contains(&"a.txt".to_string()));
        assert!(names.contains(&"b.txt".to_string()));
        remove_entries_from_zip(&zip_path.to_string_lossy(), &["a.txt".to_string()]).unwrap();
        let names: Vec<String> = list(&zip_path.to_string_lossy(), None)
            .unwrap()
            .into_iter()
            .map(|e| e.name)
            .collect();
        assert_eq!(names, vec!["b.txt".to_string()]);
        fs::remove_dir_all(&dir).unwrap();
    }
}