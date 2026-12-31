use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppError {
    pub code: String,
    pub message: String,
}

impl AppError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

/// 把系统 IO 错误转换为面向用户的中文提示，避免直接暴露 "os error N"
pub fn friendly_io_error(err: &std::io::Error) -> String {
    let permission = "没有权限访问或修改该文件/文件夹（可能被设为只读、已锁定，或正被其他程序占用；macOS 请确认已授予完全磁盘访问权限并重启应用）";
    if let Some(code) = err.raw_os_error() {
        #[cfg(target_os = "macos")]
        match code {
            1 | 13 => return permission.into(),
            2 | 20 => return "文件或文件夹不存在（可能已被移动或删除）".into(),
            16 => return "文件正被其他程序占用，请关闭相关程序后重试".into(),
            28 => return "磁盘空间不足".into(),
            30 => return "文件系统为只读，无法修改".into(),
            66 => return "文件夹不为空".into(),
            _ => {}
        }
        #[cfg(target_os = "linux")]
        match code {
            1 | 13 => return permission.into(),
            2 | 20 => return "文件或文件夹不存在（可能已被移动或删除）".into(),
            16 => return "文件正被其他程序占用，请关闭相关程序后重试".into(),
            28 => return "磁盘空间不足".into(),
            30 => return "文件系统为只读，无法修改".into(),
            39 => return "文件夹不为空".into(),
            _ => {}
        }
        #[cfg(target_os = "windows")]
        match code {
            2 | 3 => return "文件或文件夹不存在（可能已被移动或删除）".into(),
            5 => return permission.into(),
            32 | 33 => return "文件正被其他程序占用，请关闭相关程序后重试".into(),
            19 => return "磁盘或文件为只读，无法修改".into(),
            39 | 112 => return "磁盘空间不足".into(),
            145 => return "文件夹不为空".into(),
            _ => {}
        }
    }
    use std::io::ErrorKind::*;
    match err.kind() {
        NotFound => "文件或文件夹不存在（可能已被移动或删除）".into(),
        PermissionDenied => permission.into(),
        AlreadyExists => "目标已存在".into(),
        InvalidInput => "名称或路径无效".into(),
        _ => {
            let raw = err.to_string();
            let cleaned = raw
                .split(" (os error")
                .next()
                .unwrap_or(&raw)
                .trim()
                .trim_end_matches(':')
                .trim();
            if cleaned.is_empty() || cleaned.eq_ignore_ascii_case("unknown error") {
                "操作失败，请稍后重试".into()
            } else {
                format!("操作失败：{}", cleaned)
            }
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        let code = io_err_code(&err);
        Self::new(code, friendly_io_error(&err))
    }
}

pub fn io_err_code(err: &std::io::Error) -> &'static str {
    match err.kind() {
        std::io::ErrorKind::PermissionDenied => "PERMISSION_DENIED",
        std::io::ErrorKind::NotFound => "NOT_FOUND",
        std::io::ErrorKind::AlreadyExists => "ALREADY_EXISTS",
        std::io::ErrorKind::InvalidInput => "INVALID_NAME",
        _ => "IO_ERROR",
    }
}

pub fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn millis(t: std::io::Result<SystemTime>) -> i64 {
    t.ok()
        .and_then(|x| x.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub modified: i64,
    pub created: i64,
    pub is_hidden: bool,
    pub readonly: bool,
    pub extension: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Crumb {
    pub name: String,
    pub path: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DirListing {
    pub path: String,
    pub breadcrumb: Vec<Crumb>,
    pub entries: Vec<Entry>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    pub name: String,
    pub path: String,
    pub icon: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Volume {
    pub name: String,
    pub path: String,
    pub total: u64,
    pub available: u64,
    pub removable: bool,
    pub ejectable: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SidebarData {
    pub places: Vec<Place>,
    pub volumes: Vec<Volume>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FileProps {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub symlink_target: Option<String>,
    pub size: u64,
    pub disk_usage: u64,
    pub entries: u64,
    pub created: i64,
    pub modified: i64,
    pub accessed: i64,
    pub hidden: bool,
    pub readonly: bool,
    pub mode: String,
    pub extension: String,
    pub tags: Vec<String>,
    pub comment: String,
}

pub fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"))
}

pub fn resolve_input(input: &str) -> PathBuf {
    let t = input.trim();
    let home = home_dir();
    if t.is_empty() {
        return home;
    }
    if t == "~" {
        return home;
    }
    if let Some(rest) = t.strip_prefix("~/").or_else(|| t.strip_prefix("~\\")) {
        return home.join(rest);
    }
    #[cfg(target_os = "windows")]
    {
        if t.len() == 2
            && t.as_bytes()[0].is_ascii_alphabetic()
            && t.as_bytes()[1] == b':'
        {
            return PathBuf::from(format!("{}\\", t));
        }
    }
    let p = PathBuf::from(t);
    if p.is_absolute() {
        p
    } else {
        home.join(p)
    }
}

pub fn normalize_display_path(path: &Path) -> String {
    let s = path.to_string_lossy().to_string();
    if s.is_empty() {
        "/".to_string()
    } else {
        s
    }
}

/// 硬链接去重键：只在同一文件的硬链接数 > 1 时返回 (dev, ino)
#[cfg(unix)]
pub fn hardlink_key(_path: &Path, md: &fs::Metadata) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    if md.nlink() > 1 {
        Some((md.dev(), md.ino()))
    } else {
        None
    }
}

#[cfg(target_os = "windows")]
pub fn hardlink_key(path: &Path, _md: &fs::Metadata) -> Option<(u64, u64)> {
    crate::win::hardlink_key_for_path(path)
}

#[cfg(all(not(unix), not(target_os = "windows")))]
pub fn hardlink_key(_path: &Path, _md: &fs::Metadata) -> Option<(u64, u64)> {
    None
}

#[cfg(target_os = "macos")]
fn is_hidden_os(meta: &fs::Metadata, name: &str) -> bool {
    use std::os::macos::fs::MetadataExt;
    const UF_HIDDEN: u32 = 0x8000;
    name.starts_with('.') || (meta.st_flags() & UF_HIDDEN) != 0
}

#[cfg(target_os = "windows")]
fn is_hidden_os(meta: &fs::Metadata, name: &str) -> bool {
    name.starts_with('.') || crate::win::is_hidden(meta)
}

#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
fn is_hidden_os(_meta: &fs::Metadata, name: &str) -> bool {
    name.starts_with('.')
}

pub fn entry_from_path(path: &Path) -> Result<Entry, AppError> {
    let md = fs::symlink_metadata(path)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| normalize_display_path(path));
    let is_symlink = md.file_type().is_symlink();
    let target_md = if is_symlink {
        fs::metadata(path).ok()
    } else {
        None
    };
    let is_dir = md.is_dir() || target_md.as_ref().map(|m| m.is_dir()).unwrap_or(false);
    let meta_for_size = target_md.as_ref().unwrap_or(&md);
    let size = if is_dir { 0 } else { meta_for_size.len() };
    let extension = if is_dir {
        String::new()
    } else {
        path.extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    };
    Ok(Entry {
        name,
        path: normalize_display_path(path),
        is_dir,
        is_symlink,
        size,
        modified: millis(meta_for_size.modified()),
        created: millis(meta_for_size.created()),
        is_hidden: is_hidden_os(&md, &path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()),
        readonly: md.permissions().readonly(),
        extension,
    })
}

pub fn read_entries(dir: &Path) -> Result<Vec<Entry>, AppError> {
    let rd = fs::read_dir(dir).map_err(|e| {
        AppError::new(
            io_err_code(&e),
            format!("无法读取目录 {}：{}", dir.display(), friendly_io_error(&e)),
        )
    })?;
    let mut out = Vec::new();
    for item in rd {
        match item {
            Ok(de) => {
                let p = de.path();
                if let Ok(entry) = entry_from_path(&p) {
                    out.push(entry);
                }
            }
            Err(_) => continue,
        }
    }
    Ok(out)
}

#[cfg(target_os = "windows")]
pub fn breadcrumb(path: &Path) -> Vec<Crumb> {
    use std::path::Component;
    let mut out: Vec<Crumb> = Vec::new();
    let mut cur = PathBuf::new();
    let mut prefix = String::new();
    for comp in path.components() {
        cur.push(comp.as_os_str());
        match comp {
            Component::Prefix(p) => {
                prefix = p
                    .as_os_str()
                    .to_string_lossy()
                    .trim_end_matches(['\\', '/'])
                    .to_string();
            }
            Component::RootDir => {
                let p = normalize_display_path(&cur);
                let name = if prefix.is_empty() {
                    p.clone()
                } else {
                    prefix.clone()
                };
                out.push(Crumb { name, path: p });
            }
            Component::Normal(part) => {
                out.push(Crumb {
                    name: part.to_string_lossy().to_string(),
                    path: normalize_display_path(&cur),
                });
            }
            _ => {}
        }
    }
    if out.is_empty() {
        let p = normalize_display_path(path);
        out.push(Crumb {
            name: p.clone(),
            path: p,
        });
    }
    out
}

#[cfg(not(target_os = "windows"))]
pub fn breadcrumb(path: &Path) -> Vec<Crumb> {
    let mut out: Vec<Crumb> = Vec::new();
    let mut cur = PathBuf::new();
    let mut first = true;
    for comp in path.components() {
        cur.push(comp.as_os_str());
        let raw_name = comp.as_os_str().to_string_lossy().to_string();
        let name = if first {
            if cfg!(target_os = "macos") {
                "Macintosh HD".to_string()
            } else {
                raw_name
            }
        } else {
            raw_name
        };
        out.push(Crumb {
            name,
            path: normalize_display_path(&cur),
        });
        first = false;
    }
    if out.is_empty() {
        out.push(Crumb {
            name: if cfg!(target_os = "macos") {
                "Macintosh HD".to_string()
            } else {
                "/".to_string()
            },
            path: "/".to_string(),
        });
    }
    out
}

pub fn list_dir(raw_path: &str) -> Result<DirListing, AppError> {
    let path = resolve_input(raw_path);
    let md = fs::metadata(&path).map_err(|e| {
        AppError::new(
            io_err_code(&e),
            format!("无法访问 {}：{}", path.display(), friendly_io_error(&e)),
        )
    })?;
    if !md.is_dir() {
        return Err(AppError::new(
            "NOT_A_DIRECTORY",
            format!("{} 不是文件夹", path.display()),
        ));
    }
    let entries = read_entries(&path)?;
    Ok(DirListing {
        path: normalize_display_path(&path),
        breadcrumb: breadcrumb(&path),
        entries,
    })
}

pub fn validate_name(name: &str) -> Result<(), AppError> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return Err(AppError::new("INVALID_NAME", "名称不能为空或是 . / .."));
    }
    if name.contains('/') || name.contains('\0') {
        return Err(AppError::new("INVALID_NAME", "名称不能包含 / 或空字符"));
    }
    #[cfg(windows)]
    {
        if name
            .chars()
            .any(|c| matches!(c, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
            || name.ends_with('.')
            || name.ends_with(' ')
        {
            return Err(AppError::new("INVALID_NAME", "名称包含非法字符"));
        }
        let stem = name.split('.').next().unwrap_or(name).to_uppercase();
        let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.as_bytes()[3].is_ascii_digit()
                && stem.as_bytes()[3] != b'0');
        if reserved {
            return Err(AppError::new("INVALID_NAME", "名称包含非法字符"));
        }
    }
    Ok(())
}

pub fn path_exists(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok()
}

/// 生成不冲突的路径：`name (1).ext` / `dir (1)`
pub fn unique_path(candidate: &Path) -> PathBuf {
    if !path_exists(candidate) {
        return candidate.to_path_buf();
    }
    let parent = candidate.parent().unwrap_or_else(|| Path::new(""));
    let file_name = candidate
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "未命名".to_string());
    let (stem, ext) = match candidate.extension() {
        Some(e) if !file_name.starts_with('.') || file_name.matches('.').count() > 1 => {
            let e = e.to_string_lossy().to_string();
            let stem = file_name
                .strip_suffix(&format!(".{}", e))
                .unwrap_or(&file_name)
                .to_string();
            (stem, Some(e))
        }
        _ => (file_name.clone(), None),
    };
    for i in 1..100000u32 {
        let new_name = match &ext {
            Some(e) => format!("{} ({}).{}", stem, i, e),
            None => format!("{} ({})", stem, i),
        };
        let p = parent.join(new_name);
        if !path_exists(&p) {
            return p;
        }
    }
    parent.join(format!("{} (copy)", stem))
}

#[allow(dead_code)]
pub fn dir_size(path: &Path) -> u64 {
    let md = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    if md.file_type().is_symlink() {
        return 0;
    }
    if md.is_file() {
        return md.len();
    }
    let mut total = 0u64;
    if let Ok(rd) = fs::read_dir(path) {
        for item in rd.flatten() {
            total += dir_size(&item.path());
        }
    }
    total
}

/// 清理路径上的只读/锁定属性，便于重试删除
fn prepare_removable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut stack = vec![path.to_path_buf()];
        while let Some(p) = stack.pop() {
            let Ok(md) = fs::symlink_metadata(&p) else {
                continue;
            };
            if md.file_type().is_symlink() {
                continue;
            }
            if md.is_dir() {
                let mut perms = md.permissions();
                let mode = perms.mode();
                perms.set_mode(mode | 0o700);
                let _ = fs::set_permissions(&p, perms);
                if let Ok(rd) = fs::read_dir(&p) {
                    for ent in rd.flatten() {
                        stack.push(ent.path());
                    }
                }
            } else if md.is_file() {
                let mut perms = md.permissions();
                let mode = perms.mode();
                perms.set_mode(mode | 0o600);
                let _ = fs::set_permissions(&p, perms);
            }
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("/usr/bin/chflags")
                .args(["-R", "nouchg"])
                .arg(path)
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        }
    }
    #[cfg(target_os = "windows")]
    {
        let mut stack = vec![path.to_path_buf()];
        while let Some(p) = stack.pop() {
            let Ok(md) = fs::symlink_metadata(&p) else {
                continue;
            };
            if md.file_type().is_symlink() {
                continue;
            }
            if md.is_dir() {
                if let Ok(rd) = fs::read_dir(&p) {
                    for ent in rd.flatten() {
                        stack.push(ent.path());
                    }
                }
            }
            if md.permissions().readonly() {
                let mut perms = md.permissions();
                perms.set_readonly(false);
                let _ = fs::set_permissions(&p, perms);
            }
        }
    }
}

pub fn remove_any(path: &Path) -> Result<(), AppError> {
    fn once(path: &Path) -> std::io::Result<()> {
        let md = fs::symlink_metadata(path)?;
        if md.is_dir() && !md.file_type().is_symlink() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        }
    }
    match once(path) {
        Ok(()) => Ok(()),
        Err(first) => {
            if first.kind() == std::io::ErrorKind::PermissionDenied {
                prepare_removable(path);
                if once(path).is_ok() {
                    return Ok(());
                }
            }
            Err(AppError::from(first))
        }
    }
}

pub fn copy_any_simple(src: &Path, target: &Path) -> Result<(), AppError> {
    let md = fs::symlink_metadata(src).map_err(AppError::from)?;
    if md.file_type().is_symlink() {
        let link = fs::read_link(src).map_err(AppError::from)?;
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(link, target).map_err(AppError::from)?;
            return Ok(());
        }
        #[cfg(windows)]
        {
            let is_dir = fs::metadata(src).map(|m| m.is_dir()).unwrap_or(false);
            if is_dir {
                std::os::windows::fs::symlink_dir(&link, target).map_err(AppError::from)?;
            } else {
                std::os::windows::fs::symlink_file(&link, target).map_err(AppError::from)?;
            }
            return Ok(());
        }
    }
    if md.is_dir() {
        fs::create_dir_all(target).map_err(AppError::from)?;
        for item in fs::read_dir(src).map_err(AppError::from)? {
            let item = item.map_err(AppError::from)?;
            let name = item.file_name();
            copy_any_simple(&item.path(), &target.join(name))?;
        }
        Ok(())
    } else {
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(AppError::from)?;
        }
        fs::copy(src, target).map_err(AppError::from)?;
        let _ = fs::set_permissions(target, md.permissions());
        Ok(())
    }
}

/// 移动单个路径（优先 rename，跨卷回退复制+删除）
pub fn move_path(from: &Path, to: &Path) -> Result<(), AppError> {
    if let Some(parent) = to.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent).map_err(AppError::from)?;
        }
    }
    match fs::rename(from, to) {
        Ok(_) => Ok(()),
        Err(_) => {
            copy_any_simple(from, to)?;
            remove_any(from)?;
            Ok(())
        }
    }
}

pub fn file_props(path: &Path) -> Result<FileProps, AppError> {
    let md = fs::symlink_metadata(path).map_err(AppError::from)?;
    let is_symlink = md.file_type().is_symlink();
    let target_md = if is_symlink { fs::metadata(path).ok() } else { None };
    let is_dir = md.is_dir() || target_md.as_ref().map(|m| m.is_dir()).unwrap_or(false);
    let meta = target_md.as_ref().unwrap_or(&md);
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| normalize_display_path(path));
    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::PermissionsExt;
        format!("{:o}", md.permissions().mode() & 0o777)
    };
    #[cfg(not(unix))]
    let mode = if md.permissions().readonly() {
        "readonly".to_string()
    } else {
        "readwrite".to_string()
    };

    #[cfg(unix)]
    let disk_usage = {
        use std::os::unix::fs::MetadataExt;
        if is_dir {
            0
        } else {
            md.blocks() * 512
        }
    };
    #[cfg(not(unix))]
    let disk_usage = if is_dir { 0 } else { meta.len() };
    let entries = if is_dir {
        fs::read_dir(path).map(|rd| rd.count() as u64).unwrap_or(0)
    } else {
        0
    };

    Ok(FileProps {
        name: name.clone(),
        path: normalize_display_path(path),
        is_dir,
        is_symlink,
        symlink_target: if is_symlink {
            fs::read_link(path).ok().map(|p| p.to_string_lossy().to_string())
        } else {
            None
        },
        // 文件夹不递归统计大小，避免在磁盘根目录/大目录上同步遍历造成界面卡死
        size: if is_dir { 0 } else { meta.len() },
        disk_usage,
        entries,
        created: millis(meta.created()),
        modified: millis(meta.modified()),
        accessed: millis(meta.accessed()),
        hidden: is_hidden_os(&md, &name),
        readonly: md.permissions().readonly(),
        mode,
        extension,
        tags: crate::tools::read_tags(path),
        comment: crate::tools::read_comment(path),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breadcrumb_root_is_volume_name() {
        let b = breadcrumb(Path::new("/Users"));
        assert_eq!(b.len(), 2);
        assert_eq!(b[0].path, "/");
        assert_eq!(b[1].name, "Users");
        assert_eq!(b[1].path, "/Users");
    }

    #[test]
    fn validate_names() {
        assert!(validate_name("a.txt").is_ok());
        assert!(validate_name("").is_err());
        assert!(validate_name("a/b").is_err());
        assert!(validate_name("..").is_err());
    }

    #[test]
    fn resolve_tilde() {
        let p = resolve_input("~");
        assert_eq!(p, home_dir());
        let p2 = resolve_input("~/Documents");
        assert_eq!(p2, home_dir().join("Documents"));
    }

    #[test]
    fn unique_path_appends_counter() {
        let dir = std::env::temp_dir().join(format!("fm-test-{}", now_millis()));
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.txt");
        fs::write(&a, "x").unwrap();
        let u = unique_path(&a);
        assert_eq!(u.file_name().unwrap().to_string_lossy(), "a (1).txt");
        fs::write(&u, "y").unwrap();
        let u2 = unique_path(&a);
        assert_eq!(u2.file_name().unwrap().to_string_lossy(), "a (2).txt");
        fs::remove_dir_all(&dir).unwrap();
    }
}
#[cfg(test)]
mod home_tests {
    use super::*;
    #[test]
    fn home_dir_is_not_root() {
        let h = home_dir();
        println!("HOME={:?} env={:?}", h, std::env::var("HOME"));
        assert_ne!(h, PathBuf::from("/"));
    }
}

#[cfg(test)]
mod error_and_delete_tests {
    use super::*;

    #[test]
    fn friendly_io_error_hides_os_error_details() {
        let e = std::io::Error::from(std::io::ErrorKind::NotFound);
        let msg = friendly_io_error(&e);
        assert!(msg.contains("不存在"), "msg={msg}");
        assert!(!msg.contains("os error"), "msg={msg}");
        let e = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        let msg = friendly_io_error(&e);
        assert!(msg.contains("权限"), "msg={msg}");
        assert!(!msg.contains("os error"), "msg={msg}");
    }

    #[cfg(unix)]
    #[test]
    fn remove_any_retries_readonly_directories() {
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("fm-remove-retry-{}", now_millis()));
        let sub = root.join("locked");
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("a.txt"), "x").unwrap();
        let mut perms = fs::metadata(&sub).unwrap().permissions();
        perms.set_mode(0o500);
        fs::set_permissions(&sub, perms).unwrap();
        let res = remove_any(&root);
        let exists = root.exists();
        if exists {
            let _ = fs::set_permissions(&sub, fs::Permissions::from_mode(0o700));
            let _ = fs::remove_dir_all(&root);
        }
        assert!(res.is_ok(), "remove_any failed: {:?}", res.err());
        assert!(!exists);
    }
}
