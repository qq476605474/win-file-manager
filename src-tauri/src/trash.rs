use crate::fs_util::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TrashEntry {
    pub id: String,
    pub name: String,
    pub trashed_path: String,
    pub original_path: String,
    pub size: u64,
    pub is_dir: bool,
    pub deleted_at: i64,
}

pub fn journal_path(data_dir: &Path) -> PathBuf {
    data_dir.join("trash-journal.json")
}

pub fn load_journal(data_dir: &Path) -> Vec<TrashEntry> {
    fs::read_to_string(journal_path(data_dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_journal(data_dir: &Path, journal: &[TrashEntry]) {
    if let Ok(s) = serde_json::to_string_pretty(journal) {
        let _ = fs::write(journal_path(data_dir), s);
    }
}

pub fn do_trash(paths: &[String], journal: &mut Vec<TrashEntry>, data_dir: &Path) -> Vec<TrashEntry> {
    let trash_dir = crate::platform::trash_dir();
    let _ = fs::create_dir_all(&trash_dir);
    let mut done = Vec::new();
    for p in paths {
        let src = Path::new(p);
        let md = match fs::symlink_metadata(src) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let is_dir = md.is_dir();
        // 文件夹不做递归统计，避免删除大目录时卡顿
        let size = if is_dir { 0 } else { md.len() };
        let name = src
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "未命名".to_string());
        let target = unique_path(&trash_dir.join(&name));
        if move_path(src, &target).is_err() {
            continue;
        }
        let id = format!("{}-{}", now_millis(), done.len() + journal.len() + 1);
        let entry = TrashEntry {
            id,
            name: name.clone(),
            trashed_path: target.to_string_lossy().to_string(),
            original_path: normalize_display_path(src),
            size,
            is_dir,
            deleted_at: now_millis(),
        };
        journal.push(entry.clone());
        done.push(entry);
    }
    save_journal(data_dir, journal);
    done
}

pub fn restore_entries(ids: &[String], journal: &mut Vec<TrashEntry>, data_dir: &Path) -> Vec<String> {
    let mut restored = Vec::new();
    for id in ids {
        let pos = journal.iter().position(|e| &e.id == id);
        let Some(idx) = pos else { continue };
        let e = journal[idx].clone();
        let trashed = Path::new(&e.trashed_path);
        if !path_exists(trashed) {
            journal.remove(idx);
            continue;
        }
        let original = PathBuf::from(&e.original_path);
        if let Some(parent) = original.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let target = if path_exists(&original) {
            unique_path(&original)
        } else {
            original
        };
        if move_path(trashed, &target).is_ok() {
            restored.push(normalize_display_path(&target));
            journal.remove(idx);
        }
    }
    save_journal(data_dir, journal);
    restored
}

pub fn purge_entries(ids: &[String], journal: &mut Vec<TrashEntry>, data_dir: &Path) {
    journal.retain(|e| {
        if ids.contains(&e.id) {
            let _ = remove_any(Path::new(&e.trashed_path));
            false
        } else {
            true
        }
    });
    save_journal(data_dir, journal);
}

pub fn purge_older_than(journal: &mut Vec<TrashEntry>, data_dir: &Path, days: u64) -> usize {
    let cutoff = now_millis() - (days as i64) * 86_400_000;
    let mut removed = 0usize;
    journal.retain(|e| {
        if e.deleted_at > 0 && e.deleted_at < cutoff {
            let _ = remove_any(Path::new(&e.trashed_path));
            removed += 1;
            false
        } else {
            true
        }
    });
    if removed > 0 {
        save_journal(data_dir, journal);
    }
    removed
}

pub fn empty(journal: &mut Vec<TrashEntry>, data_dir: &Path) {
    for e in journal.iter() {
        let _ = remove_any(Path::new(&e.trashed_path));
    }
    journal.clear();
    save_journal(data_dir, journal);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn purge_older_than_removes_expired_entries() {
        let dir = std::env::temp_dir().join(format!("fm-trash-old-{}", now_millis()));
        fs::create_dir_all(&dir).unwrap();
        let old_file = dir.join("old.txt");
        let new_file = dir.join("new.txt");
        fs::write(&old_file, "old").unwrap();
        fs::write(&new_file, "new").unwrap();
        let mut journal = vec![
            TrashEntry {
                id: "old".into(),
                name: "old.txt".into(),
                trashed_path: old_file.to_string_lossy().to_string(),
                original_path: "/tmp/old.txt".into(),
                size: 3,
                is_dir: false,
                deleted_at: now_millis() - 31 * 86_400_000,
            },
            TrashEntry {
                id: "new".into(),
                name: "new.txt".into(),
                trashed_path: new_file.to_string_lossy().to_string(),
                original_path: "/tmp/new.txt".into(),
                size: 3,
                is_dir: false,
                deleted_at: now_millis(),
            },
        ];
        let removed = purge_older_than(&mut journal, &dir, 30);
        assert_eq!(removed, 1);
        assert_eq!(journal.len(), 1);
        assert!(!old_file.exists());
        assert!(new_file.exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn trash_journal_roundtrip() {
        let dir = std::env::temp_dir().join(format!("fm-trash-test-{}", now_millis()));
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("hello.txt");
        fs::write(&src, "hello").unwrap();
        let data = dir.join("data");
        fs::create_dir_all(&data).unwrap();
        let mut journal: Vec<TrashEntry> = Vec::new();
        // 直接调用 move_path 模拟，不依赖平台 Trash
        let trashed = dir.join("trashed.txt");
        move_path(&src, &trashed).unwrap();
        journal.push(TrashEntry {
            id: "t1".into(),
            name: "hello.txt".into(),
            trashed_path: trashed.to_string_lossy().to_string(),
            original_path: src.to_string_lossy().to_string(),
            size: 5,
            is_dir: false,
            deleted_at: now_millis(),
        });
        save_journal(&data, &journal);
        let loaded = load_journal(&data);
        assert_eq!(loaded.len(), 1);
        let restored = restore_entries(&["t1".to_string()], &mut journal, &data);
        assert_eq!(restored.len(), 1);
        assert!(src.exists());
        assert!(journal.is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }
}