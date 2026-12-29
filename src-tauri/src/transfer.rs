use crate::fs_util::*;
use crate::history::{History, UndoOp};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TransferRequest {
    pub op: String,
    pub sources: Vec<String>,
    pub dest: String,
    #[serde(default)]
    pub decisions: HashMap<String, String>,
    #[serde(default)]
    pub speed_limit_mb: u64,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Conflict {
    pub source: String,
    pub target: String,
    pub name: String,
    pub is_dir: bool,
    pub same: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FailedItem {
    pub source: String,
    pub name: String,
    pub error: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TransferProgress {
    pub task_id: String,
    pub status: String,
    pub op: String,
    pub current_name: String,
    pub index: usize,
    pub total: usize,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub speed: f64,
    pub error: Option<String>,
    pub dest: String,
    pub done_items: usize,
    pub failed_items: usize,
    pub failed: Vec<FailedItem>,
}

pub fn plan_transfer(sources: &[String], dest: &str, op: &str) -> Result<Vec<Conflict>, AppError> {
    let dest_path = Path::new(dest);
    if !dest_path.is_dir() {
        return Err(AppError::new("NOT_A_DIRECTORY", "目标不是文件夹"));
    }
    let mut out = Vec::new();
    for s in sources {
        let sp = Path::new(s);
        let name = match sp.file_name() {
            Some(n) => n.to_string_lossy().to_string(),
            None => continue,
        };
        let target = dest_path.join(&name);
        let same = sp == target;
        if same && op == "move" {
            continue;
        }
        let exists = path_exists(&target);
        if exists || same {
            let is_dir = sp.is_dir();
            out.push(Conflict {
                source: s.clone(),
                target: normalize_display_path(&target),
                name,
                is_dir,
                same,
            });
        }
    }
    Ok(out)
}

fn size_of_path(p: &Path) -> u64 {
    let md = match fs::symlink_metadata(p) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    if md.file_type().is_symlink() {
        return 0;
    }
    if md.is_dir() {
        let mut t = 0u64;
        if let Ok(rd) = fs::read_dir(p) {
            for it in rd.flatten() {
                t += size_of_path(&it.path());
            }
        }
        t
    } else {
        md.len()
    }
}

struct Ctx {
    app: AppHandle,
    task_id: String,
    op: String,
    control: Arc<AtomicU8>,
    dest: String,
    total_items: usize,
    index: usize,
    current_name: String,
    bytes_done: u64,
    bytes_total: u64,
    done_items: usize,
    failed_items: usize,
    failed: Vec<FailedItem>,
    started: Instant,
    last_emit: Instant,
    paused_emitted: bool,
    errors: Vec<String>,
    created: Vec<(String, String)>,
    moved: Vec<(String, String)>,
    speed_limit_bps: u64,
}

impl Ctx {
    fn emit(&mut self, status: &str, error: Option<String>) {
        let elapsed = self.started.elapsed().as_secs_f64().max(0.001);
        let speed = self.bytes_done as f64 / elapsed;
        let payload = TransferProgress {
            task_id: self.task_id.clone(),
            status: status.to_string(),
            op: self.op.clone(),
            current_name: self.current_name.clone(),
            index: self.index,
            total: self.total_items,
            bytes_done: self.bytes_done,
            bytes_total: self.bytes_total,
            speed,
            error,
            dest: self.dest.clone(),
            done_items: self.done_items,
            failed_items: self.failed_items,
            failed: self.failed.clone(),
        };
        let _ = self.app.emit("transfer-progress", payload);
        self.last_emit = Instant::now();
    }

    fn maybe_emit(&mut self, status: &str) {
        if self.last_emit.elapsed().as_millis() >= 80 {
            self.emit(status, None);
        }
    }

    fn check(&mut self) -> Result<(), AppError> {
        loop {
            let v = self.control.load(Ordering::SeqCst);
            if v == 2 {
                return Err(AppError::new("CANCELLED", "任务已取消"));
            }
            if v == 1 {
                if !self.paused_emitted {
                    self.paused_emitted = true;
                    self.emit("paused", None);
                }
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
            if self.paused_emitted {
                self.paused_emitted = false;
                self.emit("running", None);
            }
            return Ok(());
        }
    }
}

fn copy_file_chunked(ctx: &mut Ctx, src: &Path, target: &Path) -> Result<(), AppError> {
    let mut reader = File::open(src).map_err(AppError::from)?;
    let mut writer = File::create(target).map_err(AppError::from)?;
    let mut buf = vec![0u8; 512 * 1024];
    loop {
        ctx.check()?;
        let n = reader.read(&mut buf).map_err(AppError::from)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n]).map_err(AppError::from)?;
        ctx.bytes_done += n as u64;
        if ctx.speed_limit_bps > 0 {
            let expected = Duration::from_secs_f64(ctx.bytes_done as f64 / ctx.speed_limit_bps as f64);
            let elapsed = ctx.started.elapsed();
            if expected > elapsed {
                std::thread::sleep((expected - elapsed).min(Duration::from_millis(200)));
            }
        }
        ctx.maybe_emit("running");
    }
    let _ = writer.flush();
    if let Ok(md) = fs::metadata(src) {
        let _ = fs::set_permissions(target, md.permissions());
    }
    Ok(())
}

fn process_entry(
    ctx: &mut Ctx,
    src: &Path,
    target: &Path,
    op: &str,
    policy: &str,
    _nested: bool,
) -> Result<PathBuf, AppError> {
    let src_md = fs::symlink_metadata(src).map_err(AppError::from)?;
    let src_is_symlink = src_md.file_type().is_symlink();
    let src_is_dir = src_md.is_dir();
    let mut target_buf = target.to_path_buf();
    let target_exists = path_exists(&target_buf) || src == target_buf;

    if target_exists {
        match policy {
            "skip" => return Ok(target_buf),
            "keepBoth" => {
                target_buf = unique_path(&target_buf);
            }
            _ => {
                let tmd = fs::symlink_metadata(&target_buf).ok();
                let target_is_dir = tmd
                    .as_ref()
                    .map(|m| m.is_dir() && !m.file_type().is_symlink())
                    .unwrap_or(false);
                if src_is_dir && !src_is_symlink && target_is_dir {
                    // 文件夹合并
                    ctx.check()?;
                    let mut items: Vec<_> = fs::read_dir(src)
                        .map_err(AppError::from)?
                        .collect();
                    items.sort_by_key(|e| e.as_ref().ok().map(|d| d.file_name()));
                    for item in items {
                        let item = item.map_err(AppError::from)?;
                        ctx.check()?;
                        let child = item.path();
                        let child_target = target_buf.join(item.file_name());
                        process_entry(ctx, &child, &child_target, op, "replace", true)?;
                    }
                    if op == "move" {
                        let _ = fs::remove_dir(src);
                    }
                    return Ok(target_buf);
                }
                if src_is_dir && !src_is_symlink {
                    if tmd.is_some() {
                        let _ = remove_any(&target_buf);
                    }
                } else if target_is_dir {
                    let _ = remove_any(&target_buf);
                }
            }
        }
    }

    if src == target_buf {
        return Err(AppError::new("INVALID_OP", "源和目标相同"));
    }
    if src_is_dir && !src_is_symlink && target_buf.starts_with(src) {
        return Err(AppError::new(
            "INVALID_OP",
            "不能将文件夹复制或移动到自身子文件夹中",
        ));
    }

    // 移动快路径
    if op == "move" && !path_exists(&target_buf) {
        if fs::rename(src, &target_buf).is_ok() {
            return Ok(target_buf);
        }
    }

    if src_is_symlink {
        let link = fs::read_link(src).map_err(AppError::from)?;
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&link, &target_buf).map_err(AppError::from)?;
            if op == "move" {
                let _ = fs::remove_file(src);
            }
            return Ok(target_buf);
        }
        #[cfg(target_os = "windows")]
        {
            let is_dir = fs::metadata(src).map(|m| m.is_dir()).unwrap_or(false);
            if is_dir {
                std::os::windows::fs::symlink_dir(&link, &target_buf).map_err(AppError::from)?;
            } else {
                std::os::windows::fs::symlink_file(&link, &target_buf).map_err(AppError::from)?;
            }
            if op == "move" {
                let _ = fs::remove_file(src);
            }
            return Ok(target_buf);
        }
        #[cfg(all(not(unix), not(target_os = "windows")))]
        {
            let _ = link;
            copy_any_simple(src, &target_buf)?;
            if op == "move" {
                let _ = fs::remove_file(src);
            }
            return Ok(target_buf);
        }
    }

    if src_is_dir {
        fs::create_dir_all(&target_buf).map_err(AppError::from)?;
        let mut items: Vec<_> = fs::read_dir(src).map_err(AppError::from)?.collect();
        items.sort_by_key(|e| e.as_ref().ok().map(|d| d.file_name()));
        for item in items {
            let item = item.map_err(AppError::from)?;
            ctx.check()?;
            let child = item.path();
            let child_target = target_buf.join(item.file_name());
            process_entry(ctx, &child, &child_target, op, policy, true)?;
        }
        if op == "move" {
            let _ = fs::remove_dir(src);
        }
        return Ok(target_buf);
    }

    // 文件复制
    ctx.check()?;
    let existed = path_exists(&target_buf);
    match copy_file_chunked(ctx, src, &target_buf) {
        Ok(_) => {
            if op == "move" {
                let _ = fs::remove_file(src);
            }
            Ok(target_buf)
        }
        Err(e) => {
            if !existed {
                let _ = fs::remove_file(&target_buf);
            }
            Err(e)
        }
    }
}

pub fn start_transfer(
    app: AppHandle,
    history: Arc<Mutex<History>>,
    tasks: Arc<Mutex<HashMap<String, Arc<AtomicU8>>>>,
    req: TransferRequest,
) -> Result<String, AppError> {
    if req.op != "copy" && req.op != "move" {
        return Err(AppError::new("INVALID_OP", "不支持的传输操作"));
    }
    if req.sources.is_empty() {
        return Err(AppError::new("INVALID_ARGS", "没有选择文件"));
    }
    let dest_path = PathBuf::from(&req.dest);
    if !dest_path.is_dir() {
        return Err(AppError::new("NOT_A_DIRECTORY", "目标不是文件夹"));
    }
    let task_id = format!("t{}-{}", now_millis(), req.sources.len());
    let control = Arc::new(AtomicU8::new(0));
    tasks.lock().unwrap().insert(task_id.clone(), control.clone());

    let mut total_bytes = 0u64;
    for s in &req.sources {
        total_bytes += size_of_path(Path::new(s));
    }

    let app_handle = app.clone();
    let op = req.op.clone();
    let sources = req.sources.clone();
    let decisions = req.decisions.clone();
    let dest_str = normalize_display_path(&dest_path);
    let task_id_clone = task_id.clone();

    std::thread::spawn(move || {
        let now = Instant::now();
        let mut ctx = Ctx {
            app: app_handle,
            task_id: task_id_clone.clone(),
            op: op.clone(),
            control,
            dest: dest_str.clone(),
            total_items: sources.len(),
            index: 0,
            current_name: String::new(),
            bytes_done: 0,
            bytes_total: total_bytes,
            done_items: 0,
            failed_items: 0,
            failed: Vec::new(),
            started: now,
            last_emit: now,
            paused_emitted: false,
            errors: Vec::new(),
            created: Vec::new(),
            moved: Vec::new(),
            speed_limit_bps: req.speed_limit_mb.saturating_mul(1024 * 1024),
        };

        for (i, src_str) in sources.iter().enumerate() {
            ctx.index = i;
            let src_path = Path::new(src_str);
            let name = src_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| src_str.clone());
            ctx.current_name = name.clone();

            if ctx.check().is_err() {
                ctx.emit("cancelled", None);
                finish_history(&history, &op, &ctx);
                tasks.lock().unwrap().remove(&task_id_clone);
                return;
            }
            ctx.emit("running", None);

            let target = dest_path.join(&name);
            let policy = decisions
                .get(src_str)
                .cloned()
                .unwrap_or_else(|| {
                    if path_exists(&target) {
                        "keepBoth".to_string()
                    } else {
                        "replace".to_string()
                    }
                });

            match process_entry(&mut ctx, src_path, &target, &op, &policy, false) {
                Ok(final_target) => {
                    ctx.done_items += 1;
                    let final_str = normalize_display_path(&final_target);
                    let skipped =
                        policy == "skip" && path_exists(&target) && final_target == target;
                    if !skipped && final_str != *src_str {
                        if op == "copy" {
                            ctx.created.push((src_str.clone(), final_str));
                        } else {
                            ctx.moved.push((src_str.clone(), final_str));
                        }
                    }
                }
                Err(e) if e.code == "CANCELLED" => {
                    ctx.emit("cancelled", None);
                    finish_history(&history, &op, &ctx);
                    tasks.lock().unwrap().remove(&task_id_clone);
                    return;
                }
                Err(e) => {
                    ctx.failed_items += 1;
                    ctx.errors.push(format!("{}: {}", name, e.message));
                    ctx.failed.push(FailedItem {
                        source: src_str.clone(),
                        name: name.clone(),
                        error: e.message.clone(),
                    });
                }
            }
        }

        let status = if ctx.failed_items > 0 { "error" } else { "done" };
        let err = if ctx.errors.is_empty() {
            None
        } else {
            Some(ctx.errors.join("; "))
        };
        ctx.emit(status, err);
        finish_history(&history, &op, &ctx);
        tasks.lock().unwrap().remove(&task_id_clone);
    });

    Ok(task_id)
}

fn finish_history(history: &Arc<Mutex<History>>, op: &str, ctx: &Ctx) {
    let mut h = history.lock().unwrap();
    if op == "copy" && !ctx.created.is_empty() {
        h.record(UndoOp::Copy {
            pairs: ctx.created.clone(),
        });
    } else if op == "move" && !ctx.moved.is_empty() {
        h.record(UndoOp::Move {
            pairs: ctx.moved.clone(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_detects_conflicts_and_same_dir_move() {
        let dir = std::env::temp_dir().join(format!("fm-plan-test-{}", now_millis()));
        let a = dir.join("a");
        let b = dir.join("b");
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        fs::write(a.join("f.txt"), "1").unwrap();
        fs::write(b.join("f.txt"), "2").unwrap();
        let src = a.join("f.txt");
        let conflicts = plan_transfer(&[src.to_string_lossy().to_string()], &b.to_string_lossy(), "copy").unwrap();
        assert_eq!(conflicts.len(), 1);
        assert!(!conflicts[0].same);
        let same_move = plan_transfer(&[src.to_string_lossy().to_string()], &a.to_string_lossy(), "move").unwrap();
        assert!(same_move.is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }
}