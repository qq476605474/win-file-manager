use crate::fs_util::{millis, normalize_display_path, resolve_input, AppError};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// 防止极端目录把界面拖死；超过后标记 truncated 并停止继续扫描。
const MAX_ENTRIES: usize = 100_000;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CompareEntry {
    pub relative_path: String,
    pub name: String,
    /// leftOnly | rightOnly | different | same | typeDiff
    pub status: String,
    pub is_dir: bool,
    pub left_is_dir: bool,
    pub right_is_dir: bool,
    pub left_exists: bool,
    pub right_exists: bool,
    pub left_path: Option<String>,
    pub right_path: Option<String>,
    pub left_size: u64,
    pub right_size: u64,
    pub left_modified: i64,
    pub right_modified: i64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CompareReport {
    pub left_root: String,
    pub right_root: String,
    pub entries: Vec<CompareEntry>,
    pub left_only: usize,
    pub right_only: usize,
    pub different: usize,
    pub type_diff: usize,
    pub same: usize,
    pub duration_ms: u64,
    pub errors: Vec<String>,
    pub truncated: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CompareSyncResult {
    pub copied: usize,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug)]
struct ItemMeta {
    is_dir: bool,
    size: u64,
    modified: i64,
    link_target: Option<PathBuf>,
}

fn relative_join(root: &Path, rel: &str) -> PathBuf {
    let mut p = root.to_path_buf();
    for part in rel.split('/') {
        if !part.is_empty() {
            p.push(part);
        }
    }
    p
}

fn cancel_err() -> AppError {
    AppError::new("CANCELLED", "已取消对比")
}

fn ensure_dir(root: &Path, label: &str) -> Result<(), AppError> {
    let md = fs::metadata(root).map_err(|_| {
        AppError::new("NOT_FOUND", format!("{}文件夹不存在：{}", label, root.display()))
    })?;
    if !md.is_dir() {
        return Err(AppError::new(
            "NOT_A_DIRECTORY",
            format!("{}路径不是文件夹：{}", label, root.display()),
        ));
    }
    Ok(())
}

fn collect_tree(
    root: &Path,
    include_hidden: bool,
    recursive: bool,
    cancel: &AtomicBool,
    errors: &mut Vec<String>,
    on_progress: &mut dyn FnMut(u64, &str),
) -> Result<(BTreeMap<String, ItemMeta>, bool), AppError> {
    let mut map: BTreeMap<String, ItemMeta> = BTreeMap::new();
    let mut truncated = false;
    // (目录绝对路径, 相对路径前缀)
    let mut stack: Vec<(PathBuf, String)> = vec![(root.to_path_buf(), String::new())];
    let mut processed: u64 = 0;

    while let Some((dir, prefix)) = stack.pop() {
        if cancel.load(Ordering::SeqCst) {
            return Err(cancel_err());
        }
        let rd = match fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(e) => {
                errors.push(format!("{}: {}", dir.display(), e));
                continue;
            }
        };
        for item in rd {
            if cancel.load(Ordering::SeqCst) {
                return Err(cancel_err());
            }
            if map.len() >= MAX_ENTRIES {
                truncated = true;
                break;
            }
            let item = match item {
                Ok(i) => i,
                Err(e) => {
                    errors.push(e.to_string());
                    continue;
                }
            };
            let path = item.path();
            let name = item.file_name().to_string_lossy().to_string();
            if !include_hidden && name.starts_with('.') {
                continue;
            }
            let rel = if prefix.is_empty() {
                name
            } else {
                format!("{}/{}", prefix, name)
            };
            let md = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(e) => {
                    errors.push(format!("{}: {}", path.display(), e));
                    continue;
                }
            };
            let ft = md.file_type();
            if ft.is_symlink() {
                let target = fs::read_link(&path).ok();
                map.insert(
                    rel,
                    ItemMeta {
                        is_dir: false,
                        size: 0,
                        modified: millis(md.modified()),
                        link_target: target,
                    },
                );
            } else if ft.is_dir() {
                map.insert(
                    rel.clone(),
                    ItemMeta {
                        is_dir: true,
                        size: 0,
                        modified: millis(md.modified()),
                        link_target: None,
                    },
                );
                if recursive {
                    stack.push((path.clone(), rel));
                }
            } else {
                map.insert(
                    rel,
                    ItemMeta {
                        is_dir: false,
                        size: md.len(),
                        modified: millis(md.modified()),
                        link_target: None,
                    },
                );
            }
            processed += 1;
            if processed % 64 == 0 {
                on_progress(processed, &path.to_string_lossy());
            }
        }
        if truncated {
            break;
        }
    }
    on_progress(processed, "");
    Ok((map, truncated))
}

fn files_equal(a: &Path, b: &Path, cancel: &AtomicBool) -> std::io::Result<bool> {
    let ma = fs::metadata(a)?;
    let mb = fs::metadata(b)?;
    if ma.len() != mb.len() {
        return Ok(false);
    }
    if ma.len() == 0 {
        return Ok(true);
    }
    let mut fa = File::open(a)?;
    let mut fb = File::open(b)?;
    let mut ba = vec![0u8; 64 * 1024];
    let mut bb = vec![0u8; 64 * 1024];
    loop {
        // 大文件逐块比较时也检查取消标志，关闭弹窗后可尽快停止
        if cancel.load(Ordering::SeqCst) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Interrupted,
                "cancelled",
            ));
        }
        let na = fa.read(&mut ba)?;
        let nb = fb.read(&mut bb)?;
        if na != nb {
            return Ok(false);
        }
        if na == 0 {
            return Ok(true);
        }
        if ba[..na] != bb[..nb] {
            return Ok(false);
        }
    }
}

fn compare_pair(
    rel: &str,
    left_root: &Path,
    lm: &ItemMeta,
    right_root: &Path,
    rm: &ItemMeta,
    errors: &mut Vec<String>,
    cancel: &AtomicBool,
) -> Result<String, AppError> {
    if lm.is_dir && rm.is_dir {
        return Ok("same".to_string());
    }
    if lm.is_dir != rm.is_dir {
        return Ok("typeDiff".to_string());
    }
    match (&lm.link_target, &rm.link_target) {
        (Some(lt), Some(rt)) => {
            return Ok(if lt == rt {
                "same".to_string()
            } else {
                "different".to_string()
            });
        }
        (Some(_), None) | (None, Some(_)) => return Ok("different".to_string()),
        _ => {}
    }
    if lm.size != rm.size {
        return Ok("different".to_string());
    }
    let lp = relative_join(left_root, rel);
    let rp = relative_join(right_root, rel);
    match files_equal(&lp, &rp, cancel) {
        Ok(true) => Ok("same".to_string()),
        Ok(false) => Ok("different".to_string()),
        Err(e) => {
            if cancel.load(Ordering::SeqCst) {
                return Err(cancel_err());
            }
            errors.push(format!("{}: {}", rel, e));
            Ok("different".to_string())
        }
    }
}

pub fn compare_folders(
    left_raw: &str,
    right_raw: &str,
    include_hidden: bool,
    recursive: bool,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(u64, &str),
) -> Result<CompareReport, AppError> {
    let started = Instant::now();
    let left_root = resolve_input(left_raw);
    let right_root = resolve_input(right_raw);
    ensure_dir(&left_root, "左侧")?;
    ensure_dir(&right_root, "右侧")?;

    let mut errors: Vec<String> = Vec::new();
    let mut left_offset: u64 = 0;
    let mut last_emit = Instant::now();
    {
        let left_tree = collect_tree(
            &left_root,
            include_hidden,
            recursive,
            cancel,
            &mut errors,
            &mut |n, path| {
                if last_emit.elapsed().as_millis() >= 140 {
                    last_emit = Instant::now();
                    on_progress(left_offset + n, path);
                }
            },
        )?;
        let (left_map, left_truncated) = left_tree;
        left_offset = left_map.len() as u64;

        let (right_map, right_truncated) = collect_tree(
            &right_root,
            include_hidden,
            recursive,
            cancel,
            &mut errors,
            &mut |n, path| {
                if last_emit.elapsed().as_millis() >= 140 {
                    last_emit = Instant::now();
                    on_progress(left_offset + n, path);
                }
            },
        )?;
        let truncated = left_truncated || right_truncated;

        let keys: BTreeSet<&String> = left_map.keys().chain(right_map.keys()).collect();
        let total = keys.len() as u64;
        let mut entries: Vec<CompareEntry> = Vec::with_capacity(keys.len());

        for (idx, rel) in keys.into_iter().enumerate() {
            if cancel.load(Ordering::SeqCst) {
                return Err(cancel_err());
            }
            let lm = left_map.get(rel);
            let rm = right_map.get(rel);
            let status = match (lm, rm) {
                (Some(l), Some(r)) => {
                    compare_pair(rel, &left_root, l, &right_root, r, &mut errors, cancel)?
                }
                (Some(_), None) => "leftOnly".to_string(),
                (None, Some(_)) => "rightOnly".to_string(),
                (None, None) => unreachable!(),
            };
            let left_is_dir = lm.map(|m| m.is_dir).unwrap_or(false);
            let right_is_dir = rm.map(|m| m.is_dir).unwrap_or(false);
            let name = rel.rsplit('/').next().unwrap_or(rel).to_string();
            entries.push(CompareEntry {
                relative_path: rel.clone(),
                name,
                status,
                is_dir: left_is_dir || right_is_dir,
                left_is_dir,
                right_is_dir,
                left_exists: lm.is_some(),
                right_exists: rm.is_some(),
                left_path: lm.map(|_| normalize_display_path(&relative_join(&left_root, rel))),
                right_path: rm.map(|_| normalize_display_path(&relative_join(&right_root, rel))),
                left_size: lm.map(|m| m.size).unwrap_or(0),
                right_size: rm.map(|m| m.size).unwrap_or(0),
                left_modified: lm.map(|m| m.modified).unwrap_or(0),
                right_modified: rm.map(|m| m.modified).unwrap_or(0),
            });

            if (idx as u64) % 32 == 0 && last_emit.elapsed().as_millis() >= 140 {
                last_emit = Instant::now();
                on_progress(left_offset + total.min(idx as u64 + 1), rel);
            }
        }

        // 子项有差异时，把共同存在的父目录标成 different
        let mut diff_ancestors: BTreeSet<String> = BTreeSet::new();
        for e in &entries {
            if e.status != "same" {
                let mut cur = e.relative_path.as_str();
                while let Some(pos) = cur.rfind('/') {
                    cur = &cur[..pos];
                    diff_ancestors.insert(cur.to_string());
                }
            }
        }
        for e in &mut entries {
            if e.status == "same"
                && e.left_is_dir
                && e.right_is_dir
                && diff_ancestors.contains(&e.relative_path)
            {
                e.status = "different".to_string();
            }
        }

        let mut left_only = 0usize;
        let mut right_only = 0usize;
        let mut different = 0usize;
        let mut type_diff = 0usize;
        let mut same = 0usize;
        for e in &entries {
            match e.status.as_str() {
                "leftOnly" => left_only += 1,
                "rightOnly" => right_only += 1,
                "different" => different += 1,
                "typeDiff" => type_diff += 1,
                _ => same += 1,
            }
        }

        Ok(CompareReport {
            left_root: normalize_display_path(&left_root),
            right_root: normalize_display_path(&right_root),
            entries,
            left_only,
            right_only,
            different,
            type_diff,
            same,
            duration_ms: started.elapsed().as_millis() as u64,
            errors,
            truncated,
        })
    }
}

fn validate_relative(rel: &str) -> Result<PathBuf, AppError> {
    if rel.trim().is_empty() {
        return Err(AppError::new("INVALID_ARGS", "相对路径不能为空"));
    }
    let p = Path::new(rel);
    if p.is_absolute() {
        return Err(AppError::new("INVALID_ARGS", format!("无效的相对路径：{}", rel)));
    }
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::Normal(part) => out.push(part),
            _ => return Err(AppError::new("INVALID_ARGS", format!("无效的相对路径：{}", rel))),
        }
    }
    if out.as_os_str().is_empty() {
        return Err(AppError::new("INVALID_ARGS", "相对路径不能为空"));
    }
    Ok(out)
}

fn remove_existing(dst: &Path) -> std::io::Result<()> {
    match fs::symlink_metadata(dst) {
        Ok(md) => {
            if md.is_dir() && !md.file_type().is_symlink() {
                fs::remove_dir_all(dst)
            } else {
                fs::remove_file(dst)
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

#[cfg(unix)]
fn create_symlink(target: &Path, dst: &Path, _is_dir: bool) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, dst)
}

#[cfg(windows)]
fn create_symlink(target: &Path, dst: &Path, is_dir: bool) -> std::io::Result<()> {
    if is_dir {
        std::os::windows::fs::symlink_dir(target, dst)
    } else {
        std::os::windows::fs::symlink_file(target, dst)
    }
}

#[cfg(not(any(unix, windows)))]
fn create_symlink(_target: &Path, _dst: &Path, _is_dir: bool) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "symlinks are not supported on this platform",
    ))
}

fn copy_symlink(src: &Path, dst: &Path) -> std::io::Result<()> {
    let target = fs::read_link(src)?;
    let is_dir = fs::metadata(src).map(|m| m.is_dir()).unwrap_or(false);
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    remove_existing(dst)?;
    create_symlink(&target, dst, is_dir)
}

fn copy_path(src: &Path, dst: &Path) -> std::io::Result<()> {
    let md = fs::symlink_metadata(src)?;
    if md.file_type().is_symlink() {
        return copy_symlink(src, dst);
    }
    if md.is_dir() {
        if let Ok(dm) = fs::symlink_metadata(dst) {
            if !dm.is_dir() || dm.file_type().is_symlink() {
                remove_existing(dst)?;
            }
        }
        fs::create_dir_all(dst)?;
        for item in fs::read_dir(src)? {
            let item = item?;
            copy_path(&item.path(), &dst.join(item.file_name()))?;
        }
        Ok(())
    } else {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        if fs::symlink_metadata(dst).is_ok() {
            remove_existing(dst)?;
        }
        fs::copy(src, dst)?;
        Ok(())
    }
}

pub fn sync_entries(
    left_raw: &str,
    right_raw: &str,
    relative_paths: &[String],
    direction: &str,
) -> Result<CompareSyncResult, AppError> {
    let left_root = resolve_input(left_raw);
    let right_root = resolve_input(right_raw);
    ensure_dir(&left_root, "左侧")?;
    ensure_dir(&right_root, "右侧")?;
    let (src_root, dst_root) = match direction {
        "toRight" => (&left_root, &right_root),
        "toLeft" => (&right_root, &left_root),
        _ => {
            return Err(AppError::new(
                "INVALID_ARGS",
                format!("无效的同步方向：{}", direction),
            ))
        }
    };

    let mut copied = 0usize;
    let mut errors: Vec<String> = Vec::new();
    for rel in relative_paths {
        let rel_path = match validate_relative(rel) {
            Ok(p) => p,
            Err(e) => {
                errors.push(e.message);
                continue;
            }
        };
        let src = src_root.join(&rel_path);
        let dst = dst_root.join(&rel_path);
        if fs::symlink_metadata(&src).is_err() {
            errors.push(format!("{}：源文件不存在", rel));
            continue;
        }
        if let Some(parent) = dst.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                errors.push(format!("{}：{}", rel, e));
                continue;
            }
        }
        match copy_path(&src, &dst) {
            Ok(()) => copied += 1,
            Err(e) => errors.push(format!("{}：{}", rel, e)),
        }
    }
    Ok(CompareSyncResult { copied, errors })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fm-compare-{}-{}-{}",
            tag,
            std::process::id(),
            crate::fs_util::now_millis()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, data: &[u8]) {
        if let Some(p) = path.parent() {
            fs::create_dir_all(p).unwrap();
        }
        fs::write(path, data).unwrap();
    }

    fn find<'a>(report: &'a CompareReport, rel: &str) -> Option<&'a CompareEntry> {
        report.entries.iter().find(|e| e.relative_path == rel)
    }

    #[test]
    fn compare_detects_all_statuses_and_propagates_dirs() {
        let base = tmp_dir("status");
        let left = base.join("left");
        let right = base.join("right");
        fs::create_dir_all(&left).unwrap();
        fs::create_dir_all(&right).unwrap();

        write(&left.join("same.txt"), b"hello");
        write(&right.join("same.txt"), b"hello");
        write(&left.join("diff.txt"), b"hello");
        write(&right.join("diff.txt"), b"world");
        write(&left.join("only-left.txt"), b"L");
        write(&right.join("only-right.txt"), b"R");
        write(&left.join("sub").join("nested.txt"), b"left");
        write(&right.join("sub").join("nested.txt"), b"right");
        write(&left.join("type"), b"file");
        fs::create_dir_all(right.join("type")).unwrap();
        write(&left.join("leftdir").join("a.txt"), b"a");
        write(&left.join(".hidden"), b"h");
        write(&right.join(".hidden"), b"x");

        let cancel = AtomicBool::new(false);
        let report = compare_folders(
            &left.to_string_lossy(),
            &right.to_string_lossy(),
            false,
            true,
            &cancel,
            |_, _| {},
        )
        .unwrap();

        assert_eq!(find(&report, "same.txt").unwrap().status, "same");
        assert_eq!(find(&report, "diff.txt").unwrap().status, "different");
        assert_eq!(find(&report, "only-left.txt").unwrap().status, "leftOnly");
        assert_eq!(find(&report, "only-right.txt").unwrap().status, "rightOnly");
        assert_eq!(find(&report, "sub").unwrap().status, "different");
        assert_eq!(find(&report, "sub/nested.txt").unwrap().status, "different");
        assert_eq!(find(&report, "type").unwrap().status, "typeDiff");
        assert_eq!(find(&report, "leftdir").unwrap().status, "leftOnly");
        assert_eq!(find(&report, "leftdir/a.txt").unwrap().status, "leftOnly");
        assert!(find(&report, ".hidden").is_none());
        assert_eq!(report.left_only, 3);
        assert_eq!(report.right_only, 1);
        assert_eq!(report.type_diff, 1);

        let report_hidden = compare_folders(
            &left.to_string_lossy(),
            &right.to_string_lossy(),
            true,
            true,
            &cancel,
            |_, _| {},
        )
        .unwrap();
        assert_eq!(find(&report_hidden, ".hidden").unwrap().status, "different");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn non_recursive_ignores_nested_differences() {
        let base = tmp_dir("nonrec");
        let left = base.join("left");
        let right = base.join("right");
        write(&left.join("sub").join("a.txt"), b"one");
        write(&right.join("sub").join("a.txt"), b"two");

        let cancel = AtomicBool::new(false);
        let report = compare_folders(
            &left.to_string_lossy(),
            &right.to_string_lossy(),
            false,
            false,
            &cancel,
            |_, _| {},
        )
        .unwrap();
        assert_eq!(find(&report, "sub").unwrap().status, "same");
        assert!(find(&report, "sub/a.txt").is_none());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn sync_replaces_and_creates_both_directions() {
        let base = tmp_dir("sync");
        let left = base.join("left");
        let right = base.join("right");
        write(&left.join("a.txt"), b"left-a");
        write(&right.join("a.txt"), b"right-a");
        write(&left.join("dir").join("x.txt"), b"x");
        write(&left.join("type"), b"file");
        fs::create_dir_all(right.join("type")).unwrap();
        write(&right.join("type").join("inside.txt"), b"inside");
        write(&right.join("onlyright.txt"), b"ro");

        let res = sync_entries(
            &left.to_string_lossy(),
            &right.to_string_lossy(),
            &["a.txt".into(), "dir".into(), "type".into()],
            "toRight",
        )
        .unwrap();
        assert_eq!(res.copied, 3);
        assert!(res.errors.is_empty());
        assert_eq!(fs::read(right.join("a.txt")).unwrap(), b"left-a");
        assert_eq!(fs::read(right.join("dir").join("x.txt")).unwrap(), b"x");
        assert!(right.join("type").is_file());
        assert_eq!(fs::read(right.join("type")).unwrap(), b"file");
        // 不删除右侧独有文件
        assert!(right.join("onlyright.txt").exists());

        let res = sync_entries(
            &left.to_string_lossy(),
            &right.to_string_lossy(),
            &["onlyright.txt".into()],
            "toLeft",
        )
        .unwrap();
        assert_eq!(res.copied, 1);
        assert_eq!(fs::read(left.join("onlyright.txt")).unwrap(), b"ro");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn invalid_relative_paths_are_rejected() {
        assert!(validate_relative("../evil").is_err());
        assert!(validate_relative("/etc/passwd").is_err());
        assert!(validate_relative("").is_err());
        assert!(validate_relative("a/b.txt").is_ok());
    }

    #[test]
    fn cancel_flag_aborts_compare() {
        let base = tmp_dir("cancel");
        let left = base.join("left");
        let right = base.join("right");
        write(&left.join("a.txt"), b"a");
        write(&right.join("a.txt"), b"b");
        let cancel = AtomicBool::new(true);
        let err = compare_folders(
            &left.to_string_lossy(),
            &right.to_string_lossy(),
            false,
            true,
            &cancel,
            |_, _| {},
        )
        .unwrap_err();
        assert_eq!(err.code, "CANCELLED");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn missing_root_is_reported() {
        let cancel = AtomicBool::new(false);
        let err = compare_folders(
            "/definitely/not/exist/left",
            "/definitely/not/exist/right",
            false,
            true,
            &cancel,
            |_, _| {},
        )
        .unwrap_err();
        assert_eq!(err.code, "NOT_FOUND");
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_compared_by_target_and_synced() {
        use std::os::unix::fs::symlink;
        let base = tmp_dir("symlink");
        let left = base.join("left");
        let right = base.join("right");
        fs::create_dir_all(&left).unwrap();
        fs::create_dir_all(&right).unwrap();
        write(&left.join("target.txt"), b"t");
        write(&right.join("target.txt"), b"t");
        symlink("target.txt", left.join("link")).unwrap();
        symlink("missing.txt", right.join("link")).unwrap();

        let cancel = AtomicBool::new(false);
        let report = compare_folders(
            &left.to_string_lossy(),
            &right.to_string_lossy(),
            false,
            true,
            &cancel,
            |_, _| {},
        )
        .unwrap();
        assert_eq!(find(&report, "link").unwrap().status, "different");

        sync_entries(
            &left.to_string_lossy(),
            &right.to_string_lossy(),
            &["link".into()],
            "toRight",
        )
        .unwrap();
        assert_eq!(
            fs::read_link(right.join("link")).unwrap(),
            PathBuf::from("target.txt")
        );
        let _ = fs::remove_dir_all(&base);
    }
}
