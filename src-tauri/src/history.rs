use crate::fs_util::*;
use crate::state::AppState;
use crate::trash;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum UndoOp {
    CreateDir { path: String },
    NewFile { path: String },
    Rename { from: String, to: String },
    BatchRename { pairs: Vec<(String, String)> },
    Copy { pairs: Vec<(String, String)> },
    Move { pairs: Vec<(String, String)> },
    Trash { originals: Vec<String> },
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: i64,
    pub time: i64,
    pub description: String,
    pub kind: String,
}

pub struct History {
    pub undo: Vec<UndoOp>,
    pub redo: Vec<UndoOp>,
    pub log: Vec<HistoryEntry>,
    pub seq: i64,
    pub recording: bool,
}

impl Default for History {
    fn default() -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            log: Vec::new(),
            seq: 0,
            recording: true,
        }
    }
}

impl History {
    pub fn push_log(&mut self, kind: &str, description: &str) {
        if !self.recording {
            return;
        }
        self.seq += 1;
        self.log.push(HistoryEntry {
            id: self.seq,
            time: now_millis(),
            description: description.to_string(),
            kind: kind.to_string(),
        });
        if self.log.len() > 300 {
            self.log.remove(0);
        }
    }

    pub fn record(&mut self, op: UndoOp) {
        let desc = describe(&op);
        self.undo.push(op);
        self.redo.clear();
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.push_log("op", &desc);
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HistoryStatus {
    pub can_undo: bool,
    pub can_redo: bool,
}

pub fn status(state: &AppState) -> HistoryStatus {
    let h = state.history.lock().unwrap();
    HistoryStatus {
        can_undo: !h.undo.is_empty(),
        can_redo: !h.redo.is_empty(),
    }
}

pub fn record(state: &AppState, op: UndoOp) {
    state.history.lock().unwrap().record(op);
}

pub fn set_recording(state: &AppState, enabled: bool) {
    let mut h = state.history.lock().unwrap();
    h.recording = enabled;
    if !enabled {
        h.log.clear();
    }
}

fn short_name(p: &str) -> String {
    Path::new(p)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| p.to_string())
}

fn describe(op: &UndoOp) -> String {
    match op {
        UndoOp::CreateDir { path } => format!("新建文件夹 {}", short_name(path)),
        UndoOp::NewFile { path } => format!("新建文件 {}", short_name(path)),
        UndoOp::Rename { from, to } => format!("重命名 {} → {}", short_name(from), short_name(to)),
        UndoOp::BatchRename { pairs } => format!("批量重命名 {} 项", pairs.len()),
        UndoOp::Copy { pairs } => format!("复制 {} 项", pairs.len()),
        UndoOp::Move { pairs } => format!("移动 {} 项", pairs.len()),
        UndoOp::Trash { originals } => format!("删除 {} 项到回收站", originals.len()),
    }
}

pub fn undo(state: &AppState) -> Result<String, AppError> {
    let op = { state.history.lock().unwrap().undo.pop() };
    let Some(op) = op else {
        return Ok("没有可撤销的操作".to_string());
    };
    match perform_undo(state, &op) {
        Ok(redo_op) => {
            let desc = describe(&op);
            let mut h = state.history.lock().unwrap();
            h.redo.push(redo_op);
            h.push_log("undo", &format!("撤销：{}", desc));
            Ok(format!("已撤销：{}", desc))
        }
        Err(e) => {
            state.history.lock().unwrap().undo.push(op);
            Err(e)
        }
    }
}

pub fn redo(state: &AppState) -> Result<String, AppError> {
    let op = { state.history.lock().unwrap().redo.pop() };
    let Some(op) = op else {
        return Ok("没有可重做的操作".to_string());
    };
    match perform_redo(state, &op) {
        Ok(undo_op) => {
            let desc = describe(&op);
            let mut h = state.history.lock().unwrap();
            h.undo.push(undo_op);
            h.push_log("redo", &format!("重做：{}", desc));
            Ok(format!("已重做：{}", desc))
        }
        Err(e) => {
            state.history.lock().unwrap().redo.push(op);
            Err(e)
        }
    }
}

fn perform_undo(state: &AppState, op: &UndoOp) -> Result<UndoOp, AppError> {
    match op {
        UndoOp::CreateDir { path } => {
            let p = Path::new(path);
            if p.exists() {
                fs::remove_dir(p).map_err(|e| {
                    AppError::new("IO_ERROR", format!("撤销失败（文件夹可能非空）: {}", e))
                })?;
            }
            Ok(UndoOp::CreateDir { path: path.clone() })
        }
        UndoOp::NewFile { path } => {
            let p = Path::new(path);
            if p.exists() {
                fs::remove_file(p).map_err(AppError::from)?;
            }
            Ok(UndoOp::NewFile { path: path.clone() })
        }
        UndoOp::Rename { from, to } => {
            move_path(Path::new(to), Path::new(from))?;
            Ok(UndoOp::Rename {
                from: from.clone(),
                to: to.clone(),
            })
        }
        UndoOp::BatchRename { pairs } => {
            for (from, to) in pairs.iter().rev() {
                move_path(Path::new(to), Path::new(from))?;
            }
            Ok(UndoOp::BatchRename {
                pairs: pairs.clone(),
            })
        }
        UndoOp::Copy { pairs } => {
            for (_, target) in pairs.iter().rev() {
                if path_exists(Path::new(target)) {
                    remove_any(Path::new(target))?;
                }
            }
            Ok(UndoOp::Copy {
                pairs: pairs.clone(),
            })
        }
        UndoOp::Move { pairs } => {
            for (from, target) in pairs.iter().rev() {
                if path_exists(Path::new(target)) {
                    move_path(Path::new(target), Path::new(from))?;
                }
            }
            Ok(UndoOp::Move {
                pairs: pairs.clone(),
            })
        }
        UndoOp::Trash { originals } => {
            let mut journal = state.journal.lock().unwrap();
            let ids: Vec<String> = journal
                .iter()
                .filter(|e| originals.contains(&e.original_path))
                .map(|e| e.id.clone())
                .collect();
            let restored = trash::restore_entries(&ids, &mut journal, &state.data_dir);
            Ok(UndoOp::Trash {
                originals: if restored.is_empty() {
                    originals.clone()
                } else {
                    restored
                },
            })
        }
    }
}

fn perform_redo(state: &AppState, op: &UndoOp) -> Result<UndoOp, AppError> {
    match op {
        UndoOp::CreateDir { path } => {
            let p = Path::new(path);
            if !p.exists() {
                fs::create_dir_all(p).map_err(AppError::from)?;
            }
            Ok(UndoOp::CreateDir { path: path.clone() })
        }
        UndoOp::NewFile { path } => {
            let p = Path::new(path);
            if let Some(parent) = p.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if !p.exists() {
                fs::File::create(p).map_err(AppError::from)?;
            }
            Ok(UndoOp::NewFile { path: path.clone() })
        }
        UndoOp::Rename { from, to } => {
            move_path(Path::new(from), Path::new(to))?;
            Ok(UndoOp::Rename {
                from: from.clone(),
                to: to.clone(),
            })
        }
        UndoOp::BatchRename { pairs } => {
            for (from, to) in pairs {
                move_path(Path::new(from), Path::new(to))?;
            }
            Ok(UndoOp::BatchRename {
                pairs: pairs.clone(),
            })
        }
        UndoOp::Copy { pairs } => {
            for (src, target) in pairs {
                if !path_exists(Path::new(target)) {
                    copy_any_simple(Path::new(src), Path::new(target))?;
                }
            }
            Ok(UndoOp::Copy {
                pairs: pairs.clone(),
            })
        }
        UndoOp::Move { pairs } => {
            for (from, to) in pairs {
                move_path(Path::new(from), Path::new(to))?;
            }
            Ok(UndoOp::Move {
                pairs: pairs.clone(),
            })
        }
        UndoOp::Trash { originals } => {
            let mut journal = state.journal.lock().unwrap();
            let done = trash::do_trash(originals, &mut journal, &state.data_dir);
            Ok(UndoOp::Trash {
                originals: done.into_iter().map(|e| e.original_path).collect(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_records_and_clears_redo() {
        let mut h = History::default();
        h.record(UndoOp::CreateDir { path: "/tmp/a".into() });
        h.redo.push(UndoOp::CreateDir { path: "/tmp/b".into() });
        h.record(UndoOp::CreateDir { path: "/tmp/c".into() });
        assert_eq!(h.undo.len(), 2);
        assert!(h.redo.is_empty());
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HistoryLogResult {
    pub entries: Vec<HistoryEntry>,
    pub status: HistoryStatus,
}

pub fn list(state: &AppState) -> HistoryLogResult {
    let h = state.history.lock().unwrap();
    let mut entries = h.log.clone();
    entries.reverse();
    HistoryLogResult {
        entries,
        status: HistoryStatus {
            can_undo: !h.undo.is_empty(),
            can_redo: !h.redo.is_empty(),
        },
    }
}
