use crate::fs_util::{entry_from_path, now_millis, resolve_input, AppError};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};
use walkdir::WalkDir;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub name: String,
    pub path: String,
    pub parent: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: i64,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SearchResultPayload {
    pub search_id: String,
    pub entries: Vec<SearchHit>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SearchDonePayload {
    pub search_id: String,
    pub total: usize,
    pub cancelled: bool,
}

pub fn start(
    app: AppHandle,
    searches: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    root: String,
    query: String,
) -> Result<String, AppError> {
    let root_path = resolve_input(&root);
    if !root_path.is_dir() {
        return Err(AppError::new("NOT_A_DIRECTORY", "不是文件夹"));
    }
    let id = format!("s{}", now_millis());
    let cancel = Arc::new(AtomicBool::new(false));
    searches.lock().unwrap().insert(id.clone(), cancel.clone());
    let search_id = id.clone();

    std::thread::spawn(move || {
        let q = query.to_lowercase();
        let mut total = 0usize;
        let mut batch: Vec<SearchHit> = Vec::new();
        let mut cancelled = false;

        for entry in WalkDir::new(&root_path)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| {
                if e.depth() == 0 {
                    return true;
                }
                !e.file_name().to_string_lossy().starts_with('.')
            })
        {
            if cancel.load(Ordering::SeqCst) {
                cancelled = true;
                break;
            }
            let Ok(entry) = entry else { continue };
            if entry.depth() == 0 {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.to_lowercase().contains(&q) {
                continue;
            }
            if let Ok(en) = entry_from_path(entry.path()) {
                let parent = entry
                    .path()
                    .parent()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_default();
                batch.push(SearchHit {
                    name: en.name,
                    path: en.path,
                    parent,
                    is_dir: en.is_dir,
                    size: en.size,
                    modified: en.modified,
                });
                total += 1;
                if batch.len() >= 80 {
                    let _ = app.emit(
                        "search-result",
                        SearchResultPayload {
                            search_id: search_id.clone(),
                            entries: std::mem::take(&mut batch),
                        },
                    );
                }
            }
        }
        if !batch.is_empty() {
            let _ = app.emit(
                "search-result",
                SearchResultPayload {
                    search_id: search_id.clone(),
                    entries: batch,
                },
            );
        }
        let _ = app.emit(
            "search-done",
            SearchDonePayload {
                search_id: search_id.clone(),
                total,
                cancelled,
            },
        );
        searches.lock().unwrap().remove(&search_id);
    });

    Ok(id)
}

pub fn cancel(searches: &Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>, search_id: &str) {
    if let Some(flag) = searches.lock().unwrap().get(search_id) {
        flag.store(true, Ordering::SeqCst);
    }
}