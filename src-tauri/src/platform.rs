use std::path::PathBuf;

use crate::fs_util::{AppError, Place, Volume};

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use crate::state::AppState;
    use std::process::{Command, Stdio};

    pub fn trash_dir() -> PathBuf {
        crate::fs_util::home_dir().join(".Trash")
    }

    pub fn list_volumes() -> Vec<Volume> {
        use sysinfo::Disks;
        let disks = Disks::new_with_refreshed_list();
        let mut seen = std::collections::HashSet::new();
        let mut out: Vec<Volume> = Vec::new();
        for d in disks.list() {
            let mp = d.mount_point().to_string_lossy().to_string();
            let keep = mp == "/" || mp.starts_with("/Volumes/");
            if !keep || !seen.insert(mp.clone()) {
                continue;
            }
            let name = if mp == "/" {
                let n = d.name().to_string_lossy().to_string();
                if n.is_empty() || n.contains("Data") {
                    "Macintosh HD".to_string()
                } else {
                    n
                }
            } else {
                PathBuf::from(&mp)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| mp.clone())
            };
            let ejectable = mp != "/" && mp.starts_with("/Volumes/");
            out.push(Volume {
                name,
                path: mp,
                total: d.total_space(),
                available: d.available_space(),
                removable: d.is_removable(),
                ejectable,
            });
        }
        if !seen.contains("/") {
            out.insert(
                0,
                Volume {
                    name: "Macintosh HD".to_string(),
                    path: "/".to_string(),
                    total: 0,
                    available: 0,
                    removable: false,
                    ejectable: false,
                },
            );
        }
        out.sort_by(|a, b| {
            let ar = a.path == "/";
            let br = b.path == "/";
            br.cmp(&ar).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        out
    }

    pub fn places() -> Vec<Place> {
        let home = crate::fs_util::home_dir();
        let mut v = vec![
            Place { name: "主目录".into(), path: home.to_string_lossy().to_string(), icon: "home".into() },
            Place { name: "桌面".into(), path: home.join("Desktop").to_string_lossy().to_string(), icon: "desktop".into() },
            Place { name: "文稿".into(), path: home.join("Documents").to_string_lossy().to_string(), icon: "documents".into() },
            Place { name: "下载".into(), path: home.join("Downloads").to_string_lossy().to_string(), icon: "downloads".into() },
            Place { name: "图片".into(), path: home.join("Pictures").to_string_lossy().to_string(), icon: "image".into() },
            Place { name: "视频".into(), path: home.join("Movies").to_string_lossy().to_string(), icon: "video".into() },
            Place { name: "音乐".into(), path: home.join("Music").to_string_lossy().to_string(), icon: "audio".into() },
            Place { name: "应用程序".into(), path: "/Applications".into(), icon: "applications".into() },
        ];
        // 云盘位置：iCloud 云盘、macOS「云存储」目录及其他常见网盘同步目录
        let icloud = home.join("Library/Mobile Documents/com~apple~CloudDocs");
        if icloud.is_dir() {
            v.push(Place {
                name: "iCloud 云盘".into(),
                path: icloud.to_string_lossy().to_string(),
                icon: "cloud".into(),
            });
        }
        let cloud_storage = home.join("Library/CloudStorage");
        if let Ok(rd) = std::fs::read_dir(&cloud_storage) {
            let mut dirs: Vec<(String, PathBuf)> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .filter_map(|p| {
                    let name = p.file_name()?.to_string_lossy().to_string();
                    Some((name, p))
                })
                .collect();
            dirs.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
            for (raw, path) in dirs {
                let label = if let Some(rest) = raw.strip_prefix("OneDrive-") {
                    format!("OneDrive · {}", rest)
                } else if let Some(rest) = raw.strip_prefix("GoogleDrive-") {
                    format!("Google Drive · {}", rest)
                } else if raw.starts_with("iCloud-") || raw.starts_with("iCloud~") {
                    continue;
                } else {
                    raw
                };
                v.push(Place {
                    name: label,
                    path: path.to_string_lossy().to_string(),
                    icon: "cloud".into(),
                });
            }
        }
        for dir in ["Dropbox", "OneDrive", "Google Drive"] {
            let p = home.join(dir);
            if p.is_dir() && !v.iter().any(|x| x.path == p.to_string_lossy()) {
                v.push(Place {
                    name: dir.to_string(),
                    path: p.to_string_lossy().to_string(),
                    icon: "cloud".into(),
                });
            }
        }
        // 网络位置（/Volumes 下的 SMB/AFP/NFS 等挂载也会显示在磁盘区域）
        v.push(Place { name: "网络位置".into(), path: "/Volumes".into(), icon: "network".into() });
        v.push(Place { name: "共享".into(), path: "shared://".into(), icon: "share".into() });
        v.push(Place { name: "回收站".into(), path: "trash://".into(), icon: "trash".into() });
        v
    }

    pub fn list_shared_dirs() -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        if let Ok(output) = Command::new("/usr/sbin/sharing").arg("-l").output() {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout).to_string();
                let mut cur_name: Option<String> = None;
                for line in text.lines() {
                    let t = line.trim();
                    if let Some(v) = t.strip_prefix("name:") {
                        cur_name = Some(v.trim().trim_matches('"').to_string());
                    } else if let Some(v) = t.strip_prefix("path:") {
                        let path = v.trim().to_string();
                        if !path.is_empty() {
                            let name = cur_name
                                .take()
                                .unwrap_or_else(|| {
                                    PathBuf::from(&path)
                                        .file_name()
                                        .map(|n| n.to_string_lossy().to_string())
                                        .unwrap_or_else(|| path.clone())
                                });
                            if !out.iter().any(|(_, p)| p == &path) {
                                out.push((name, path));
                            }
                        }
                    }
                }
            }
        }
        if out.is_empty() {
            let shared = PathBuf::from("/Users/Shared");
            if shared.is_dir() {
                out.push(("公共文件夹".to_string(), shared.to_string_lossy().to_string()));
            }
        }
        out
    }

    pub fn open_path(path: &str) -> Result<(), AppError> {
        Command::new("open")
            .arg(path)
            .status()
            .map(|_| ())
            .map_err(|e| AppError::new("IO_ERROR", format!("无法打开 {}: {}", path, e)))
    }

    pub fn reveal(path: &str) -> Result<(), AppError> {
        Command::new("open")
            .arg("-R")
            .arg(path)
            .status()
            .map(|_| ())
            .map_err(|e| AppError::new("IO_ERROR", format!("无法在 Finder 中显示: {}", e)))
    }

    pub fn open_url(url: &str) -> Result<(), AppError> {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(AppError::new("INVALID_ARGS", "不支持的链接协议"));
        }
        Command::new("open")
            .arg(url)
            .status()
            .map(|_| ())
            .map_err(|e| AppError::new("IO_ERROR", format!("无法打开链接: {}", e)))
    }

    pub fn open_terminal(path: &str) -> Result<(), AppError> {
        Command::new("open")
            .arg("-a")
            .arg("Terminal")
            .arg(path)
            .status()
            .map(|_| ())
            .map_err(|e| AppError::new("IO_ERROR", format!("无法打开终端: {}", e)))
    }

    pub fn open_with(path: &str, app_path: &str) -> Result<(), AppError> {
        Command::new("open")
            .arg("-a")
            .arg(app_path)
            .arg(path)
            .status()
            .map(|_| ())
            .map_err(|e| AppError::new("IO_ERROR", format!("无法用指定应用打开: {}", e)))
    }

    pub fn list_apps() -> Vec<(String, String)> {
        let mut out = Vec::new();
        let dirs = vec![
            PathBuf::from("/Applications"),
            crate::fs_util::home_dir().join("Applications"),
            PathBuf::from("/Applications/Utilities"),
            PathBuf::from("/System/Applications"),
            PathBuf::from("/System/Applications/Utilities"),
            PathBuf::from("/System/Library/CoreServices/Applications"),
        ];
        for dir in dirs {
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for item in rd.flatten() {
                    let p = item.path();
                    if p.extension().map(|e| e == "app").unwrap_or(false) {
                        let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                        out.push((name, p.to_string_lossy().to_string()));
                    }
                }
            }
        }
        out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        out.dedup_by(|a, b| a.0 == b.0);
        out
    }

    pub fn quick_look_toggle(state: &AppState, path: &str) -> Result<bool, AppError> {
        let mut guard = state.quicklook.lock().unwrap();
        let mut pguard = state.quicklook_path.lock().unwrap();
        if let Some(mut child) = guard.take() {
            let same = pguard.as_deref() == Some(path);
            let _ = child.kill();
            let _ = child.wait();
            *pguard = None;
            if same {
                return Ok(false);
            }
        }
        let child = Command::new("qlmanage")
            .arg("-p")
            .arg(path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| AppError::new("IO_ERROR", format!("无法启动快速预览: {}", e)))?;
        *guard = Some(child);
        *pguard = Some(path.to_string());
        Ok(true)
    }

    pub fn close_quick_look(state: &AppState) {
        if let Some(mut child) = state.quicklook.lock().unwrap().take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        *state.quicklook_path.lock().unwrap() = None;
    }

    pub fn clipboard_set_files(paths: &[String]) -> Result<(), AppError> {
        use objc2::rc::Retained;
        use objc2::runtime::ProtocolObject;
        use objc2_app_kit::{
            NSPasteboard, NSPasteboardItem, NSPasteboardTypeFileURL, NSPasteboardWriting,
        };
        use objc2_foundation::{NSArray, NSString, NSURL};

        let pb = NSPasteboard::generalPasteboard();
        pb.clearContents();
        let mut proto_items: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = Vec::new();
        for p in paths {
            let ns_path = NSString::from_str(p);
            let ns_url = NSURL::fileURLWithPath(&ns_path);
            let Some(abs) = ns_url.absoluteString() else {
                continue;
            };
            let item = NSPasteboardItem::new();
            if item.setString_forType(&abs, unsafe { NSPasteboardTypeFileURL }) {
                proto_items.push(ProtocolObject::from_retained(item));
            }
        }
        if proto_items.is_empty() {
            return Err(AppError::new("IO_ERROR", "写入剪贴板失败"));
        }
        let arr = NSArray::from_retained_slice(&proto_items);
        if pb.writeObjects(&arr) {
            Ok(())
        } else {
            Err(AppError::new("IO_ERROR", "写入剪贴板失败"))
        }
    }

    pub fn clipboard_get_files() -> Result<Vec<String>, AppError> {
        use objc2_app_kit::{NSPasteboard, NSPasteboardTypeFileURL};
        use objc2_foundation::NSURL;

        let pb = NSPasteboard::generalPasteboard();
        let mut out = Vec::new();
        if let Some(items) = pb.pasteboardItems() {
            for i in 0..items.count() {
                let item = items.objectAtIndex(i);
                if let Some(s) = item.stringForType(unsafe { NSPasteboardTypeFileURL }) {
                    if let Some(url) = NSURL::URLWithString(&s) {
                        if let Some(path) = url.path() {
                            out.push(path.to_string());
                        }
                    }
                }
            }
        }
        // 去重并保持顺序
        let mut seen = std::collections::HashSet::new();
        out.retain(|p| seen.insert(p.clone()));
        Ok(out)
    }

    pub fn clear_clipboard() {
        let script = r#"ObjC.import("AppKit"); var pb=$.NSPasteboard.generalPasteboard; pb.clearContents;"#;
        let _ = Command::new("osascript")
            .arg("-l")
            .arg("JavaScript")
            .arg("-e")
            .arg(script)
            .status();
    }

    pub fn register_global_hotkey(app: tauri::AppHandle) {
        use std::ffi::c_void;
        use std::sync::OnceLock;
        use tauri::Manager;
        static APP: OnceLock<tauri::AppHandle> = OnceLock::new();
        let _ = APP.set(app);
        #[repr(C)]
        struct EventTypeSpec {
            event_class: u32,
            event_kind: u32,
        }
        #[repr(C)]
        struct EventHotKeyID {
            signature: u32,
            id: u32,
        }
        type EventHandler = extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;
        #[link(name = "Carbon", kind = "framework")]
        unsafe extern "C" {
            fn RegisterEventHotKey(
                hot_key_code: u32,
                modifiers: u32,
                hot_key_id: EventHotKeyID,
                target: *mut c_void,
                options: u32,
                out_ref: *mut *mut c_void,
            ) -> i32;
            fn InstallEventHandler(
                target: *mut c_void,
                handler: EventHandler,
                num_types: usize,
                types: *const EventTypeSpec,
                user_data: *mut c_void,
                out_ref: *mut *mut c_void,
            ) -> i32;
            fn GetApplicationEventTarget() -> *mut c_void;
        }
        extern "C" fn handler(_call: *mut c_void, _event: *mut c_void, _user: *mut c_void) -> i32 {
            if let Some(app) = APP.get() {
                if let Some(w) = app.get_webview_window("main") {
                    let visible = w.is_visible().unwrap_or(false);
                    let focused = w.is_focused().unwrap_or(false);
                    if visible && focused {
                        let _ = w.hide();
                    } else {
                        let _ = w.show();
                        let _ = w.unminimize();
                        let _ = w.set_focus();
                    }
                }
            }
            0
        }
        unsafe {
            let spec = EventTypeSpec {
                event_class: 0x6b65_7962,
                event_kind: 5,
            };
            let mut handler_ref: *mut c_void = std::ptr::null_mut();
            InstallEventHandler(
                GetApplicationEventTarget(),
                handler,
                1,
                &spec,
                std::ptr::null_mut(),
                &mut handler_ref,
            );
            let mut hotkey_ref: *mut c_void = std::ptr::null_mut();
            RegisterEventHotKey(
                3,
                0x0100 | 0x0200,
                EventHotKeyID {
                    signature: 0x464d_4752,
                    id: 1,
                },
                GetApplicationEventTarget(),
                0,
                &mut hotkey_ref,
            );
        }
    }

    pub fn start_drag(window: &tauri::WebviewWindow, paths: Vec<String>) -> Result<(), AppError> {
        use objc2::rc::Retained;
        use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
        use objc2::{define_class, msg_send, AllocAnyThread, MainThreadMarker, MainThreadOnly};
        use objc2_app_kit::{
            NSDraggingContext, NSDraggingItem, NSDraggingSession, NSDraggingSource, NSDragOperation,
            NSEvent, NSEventModifierFlags, NSEventType, NSImage, NSPasteboardWriting, NSView,
            NSWindow,
        };
        use objc2_foundation::{NSArray, NSRect, NSSize, NSString, NSURL};

        if paths.is_empty() {
            return Err(AppError::new("INVALID_ARGS", "没有可拖拽的项目"));
        }
        if !window.ns_view().is_ok() {
            return Err(AppError::new("IO_ERROR", "无法获取窗口视图"));
        }

        struct DragSourceIvars;
        define_class!(
            #[unsafe(super(NSObject))]
            #[thread_kind = MainThreadOnly]
            #[ivars = DragSourceIvars]
            struct DragSource;

            unsafe impl NSObjectProtocol for DragSource {}

            unsafe impl NSDraggingSource for DragSource {
                #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
                fn dragging_session_source_operation_mask(
                    &self,
                    _session: &NSDraggingSession,
                    _context: NSDraggingContext,
                ) -> NSDragOperation {
                    let _ = _context;
                    NSDragOperation::Copy
                }
            }
        );

        impl DragSource {
            fn new(mtm: MainThreadMarker) -> Retained<Self> {
                let this = Self::alloc(mtm).set_ivars(DragSourceIvars);
                unsafe { msg_send![super(this), init] }
            }
        }

        let mtm = MainThreadMarker::new()
            .ok_or_else(|| AppError::new("IO_ERROR", "拖拽需要在主线程执行"))?;
        let view_ptr = window
            .ns_view()
            .map_err(|e| AppError::new("IO_ERROR", e.to_string()))? as *mut NSView;
        let win_ptr = window
            .ns_window()
            .map_err(|e| AppError::new("IO_ERROR", e.to_string()))? as *mut NSWindow;
        let ns_view: &NSView = unsafe { &*view_ptr };
        let ns_window: &NSWindow = unsafe { &*win_ptr };
        let mouse_screen = NSEvent::mouseLocation();
        let location = ns_window.convertPointFromScreen(mouse_screen);
        let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
            NSEventType::LeftMouseDragged,
            location,
            NSEventModifierFlags::empty(),
            0.0,
            ns_window.windowNumber(),
            None,
            0,
            1,
            1.0,
        )
        .ok_or_else(|| AppError::new("IO_ERROR", "无法创建拖拽事件"))?;

        // 使用应用图标作为拖拽预览图（找不到时退化为空白 32x32 图）
        let icon_path = NSString::from_str("/Applications/WinFile.app/Contents/Resources/icon.icns");
        let drag_image = NSImage::initWithContentsOfFile(NSImage::alloc(), &icon_path)
            .unwrap_or_else(|| NSImage::initWithSize(NSImage::alloc(), NSSize::new(32.0, 32.0)));
        let drag_image_obj: &AnyObject =
            unsafe { &*(Retained::as_ptr(&drag_image) as *const AnyObject) };

        let mut items: Vec<Retained<NSDraggingItem>> = Vec::new();
        for p in &paths {
            let ns_path = NSString::from_str(p);
            let url = NSURL::fileURLWithPath(&ns_path);
            let writer: &ProtocolObject<dyn NSPasteboardWriting> =
                ProtocolObject::from_ref(&*url);
            let item = NSDraggingItem::initWithPasteboardWriter(NSDraggingItem::alloc(), writer);
            unsafe {
                item.setDraggingFrame_contents(
                    NSRect::new(location, NSSize::new(32.0, 32.0)),
                    Some(drag_image_obj),
                );
            }
            items.push(item);
        }
        let arr = NSArray::from_retained_slice(&items);
        let source = DragSource::new(mtm);
        let source_proto: &ProtocolObject<dyn NSDraggingSource> =
            ProtocolObject::from_ref(&*source);
        let _session = ns_view.beginDraggingSessionWithItems_event_source(&arr, &event, source_proto);
        // 拖拽会话可能弱引用 source，保留到进程结束避免提前释放
        std::mem::forget(source);
        Ok(())
    }

    pub fn eject_volume(path: &str) -> Result<(), AppError> {
        if path == "/" {
            return Err(AppError::new("INVALID_ARGS", "无法推出系统磁盘"));
        }
        let output = Command::new("diskutil")
            .arg("eject")
            .arg(path)
            .output()
            .map_err(|e| AppError::new("IO_ERROR", format!("推出失败: {}", e)))?;
        if output.status.success() {
            Ok(())
        } else {
            let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
            Err(AppError::new(
                "EJECT_FAILED",
                if err.is_empty() {
                    "推出失败，可能仍有文件正在使用该磁盘".to_string()
                } else {
                    format!("推出失败: {}", err)
                },
            ))
        }
    }

    pub fn open_full_disk_access_settings() -> Result<(), AppError> {
        Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles")
            .status()
            .map(|_| ())
            .map_err(|e| AppError::new("IO_ERROR", format!("无法打开系统设置: {}", e)))
    }

    pub fn has_full_disk_access() -> bool {
        let home = crate::fs_util::home_dir();
        // 这些位置均由 macOS TCC 保护，未授权完全磁盘访问时会返回 EPERM。
        // 只要有一个可读即认为已授权；全部不存在时无法判断，按已授权处理避免误报。
        let candidates: Vec<PathBuf> = vec![
            home.join("Library/Mail"),
            home.join("Library/Safari"),
            home.join("Library/Messages"),
            home.join("Library/Cookies"),
            home.join("Library/Application Support/com.apple.TCC/TCC.db"),
            PathBuf::from("/Library/Application Support/com.apple.TCC/TCC.db"),
            home.join("Library/Safari/History.db"),
            home.join("Library/Group Containers/group.com.apple.notes"),
        ];
        let mut blocked_any = false;
        for probe in candidates {
            let md = match std::fs::metadata(&probe) {
                Ok(m) => m,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_) => {
                    blocked_any = true;
                    continue;
                }
            };
            let ok = if md.is_dir() {
                std::fs::read_dir(&probe).is_ok()
            } else {
                std::fs::File::open(&probe).is_ok()
            };
            if ok {
                return true;
            }
            blocked_any = true;
        }
        !blocked_any
    }
}

#[cfg(target_os = "windows")]
mod imp {
    use super::*;
    use crate::state::AppState;
    use std::process::{Command, Stdio};
    pub fn open_url(url: &str) -> Result<(), AppError> {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(AppError::new("INVALID_ARGS", "不支持的链接协议"));
        }
        Command::new("cmd").args(["/C", "start", "", url]).status().map(|_| ()).map_err(|e| AppError::new("IO_ERROR", e.to_string()))
    }


    pub fn trash_dir() -> PathBuf {
        PathBuf::from("C:\\$Recycle.Bin")
    }
    pub fn list_volumes() -> Vec<Volume> {
        use sysinfo::Disks;
        let disks = Disks::new_with_refreshed_list();
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for d in disks.list() {
            let mp = d.mount_point().to_string_lossy().to_string();
            if mp.is_empty() || !seen.insert(mp.clone()) {
                continue;
            }
            let name = if d.name().is_empty() { mp.clone() } else { d.name().to_string_lossy().to_string() };
            let removable = d.is_removable();
            out.push(Volume { name, path: mp, total: d.total_space(), available: d.available_space(), removable, ejectable: removable });
        }
        out
    }
    pub fn places() -> Vec<Place> {
        let mut v = Vec::new();
        if let Some(home) = dirs::home_dir() {
            v.push(Place { name: "主目录".into(), path: home.to_string_lossy().to_string(), icon: "home".into() });
            v.push(Place { name: "桌面".into(), path: home.join("Desktop").to_string_lossy().to_string(), icon: "desktop".into() });
            v.push(Place { name: "文档".into(), path: home.join("Documents").to_string_lossy().to_string(), icon: "documents".into() });
            v.push(Place { name: "下载".into(), path: home.join("Downloads").to_string_lossy().to_string(), icon: "downloads".into() });
            v.push(Place { name: "图片".into(), path: home.join("Pictures").to_string_lossy().to_string(), icon: "image".into() });
            v.push(Place { name: "视频".into(), path: home.join("Videos").to_string_lossy().to_string(), icon: "video".into() });
            v.push(Place { name: "音乐".into(), path: home.join("Music").to_string_lossy().to_string(), icon: "audio".into() });
        }
        v.push(Place { name: "回收站".into(), path: "trash://".into(), icon: "trash".into() });
        v
    }
    pub fn open_path(path: &str) -> Result<(), AppError> {
        Command::new("cmd").args(["/C", "start", "", path]).status().map(|_| ()).map_err(|e| AppError::new("IO_ERROR", e.to_string()))
    }
    pub fn reveal(path: &str) -> Result<(), AppError> {
        Command::new("explorer").arg(format!("/select,{}", path)).status().map(|_| ()).map_err(|e| AppError::new("IO_ERROR", e.to_string()))
    }
    pub fn open_terminal(path: &str) -> Result<(), AppError> {
        Command::new("cmd").args(["/C", "start", "cmd", "/K", "cd", "/d", path]).status().map(|_| ()).map_err(|e| AppError::new("IO_ERROR", e.to_string()))
    }
    pub fn open_with(path: &str, app_path: &str) -> Result<(), AppError> {
        Command::new(app_path).arg(path).status().map(|_| ()).map_err(|e| AppError::new("IO_ERROR", e.to_string()))
    }
    pub fn list_apps() -> Vec<(String, String)> {
        Vec::new()
    }
    pub fn quick_look_toggle(_state: &AppState, path: &str) -> Result<bool, AppError> {
        open_path(path)?;
        Ok(true)
    }
    pub fn close_quick_look(_state: &AppState) {}
    pub fn clipboard_set_files(_paths: &[String]) -> Result<(), AppError> {
        Ok(())
    }
    pub fn clipboard_get_files() -> Result<Vec<String>, AppError> {
        Ok(Vec::new())
    }
    pub fn clear_clipboard() {}
    pub fn register_global_hotkey(_app: tauri::AppHandle) {}

    pub fn start_drag(
        _window: &tauri::WebviewWindow,
        _paths: Vec<String>,
    ) -> Result<(), AppError> {
        Err(AppError::new("UNSUPPORTED", "当前平台暂不支持拖出到系统"))
    }

    pub fn list_shared_dirs() -> Vec<(String, String)> {
        Vec::new()
    }

    pub fn eject_volume(_path: &str) -> Result<(), AppError> {
        Err(AppError::new("UNSUPPORTED", "当前平台暂不支持推出磁盘"))
    }

    pub fn open_full_disk_access_settings() -> Result<(), AppError> {
        Ok(())
    }
    pub fn has_full_disk_access() -> bool {
        true
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod imp {
    use super::*;
    use crate::state::AppState;
    use std::process::{Command, Stdio};
    pub fn open_url(url: &str) -> Result<(), AppError> {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(AppError::new("INVALID_ARGS", "不支持的链接协议"));
        }
        Command::new("xdg-open").arg(url).status().map(|_| ()).map_err(|e| AppError::new("IO_ERROR", e.to_string()))
    }


    pub fn trash_dir() -> PathBuf {
        crate::fs_util::home_dir().join(".local/share/Trash/files")
    }
    pub fn list_volumes() -> Vec<Volume> {
        use sysinfo::Disks;
        let disks = Disks::new_with_refreshed_list();
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for d in disks.list() {
            let mp = d.mount_point().to_string_lossy().to_string();
            if mp.is_empty() || !seen.insert(mp.clone()) {
                continue;
            }
            let removable = d.is_removable();
            let ejectable = removable || mp.starts_with("/media/") || mp.starts_with("/run/media/");
            out.push(Volume {
                name: d.name().to_string_lossy().to_string(),
                path: mp,
                total: d.total_space(),
                available: d.available_space(),
                removable,
                ejectable,
            });
        }
        out
    }
    pub fn places() -> Vec<Place> {
        let home = crate::fs_util::home_dir();
        let mut v = vec![
            Place { name: "主目录".into(), path: home.to_string_lossy().to_string(), icon: "home".into() },
            Place { name: "桌面".into(), path: home.join("Desktop").to_string_lossy().to_string(), icon: "desktop".into() },
            Place { name: "文档".into(), path: home.join("Documents").to_string_lossy().to_string(), icon: "documents".into() },
            Place { name: "下载".into(), path: home.join("Downloads").to_string_lossy().to_string(), icon: "downloads".into() },
            Place { name: "图片".into(), path: home.join("Pictures").to_string_lossy().to_string(), icon: "image".into() },
            Place { name: "视频".into(), path: home.join("Videos").to_string_lossy().to_string(), icon: "video".into() },
            Place { name: "音乐".into(), path: home.join("Music").to_string_lossy().to_string(), icon: "audio".into() },
            Place { name: "回收站".into(), path: "trash://".into(), icon: "trash".into() },
        ];
        v
    }
    pub fn open_path(path: &str) -> Result<(), AppError> {
        Command::new("xdg-open").arg(path).status().map(|_| ()).map_err(|e| AppError::new("IO_ERROR", e.to_string()))
    }
    pub fn reveal(path: &str) -> Result<(), AppError> {
        let parent = std::path::Path::new(path).parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("/"));
        open_path(&parent.to_string_lossy())
    }
    pub fn open_terminal(path: &str) -> Result<(), AppError> {
        Command::new("x-terminal-emulator").arg(path).status().map(|_| ()).map_err(|e| AppError::new("IO_ERROR", e.to_string()))
    }
    pub fn open_with(path: &str, app_path: &str) -> Result<(), AppError> {
        Command::new(app_path).arg(path).status().map(|_| ()).map_err(|e| AppError::new("IO_ERROR", e.to_string()))
    }
    pub fn list_apps() -> Vec<(String, String)> {
        Vec::new()
    }
    pub fn quick_look_toggle(_state: &AppState, path: &str) -> Result<bool, AppError> {
        open_path(path)?;
        Ok(true)
    }
    pub fn close_quick_look(_state: &AppState) {}
    pub fn clipboard_set_files(_paths: &[String]) -> Result<(), AppError> {
        Ok(())
    }
    pub fn clipboard_get_files() -> Result<Vec<String>, AppError> {
        Ok(Vec::new())
    }
    pub fn clear_clipboard() {}
    pub fn register_global_hotkey(_app: tauri::AppHandle) {}

    pub fn start_drag(
        _window: &tauri::WebviewWindow,
        _paths: Vec<String>,
    ) -> Result<(), AppError> {
        Err(AppError::new("UNSUPPORTED", "当前平台暂不支持拖出到系统"))
    }

    pub fn list_shared_dirs() -> Vec<(String, String)> {
        Vec::new()
    }

    pub fn eject_volume(_path: &str) -> Result<(), AppError> {
        Err(AppError::new("UNSUPPORTED", "当前平台暂不支持推出磁盘"))
    }

    pub fn open_full_disk_access_settings() -> Result<(), AppError> {
        Ok(())
    }
    pub fn has_full_disk_access() -> bool {
        true
    }
}

pub use imp::*;

pub fn sidebar() -> crate::fs_util::SidebarData {
    crate::fs_util::SidebarData {
        places: places(),
        volumes: list_volumes(),
    }
}
#[cfg(all(test, target_os = "macos"))]
mod clipboard_tests {
    #[test]
    #[ignore]
    fn clipboard_multi_roundtrip() {
        let paths = vec![
            "/etc/hosts".to_string(),
            "/etc/passwd".to_string(),
            "/etc/group".to_string(),
            "/etc/shells".to_string(),
        ];
        crate::platform::clipboard_set_files(&paths).unwrap();
        let got = crate::platform::clipboard_get_files().unwrap();
        crate::platform::clear_clipboard();
        assert_eq!(got, paths);
    }
}
