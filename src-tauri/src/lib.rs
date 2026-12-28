mod archive;
mod commands;
mod compare;
mod disk_usage;
mod extras;
mod fs_util;
mod history;
mod index;
mod menu;
mod platform;
mod remote;
mod search;
mod state;
mod tools;
mod transfer;
mod trash;

use state::AppState;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::Manager;

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let menu = menu::build_tray_menu(app.handle(), "zh-CN")?;
    let (tooltip, _, _, _) = menu::tray_labels("zh-CN");
    let mut builder = TrayIconBuilder::with_id("main-tray")
        .tooltip(tooltip)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main_window(app),
            "hide" => {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(w) = app.get_webview_window("main") {
                    if w.is_visible().unwrap_or(false) {
                        let _ = w.hide();
                    } else {
                        show_main_window(app);
                    }
                }
            }
        });
    #[cfg(target_os = "macos")]
    {
        // 使用透明底的单色模板图标，macOS 会自动跟随浅色/深色菜单栏着色，与其他状态栏图标风格一致
        let tray_icon =
            tauri::image::Image::from_bytes(include_bytes!("../icons/tray.png"))?;
        builder = builder.icon_templated(tray_icon);
    }
    #[cfg(not(target_os = "macos"))]
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            setup_tray(app)?;
            let app_menu = menu::build_app_menu(app.handle(), "zh-CN")?;
            app.handle().set_menu(app_menu)?;
            platform::register_global_hotkey(app.handle().clone());
            platform::register_finder_service(app.handle().clone());
            platform::register_dock_menu(app.handle().clone());
            Ok(())
        })
        .on_menu_event(|app, event| {
            menu::handle_menu_event(app, event.id().as_ref());
        })
        .manage(AppState::new());
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    builder
        .invoke_handler(tauri::generate_handler![
            commands::get_home,
            commands::client_log,
            commands::set_app_language,
            commands::list_dir,
            commands::get_sidebar,
            commands::list_shared,
            commands::complete_path,
            commands::get_properties,
            commands::create_folder,
            commands::create_file,
            commands::rename_path,
            commands::create_symlink,
            commands::plan_transfer,
            commands::start_transfer,
            commands::pause_task,
            commands::cancel_task,
            commands::trash_delete,
            commands::trash_list,
            commands::trash_restore,
            commands::trash_purge,
            commands::trash_purge_old,
            commands::trash_empty,
            commands::permanent_delete,
            commands::undo,
            commands::redo,
            commands::history_status,
            commands::search_start,
            commands::search_cancel,
            commands::watch_dir,
            commands::clipboard_set_files,
            commands::clipboard_get_files,
            commands::clipboard_mark_cut_done,
            commands::clipboard_write_text,
            commands::clipboard_read_text,
            commands::open_path,
            commands::open_with,
            commands::open_paths,
            commands::open_with_many,
            commands::get_thumbnail,
            commands::rename_many,
            commands::begin_file_drag,
            commands::archive_list,
            commands::archive_extract,
            commands::archive_verify_password,
            commands::archive_compress,
            commands::archive_compress_advanced,
            commands::archive_add_files,
            commands::archive_remove_entries,
            commands::dup_start,
            commands::dup_cancel,
            commands::compute_file_hash,
            commands::set_file_attr,
            commands::history_list,
            commands::set_history_recording,
            commands::open_url,
            commands::set_file_tags,
            commands::set_file_comment,
            commands::set_file_time,
            commands::read_text_preview,
            commands::list_apps,
            commands::reveal_in_finder,
            commands::open_terminal,
            commands::quick_look_toggle,
            commands::close_quick_look,
            commands::eject_volume,
            commands::has_full_disk_access,
            commands::open_full_disk_access_settings,
            commands::load_settings,
            commands::save_settings,
            commands::load_window_states,
            commands::save_window_state,
            commands::remove_window_state,
            commands::paths_same_volume,
            commands::read_hex_preview,
            commands::read_office_preview,
            commands::media_metadata,
            commands::write_text_file,
            commands::archive_preview_entry,
            commands::list_share_services,
            commands::share_with_service,
            commands::set_default_app,
            commands::take_service_paths,
            commands::set_recent_files,
            commands::remote_list_connections,
            commands::remote_save_connection,
            commands::remote_delete_connection,
            commands::remote_duplicate_connection,
            commands::remote_test_connection,
            commands::remote_list_dir,
            commands::remote_create_dir,
            commands::remote_rename,
            commands::remote_delete,
            commands::remote_upload,
            commands::remote_download,
            commands::remote_fetch_temp,
            commands::remote_start_transfer,
            commands::remote_ping_connection,
            commands::compare_folders,
            commands::compare_cancel,
            commands::compare_sync,
            commands::disk_usage_scan,
            commands::disk_usage_cancel,
            commands::disk_usage_children,
            commands::disk_usage_children_cancel,
            commands::index_status,
            commands::index_rebuild,
            commands::index_cancel,
            commands::index_search,
            commands::folder_size,
            commands::folder_size_cancel,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}