// Windows-specific helpers: Shell integration, clipboard, file attributes and hidden process spawning.
#![cfg(target_os = "windows")]

use crate::fs_util::AppError;
use base64::Engine;
use std::ffi::{c_void, OsStr};
use std::fs;
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
const SW_SHOWNORMAL: i32 = 1;
const CF_UNICODETEXT: u32 = 13;
const CF_HDROP: u32 = 15;
const GMEM_MOVEABLE: u32 = 0x0002;
const FILE_ATTRIBUTE_READONLY: u32 = 0x0000_0001;
const FILE_ATTRIBUTE_HIDDEN: u32 = 0x0000_0002;
const INVALID_FILE_ATTRIBUTES: u32 = u32::MAX;

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        operation: *const u16,
        file: *const u16,
        params: *const u16,
        directory: *const u16,
        show_cmd: i32,
    ) -> isize;
}

#[repr(C)]
struct FileTime {
    low: u32,
    high: u32,
}

#[repr(C)]
struct ByHandleFileInformation {
    file_attributes: u32,
    creation_time: FileTime,
    last_access_time: FileTime,
    last_write_time: FileTime,
    volume_serial_number: u32,
    file_size_high: u32,
    file_size_low: u32,
    number_of_links: u32,
    file_index_high: u32,
    file_index_low: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(
        file_name: *const u16,
        desired_access: u32,
        share_mode: u32,
        security_attributes: *mut c_void,
        creation_disposition: u32,
        flags_and_attributes: u32,
        template_file: isize,
    ) -> isize;
    fn GetFileInformationByHandle(
        file: isize,
        info: *mut ByHandleFileInformation,
    ) -> i32;
    fn CloseHandle(handle: isize) -> i32;
    fn GlobalAlloc(flags: u32, bytes: usize) -> isize;
    fn GlobalLock(hmem: isize) -> *mut c_void;
    fn GlobalUnlock(hmem: isize) -> i32;
    fn GlobalFree(hmem: isize) -> isize;
    fn GlobalSize(hmem: isize) -> usize;
    fn GetFileAttributesW(path: *const u16) -> u32;
    fn SetFileAttributesW(path: *const u16, attrs: u32) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn OpenClipboard(hwnd: isize) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(format: u32, mem: isize) -> isize;
    fn GetClipboardData(format: u32) -> isize;
    fn IsClipboardFormatAvailable(format: u32) -> i32;
    fn RegisterClipboardFormatW(name: *const u16) -> u32;
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn hardlink_key_for_path(path: &Path) -> Option<(u64, u64)> {
    let w = wide(&path.to_string_lossy());
    let handle = unsafe {
        CreateFileW(
            w.as_ptr(),
            0,
            0x7,
            std::ptr::null_mut(),
            3,
            0x0200_0000 | 0x0020_0000,
            0,
        )
    };
    if handle == -1 || handle == 0 {
        return None;
    }
    let mut info = ByHandleFileInformation {
        file_attributes: 0,
        creation_time: FileTime { low: 0, high: 0 },
        last_access_time: FileTime { low: 0, high: 0 },
        last_write_time: FileTime { low: 0, high: 0 },
        volume_serial_number: 0,
        file_size_high: 0,
        file_size_low: 0,
        number_of_links: 0,
        file_index_high: 0,
        file_index_low: 0,
    };
    let ok = unsafe { GetFileInformationByHandle(handle, &mut info) };
    unsafe {
        CloseHandle(handle);
    }
    if ok == 0 || info.number_of_links <= 1 {
        return None;
    }
    let file_index = ((info.file_index_high as u64) << 32) | info.file_index_low as u64;
    Some((info.volume_serial_number as u64, file_index))
}

pub fn is_hidden(md: &fs::Metadata) -> bool {
    (md.file_attributes() & FILE_ATTRIBUTE_HIDDEN) != 0
}

pub fn set_file_attributes(
    path: &Path,
    hidden: Option<bool>,
    readonly: Option<bool>,
) -> Result<(), AppError> {
    let w = wide(&path.to_string_lossy());
    let mut attrs = unsafe { GetFileAttributesW(w.as_ptr()) };
    if attrs == INVALID_FILE_ATTRIBUTES {
        return Err(AppError::new("IO_ERROR", "无法读取文件属性"));
    }
    if let Some(h) = hidden {
        if h {
            attrs |= FILE_ATTRIBUTE_HIDDEN;
        } else {
            attrs &= !FILE_ATTRIBUTE_HIDDEN;
        }
    }
    if let Some(ro) = readonly {
        if ro {
            attrs |= FILE_ATTRIBUTE_READONLY;
        } else {
            attrs &= !FILE_ATTRIBUTE_READONLY;
        }
    }
    let ok = unsafe { SetFileAttributesW(w.as_ptr(), attrs) };
    if ok == 0 {
        return Err(AppError::new("IO_ERROR", "无法修改文件属性"));
    }
    Ok(())
}

/// 使用 ShellExecuteW 打开文件、文件夹或已注册协议，不经过 cmd 解析，路径无需手动转义。
pub fn shell_open(file: &str, params: Option<&str>) -> Result<(), AppError> {
    let op = wide("open");
    let file_w = wide(file);
    let params_w = params.map(wide);
    let result = unsafe {
        ShellExecuteW(
            0,
            op.as_ptr(),
            file_w.as_ptr(),
            params_w.as_ref().map(|v| v.as_ptr()).unwrap_or(std::ptr::null()),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result > 32 {
        Ok(())
    } else {
        Err(AppError::new(
            "IO_ERROR",
            format!("无法打开 {}（ShellExecute 错误 {}）", file, result),
        ))
    }
}

pub fn reveal_in_explorer(path: &str) -> Result<(), AppError> {
    let mut cmd = Command::new("explorer");
    cmd.raw_arg(format!("/select,\"{}\"", path));
    spawn_detached(cmd)
}

pub fn open_terminal(path: &str) -> Result<(), AppError> {
    let mut cmd = Command::new("cmd");
    cmd.current_dir(path).arg("/K");
    cmd.creation_flags(CREATE_NEW_CONSOLE);
    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

pub fn spawn_detached(mut cmd: Command) -> Result<(), AppError> {
    cmd.creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

pub fn hidden_output(program: &str, args: &[&str]) -> Result<Vec<u8>, AppError> {
    let mut cmd = Command::new(program);
    cmd.args(args).creation_flags(CREATE_NO_WINDOW);
    let out = cmd
        .output()
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(AppError::new(
            "IO_ERROR",
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ))
    }
}

fn powershell(script: &str) -> Result<Vec<u8>, AppError> {
    let utf16: Vec<u8> = script
        .encode_utf16()
        .flat_map(|u| u.to_le_bytes())
        .collect();
    let encoded = base64::engine::general_purpose::STANDARD.encode(utf16);
    hidden_output(
        "powershell",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            encoded.as_str(),
        ],
    )
}

pub fn list_start_menu_apps() -> Vec<(String, String)> {
    let script = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$shell = New-Object -ComObject WScript.Shell
$dirs = @(
  "$env:ProgramData\Microsoft\Windows\Start Menu\Programs",
  "$env:APPDATA\Microsoft\Windows\Start Menu\Programs"
)
$seen = @{}
foreach ($d in $dirs) {
  if (Test-Path -LiteralPath $d) {
    Get-ChildItem -LiteralPath $d -Recurse -Filter *.lnk -ErrorAction SilentlyContinue | ForEach-Object {
      try {
        $sc = $shell.CreateShortcut($_.FullName)
        $t = $sc.TargetPath
        if ($t -and (Test-Path -LiteralPath $t) -and -not $seen.ContainsKey($t.ToLower())) {
          $seen[$t.ToLower()] = $true
          Write-Output ($_.BaseName + "`t" + $t)
        }
      } catch {}
    }
  }
}
"#;
    let Ok(out) = powershell(script) else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out);
    let mut apps: Vec<(String, String)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for line in text.lines() {
        let line = line.trim();
        let Some((name, target)) = line.split_once('\t') else {
            continue;
        };
        let name = name.trim();
        let target = target.trim();
        if name.is_empty() || target.is_empty() {
            continue;
        }
        let lower = target.to_lowercase();
        if !seen.insert(lower) {
            continue;
        }
        apps.push((name.to_string(), target.to_string()));
    }
    apps.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    apps
}

fn open_clipboard() -> Result<(), AppError> {
    for _ in 0..25 {
        if unsafe { OpenClipboard(0) } != 0 {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(20));
    }
    Err(AppError::new("IO_ERROR", "剪贴板正被其他程序占用"))
}

fn alloc_global(bytes: &[u8]) -> Option<isize> {
    let size = bytes.len().max(1);
    let h = unsafe { GlobalAlloc(GMEM_MOVEABLE, size) };
    if h == 0 {
        return None;
    }
    let p = unsafe { GlobalLock(h) };
    if p.is_null() {
        unsafe {
            GlobalFree(h);
        }
        return None;
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), p as *mut u8, bytes.len());
        GlobalUnlock(h);
    }
    Some(h)
}

fn set_clipboard_format(format: u32, bytes: &[u8]) -> bool {
    let Some(h) = alloc_global(bytes) else {
        return false;
    };
    let ok = unsafe { SetClipboardData(format, h) } != 0;
    if !ok {
        unsafe {
            GlobalFree(h);
        }
    }
    ok
}

pub fn clipboard_write_text(text: &str) -> Result<(), AppError> {
    let utf16: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = unsafe {
        std::slice::from_raw_parts(utf16.as_ptr() as *const u8, utf16.len() * size_of::<u16>())
    };
    let h = alloc_global(bytes).ok_or_else(|| AppError::new("IO_ERROR", "无法分配剪贴板内存"))?;
    open_clipboard()?;
    let ok = unsafe { EmptyClipboard() != 0 && SetClipboardData(CF_UNICODETEXT, h) != 0 };
    unsafe {
        CloseClipboard();
    }
    if !ok {
        unsafe {
            GlobalFree(h);
        }
        return Err(AppError::new("IO_ERROR", "写入剪贴板失败"));
    }
    Ok(())
}

pub fn clipboard_read_text() -> Result<String, AppError> {
    if unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT) } == 0 {
        return Ok(String::new());
    }
    open_clipboard()?;
    let h = unsafe { GetClipboardData(CF_UNICODETEXT) };
    let mut out = String::new();
    if h != 0 {
        let p = unsafe { GlobalLock(h) };
        if !p.is_null() {
            let size = unsafe { GlobalSize(h) } / size_of::<u16>();
            let slice = unsafe { std::slice::from_raw_parts(p as *const u16, size) };
            let len = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
            out = String::from_utf16_lossy(&slice[..len]);
            unsafe {
                GlobalUnlock(h);
            }
        }
    }
    unsafe {
        CloseClipboard();
    }
    Ok(out)
}

pub fn clipboard_set_files(paths: &[String]) -> Result<(), AppError> {
    let mut data: Vec<u8> = Vec::new();
    let header_len = 20usize;
    data.resize(header_len, 0);
    data[0..4].copy_from_slice(&(header_len as u32).to_le_bytes());
    data[16..20].copy_from_slice(&1u32.to_le_bytes());
    let mut count = 0usize;
    for p in paths {
        let w: Vec<u16> = p.encode_utf16().collect();
        if w.is_empty() {
            continue;
        }
        let bytes = unsafe {
            std::slice::from_raw_parts(w.as_ptr() as *const u8, w.len() * size_of::<u16>())
        };
        data.extend_from_slice(bytes);
        data.extend_from_slice(&[0u8, 0u8]);
        count += 1;
    }
    if count == 0 {
        return Ok(());
    }
    data.extend_from_slice(&[0u8, 0u8]);
    let hdrop =
        alloc_global(&data).ok_or_else(|| AppError::new("IO_ERROR", "无法分配剪贴板内存"))?;
    let effect = (1u32).to_le_bytes();
    open_clipboard()?;
    let moved = unsafe { EmptyClipboard() != 0 && SetClipboardData(CF_HDROP, hdrop) != 0 };
    if moved {
        let fmt_name = wide("Preferred DropEffect");
        let fmt = unsafe { RegisterClipboardFormatW(fmt_name.as_ptr()) };
        if fmt != 0 {
            let _ = set_clipboard_format(fmt, &effect);
        }
    }
    unsafe {
        CloseClipboard();
    }
    if !moved {
        unsafe {
            GlobalFree(hdrop);
        }
        return Err(AppError::new("IO_ERROR", "写入文件剪贴板失败"));
    }
    Ok(())
}

pub fn clipboard_get_files() -> Result<Vec<String>, AppError> {
    if unsafe { IsClipboardFormatAvailable(CF_HDROP) } == 0 {
        return Ok(Vec::new());
    }
    open_clipboard()?;
    let h = unsafe { GetClipboardData(CF_HDROP) };
    let mut out = Vec::new();
    if h != 0 {
        let p = unsafe { GlobalLock(h) };
        if !p.is_null() {
            let size = unsafe { GlobalSize(h) };
            let bytes = unsafe { std::slice::from_raw_parts(p as *const u8, size) };
            if let Some(paths) = parse_dropfiles(bytes) {
                out = paths;
            }
            unsafe {
                GlobalUnlock(h);
            }
        }
    }
    unsafe {
        CloseClipboard();
    }
    Ok(out)
}

fn parse_dropfiles(bytes: &[u8]) -> Option<Vec<String>> {
    if bytes.len() < 20 {
        return None;
    }
    let offset = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
    let wide_flag = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    if offset >= bytes.len() {
        return None;
    }
    let mut out = Vec::new();
    if wide_flag != 0 {
        let mut i = offset;
        while i + 1 < bytes.len() {
            let mut w: Vec<u16> = Vec::new();
            while i + 1 < bytes.len() {
                let c = u16::from_le_bytes([bytes[i], bytes[i + 1]]);
                i += 2;
                if c == 0 {
                    break;
                }
                w.push(c);
            }
            if w.is_empty() {
                break;
            }
            out.push(String::from_utf16_lossy(&w));
        }
    } else {
        let mut i = offset;
        while i < bytes.len() {
            let start = i;
            while i < bytes.len() && bytes[i] != 0 {
                i += 1;
            }
            if i == start {
                break;
            }
            out.push(String::from_utf8_lossy(&bytes[start..i]).to_string());
            i += 1;
        }
    }
    Some(out)
}

pub fn clear_clipboard() {
    if open_clipboard().is_ok() {
        unsafe {
            EmptyClipboard();
            CloseClipboard();
        }
    }
}

// ---- 拖拽到系统（OLE DoDragDrop） ----
use windows::Win32::System::Com::{IDataObject, IEnumFORMATETC};
use windows::Win32::System::Ole::IDropSource;

fn alloc_hdrop(paths: &[String]) -> Option<isize> {
    let mut data: Vec<u8> = Vec::new();
    let header_len = 20usize;
    data.resize(header_len, 0);
    data[0..4].copy_from_slice(&(header_len as u32).to_le_bytes());
    data[16..20].copy_from_slice(&1u32.to_le_bytes());
    let mut count = 0usize;
    for p in paths {
        let w: Vec<u16> = p.encode_utf16().collect();
        if w.is_empty() {
            continue;
        }
        let bytes = unsafe {
            std::slice::from_raw_parts(w.as_ptr() as *const u8, w.len() * size_of::<u16>())
        };
        data.extend_from_slice(bytes);
        data.extend_from_slice(&[0u8, 0u8]);
        count += 1;
    }
    if count == 0 {
        return None;
    }
    data.extend_from_slice(&[0u8, 0u8]);
    alloc_global(&data)
}

fn hdrop_format_supported(fmt: &windows::Win32::System::Com::FORMATETC) -> bool {
    fmt.cfFormat == CF_HDROP as u16
        && (fmt.tymed & 1) != 0
        && fmt.dwAspect == 1
        && fmt.lindex == -1
}

#[windows::core::implement(IDataObject)]
struct FileDataObject {
    paths: Vec<String>,
}

impl windows::Win32::System::Com::IDataObject_Impl for FileDataObject_Impl {
    fn GetData(
        &self,
        pformatetcin: *const windows::Win32::System::Com::FORMATETC,
    ) -> windows::core::Result<windows::Win32::System::Com::STGMEDIUM> {
        use windows::Win32::System::Com::{STGMEDIUM, STGMEDIUM_0};
        if pformatetcin.is_null() {
            return Err(windows::core::Error::from(windows::core::HRESULT(
                0x8007_0057u32 as i32,
            )));
        }
        let fmt = unsafe { &*pformatetcin };
        if !hdrop_format_supported(fmt) {
            return Err(windows::core::Error::from(windows::core::HRESULT(
                0x8004_0064u32 as i32,
            )));
        }
        let handle = alloc_hdrop(&self.paths).ok_or_else(|| {
            windows::core::Error::from(windows::core::HRESULT(0x8007_000Eu32 as i32))
        })?;
        Ok(STGMEDIUM {
            tymed: 1,
            u: STGMEDIUM_0 {
                hGlobal: windows::Win32::Foundation::HGLOBAL(handle as *mut c_void),
            },
            pUnkForRelease: std::mem::ManuallyDrop::new(None),
        })
    }

    fn GetDataHere(
        &self,
        _pformatetc: *const windows::Win32::System::Com::FORMATETC,
        _pmedium: *mut windows::Win32::System::Com::STGMEDIUM,
    ) -> windows::core::Result<()> {
        Err(windows::core::Error::from(windows::core::HRESULT(
            0x8000_4001u32 as i32,
        )))
    }

    fn QueryGetData(
        &self,
        pformatetc: *const windows::Win32::System::Com::FORMATETC,
    ) -> windows::core::HRESULT {
        if pformatetc.is_null() {
            return windows::core::HRESULT(1);
        }
        let fmt = unsafe { &*pformatetc };
        if hdrop_format_supported(fmt) {
            windows::core::HRESULT(0)
        } else {
            windows::core::HRESULT(1)
        }
    }

    fn GetCanonicalFormatEtc(
        &self,
        pformatectin: *const windows::Win32::System::Com::FORMATETC,
        pformatectout: *mut windows::Win32::System::Com::FORMATETC,
    ) -> windows::core::HRESULT {
        use windows::Win32::System::Com::FORMATETC;
        if !pformatectout.is_null() {
            let f = if pformatectin.is_null() {
                FORMATETC::default()
            } else {
                let src = unsafe { &*pformatectin };
                FORMATETC {
                    cfFormat: src.cfFormat,
                    ptd: std::ptr::null_mut(),
                    dwAspect: src.dwAspect,
                    lindex: src.lindex,
                    tymed: src.tymed,
                }
            };
            unsafe {
                *pformatectout = f;
            }
        }
        // DATA_S_SAMEFORMATETC
        windows::core::HRESULT(0x0004_0130)
    }

    fn SetData(
        &self,
        _pformatetc: *const windows::Win32::System::Com::FORMATETC,
        _pmedium: *const windows::Win32::System::Com::STGMEDIUM,
        _frelease: windows::core::BOOL,
    ) -> windows::core::Result<()> {
        Err(windows::core::Error::from(windows::core::HRESULT(
            0x8000_4001u32 as i32,
        )))
    }

    fn EnumFormatEtc(
        &self,
        dwdirection: u32,
    ) -> windows::core::Result<windows::Win32::System::Com::IEnumFORMATETC> {
        if dwdirection != 1 {
            return Err(windows::core::Error::from(windows::core::HRESULT(
                0x8000_4001u32 as i32,
            )));
        }
        Ok(windows::core::ComObject::new(FormatEnum {
            index: std::sync::atomic::AtomicUsize::new(0),
        })
        .into_interface())
    }

    fn DAdvise(
        &self,
        _pformatetc: *const windows::Win32::System::Com::FORMATETC,
        _advf: u32,
        _padvsink: windows::core::Ref<windows::Win32::System::Com::IAdviseSink>,
    ) -> windows::core::Result<u32> {
        Err(windows::core::Error::from(windows::core::HRESULT(
            0x8004_0003u32 as i32,
        )))
    }

    fn DUnadvise(&self, _dwconnection: u32) -> windows::core::Result<()> {
        Err(windows::core::Error::from(windows::core::HRESULT(
            0x8004_0003u32 as i32,
        )))
    }

    fn EnumDAdvise(
        &self,
    ) -> windows::core::Result<windows::Win32::System::Com::IEnumSTATDATA> {
        Err(windows::core::Error::from(windows::core::HRESULT(
            0x8004_0003u32 as i32,
        )))
    }
}

#[windows::core::implement(IEnumFORMATETC)]
struct FormatEnum {
    index: std::sync::atomic::AtomicUsize,
}

impl windows::Win32::System::Com::IEnumFORMATETC_Impl for FormatEnum_Impl {
    fn Next(
        &self,
        celt: u32,
        rgelt: *mut windows::Win32::System::Com::FORMATETC,
        pceltfetched: *mut u32,
    ) -> windows::core::HRESULT {
        use std::sync::atomic::Ordering;
        use windows::Win32::System::Com::FORMATETC;
        let start = self.index.load(Ordering::Relaxed);
        if celt == 0 || rgelt.is_null() || start >= 1 {
            if !pceltfetched.is_null() {
                unsafe {
                    *pceltfetched = 0;
                }
            }
            return windows::core::HRESULT(1);
        }
        let fmt = FORMATETC {
            cfFormat: CF_HDROP as u16,
            ptd: std::ptr::null_mut(),
            dwAspect: 1,
            lindex: -1,
            tymed: 1,
        };
        unsafe {
            *rgelt = fmt;
        }
        self.index.store(1, Ordering::Relaxed);
        if !pceltfetched.is_null() {
            unsafe {
                *pceltfetched = 1;
            }
        }
        windows::core::HRESULT(0)
    }

    fn Skip(&self, celt: u32) -> windows::core::Result<()> {
        use std::sync::atomic::Ordering;
        let cur = self.index.load(Ordering::Relaxed);
        self.index.store((cur + celt as usize).min(1), Ordering::Relaxed);
        Ok(())
    }

    fn Reset(&self) -> windows::core::Result<()> {
        self.index.store(0, std::sync::atomic::Ordering::Relaxed);
        Ok(())
    }

    fn Clone(&self) -> windows::core::Result<windows::Win32::System::Com::IEnumFORMATETC> {
        Ok(windows::core::ComObject::new(FormatEnum {
            index: std::sync::atomic::AtomicUsize::new(
                self.index.load(std::sync::atomic::Ordering::Relaxed),
            ),
        })
        .into_interface())
    }
}

#[windows::core::implement(IDropSource)]
struct FileDropSource;

impl windows::Win32::System::Ole::IDropSource_Impl for FileDropSource_Impl {
    fn QueryContinueDrag(
        &self,
        fescapepressed: windows::core::BOOL,
        grfkeystate: windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS,
    ) -> windows::core::HRESULT {
        use windows::Win32::System::SystemServices::{MK_LBUTTON, MK_RBUTTON};
        if fescapepressed.as_bool() {
            // DRAGDROP_S_CANCEL
            return windows::core::HRESULT(0x0004_0101);
        }
        if (grfkeystate.0 & (MK_LBUTTON.0 | MK_RBUTTON.0)) == 0 {
            // DRAGDROP_S_DROP
            return windows::core::HRESULT(0x0004_0100);
        }
        windows::core::HRESULT(0)
    }

    fn GiveFeedback(
        &self,
        _dweffect: windows::Win32::System::Ole::DROPEFFECT,
    ) -> windows::core::HRESULT {
        // DRAGDROP_S_USEDEFAULTCURSORS
        windows::core::HRESULT(0x0004_0102)
    }
}

/// 以 OLE 拖放把文件拖出到资源管理器或其他应用
pub fn start_drag(window: &tauri::WebviewWindow, paths: Vec<String>) -> Result<(), AppError> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::IDataObject;
    use windows::Win32::System::Ole::{
        OleInitialize, OleUninitialize, DROPEFFECT_COPY, DROPEFFECT_MOVE,
    };
    use windows::Win32::UI::Shell::SHDoDragDrop;

    if paths.is_empty() {
        return Err(AppError::new("INVALID_ARGS", "没有可拖拽的项目"));
    }
    let raw_hwnd = window
        .hwnd()
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
    let hwnd_raw = raw_hwnd.0 as isize;

    let run = move || -> Result<(), AppError> {
        let hwnd = HWND(hwnd_raw as *mut c_void);
        let data: IDataObject = windows::core::ComObject::new(FileDataObject {
            paths: paths.clone(),
        })
        .into_interface();
        let source: IDropSource = FileDropSource.into();
        let drop_res = unsafe {
            SHDoDragDrop(
                Some(hwnd),
                &data,
                &source,
                DROPEFFECT_COPY | DROPEFFECT_MOVE,
            )
        };
        let _ = drop_res;
        Ok(())
    };

    // OLE 拖放要求调用线程为 STA；主线程通常已满足，否则退回独立 STA 线程
    let ole_ok = unsafe { OleInitialize(None) }.is_ok();
    if ole_ok {
        let res = run();
        unsafe {
            OleUninitialize();
        }
        res
    } else {
        let handle = thread::spawn(move || {
            let ok = unsafe { OleInitialize(None) }.is_ok();
            let res = run();
            if ok {
                unsafe {
                    OleUninitialize();
                }
            }
            res
        });
        handle
            .join()
            .map_err(|_| AppError::new("IO_ERROR", "拖拽线程异常退出"))?
    }
}

// ---- 设为默认打开方式：打开系统“打开方式”选择框 ----
pub fn open_with_dialog(file: &str) -> Result<(), AppError> {
    let op = wide("openas");
    let file_w = wide(file);
    let result = unsafe {
        ShellExecuteW(
            0,
            op.as_ptr(),
            file_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result > 32 {
        return Ok(());
    }
    let mut cmd = Command::new("rundll32.exe");
    cmd.arg("shell32.dll,OpenAs_RunDLL").arg(file);
    spawn_detached(cmd)
}

// ---- 推出可移动磁盘 ----
#[link(name = "kernel32")]
extern "system" {
    fn DeviceIoControl(
        handle: isize,
        io_control_code: u32,
        in_buffer: *const c_void,
        in_buffer_size: u32,
        out_buffer: *mut c_void,
        out_buffer_size: u32,
        bytes_returned: *mut u32,
        overlapped: *mut c_void,
    ) -> i32;
    fn GetDriveTypeW(root_path_name: *const u16) -> u32;
}

const GENERIC_READ_WRITE: u32 = 0xC000_0000;
const FSCTL_LOCK_VOLUME: u32 = 0x0009_0018;
const FSCTL_DISMOUNT_VOLUME: u32 = 0x0009_0020;
const IOCTL_STORAGE_MEDIA_REMOVAL: u32 = 0x002D_4804;
const IOCTL_STORAGE_EJECT_MEDIA: u32 = 0x002D_4808;

pub fn eject_volume(path: &str) -> Result<(), AppError> {
    let trimmed = path.trim_end_matches(['\\', '/']);
    let bytes = trimmed.as_bytes();
    if bytes.len() != 2 || bytes[1] != b':' || !bytes[0].is_ascii_alphabetic() {
        return Err(AppError::new("INVALID_ARGS", "无法推出系统磁盘"));
    }
    let root = format!("{}\\", trimmed);
    let root_w = wide(&root);
    let drive_type = unsafe { GetDriveTypeW(root_w.as_ptr()) };
    // DRIVE_FIXED = 3, DRIVE_REMOTE = 4
    if drive_type == 3 || drive_type == 4 {
        return Err(AppError::new("INVALID_ARGS", "只能推出可移动磁盘"));
    }

    let device = format!("\\\\.\\{}:", trimmed.chars().next().unwrap());
    let device_w = wide(&device);
    let handle = unsafe {
        CreateFileW(
            device_w.as_ptr(),
            GENERIC_READ_WRITE,
            0x7,
            std::ptr::null_mut(),
            3,
            0,
            0,
        )
    };
    if handle != -1 && handle != 0 {
        let mut success = false;
        unsafe {
            let mut returned: u32 = 0;
            for _ in 0..12 {
                if DeviceIoControl(
                    handle,
                    FSCTL_LOCK_VOLUME,
                    std::ptr::null(),
                    0,
                    std::ptr::null_mut(),
                    0,
                    &mut returned,
                    std::ptr::null_mut(),
                ) != 0
                {
                    success = true;
                    break;
                }
                thread::sleep(Duration::from_millis(120));
            }
            if success {
                let _ = DeviceIoControl(
                    handle,
                    FSCTL_DISMOUNT_VOLUME,
                    std::ptr::null(),
                    0,
                    std::ptr::null_mut(),
                    0,
                    &mut returned,
                    std::ptr::null_mut(),
                );
                let allow_removal: u8 = 0;
                let _ = DeviceIoControl(
                    handle,
                    IOCTL_STORAGE_MEDIA_REMOVAL,
                    &allow_removal as *const u8 as *const c_void,
                    1,
                    std::ptr::null_mut(),
                    0,
                    &mut returned,
                    std::ptr::null_mut(),
                );
                success = DeviceIoControl(
                    handle,
                    IOCTL_STORAGE_EJECT_MEDIA,
                    std::ptr::null(),
                    0,
                    std::ptr::null_mut(),
                    0,
                    &mut returned,
                    std::ptr::null_mut(),
                ) != 0;
            }
            CloseHandle(handle);
        }
        if success {
            return Ok(());
        }
    }
    // 回退：调用资源管理器“弹出”动词（对部分 USB 硬盘盒有效）
    let script = format!(
        r#"
$shell = New-Object -ComObject Shell.Application
$item = $shell.NameSpace(17).ParseName('{}')
if ($null -eq $item) {{ exit 2 }}
$verbs = $item.Verbs()
$v = $verbs | Where-Object {{ $_.Name -match 'Eject|弹出|退出|安全移除|卸除' }} | Select-Object -First 1
if ($null -eq $v) {{ exit 3 }}
$v.DoIt()
Start-Sleep -Milliseconds 800
"#,
        root.replace('\'', "''")
    );
    match powershell(&script) {
        Ok(_) => Ok(()),
        Err(_) => Err(AppError::new(
            "EJECT_FAILED",
            "推出失败，可能仍有文件正在使用该磁盘",
        )),
    }
}

// ---- 系统分享面板（WinRT DataTransferManager） ----
struct SendItems(Vec<windows::Storage::IStorageItem>);
unsafe impl Send for SendItems {}

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    use std::sync::{Arc, Condvar, Mutex};
    use std::task::{Context, Poll, Wake, Waker};
    struct Signal {
        done: Mutex<bool>,
        cv: Condvar,
    }
    impl Wake for Signal {
        fn wake(self: Arc<Self>) {
            self.wake_by_ref();
        }
        fn wake_by_ref(self: &Arc<Self>) {
            *self.done.lock().unwrap() = true;
            self.cv.notify_all();
        }
    }
    let signal = Arc::new(Signal {
        done: Mutex::new(false),
        cv: Condvar::new(),
    });
    let waker = Waker::from(signal.clone());
    let mut cx = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => {
                let mut done = signal.done.lock().unwrap();
                while !*done {
                    done = signal.cv.wait(done).unwrap();
                }
                *done = false;
            }
        }
    }
}

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(callback: extern "system" fn(isize, isize) -> i32, lparam: isize) -> i32;
    fn GetWindowThreadProcessId(hwnd: isize, process_id: *mut u32) -> u32;
    fn IsWindowVisible(hwnd: isize) -> i32;
    fn GetWindowTextLengthW(hwnd: isize) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcessId() -> u32;
}

extern "system" fn find_main_window_proc(hwnd: isize, lparam: isize) -> i32 {
    let state = lparam as *mut (u32, isize);
    unsafe {
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == (*state).0 && IsWindowVisible(hwnd) != 0 && GetWindowTextLengthW(hwnd) > 0 {
            (*state).1 = hwnd;
            return 0;
        }
    }
    1
}

fn main_window_hwnd() -> Option<isize> {
    let mut state: (u32, isize) = (unsafe { GetCurrentProcessId() }, 0);
    unsafe {
        EnumWindows(find_main_window_proc, &mut state as *mut _ as isize);
    }
    if state.1 != 0 {
        Some(state.1)
    } else {
        None
    }
}

pub fn share_files(paths: Vec<String>) -> Result<(), AppError> {
    if paths.is_empty() {
        return Err(AppError::new("INVALID_ARGS", "没有可分享的项目"));
    }
    let hwnd_raw = main_window_hwnd().ok_or_else(|| AppError::new("IO_ERROR", "无法获取窗口"))?;
    std::thread::spawn(move || {
        let _ = unsafe {
            windows::Win32::System::WinRT::RoInitialize(
                windows::Win32::System::WinRT::RO_INIT_MULTITHREADED,
            )
        };
        let hwnd = windows::Win32::Foundation::HWND(hwnd_raw as *mut c_void);
        let _ = share_worker(paths, hwnd);
    });
    Ok(())
}

fn share_worker(
    paths: Vec<String>,
    hwnd: windows::Win32::Foundation::HWND,
) -> Result<(), AppError> {
    use std::future::IntoFuture;
    use windows::ApplicationModel::DataTransfer::{
        DataRequestedEventArgs, DataTransferManager,
    };
    use windows::core::{HSTRING, Interface};
    use windows::Foundation::TypedEventHandler;
    use windows::Storage::{IStorageItem, StorageFile};
    use windows::Win32::System::WinRT::RoGetActivationFactory;
    use windows::Win32::UI::Shell::IDataTransferManagerInterop;

    let mut items: Vec<IStorageItem> = Vec::new();
    for p in &paths {
        let op = StorageFile::GetFileFromPathAsync(&HSTRING::from(p.as_str()))
            .map_err(|e| AppError::new("IO_ERROR", format!("无法读取文件: {}", e)))?;
        let file = block_on(op.into_future())
            .map_err(|e| AppError::new("IO_ERROR", format!("无法读取文件: {}", e)))?;
        let item: IStorageItem = file
            .cast()
            .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
        items.push(item);
    }
    if items.is_empty() {
        return Err(AppError::new("INVALID_ARGS", "没有可分享的项目"));
    }
    let interop: IDataTransferManagerInterop = unsafe {
        RoGetActivationFactory(&HSTRING::from(
            "Windows.ApplicationModel.DataTransfer.DataTransferManager",
        ))
    }
    .map_err(|e| AppError::new("IO_ERROR", format!("无法打开系统分享: {}", e)))?;
    let dtm: DataTransferManager = unsafe { interop.GetForWindow(hwnd) }
        .map_err(|e| AppError::new("IO_ERROR", format!("无法打开系统分享: {}", e)))?;
    let holder = std::sync::Mutex::new(Some(SendItems(items)));
    let handler = TypedEventHandler::<DataTransferManager, DataRequestedEventArgs>::new(
        move |_sender, args| -> windows::core::Result<()> {
            let args = args.ok()?;
            let req = args.Request()?;
            let data = req.Data()?;
            let _ = data.Properties()?.SetTitle(&HSTRING::from("WinFile"));
            if let Ok(mut guard) = holder.lock() {
                if let Some(SendItems(list)) = guard.take() {
                    let opt: Vec<Option<IStorageItem>> = list.into_iter().map(Some).collect();
                    data.SetStorageItems(&windows_collections::IIterable::from(opt), true)?;
                }
            }
            Ok(())
        },
    );
    let _token = dtm
        .DataRequested(&handler)
        .map_err(|e| AppError::new("IO_ERROR", e.to_string()))?;
    unsafe { interop.ShowShareUIForWindow(hwnd) }
        .map_err(|e| AppError::new("IO_ERROR", format!("无法打开系统分享: {}", e)))?;
    // 分享面板显示期间保持事件处理器与 DataTransferManager 存活
    std::mem::forget(dtm);
    Box::leak(Box::new(handler));
    Ok(())
}
