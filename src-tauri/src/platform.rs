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

    pub fn clipboard_write_text(text: &str) -> Result<(), AppError> {
        use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
        use objc2_foundation::NSString;
        let pb = NSPasteboard::generalPasteboard();
        pb.clearContents();
        let ns = NSString::from_str(text);
        if pb.setString_forType(&ns, unsafe { NSPasteboardTypeString }) {
            Ok(())
        } else {
            Err(AppError::new("IO_ERROR", "写入剪贴板失败"))
        }
    }

    pub fn clipboard_read_text() -> Result<String, AppError> {
        use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
        let pb = NSPasteboard::generalPasteboard();
        Ok(pb
            .stringForType(unsafe { NSPasteboardTypeString })
            .map(|s| s.to_string())
            .unwrap_or_default())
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

    // ---- Finder 服务：在 WinFile 中打开 ----
    static SERVICE_APP: std::sync::OnceLock<tauri::AppHandle> = std::sync::OnceLock::new();
    static SERVICE_PATHS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

    pub fn register_finder_service(app: tauri::AppHandle) {
        use objc2::rc::Retained;
        use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
        use objc2::{define_class, msg_send, MainThreadMarker, MainThreadOnly};
        use objc2_app_kit::{NSApplication, NSPasteboard};
        use objc2_foundation::{NSArray, NSError, NSString};

        let _ = SERVICE_APP.set(app.clone());
        struct ServiceProviderIvars;
        define_class!(
            #[unsafe(super(NSObject))]
            #[thread_kind = MainThreadOnly]
            #[ivars = ServiceProviderIvars]
            struct ServiceProvider;

            unsafe impl NSObjectProtocol for ServiceProvider {}

            impl ServiceProvider {
                #[unsafe(method(openInWinFile:userData:error:))]
                fn open_in_winfile(
                    &self,
                    pboard: &NSPasteboard,
                    _user_data: &NSString,
                    _error: *mut *mut NSError,
                ) {
                    let pb_type = NSString::from_str("NSFilenamesPboardType");
                    let mut paths: Vec<String> = Vec::new();
                    if let Some(obj) = pboard.propertyListForType(&pb_type) {
                        let arr: &NSArray<NSString> =
                            unsafe { &*(Retained::as_ptr(&obj) as *const NSArray<NSString>) };
                        for s in arr.iter() {
                            paths.push(s.to_string());
                        }
                    }
                    if paths.is_empty() {
                        let url_type = unsafe { objc2_app_kit::NSPasteboardTypeFileURL };
                        if let Some(s) = pboard.stringForType(url_type) {
                            let raw = s.to_string();
                            if let Some(rest) = raw.strip_prefix("file://") {
                                if let Ok(decoded) = percent_decode(rest) {
                                    paths.push(decoded);
                                }
                            }
                        }
                    }
                    if paths.is_empty() {
                        return;
                    }
                    if let Ok(mut guard) = SERVICE_PATHS.lock() {
                        guard.extend(paths.clone());
                    }
                    if let Some(app) = SERVICE_APP.get() {
                        use tauri::{Emitter, Manager};
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                        let _ = app.emit("open-external-paths", paths);
                    }
                }
            }
        );

        impl ServiceProvider {
            fn new(mtm: MainThreadMarker) -> Retained<Self> {
                let this = Self::alloc(mtm).set_ivars(ServiceProviderIvars);
                unsafe { msg_send![super(this), init] }
            }
        }

        if let Some(mtm) = MainThreadMarker::new() {
            let provider = ServiceProvider::new(mtm);
            let app = NSApplication::sharedApplication(mtm);
            let any: &AnyObject = &provider;
            unsafe {
                app.setServicesProvider(Some(any));
            }
            std::mem::forget(provider);
        }
    }

    fn percent_decode(input: &str) -> Result<String, ()> {
        let bytes = input.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'%' && i + 2 < bytes.len() {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).map_err(|_| ())?;
                let v = u8::from_str_radix(hex, 16).map_err(|_| ())?;
                out.push(v);
                i += 3;
            } else {
                out.push(bytes[i]);
                i += 1;
            }
        }
        String::from_utf8(out).map_err(|_| ())
    }

    pub fn take_service_paths() -> Vec<String> {
        SERVICE_PATHS
            .lock()
            .map(|mut g| std::mem::take(&mut *g))
            .unwrap_or_default()
    }

    // ---- Dock 菜单 ----
    static DOCK_MENU_PTR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static DOCK_TARGET_PTR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static DOCK_APP: std::sync::OnceLock<tauri::AppHandle> = std::sync::OnceLock::new();

    extern "C" fn dock_menu_imp(_this: *mut std::ffi::c_void, _cmd: *mut std::ffi::c_void) -> *mut std::ffi::c_void {
        DOCK_MENU_PTR.load(std::sync::atomic::Ordering::SeqCst) as *mut std::ffi::c_void
    }

    pub fn register_dock_menu(app: tauri::AppHandle) {
        use objc2::rc::Retained;
        use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
        use objc2::{define_class, msg_send, MainThreadMarker, MainThreadOnly};
        use objc2_app_kit::{NSApplication, NSMenuItem};
        use objc2_foundation::NSString;

        let _ = DOCK_APP.set(app);

        struct DockTargetIvars;
        define_class!(
            #[unsafe(super(NSObject))]
            #[thread_kind = MainThreadOnly]
            #[ivars = DockTargetIvars]
            struct DockTarget;

            unsafe impl NSObjectProtocol for DockTarget {}

            impl DockTarget {
                #[unsafe(method(showMainWindow:))]
                fn show_main_window(&self, _sender: &NSMenuItem) {
                    if let Some(app) = DOCK_APP.get() {
                        use tauri::{Emitter, Manager};
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                        let _ = app.emit("menu-action", "app.show".to_string());
                    }
                }

                #[unsafe(method(newWindow:))]
                fn new_window(&self, _sender: &NSMenuItem) {
                    use tauri::Emitter;
                    if let Some(app) = DOCK_APP.get() {
                        let _ = app.emit("menu-action", "file.newWindow".to_string());
                        use tauri::Manager;
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                }

                #[unsafe(method(openRecent:))]
                fn open_recent(&self, sender: &NSMenuItem) {
                    use tauri::Emitter;
                    if let Some(app) = DOCK_APP.get() {
                        if let Some(obj) = sender.representedObject() {
                            let path: &NSString = unsafe {
                                &*(Retained::as_ptr(&obj) as *const NSString)
                            };
                            let _ = tauri::Emitter::emit(
                                app,
                                "menu-action",
                                format!("file.openRecent:{}", path.to_string()),
                            );
                            use tauri::Manager;
                            if let Some(w) = app.get_webview_window("main") {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                    }
                }
            }
        );

        impl DockTarget {
            fn new(mtm: MainThreadMarker) -> Retained<Self> {
                let this = Self::alloc(mtm).set_ivars(DockTargetIvars);
                unsafe { msg_send![super(this), init] }
            }
        }

        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        // 保存 target，避免菜单项弱引用失效
        if DOCK_TARGET_PTR.load(std::sync::atomic::Ordering::SeqCst) == 0 {
            let target = DockTarget::new(mtm);
            DOCK_TARGET_PTR.store(
                Retained::into_raw(target) as usize,
                std::sync::atomic::Ordering::SeqCst,
            );
        }
        let target_ptr = DOCK_TARGET_PTR.load(std::sync::atomic::Ordering::SeqCst) as *mut AnyObject;
        let target: &AnyObject = unsafe { &*target_ptr };

        let menu = objc2_app_kit::NSMenu::initWithTitle(
            objc2_app_kit::NSMenu::alloc(mtm),
            &NSString::from_str("WinFile"),
        );
        let show_item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str("显示主窗口"),
                Some(objc2::sel!(showMainWindow:)),
                &NSString::from_str(""),
            )
        };
        unsafe { show_item.setTarget(Some(target)) };
        menu.addItem(&show_item);
        let new_item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str("新建窗口"),
                Some(objc2::sel!(newWindow:)),
                &NSString::from_str(""),
            )
        };
        unsafe { new_item.setTarget(Some(target)) };
        menu.addItem(&new_item);

        let menu_ptr = Retained::into_raw(menu) as usize;
        let old = DOCK_MENU_PTR.swap(menu_ptr, std::sync::atomic::Ordering::SeqCst);
        if old != 0 {
            // 旧菜单可能仍被系统引用，先不释放
            let _ = old;
        }

        // 将 applicationDockMenu: 方法注入当前应用 delegate
        let nsapp = NSApplication::sharedApplication(mtm);
        if let Some(delegate) = nsapp.delegate() {
            let obj_ptr = Retained::as_ptr(&delegate) as *const std::ffi::c_void as *mut std::ffi::c_void;
            #[link(name = "objc")]
            unsafe extern "C" {
                fn object_getClass(obj: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
                fn class_addMethod(
                    cls: *mut std::ffi::c_void,
                    name: *const std::ffi::c_void,
                    imp: *const std::ffi::c_void,
                    types: *const std::ffi::c_char,
                ) -> u8;
                fn class_getInstanceMethod(
                    cls: *mut std::ffi::c_void,
                    name: *const std::ffi::c_void,
                ) -> *mut std::ffi::c_void;
                fn method_setImplementation(
                    method: *mut std::ffi::c_void,
                    imp: *const std::ffi::c_void,
                ) -> *const std::ffi::c_void;
            }
            unsafe {
                let cls = object_getClass(obj_ptr);
                let sel = objc2::sel!(applicationDockMenu:);
                let sel_ptr: *const std::ffi::c_void =
                    std::mem::transmute::<objc2::runtime::Sel, *const std::ffi::c_void>(sel);
                let types = b"@:@\0".as_ptr() as *const std::ffi::c_char;
                let imp = dock_menu_imp as *const std::ffi::c_void;
                if class_addMethod(cls, sel_ptr, imp, types) == 0 {
                    let existing = class_getInstanceMethod(cls, sel_ptr);
                    if !existing.is_null() {
                        method_setImplementation(existing, imp);
                    }
                }
            }
        }
    }

    pub fn update_dock_menu(app: &tauri::AppHandle, recent: &[String], language: &str) {
        use objc2::rc::Retained;
        use objc2::runtime::AnyObject;
        use objc2::{MainThreadMarker, MainThreadOnly};
        use objc2_app_kit::{NSMenu, NSMenuItem};
        use objc2_foundation::{NSString, NSURL};

        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let menu_ptr = DOCK_MENU_PTR.load(std::sync::atomic::Ordering::SeqCst) as *mut NSMenu;
        let target_ptr = DOCK_TARGET_PTR.load(std::sync::atomic::Ordering::SeqCst) as *mut AnyObject;
        if menu_ptr.is_null() || target_ptr.is_null() {
            return;
        }
        let menu: &NSMenu = unsafe { &*menu_ptr };
        let target: &AnyObject = unsafe { &*target_ptr };
        let t = crate::menu::Translator::new(language);
        menu.removeAllItems();
        let show_item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(&t.t("显示主窗口", "Show Main Window")),
                Some(objc2::sel!(showMainWindow:)),
                &NSString::from_str(""),
            )
        };
        unsafe { show_item.setTarget(Some(target)) };
        menu.addItem(&show_item);
        let new_item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(&t.t("新建窗口", "New Window")),
                Some(objc2::sel!(newWindow:)),
                &NSString::from_str(""),
            )
        };
        unsafe { new_item.setTarget(Some(target)) };
        menu.addItem(&new_item);
        let _ = app;
        if recent.is_empty() {
            return;
        }
        menu.addItem(&NSMenuItem::separatorItem(mtm));
        let header = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(&t.t("最近打开", "Recent")),
                None,
                &NSString::from_str(""),
            )
        };
        header.setEnabled(false);
        menu.addItem(&header);
        for path in recent.iter().take(8) {
            let name = std::path::Path::new(path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.clone());
            let item = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(mtm),
                    &NSString::from_str(&name),
                    Some(objc2::sel!(openRecent:)),
                    &NSString::from_str(""),
                )
            };
            unsafe {
                item.setTarget(Some(target));
                let url_obj = NSURL::fileURLWithPath(&NSString::from_str(path));
                let any: &AnyObject = &url_obj;
                let ns_path = NSString::from_str(path);
                let any_str: &AnyObject = &ns_path;
                let _ = any;
                item.setRepresentedObject(Some(any_str));
            }
            menu.addItem(&item);
        }
    }

    // ---- 分享菜单 ----
    fn sharing_items(paths: &[String]) -> objc2::rc::Retained<objc2_foundation::NSArray<objc2_foundation::NSURL>> {
        use objc2_foundation::{NSArray, NSString, NSURL};
        let urls: Vec<objc2::rc::Retained<NSURL>> = paths
            .iter()
            .filter(|p| !p.is_empty())
            .map(|p| NSURL::fileURLWithPath(&NSString::from_str(p)))
            .collect();
        NSArray::from_retained_slice(&urls)
    }

    pub fn list_share_services(paths: &[String]) -> Result<Vec<String>, AppError> {
        use objc2_app_kit::NSSharingService;
        if paths.is_empty() {
            return Ok(Vec::new());
        }
        let items = sharing_items(paths);
        let arr: &objc2_foundation::NSArray =
            unsafe { &*(objc2::rc::Retained::as_ptr(&items) as *const objc2_foundation::NSArray) };
        let services = unsafe { NSSharingService::sharingServicesForItems(arr) };
        let mut out = Vec::new();
        for svc in services.iter() {
            out.push(svc.title().to_string());
        }
        Ok(out)
    }

    pub fn share_with_service(paths: &[String], index: usize) -> Result<(), AppError> {
        use objc2_app_kit::NSSharingService;
        if paths.is_empty() {
            return Err(AppError::new("INVALID_ARGS", "没有可分享的项目"));
        }
        let items = sharing_items(paths);
        let arr: &objc2_foundation::NSArray =
            unsafe { &*(objc2::rc::Retained::as_ptr(&items) as *const objc2_foundation::NSArray) };
        let services = unsafe { NSSharingService::sharingServicesForItems(arr) };
        let Some(svc) = services.iter().nth(index) else {
            return Err(AppError::new("NOT_FOUND", "分享服务不可用"));
        };
        unsafe {
            svc.performWithItems(arr);
        }
        Ok(())
    }

    // ---- 设为默认打开方式 ----
    pub fn set_default_app(file: &str, app_path: &str) -> Result<(), AppError> {
        use objc2_app_kit::NSWorkspace;
        use objc2_foundation::{NSError, NSString, NSURL};
        use std::sync::mpsc;
        use std::time::Duration;
        let app_url = NSURL::fileURLWithPath(&NSString::from_str(app_path));
        let file_url = NSURL::fileURLWithPath(&NSString::from_str(file));
        let (tx, rx) = mpsc::channel::<Option<String>>();
        let tx = std::sync::Mutex::new(tx);
        let handler = block2::RcBlock::new(move |err: *mut NSError| {
            let msg = if err.is_null() {
                None
            } else {
                Some(unsafe { (*err).localizedDescription().to_string() })
            };
            if let Ok(guard) = tx.lock() {
                let _ = guard.send(msg);
            }
        });
        let ws = NSWorkspace::sharedWorkspace();
        ws.setDefaultApplicationAtURL_toOpenFileAtURL_completionHandler(
            &app_url,
            &file_url,
            Some(&handler),
        );
        match rx.recv_timeout(Duration::from_secs(6)) {
            Ok(None) => Ok(()),
            Ok(Some(msg)) => Err(AppError::new("IO_ERROR", format!("设置默认打开方式失败: {}", msg))),
            Err(_) => Ok(()),
        }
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
    use crate::win;

    pub fn open_url(url: &str) -> Result<(), AppError> {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(AppError::new("INVALID_ARGS", "不支持的链接协议"));
        }
        win::shell_open(url, None)
    }

    pub fn trash_dir() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(crate::fs_util::home_dir)
            .join("win-file-manager")
            .join("trash-files")
    }

    pub fn list_volumes() -> Vec<Volume> {
        use sysinfo::Disks;
        let disks = Disks::new_with_refreshed_list();
        let mut out: Vec<Volume> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for d in disks.list() {
            let raw = d.mount_point().to_string_lossy().to_string();
            if raw.is_empty() {
                continue;
            }
            let mp = if raw.ends_with('\\') || raw.ends_with('/') {
                raw.trim_end_matches(['\\', '/']).to_string() + "\\"
            } else {
                format!("{}\\", raw)
            };
            if !seen.insert(mp.to_lowercase()) {
                continue;
            }
            let drive = mp.trim_end_matches('\\').to_string();
            let label = d.name().to_string_lossy().trim().to_string();
            let name = if label.is_empty() || label.eq_ignore_ascii_case(&drive) {
                drive
            } else {
                format!("{} ({})", label, drive)
            };
            let removable = d.is_removable();
            out.push(Volume {
                name,
                path: mp,
                total: d.total_space(),
                available: d.available_space(),
                removable,
                ejectable: removable,
            });
        }
        out.sort_by(|a, b| a.path.to_lowercase().cmp(&b.path.to_lowercase()));
        out
    }

    pub fn places() -> Vec<Place> {
        let mut v = Vec::new();
        if let Some(home) = dirs::home_dir() {
            v.push(Place {
                name: "主目录".into(),
                path: home.to_string_lossy().to_string(),
                icon: "home".into(),
            });
            for (name, dir, icon) in [
                ("桌面", "Desktop", "desktop"),
                ("文档", "Documents", "documents"),
                ("下载", "Downloads", "downloads"),
                ("图片", "Pictures", "image"),
                ("视频", "Videos", "video"),
                ("音乐", "Music", "audio"),
            ] {
                let p = home.join(dir);
                if p.is_dir() {
                    v.push(Place {
                        name: name.into(),
                        path: p.to_string_lossy().to_string(),
                        icon: icon.into(),
                    });
                }
            }
        }
        v.push(Place {
            name: "回收站".into(),
            path: "trash://".into(),
            icon: "trash".into(),
        });
        v
    }

    pub fn open_path(path: &str) -> Result<(), AppError> {
        win::shell_open(path, None)
    }

    pub fn reveal(path: &str) -> Result<(), AppError> {
        win::reveal_in_explorer(path)
    }

    pub fn open_terminal(path: &str) -> Result<(), AppError> {
        win::open_terminal(path)
    }

    pub fn open_with(path: &str, app_path: &str) -> Result<(), AppError> {
        let params = format!("\"{}\"", path);
        win::shell_open(app_path, Some(&params))
    }

    pub fn list_apps() -> Vec<(String, String)> {
        win::list_start_menu_apps()
    }

    pub fn quick_look_toggle(_state: &AppState, path: &str) -> Result<bool, AppError> {
        open_path(path)?;
        Ok(true)
    }
    pub fn close_quick_look(_state: &AppState) {}

    pub fn clipboard_set_files(paths: &[String]) -> Result<(), AppError> {
        win::clipboard_set_files(paths)
    }
    pub fn clipboard_get_files() -> Result<Vec<String>, AppError> {
        win::clipboard_get_files()
    }
    pub fn clear_clipboard() {
        win::clear_clipboard();
    }
    pub fn clipboard_write_text(text: &str) -> Result<(), AppError> {
        win::clipboard_write_text(text)
    }
    pub fn clipboard_read_text() -> Result<String, AppError> {
        win::clipboard_read_text()
    }
    pub fn register_global_hotkey(_app: tauri::AppHandle) {}

    pub fn start_drag(
        window: &tauri::WebviewWindow,
        paths: Vec<String>,
    ) -> Result<(), AppError> {
        win::start_drag(window, paths)
    }

    pub fn list_shared_dirs() -> Vec<(String, String)> {
        Vec::new()
    }

    pub fn register_dock_menu(_app: tauri::AppHandle) {}
    pub fn update_dock_menu(_app: &tauri::AppHandle, _recent: &[String], _language: &str) {}
    pub fn register_finder_service(_app: tauri::AppHandle) {}
    pub fn take_service_paths() -> Vec<String> {
        Vec::new()
    }
    pub fn list_share_services(paths: &[String]) -> Result<Vec<String>, AppError> {
        if paths.is_empty() {
            return Ok(Vec::new());
        }
        Ok(vec!["系统分享面板".to_string()])
    }
    pub fn share_with_service(paths: &[String], index: usize) -> Result<(), AppError> {
        if index != 0 {
            return Err(AppError::new("NOT_FOUND", "分享服务不可用"));
        }
        win::share_files(paths.to_vec())
    }
    pub fn set_default_app(file: &str, _app_path: &str) -> Result<(), AppError> {
        win::open_with_dialog(file)
    }
    pub fn eject_volume(path: &str) -> Result<(), AppError> {
        win::eject_volume(path)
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
    fn is_pseudo_fs(fs: &str) -> bool {
        let fs = fs.to_ascii_lowercase();
        if fs.is_empty()
            || fs.starts_with("fuse.")
            || fs.starts_with("cgroup")
            || fs.starts_with("overlay")
        {
            return true;
        }
        matches!(
            fs.as_str(),
            "tmpfs"
                | "devtmpfs"
                | "proc"
                | "sysfs"
                | "devpts"
                | "pstore"
                | "efivarfs"
                | "securityfs"
                | "debugfs"
                | "tracefs"
                | "configfs"
                | "fusectl"
                | "mqueue"
                | "hugetlbfs"
                | "autofs"
                | "binfmt_misc"
                | "rpc_pipefs"
                | "nsfs"
                | "ramfs"
                | "squashfs"
                | "bpf"
                | "nfsd"
                | "selinuxfs"
        )
    }

    pub fn list_volumes() -> Vec<Volume> {
        use sysinfo::Disks;
        let disks = Disks::new_with_refreshed_list();
        let mut seen = std::collections::HashSet::new();
        let mut raw: Vec<(Volume, String)> = Vec::new();
        for d in disks.list() {
            let mp = d.mount_point().to_string_lossy().to_string();
            if mp.is_empty() {
                continue;
            }
            let fs_type = d.file_system().to_string_lossy().to_string();
            if is_pseudo_fs(&fs_type) {
                continue;
            }
            // 跳过系统内部挂载点，保留 /、/boot、/persistent、/media、/mnt 等真实卷
            let is_system_internal = mp.starts_with("/proc")
                || mp.starts_with("/sys")
                || mp.starts_with("/dev")
                || mp.starts_with("/snap")
                || mp.starts_with("/var/snap")
                || mp == "/boot"
                || mp.starts_with("/boot/")
                || (mp.starts_with("/run") && !mp.starts_with("/run/media"));
            if is_system_internal {
                continue;
            }
            if !seen.insert(mp.clone()) {
                continue;
            }
            let dev_name = d.name().to_string_lossy().to_string();
            let removable = d.is_removable();
            let ejectable = removable || mp.starts_with("/media/") || mp.starts_with("/run/media/");
            let label = PathBuf::from(&mp)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .filter(|n| !n.is_empty());
            let name = if mp == "/" {
                "/".to_string()
            } else if let Some(l) = label {
                l
            } else if !dev_name.is_empty() {
                dev_name.clone()
            } else {
                mp.clone()
            };
            raw.push((
                Volume {
                    name,
                    path: mp,
                    total: d.total_space(),
                    available: d.available_space(),
                    removable,
                    ejectable,
                },
                dev_name,
            ));
        }
        // 同一设备可能挂载在多个路径（例如 / 与 /home），合并为一项并优先保留根挂载点
        let mut collected: Vec<(Volume, String)> = Vec::new();
        for (v, dev) in raw {
            if !v.removable && dev.starts_with("/dev/") {
                if let Some(pos) = collected
                    .iter()
                    .position(|(k, d): &(Volume, String)| *d == dev && k.path != "/")
                {
                    if v.path == "/" {
                        collected[pos] = (v, dev);
                    }
                    continue;
                }
                if collected.iter().any(|(_, d)| *d == dev) {
                    continue;
                }
            }
            collected.push((v, dev));
        }
        let mut out: Vec<Volume> = collected.into_iter().map(|(v, _)| v).collect();
        out.sort_by(|a, b| {
            let ar = a.path == "/";
            let br = b.path == "/";
            br.cmp(&ar)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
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
    fn spawn_detached(mut cmd: Command) -> Result<(), AppError> {
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = cmd
            .spawn()
            .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
        // 启动的后台进程由独立线程回收，避免阻塞界面线程或产生僵尸进程
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        Ok(())
    }
    pub fn open_path(path: &str) -> Result<(), AppError> {
        let mut cmd = Command::new("xdg-open");
        cmd.arg(path);
        spawn_detached(cmd)
    }
    pub fn reveal(path: &str) -> Result<(), AppError> {
        let parent = std::path::Path::new(path).parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("/"));
        open_path(&parent.to_string_lossy())
    }
    pub fn open_terminal(path: &str) -> Result<(), AppError> {
        let mut cmd = Command::new("x-terminal-emulator");
        cmd.current_dir(path);
        spawn_detached(cmd)
    }
    fn split_exec_tokens(exec: &str) -> Vec<String> {
        let mut tokens = Vec::new();
        let mut cur = String::new();
        let mut chars = exec.chars().peekable();
        let mut in_single = false;
        let mut in_double = false;
        let mut token_started = false;
        while let Some(c) = chars.next() {
            if in_single {
                if c == '\'' {
                    in_single = false;
                } else {
                    cur.push(c);
                }
                continue;
            }
            if in_double {
                if c == '"' {
                    in_double = false;
                } else if c == '\\' {
                    if let Some(&n) = chars.peek() {
                        if matches!(n, '"' | '\\' | '$' | '`') {
                            chars.next();
                            cur.push(n);
                        } else {
                            cur.push(c);
                        }
                    }
                } else {
                    cur.push(c);
                }
                continue;
            }
            match c {
                ' ' | '\t' => {
                    if token_started {
                        tokens.push(std::mem::take(&mut cur));
                        token_started = false;
                    }
                }
                '\'' => {
                    in_single = true;
                    token_started = true;
                }
                '"' => {
                    in_double = true;
                    token_started = true;
                }
                '\\' => {
                    if let Some(n) = chars.next() {
                        cur.push(n);
                    }
                    token_started = true;
                }
                _ => {
                    cur.push(c);
                    token_started = true;
                }
            }
        }
        if token_started {
            tokens.push(cur);
        }
        tokens
    }

    fn build_open_command(exec: &str, path: &str) -> (String, Vec<String>) {
        let mut out: Vec<String> = Vec::new();
        let mut inserted = false;
        for token in split_exec_tokens(exec) {
            if matches!(token.as_str(), "%f" | "%F" | "%u" | "%U") {
                if !inserted {
                    out.push(path.to_string());
                    inserted = true;
                }
                continue;
            }
            if matches!(
                token.as_str(),
                "%i" | "%c" | "%k" | "%d" | "%D" | "%n" | "%N" | "%v" | "%m"
            ) {
                continue;
            }
            if token.contains("%f")
                || token.contains("%F")
                || token.contains("%u")
                || token.contains("%U")
            {
                let replaced = token
                    .replace("%f", path)
                    .replace("%F", path)
                    .replace("%u", path)
                    .replace("%U", path);
                out.push(replaced);
                inserted = true;
            } else {
                out.push(token);
            }
        }
        if !inserted {
            out.push(path.to_string());
        }
        if out.is_empty() {
            return (String::new(), Vec::new());
        }
        let prog = out.remove(0);
        (prog, out)
    }

    fn unescape_desktop(s: &str) -> String {
        let mut out = String::new();
        let mut it = s.chars();
        while let Some(c) = it.next() {
            if c == '\\' {
                match it.next() {
                    Some('s') => out.push(' '),
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('\\') => out.push('\\'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    fn parse_desktop_file(path: &std::path::Path, lang: &str) -> Option<(String, String)> {
        let content = std::fs::read_to_string(path).ok()?;
        let mut in_entry = false;
        let mut name: Option<String> = None;
        let mut name_lang: Option<String> = None;
        let mut name_prefix: Option<String> = None;
        let mut exec: Option<String> = None;
        let mut hidden = false;
        let mut no_display = false;
        let mut terminal = false;
        let mut app_type = String::new();
        let mut try_exec: Option<String> = None;
        let lang_prefix = lang.split(['_', '.', '-']).next().unwrap_or(lang);
        for raw in content.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') {
                in_entry = line == "[Desktop Entry]";
                continue;
            }
            if !in_entry {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = unescape_desktop(value.trim());
            match key {
                "Type" => app_type = value.clone(),
                "Name" => name = Some(value.clone()),
                "Exec" => exec = Some(value.clone()),
                "Hidden" => hidden = value.eq_ignore_ascii_case("true"),
                "NoDisplay" => no_display = value.eq_ignore_ascii_case("true"),
                "Terminal" => terminal = value.eq_ignore_ascii_case("true"),
                "TryExec" => try_exec = Some(value.clone()),
                _ => {}
            }
            if let Some(rest) = key.strip_prefix("Name[") {
                if let Some(code) = rest.strip_suffix(']') {
                    if !lang.is_empty() && code.eq_ignore_ascii_case(lang) {
                        name_lang = Some(value.clone());
                    }
                    if !lang_prefix.is_empty() && code.eq_ignore_ascii_case(lang_prefix) {
                        name_prefix = Some(value);
                    }
                }
            }
        }
        if hidden || no_display || terminal || app_type != "Application" {
            return None;
        }
        let name = name_lang.or(name_prefix).or(name)?;
        let exec = exec?;
        if exec.trim().is_empty() {
            return None;
        }
        if let Some(te) = try_exec {
            if te.starts_with('/') && !std::path::Path::new(&te).exists() {
                return None;
            }
        }
        Some((name, exec))
    }

    pub fn open_with(path: &str, app_path: &str) -> Result<(), AppError> {
        let (prog, args) = if std::path::Path::new(app_path).is_file() {
            (app_path.to_string(), vec![path.to_string()])
        } else {
            build_open_command(app_path, path)
        };
        if prog.is_empty() {
            return Err(AppError::new("INVALID_ARGS", "无效的应用程序"));
        }
        let mut cmd = Command::new(prog);
        cmd.args(args);
        spawn_detached(cmd)
    }
    fn desktop_dirs() -> Vec<PathBuf> {
        let home = crate::fs_util::home_dir();
        vec![
            PathBuf::from("/usr/share/applications"),
            PathBuf::from("/usr/local/share/applications"),
            PathBuf::from("/var/lib/flatpak/exports/share/applications"),
            PathBuf::from("/var/lib/snapd/desktop/applications"),
            home.join(".local/share/applications"),
            home.join(".local/share/flatpak/exports/share/applications"),
        ]
    }
    fn find_desktop_by_exec(exec: &str) -> Option<PathBuf> {
        let lang = std::env::var("LANG")
            .ok()
            .map(|v| v.split('.').next().unwrap_or("").to_string())
            .filter(|v| !v.is_empty() && v != "C" && v != "POSIX")
            .unwrap_or_default();
        for dir in desktop_dirs() {
            if !dir.is_dir() {
                continue;
            }
            for entry in walkdir::WalkDir::new(&dir)
                .max_depth(2)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                if !entry.file_type().is_file() {
                    continue;
                }
                if entry.path().extension().and_then(|e| e.to_str()) != Some("desktop") {
                    continue;
                }
                if let Some((_, e)) = parse_desktop_file(entry.path(), &lang) {
                    if e == exec {
                        return Some(entry.path().to_path_buf());
                    }
                }
            }
        }
        None
    }
    pub fn list_apps() -> Vec<(String, String)> {
        let dirs = desktop_dirs();
        let lang = std::env::var("LANG")
            .ok()
            .map(|v| v.split('.').next().unwrap_or("").to_string())
            .filter(|v| !v.is_empty() && v != "C" && v != "POSIX")
            .unwrap_or_default();
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for dir in dirs {
            if !dir.is_dir() {
                continue;
            }
            for entry in walkdir::WalkDir::new(&dir)
                .max_depth(2)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                if !entry.file_type().is_file() {
                    continue;
                }
                if entry.path().extension().and_then(|e| e.to_str()) != Some("desktop") {
                    continue;
                }
                if let Some((name, exec)) = parse_desktop_file(entry.path(), &lang) {
                    if seen.insert(name.to_lowercase()) {
                        out.push((name, exec));
                    }
                }
            }
        }
        out.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
        out
    }
    pub fn quick_look_toggle(_state: &AppState, path: &str) -> Result<bool, AppError> {
        open_path(path)?;
        Ok(true)
    }
    pub fn close_quick_look(_state: &AppState) {}
    fn percent_encode_path(path: &str) -> String {
        let mut out = String::new();
        for &b in path.as_bytes() {
            if b.is_ascii_alphanumeric() || matches!(b, b'/' | b'-' | b'.' | b'_' | b'~' | b':') {
                out.push(b as char);
            } else {
                out.push_str(&format!("%{:02X}", b));
            }
        }
        out
    }
    fn percent_decode(input: &str) -> String {
        let hex = |b: u8| -> Option<u8> {
            match b {
                b'0'..=b'9' => Some(b - b'0'),
                b'a'..=b'f' => Some(b - b'a' + 10),
                b'A'..=b'F' => Some(b - b'A' + 10),
                _ => None,
            }
        };
        let bytes = input.as_bytes();
        let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%' && i + 2 < bytes.len() {
                if let (Some(a), Some(b)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                    out.push((a << 4) | b);
                    i += 3;
                    continue;
                }
            }
            out.push(bytes[i]);
            i += 1;
        }
        String::from_utf8_lossy(&out).to_string()
    }
    fn parse_uri_list(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix("file://") {
                let path_part = if let Some(p) = rest.strip_prefix("localhost") {
                    p
                } else if rest.starts_with('/') {
                    rest
                } else {
                    continue;
                };
                let decoded = percent_decode(path_part);
                if decoded.starts_with('/') {
                    out.push(decoded);
                }
            }
        }
        out
    }
    pub fn clipboard_set_files(paths: &[String]) -> Result<(), AppError> {
        use std::io::Write;
        let mut data = String::new();
        for p in paths {
            if !p.starts_with('/') {
                continue;
            }
            data.push_str("file://");
            data.push_str(&percent_encode_path(p));
            data.push_str("\r\n");
        }
        if data.is_empty() {
            return Ok(());
        }
        if let Ok(mut child) = Command::new("xclip")
            .args(["-selection", "clipboard", "-target", "text/uri-list"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(data.as_bytes());
            }
            let _ = child.wait();
        }
        Ok(())
    }
    pub fn clipboard_get_files() -> Result<Vec<String>, AppError> {
        for target in ["text/uri-list", "x-special/gnome-copied-files"] {
            if let Ok(out) = Command::new("xclip")
                .args(["-selection", "clipboard", "-o", "-target", target])
                .output()
            {
                if out.status.success() {
                    let paths = parse_uri_list(&String::from_utf8_lossy(&out.stdout));
                    if !paths.is_empty() {
                        return Ok(paths);
                    }
                }
            }
        }
        Ok(Vec::new())
    }
    pub fn clear_clipboard() {}
    pub fn clipboard_write_text(text: &str) -> Result<(), AppError> {
        use std::io::Write;
        if std::env::var("WAYLAND_DISPLAY").is_ok() {
            if let Ok(mut child) = Command::new("wl-copy")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()
            {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(text.as_bytes());
                }
                if child.wait().map(|s| s.success()).unwrap_or(false) {
                    return Ok(());
                }
            }
        }
        if let Ok(mut child) = Command::new("xclip")
            .args(["-selection", "clipboard"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(text.as_bytes());
            }
            if child.wait().map(|s| s.success()).unwrap_or(false) {
                return Ok(());
            }
        }
        Err(AppError::new("UNSUPPORTED", "当前平台暂不支持写入文本剪贴板"))
    }
    pub fn clipboard_read_text() -> Result<String, AppError> {
        for (cmd, args) in [
            ("wl-paste", vec!["--no-newline"]),
            ("xclip", vec!["-selection", "clipboard", "-o"]),
            ("xsel", vec!["--clipboard", "--output"]),
        ] {
            if let Ok(out) = Command::new(cmd).args(args).output() {
                if out.status.success() {
                    return Ok(String::from_utf8_lossy(&out.stdout).to_string());
                }
            }
        }
        Err(AppError::new("UNSUPPORTED", "当前平台暂不支持读取文本剪贴板"))
    }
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

    pub fn register_dock_menu(_app: tauri::AppHandle) {}
    pub fn update_dock_menu(_app: &tauri::AppHandle, _recent: &[String], _language: &str) {}
    pub fn register_finder_service(_app: tauri::AppHandle) {}
    pub fn take_service_paths() -> Vec<String> { Vec::new() }
    pub fn list_share_services(_paths: &[String]) -> Result<Vec<String>, AppError> { Ok(Vec::new()) }
    pub fn share_with_service(_paths: &[String], _index: usize) -> Result<(), AppError> {
        Err(AppError::new("UNSUPPORTED", "当前平台暂不支持系统分享"))
    }
    pub fn set_default_app(file: &str, app_path: &str) -> Result<(), AppError> {
        let desktop_path = if app_path.ends_with(".desktop") && std::path::Path::new(app_path).exists() {
            PathBuf::from(app_path)
        } else {
            find_desktop_by_exec(app_path).ok_or_else(|| {
                AppError::new("UNSUPPORTED", "当前平台暂不支持设置默认打开方式")
            })?
        };
        let desktop_id = desktop_path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| AppError::new("INVALID_ARGS", "无效的应用程序"))?;
        let out = Command::new("xdg-mime")
            .args(["query", "filetype", file])
            .output()
            .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
        if !out.status.success() {
            return Err(AppError::new("IO_ERROR", "无法识别文件类型"));
        }
        let mime = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if mime.is_empty() {
            return Err(AppError::new("IO_ERROR", "无法识别文件类型"));
        }
        let status = Command::new("xdg-mime")
            .args(["default", desktop_id])
            .arg(&mime)
            .status()
            .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
        if status.success() {
            Ok(())
        } else {
            Err(AppError::new("IO_ERROR", "设置默认打开方式失败"))
        }
    }
    pub fn eject_volume(path: &str) -> Result<(), AppError> {
        if let Ok(status) = Command::new("gio").args(["mount", "-u", path]).status() {
            if status.success() {
                return Ok(());
            }
        }
        if let Ok(out) = Command::new("findmnt")
            .args(["-n", "-o", "SOURCE", "--target", path])
            .output()
        {
            if out.status.success() {
                let dev = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if dev.starts_with("/dev/") {
                    if let Ok(status) = Command::new("udisksctl")
                        .args(["unmount", "-b"])
                        .arg(&dev)
                        .status()
                    {
                        if status.success() {
                            if path.starts_with("/media/") || path.starts_with("/run/media/") {
                                let _ = Command::new("udisksctl")
                                    .args(["power-off", "-b"])
                                    .arg(&dev)
                                    .status();
                            }
                            return Ok(());
                        }
                    }
                }
            }
        }
        Err(AppError::new("UNSUPPORTED", "无法推出该磁盘"))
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
