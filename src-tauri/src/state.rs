use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::sync::Mutex;
use std::collections::HashMap;
use std::path::PathBuf;

use crate::history::History;
use crate::index::IndexState;
use crate::trash::TrashEntry;

pub struct ClipState {
    pub paths: Vec<String>,
    pub cut: bool,
}

pub struct AppState {
    pub data_dir: PathBuf,
    pub journal: Mutex<Vec<TrashEntry>>,
    pub history: Arc<Mutex<History>>,
    pub tasks: Arc<Mutex<HashMap<String, Arc<std::sync::atomic::AtomicU8>>>>,
    pub searches: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    pub watcher: Mutex<Option<notify::RecommendedWatcher>>,
    pub watched_paths: Arc<Mutex<HashMap<PathBuf, String>>>,
    pub clipboard: Mutex<ClipState>,
    pub quicklook: Mutex<Option<std::process::Child>>,
    pub quicklook_path: Mutex<Option<String>>,
    pub state_file_lock: Mutex<()>,
    pub settings_lock: Mutex<()>,
    pub compare_cancel: Mutex<Option<Arc<AtomicBool>>>,
    pub disk_cancel: Mutex<Option<Arc<AtomicBool>>>,
    pub folder_size_cancel: Mutex<Option<Arc<AtomicBool>>>,
    pub disk_children_cancel: Mutex<Option<Arc<AtomicBool>>>,
    pub index: Arc<IndexState>,
    pub open_paths: Mutex<Vec<String>>,
    pub cleaner_cancel: Mutex<Option<Arc<AtomicBool>>>,
}

impl AppState {
    pub fn new() -> Self {
        let data_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("win-file-manager");
        let _ = std::fs::create_dir_all(&data_dir);
        let journal = crate::trash::load_journal(&data_dir);
        Self {
            data_dir,
            journal: Mutex::new(journal),
            history: Arc::new(Mutex::new(History::default())),
            tasks: Arc::new(Mutex::new(HashMap::new())),
            searches: Arc::new(Mutex::new(HashMap::new())),
            watcher: Mutex::new(None),
            watched_paths: Arc::new(Mutex::new(HashMap::new())),
            clipboard: Mutex::new(ClipState {
                paths: Vec::new(),
                cut: false,
            }),
            quicklook: Mutex::new(None),
            quicklook_path: Mutex::new(None),
            state_file_lock: Mutex::new(()),
            settings_lock: Mutex::new(()),
            compare_cancel: Mutex::new(None),
            disk_cancel: Mutex::new(None),
            folder_size_cancel: Mutex::new(None),
            disk_children_cancel: Mutex::new(None),
            index: Arc::new(IndexState::new(
                dirs::data_local_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("win-file-manager"),
            )),
            open_paths: Mutex::new(Vec::new()),
            cleaner_cancel: Mutex::new(None),
        }
    }
}