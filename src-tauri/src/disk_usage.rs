use crate::fs_util::{friendly_io_error, hardlink_key, normalize_display_path, AppError};
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsageChild {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub file_count: u64,
    pub is_dir: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsageDir {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub file_count: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsageFile {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub modified: i64,
    pub extension: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsageReport {
    pub root: String,
    pub name: String,
    pub total_size: u64,
    pub total_files: u64,
    pub total_dirs: u64,
    pub scanned: u64,
    pub children: Vec<DiskUsageChild>,
    pub dirs: Vec<DiskUsageDir>,
    pub large_files: Vec<DiskUsageFile>,
    pub empty_dirs: Vec<String>,
    pub errors: Vec<String>,
    pub cancelled: bool,
    pub duration_ms: u64,
    pub top_limit: usize,
}

struct Frame {
    path: PathBuf,
    depth: usize,
    iter: fs::ReadDir,
    size: u64,
    file_count: u64,
    entry_count: u64,
}

impl Frame {
    fn new(path: PathBuf, depth: usize) -> Result<Self, AppError> {
        let iter = fs::read_dir(&path).map_err(|e| {
            AppError::new(
                "IO_ERROR",
                format!("无法读取目录 {}: {}", path.display(), e),
            )
        })?;
        Ok(Self {
            path,
            depth,
            iter,
            size: 0,
            file_count: 0,
            entry_count: 0,
        })
    }
}

fn file_name_of(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string())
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

pub fn scan(
    root_input: &str,
    top_limit: usize,
    cancel: std::sync::Arc<AtomicBool>,
    mut on_progress: impl FnMut(u64, &str),
) -> Result<DiskUsageReport, AppError> {
    let started = Instant::now();
    let root_path = PathBuf::from(root_input);
    let md = fs::metadata(&root_path)
        .map_err(|e| AppError::new("NOT_FOUND", format!("无法访问路径：{}", friendly_io_error(&e))))?;
    if !md.is_dir() {
        return Err(AppError::new("NOT_A_DIRECTORY", "请选择文件夹或磁盘"));
    }
    let root_display = normalize_display_path(&root_path);
    let root_name = file_name_of(&root_path);
    let top_limit = top_limit.clamp(10, 1000);

    let mut children: Vec<DiskUsageChild> = Vec::new();
    let mut dirs: Vec<DiskUsageDir> = Vec::new();
    let mut empty_dirs: Vec<String> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    let mut heap: BinaryHeap<Reverse<(u64, String, i64)>> = BinaryHeap::new();
    let mut seen_inodes: HashSet<(u64, u64)> = HashSet::new();

    let mut total_size = 0u64;
    let mut total_files = 0u64;
    let mut total_dirs = 0u64;
    let mut scanned = 0u64;
    let mut cancelled = false;
    let mut last_emit = Instant::now();

    let first = Frame::new(root_path.clone(), 0)?;
    let mut stack: Vec<Frame> = Vec::new();
    let mut current = first;

    loop {
        if cancel.load(Ordering::SeqCst) {
            cancelled = true;
            break;
        }
        match current.iter.next() {
            Some(Ok(ent)) => {
                current.entry_count += 1;
                scanned += 1;
                if scanned % 256 == 0 && last_emit.elapsed().as_millis() >= 180 {
                    last_emit = Instant::now();
                    let cur = normalize_display_path(&ent.path());
                    on_progress(scanned, &cur);
                }
                let ft = match ent.file_type() {
                    Ok(ft) => ft,
                    Err(e) => {
                        if errors.len() < 80 {
                            errors.push(format!("{}: {}", ent.path().display(), e));
                        }
                        continue;
                    }
                };
                if ft.is_symlink() {
                    continue;
                }
                let path = ent.path();
                if ft.is_dir() {
                    total_dirs += 1;
                    match Frame::new(path.clone(), current.depth + 1) {
                        Ok(frame) => {
                            stack.push(current);
                            current = frame;
                        }
                        Err(e) => {
                            if errors.len() < 80 {
                                errors.push(e.message);
                            }
                        }
                    }
                } else if ft.is_file() {
                    let md = match ent.metadata() {
                        Ok(md) => md,
                        Err(e) => {
                            if errors.len() < 80 {
                                errors.push(format!("{}: {}", path.display(), e));
                            }
                            continue;
                        }
                    };
                    let raw_len = md.len();
                    let duplicate = match hardlink_key(&path, &md) {
                        Some(key) => !seen_inodes.insert(key),
                        None => false,
                    };
                    let len = if duplicate { 0 } else { raw_len };
                    current.size += len;
                    current.file_count += 1;
                    total_size += len;
                    total_files += 1;
                    if !duplicate {
                        let path_str = normalize_display_path(&path);
                        let modified = modified_ms(&md);
                        let entry = (len, path_str, modified);
                        if heap.len() < top_limit {
                            heap.push(Reverse(entry));
                        } else if let Some(Reverse(min)) = heap.peek() {
                            if len > min.0 {
                                heap.pop();
                                heap.push(Reverse(entry));
                            }
                        }
                    }
                }
            }
            Some(Err(e)) => {
                if errors.len() < 80 {
                    errors.push(e.to_string());
                }
            }
            None => {
                let finished = current;
                let path_str = normalize_display_path(&finished.path);
                let name = file_name_of(&finished.path);
                dirs.push(DiskUsageDir {
                    path: path_str.clone(),
                    name: name.clone(),
                    size: finished.size,
                    file_count: finished.file_count,
                });
                if finished.depth == 1 {
                    children.push(DiskUsageChild {
                        path: path_str.clone(),
                        name,
                        size: finished.size,
                        file_count: finished.file_count,
                        is_dir: true,
                    });
                }
                if finished.depth > 0 && finished.entry_count == 0 {
                    empty_dirs.push(path_str);
                }
                if let Some(parent) = stack.last_mut() {
                    parent.size += finished.size;
                    parent.file_count += finished.file_count;
                }
                match stack.pop() {
                    Some(frame) => current = frame,
                    None => break,
                }
            }
        }
    }

    children.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    dirs.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.path.cmp(&b.path)));
    dirs.truncate(400);
    empty_dirs.sort();
    let mut large_files: Vec<DiskUsageFile> = heap
        .into_iter()
        .map(|Reverse((size, path, modified))| {
            let p = Path::new(&path);
            let name = file_name_of(p);
            DiskUsageFile {
                extension: ext_of(&name),
                name,
                path,
                size,
                modified,
            }
        })
        .collect();
    large_files.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.path.cmp(&b.path)));

    let _ = SystemTime::now();
    Ok(DiskUsageReport {
        root: root_display,
        name: root_name,
        total_size,
        total_files,
        total_dirs,
        scanned,
        children,
        dirs,
        large_files,
        empty_dirs,
        errors,
        cancelled,
        duration_ms: started.elapsed().as_millis() as u64,
        top_limit,
    })
}


fn dir_stats(
    path: &Path,
    cancel: &std::sync::Arc<AtomicBool>,
    seen_inodes: &mut HashSet<(u64, u64)>,
) -> Result<(u64, u64), AppError> {
    let mut stack: Vec<PathBuf> = vec![path.to_path_buf()];
    let mut size = 0u64;
    let mut files = 0u64;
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
                stack.push(item.path());
            } else if ft.is_file() {
                if let Ok(md) = item.metadata() {
                    let duplicate = match hardlink_key(&item.path(), &md) {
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
    Ok((size, files))
}

/// 只统计某目录下直接子文件夹的占用与文件数，用于逐层展开查看
pub fn list_children(root_input: &str, cancel: std::sync::Arc<AtomicBool>) -> Result<Vec<DiskUsageChild>, AppError> {
    let root = PathBuf::from(root_input);
    let md = fs::metadata(&root)
        .map_err(|e| AppError::new("NOT_FOUND", format!("无法访问路径：{}", friendly_io_error(&e))))?;
    if !md.is_dir() {
        return Err(AppError::new("NOT_A_DIRECTORY", "不是文件夹"));
    }
    let rd = fs::read_dir(&root).map_err(AppError::from)?;
    let mut out: Vec<DiskUsageChild> = Vec::new();
    let mut seen_inodes: HashSet<(u64, u64)> = HashSet::new();
    for item in rd.flatten() {
        if cancel.load(Ordering::SeqCst) {
            return Err(AppError::new("CANCELLED", "已取消"));
        }
        let Ok(ft) = item.file_type() else { continue };
        if ft.is_symlink() || !ft.is_dir() {
            continue;
        }
        let path = item.path();
        let name = file_name_of(&path);
        let (size, files) = dir_stats(&path, &cancel, &mut seen_inodes)?;
        out.push(DiskUsageChild {
            path: normalize_display_path(&path),
            name,
            size,
            file_count: files,
            is_dir: true,
        });
    }
    out.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_children_reports_subdirectory_sizes() {
        let base = std::env::temp_dir().join(format!(
            "fm-disk-children-test-{}",
            crate::fs_util::now_millis()
        ));
        let root = base.join("root");
        fs::create_dir_all(root.join("a").join("deep")).unwrap();
        fs::create_dir_all(root.join("b")).unwrap();
        fs::write(root.join("a").join("deep").join("f.bin"), vec![1u8; 300]).unwrap();
        fs::write(root.join("b").join("g.bin"), vec![2u8; 50]).unwrap();
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let kids = list_children(&root.to_string_lossy(), cancel).unwrap();
        assert_eq!(kids.len(), 2);
        assert_eq!(kids[0].name, "a");
        assert_eq!(kids[0].size, 300);
        assert_eq!(kids[1].name, "b");
        assert_eq!(kids[1].size, 50);
        let _ = fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn hardlinks_are_counted_only_once() {
        let base = std::env::temp_dir().join(format!(
            "fm-disk-hardlink-test-{}",
            crate::fs_util::now_millis()
        ));
        let root = base.join("root");
        fs::create_dir_all(root.join("a")).unwrap();
        fs::create_dir_all(root.join("b")).unwrap();
        let orig = root.join("a").join("orig.bin");
        fs::write(&orig, vec![3u8; 1000]).unwrap();
        fs::hard_link(&orig, root.join("b").join("link.bin")).unwrap();
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let report = scan(&root.to_string_lossy(), 10, cancel.clone(), |_, _| {}).unwrap();
        assert_eq!(report.total_size, 1000);
        let kids = list_children(&root.to_string_lossy(), cancel).unwrap();
        assert_eq!(kids[0].size, 1000);
        assert_eq!(kids[1].size, 0);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn scan_reports_sizes_large_files_and_empty_dirs() {
        let base = std::env::temp_dir().join(format!(
            "fm-disk-test-{}",
            crate::fs_util::now_millis()
        ));
        let root = base.join("root");
        fs::create_dir_all(root.join("big")).unwrap();
        fs::create_dir_all(root.join("empty")).unwrap();
        fs::write(root.join("big").join("large.bin"), vec![7u8; 2048]).unwrap();
        fs::write(root.join("small.txt"), b"hello").unwrap();
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let report = scan(&root.to_string_lossy(), 10, cancel, |_, _| {}).unwrap();
        assert!(report.total_size >= 2053);
        assert_eq!(report.total_files, 2);
        assert!(report.empty_dirs.iter().any(|p| p.ends_with("/empty")));
        assert_eq!(report.large_files[0].name, "large.bin");
        assert!(report.children.iter().any(|c| c.name == "big"));
        let _ = fs::remove_dir_all(&base);
    }
}
