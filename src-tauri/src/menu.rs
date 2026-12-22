use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use std::sync::Mutex;
use tauri::menu::IsMenuItem;
use tauri::{AppHandle, Emitter, Manager, Wry};

static RECENT_FILES: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub(crate) struct Translator {
    lang: String,
    dict: Option<serde_json::Value>,
}

impl Translator {
    pub(crate) fn new(language: &str) -> Self {
        let dict = match language {
            "zh-TW" => serde_json::from_str(include_str!("../../src/utils/locales/zh-TW.json")).ok(),
            "fr" => serde_json::from_str(include_str!("../../src/utils/locales/fr.json")).ok(),
            "de" => serde_json::from_str(include_str!("../../src/utils/locales/de.json")).ok(),
            "it" => serde_json::from_str(include_str!("../../src/utils/locales/it.json")).ok(),
            "es" => serde_json::from_str(include_str!("../../src/utils/locales/es.json")).ok(),
            "ja" => serde_json::from_str(include_str!("../../src/utils/locales/ja.json")).ok(),
            "ko" => serde_json::from_str(include_str!("../../src/utils/locales/ko.json")).ok(),
            _ => None,
        };
        Self {
            lang: language.to_string(),
            dict,
        }
    }

    pub(crate) fn t(&self, zh: &str, en: &str) -> String {
        if self.lang == "zh-CN" {
            return zh.to_string();
        }
        if let Some(d) = &self.dict {
            if let Some(s) = d
                .get("dict")
                .and_then(|v| v.get(zh))
                .and_then(|v| v.as_str())
            {
                return s.to_string();
            }
        }
        en.to_string()
    }
}

fn item(
    app: &AppHandle,
    id: &'static str,
    t: &Translator,
    zh: &'static str,
    en: &'static str,
) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, id, t.t(zh, en), true, None::<&str>)
}

pub fn build_app_menu(app: &AppHandle, language: &str) -> tauri::Result<Menu<Wry>> {
    let t = Translator::new(language);

    // 应用菜单
    let about = item(app, "app.about", &t, "关于软件", "About File Manager")?;
    let settings = item(app, "app.settings", &t, "设置…", "Settings…")?;
    let sep_a1 = PredefinedMenuItem::separator(app)?;
    let sep_a2 = PredefinedMenuItem::separator(app)?;
    let sep_a3 = PredefinedMenuItem::separator(app)?;
    let sep_a4 = PredefinedMenuItem::separator(app)?;
    #[cfg(target_os = "macos")]
    let services_text = t.t("服务", "Services");
    #[cfg(target_os = "macos")]
    let services = PredefinedMenuItem::services(app, Some(services_text.as_str()))?;
    let hide_text = t.t("隐藏 WinFile", "Hide WinFile");
    let hide = PredefinedMenuItem::hide(app, Some(hide_text.as_str()))?;
    #[cfg(target_os = "macos")]
    let hide_others_text = t.t("隐藏其他", "Hide Others");
    #[cfg(target_os = "macos")]
    let hide_others = PredefinedMenuItem::hide_others(app, Some(hide_others_text.as_str()))?;
    #[cfg(target_os = "macos")]
    let show_all_text = t.t("全部显示", "Show All");
    #[cfg(target_os = "macos")]
    let show_all = PredefinedMenuItem::show_all(app, Some(show_all_text.as_str()))?;
    let quit_text = t.t("退出 WinFile", "Quit WinFile");
    let quit = PredefinedMenuItem::quit(app, Some(quit_text.as_str()))?;
    #[cfg(target_os = "macos")]
    let app_menu = Submenu::with_items(
        app,
        "WinFile".to_string(),
        true,
        &[
            &about,
            &sep_a1,
            &settings,
            &sep_a2,
            &services,
            &sep_a3,
            &hide,
            &hide_others,
            &show_all,
            &sep_a4,
            &quit,
        ],
    )?;
    #[cfg(not(target_os = "macos"))]
    let app_menu = Submenu::with_items(
        app,
        "WinFile".to_string(),
        true,
        &[&about, &sep_a1, &settings, &sep_a2, &hide, &sep_a3, &quit],
    )?;

    // 文件
    let new_tab = item(app, "file.newTab", &t, "新建标签页", "New Tab")?;
    let new_window = item(app, "file.newWindow", &t, "新建窗口", "New Window")?;
    let close_tab = item(app, "file.closeTab", &t, "关闭标签页", "Close Tab")?;
    let _sep_f1 = PredefinedMenuItem::separator(app)?;
    let new_folder = item(app, "file.newFolder", &t, "新建文件夹", "New Folder")?;
    let new_file = item(app, "file.newFile", &t, "新建文本文档", "New Text Document")?;
    let sep_f2 = PredefinedMenuItem::separator(app)?;
    let rename = item(app, "file.rename", &t, "重命名", "Rename")?;
    let trash = item(app, "file.trash", &t, "移到回收站", "Move to Trash")?;
    let reopen_closed = item(
        app,
        "file.reopenClosedTab",
        &t,
        "重新打开关闭的标签页",
        "Reopen Closed Tab",
    )?;
    let recent_list = RECENT_FILES.lock().map(|g| g.clone()).unwrap_or_default();
    let mut recent_items: Vec<MenuItem<Wry>> = Vec::new();
    for path in recent_list.iter().take(10) {
        let name = std::path::Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.clone());
        recent_items.push(MenuItem::with_id(
            app,
            format!("file.openRecent:{}", path),
            name,
            true,
            None::<&str>,
        )?);
    }
    if recent_items.is_empty() {
        recent_items.push(MenuItem::with_id(
            app,
            "file.recentEmpty",
            t.t("（无）", "(None)"),
            false,
            None::<&str>,
        )?);
    }
    let recent_refs: Vec<&dyn IsMenuItem<Wry>> =
        recent_items.iter().map(|i| i as &dyn IsMenuItem<Wry>).collect();
    let recent_submenu = Submenu::with_items(
        app,
        t.t("最近打开", "Recent"),
        true,
        &recent_refs,
    )?;
    let sep_f3 = PredefinedMenuItem::separator(app)?;
    let sep_f4 = PredefinedMenuItem::separator(app)?;
    let file_menu = Submenu::with_items(
        app,
        t.t("文件", "File"),
        true,
        &[
            &new_tab,
            &new_window,
            &close_tab,
            &reopen_closed,
            &sep_f3,
            &recent_submenu,
            &sep_f4,
            &new_folder,
            &new_file,
            &sep_f2,
            &rename,
            &trash,
        ],
    )?;

    // 编辑
    let undo = item(app, "edit.undo", &t, "撤销", "Undo")?;
    let redo = item(app, "edit.redo", &t, "重做", "Redo")?;
    let sep_e1 = PredefinedMenuItem::separator(app)?;
    let cut = item(app, "edit.cut", &t, "剪切", "Cut")?;
    let copy = item(app, "edit.copy", &t, "复制", "Copy")?;
    let paste = item(app, "edit.paste", &t, "粘贴", "Paste")?;
    let sep_e2 = PredefinedMenuItem::separator(app)?;
    let select_all = item(app, "edit.selectAll", &t, "全选", "Select All")?;
    let edit_menu = Submenu::with_items(
        app,
        t.t("编辑", "Edit"),
        true,
        &[&undo, &redo, &sep_e1, &cut, &copy, &paste, &sep_e2, &select_all],
    )?;

    // 视图
    let back = item(app, "view.back", &t, "后退", "Back")?;
    let forward = item(app, "view.forward", &t, "前进", "Forward")?;
    let up = item(app, "view.up", &t, "上一级", "Enclosing Folder")?;
    let refresh = item(app, "view.refresh", &t, "刷新", "Refresh")?;
    let sep_v1 = PredefinedMenuItem::separator(app)?;
    let toggle_sidebar = item(
        app,
        "view.toggleSidebar",
        &t,
        "显示/隐藏侧边栏",
        "Show/Hide Sidebar",
    )?;
    let toggle_preview = item(
        app,
        "view.togglePreview",
        &t,
        "显示/隐藏预览窗格",
        "Show/Hide Preview Pane",
    )?;
    let toggle_dual = item(app, "view.toggleDualPane", &t, "双栏模式", "Dual Pane Mode")?;
    let sep_v2 = PredefinedMenuItem::separator(app)?;
    let fullscreen_text = t.t("进入全屏", "Enter Full Screen");
    let fullscreen = PredefinedMenuItem::fullscreen(app, Some(fullscreen_text.as_str()))?;
    let view_menu = Submenu::with_items(
        app,
        t.t("视图", "View"),
        true,
        &[
            &back,
            &forward,
            &up,
            &refresh,
            &sep_v1,
            &toggle_sidebar,
            &toggle_preview,
            &toggle_dual,
            &sep_v2,
            &fullscreen,
        ],
    )?;

    // 窗口
    let minimize_text = t.t("最小化", "Minimize");
    let minimize = PredefinedMenuItem::minimize(app, Some(minimize_text.as_str()))?;
    let maximize_text = t.t("缩放", "Zoom");
    let maximize = PredefinedMenuItem::maximize(app, Some(maximize_text.as_str()))?;
    let close_window_text = t.t("关闭窗口", "Close Window");
    let close_window = PredefinedMenuItem::close_window(app, Some(close_window_text.as_str()))?;
    let sep_w1 = PredefinedMenuItem::separator(app)?;
    #[cfg(target_os = "macos")]
    let bring_all_text = t.t("全部置于前台", "Bring All to Front");
    #[cfg(target_os = "macos")]
    let bring_all = PredefinedMenuItem::bring_all_to_front(app, Some(bring_all_text.as_str()))?;
    #[cfg(target_os = "macos")]
    let window_menu = Submenu::with_items(
        app,
        t.t("窗口", "Window"),
        true,
        &[&minimize, &maximize, &sep_w1, &bring_all, &close_window],
    )?;
    #[cfg(not(target_os = "macos"))]
    let window_menu = Submenu::with_items(
        app,
        t.t("窗口", "Window"),
        true,
        &[&minimize, &maximize, &sep_w1, &close_window],
    )?;

    // 帮助
    let shortcuts = item(app, "help.shortcuts", &t, "快捷键速查", "Keyboard Shortcuts")?;
    let custom_shortcuts = item(
        app,
        "help.customShortcuts",
        &t,
        "自定义快捷键…",
        "Customize Shortcuts…",
    )?;
    let history = item(app, "help.history", &t, "操作历史", "Operation History")?;
    let help_menu = Submenu::with_items(
        app,
        t.t("帮助", "Help"),
        true,
        &[&shortcuts, &custom_shortcuts, &history],
    )?;

    Menu::with_items(
        app,
        &[&app_menu, &file_menu, &edit_menu, &view_menu, &window_menu, &help_menu],
    )
}

pub fn tray_labels(language: &str) -> (String, String, String, String) {
    let t = Translator::new(language);
    (
        "WinFile".to_string(),
        t.t("显示主窗口", "Show Main Window"),
        t.t("隐藏主窗口", "Hide Main Window"),
        t.t("退出", "Quit"),
    )
}

pub fn build_tray_menu(app: &AppHandle, language: &str) -> tauri::Result<Menu<Wry>> {
    let (_, show_label, hide_label, quit_label) = tray_labels(language);
    let show = MenuItem::with_id(app, "show", show_label, true, None::<&str>)?;
    let hide = MenuItem::with_id(app, "hide", hide_label, true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", quit_label, true, None::<&str>)?;
    Menu::with_items(app, &[&show, &hide, &sep, &quit])
}

pub fn apply_language(app: &AppHandle, language: &str) -> Result<(), String> {
    let menu = build_app_menu(app, language).map_err(|e| e.to_string())?;
    app.set_menu(menu).map_err(|e| e.to_string())?;
    let title = "WinFile".to_string();
    for win in app.webview_windows().values() {
        let _ = win.set_title(&title);
    }
    if let Some(tray) = app.tray_by_id("main-tray") {
        if let Ok(tray_menu) = build_tray_menu(app, language) {
            let _ = tray.set_menu(Some(tray_menu));
        }
        let (tooltip, _, _, _) = tray_labels(language);
        let _ = tray.set_tooltip(Some(tooltip));
    }
    let recent = RECENT_FILES.lock().map(|g| g.clone()).unwrap_or_default();
    crate::platform::update_dock_menu(app, &recent, language);
    Ok(())
}

pub fn set_recent_files(app: &AppHandle, language: &str, files: &[String]) -> Result<(), String> {
    if let Ok(mut guard) = RECENT_FILES.lock() {
        *guard = files.iter().take(10).cloned().collect();
    }
    apply_language(app, language)
}

pub fn handle_menu_event(app: &AppHandle, id: &str) {
    let custom = id.starts_with("app.")
        || id.starts_with("file.")
        || id.starts_with("edit.")
        || id.starts_with("view.")
        || id.starts_with("help.");
    if custom {
        let _ = app.emit("menu-action", id.to_string());
    }
}