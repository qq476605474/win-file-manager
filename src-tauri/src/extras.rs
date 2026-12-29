use crate::fs_util::{resolve_input, AppError};
use base64::Engine;
use serde::Serialize;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HexPreview {
    pub size: u64,
    pub content: String,
    pub truncated: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OfficePreview {
    pub kind: String,
    pub content: String,
    pub truncated: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MetaItem {
    pub label: String,
    pub value: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveEntryPreview {
    pub kind: String,
    pub content: Option<String>,
    pub data_url: Option<String>,
}

pub fn paths_same_volume(sources: &[String], dest_dir: &str) -> bool {
    if sources.is_empty() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let dest = nearest_existing(Path::new(dest_dir));
        let Some(dest_md) = fs::metadata(&dest).ok() else {
            return false;
        };
        let dest_dev = dest_md.dev();
        for s in sources {
            let src = nearest_existing(Path::new(s));
            let Ok(md) = fs::metadata(&src) else {
                return false;
            };
            if md.dev() != dest_dev {
                return false;
            }
        }
        true
    }
    #[cfg(target_os = "windows")]
    {
        use std::path::Component;
        let volume_of = |p: &Path| -> Option<String> {
            let full = nearest_existing(p);
            match full.components().next() {
                Some(Component::Prefix(pre)) => {
                    Some(pre.as_os_str().to_string_lossy().to_lowercase())
                }
                _ => None,
            }
        };
        let Some(dest_vol) = volume_of(Path::new(dest_dir)) else {
            return false;
        };
        for s in sources {
            if volume_of(Path::new(s)).as_deref() != Some(dest_vol.as_str()) {
                return false;
            }
        }
        true
    }
    #[cfg(all(not(unix), not(target_os = "windows")))]
    {
        let _ = (sources, dest_dir);
        false
    }
}

fn nearest_existing(p: &Path) -> PathBuf {
    let mut cur = p.to_path_buf();
    while !cur.exists() {
        match cur.parent() {
            Some(parent) if parent != cur => cur = parent.to_path_buf(),
            _ => break,
        }
    }
    cur
}

pub fn write_text_file(raw_path: &str, content: &str) -> Result<(), AppError> {
    let path = resolve_input(raw_path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(AppError::from)?;
    }
    let mut f = File::create(&path).map_err(AppError::from)?;
    f.write_all(content.as_bytes()).map_err(AppError::from)?;
    Ok(())
}

fn format_hex_line(base: u64, bytes: &[u8]) -> String {
    let mut hex = String::new();
    for i in 0..16 {
        if i < bytes.len() {
            hex.push_str(&format!("{:02X} ", bytes[i]));
        } else {
            hex.push_str("   ");
        }
        if i == 7 {
            hex.push(' ');
        }
    }
    let mut ascii = String::new();
    for b in bytes {
        let c = *b;
        ascii.push(if (0x20..=0x7e).contains(&c) { c as char } else { '.' });
    }
    format!("{:08X}  {} |{}|", base, hex.trim_end(), ascii)
}

pub fn read_hex_preview(raw_path: &str, max_bytes: Option<u32>) -> Result<HexPreview, AppError> {
    let path = resolve_input(raw_path);
    let meta = fs::metadata(&path).map_err(AppError::from)?;
    if meta.is_dir() {
        return Err(AppError::new("INVALID_ARGS", "无法预览文件夹的十六进制内容"));
    }
    let limit = max_bytes.unwrap_or(32 * 1024).min(256 * 1024) as u64;
    let mut f = File::open(&path).map_err(AppError::from)?;
    let mut buf = vec![0u8; limit.min(meta.len()) as usize];
    let mut read_total = 0usize;
    while read_total < buf.len() {
        let n = f.read(&mut buf[read_total..]).map_err(AppError::from)?;
        if n == 0 {
            break;
        }
        read_total += n;
    }
    buf.truncate(read_total);
    let mut lines = Vec::new();
    for (i, chunk) in buf.chunks(16).enumerate() {
        lines.push(format_hex_line((i * 16) as u64, chunk));
    }
    Ok(HexPreview {
        size: meta.len(),
        content: lines.join("\n"),
        truncated: meta.len() > read_total as u64,
    })
}

fn decode_xml_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '&' {
            let mut ent = String::new();
            while let Some(&nc) = chars.peek() {
                if nc == ';' || ent.len() > 12 {
                    if nc == ';' {
                        chars.next();
                    }
                    break;
                }
                ent.push(nc);
                chars.next();
            }
            match ent.as_str() {
                "amp" => out.push('&'),
                "lt" => out.push('<'),
                "gt" => out.push('>'),
                "quot" => out.push('"'),
                "apos" => out.push('\''),
                "nbsp" => out.push(' '),
                other => {
                    if let Some(hex) = other.strip_prefix("#x").or_else(|| other.strip_prefix("#X")) {
                        if let Ok(v) = u32::from_str_radix(hex, 16) {
                            if let Some(ch) = char::from_u32(v) {
                                out.push(ch);
                            }
                        }
                    } else if let Some(dec) = other.strip_prefix('#') {
                        if let Ok(v) = dec.parse::<u32>() {
                            if let Some(ch) = char::from_u32(v) {
                                out.push(ch);
                            }
                        }
                    } else {
                        out.push('&');
                        out.push_str(other);
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn tag_texts(xml: &str, tag: &str) -> Vec<String> {
    // 简单 XML 文本提取：适用于 docx / xlsx / pptx 的已知标签结构
    let open_prefix = format!("<{}", tag);
    let close = format!("</{}>", tag);
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some(start_rel) = xml[pos..].find(&open_prefix) {
        let start = pos + start_rel;
        let open_end = match xml[start..].find('>') {
            Some(v) => start + v + 1,
            None => break,
        };
        // 自闭合标签
        if open_end >= 2 && xml.as_bytes().get(open_end - 2) == Some(&b'/') {
            pos = open_end;
            continue;
        }
        let Some(close_rel) = xml[open_end..].find(&close) else {
            break;
        };
        let inner = &xml[open_end..open_end + close_rel];
        out.push(decode_xml_entities(&inner.replace("<w:tab/>", "\t").replace("<w:br/>", "\n")));
        pos = open_end + close_rel + close.len();
    }
    out
}

fn read_zip_entry(zip_path: &Path, name: &str) -> Result<String, AppError> {
    let file = File::open(zip_path).map_err(AppError::from)?;
    let mut ar = zip::ZipArchive::new(file)
        .map_err(|e| AppError::new("ARCHIVE_ERROR", format!("无法读取文档: {}", e)))?;
    let mut entry = ar
        .by_name(name)
        .map_err(|e| AppError::new("NOT_FOUND", format!("文档缺少内容: {}", e)))?;
    let mut s = String::new();
    entry.read_to_string(&mut s).map_err(AppError::from)?;
    Ok(s)
}

fn read_zip_entry_strings(zip_path: &Path, name: &str) -> Result<Vec<String>, AppError> {
    let file = File::open(zip_path).map_err(AppError::from)?;
    let mut ar = zip::ZipArchive::new(file)
        .map_err(|e| AppError::new("ARCHIVE_ERROR", format!("无法读取文档: {}", e)))?;
    let mut entry = ar
        .by_name(name)
        .map_err(|e| AppError::new("NOT_FOUND", format!("文档缺少内容: {}", e)))?;
    let mut s = String::new();
    entry.read_to_string(&mut s).map_err(AppError::from)?;
    Ok(tag_texts(&s, "t"))
}

fn strip_office_noise(s: &str) -> String {
    let cleaned = s.replace('\u{000b}', "\n");
    let mut out = String::new();
    let mut blank = 0;
    for line in cleaned.lines() {
        let t = line.trim_end();
        if t.trim().is_empty() {
            blank += 1;
            if blank > 1 {
                continue;
            }
        } else {
            blank = 0;
        }
        out.push_str(t);
        out.push('\n');
    }
    out.trim().to_string()
}

pub fn read_office_preview(raw_path: &str) -> Result<OfficePreview, AppError> {
    let path = resolve_input(raw_path);
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let (kind, content) = match ext.as_str() {
        "docx" => {
            let xml = read_zip_entry(&path, "word/document.xml")?;
            // 段落、换行与制表符
            let mut text = String::new();
            let mut pos = 0usize;
            while let Some(p_rel) = xml[pos..].find("<w:p") {
                let p_start = pos + p_rel;
                let p_open_end = match xml[p_start..].find('>') {
                    Some(v) => p_start + v + 1,
                    None => break,
                };
                let p_end = xml[p_open_end..]
                    .find("</w:p>")
                    .map(|v| p_open_end + v)
                    .unwrap_or(xml.len());
                let para = &xml[p_open_end..p_end];
                let mut para_text = String::new();
                let mut inner_pos = 0usize;
                while let Some(t_rel) = para[inner_pos..].find("<w:t") {
                    let t_start = inner_pos + t_rel;
                    let t_open_end = match para[t_start..].find('>') {
                        Some(v) => t_start + v + 1,
                        None => break,
                    };
                    let Some(t_close_rel) = para[t_open_end..].find("</w:t>") else {
                        break;
                    };
                    para_text.push_str(&decode_xml_entities(&para[t_open_end..t_open_end + t_close_rel]));
                    inner_pos = t_open_end + t_close_rel + 6;
                }
                // 制表符
                let para_text = para_text.replace("<w:tab/>", "\t");
                if !para_text.trim().is_empty() {
                    text.push_str(&para_text);
                    text.push('\n');
                }
                pos = if p_end > p_start { p_end } else { p_open_end };
                if pos >= xml.len() {
                    break;
                }
            }
            ("docx".to_string(), strip_office_noise(&text))
        }
        "xlsx" => {
            let shared = read_zip_entry_strings(&path, "xl/sharedStrings.xml").unwrap_or_default();
            let file = File::open(&path).map_err(AppError::from)?;
            let mut ar = zip::ZipArchive::new(file)
                .map_err(|e| AppError::new("ARCHIVE_ERROR", format!("无法读取表格: {}", e)))?;
            let mut sheet_names: Vec<String> = Vec::new();
            for i in 0..ar.len() {
                if let Ok(f) = ar.by_index(i) {
                    let n = f.name().to_string();
                    if n.starts_with("xl/worksheets/sheet") && n.ends_with(".xml") {
                        sheet_names.push(n);
                    }
                }
            }
            sheet_names.sort();
            let mut out = String::new();
            for (si, sheet_name) in sheet_names.iter().enumerate().take(5) {
                let xml = match read_zip_entry(&path, sheet_name) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                if si > 0 {
                    out.push('\n');
                }
                out.push_str(&format!("[Sheet {}]\n", si + 1));
                let mut pos = 0usize;
                while let Some(row_rel) = xml[pos..].find("<row") {
                    let row_start = pos + row_rel;
                    let row_open_end = match xml[row_start..].find('>') {
                        Some(v) => row_start + v + 1,
                        None => break,
                    };
                    let row_end = xml[row_open_end..]
                        .find("</row>")
                        .map(|v| row_open_end + v)
                        .unwrap_or(xml.len());
                    let row_xml = &xml[row_open_end..row_end];
                    let mut cells: Vec<String> = Vec::new();
                    let mut cpos = 0usize;
                    while let Some(c_rel) = row_xml[cpos..].find("<c") {
                        let c_start = cpos + c_rel;
                        let c_open_end = match row_xml[c_start..].find('>') {
                            Some(v) => c_start + v + 1,
                            None => break,
                        };
                        let open_tag = &row_xml[c_start..c_open_end];
                        let (c_end, next_pos) = match row_xml[c_open_end..].find("</c>") {
                            Some(v) => (c_open_end + v, c_open_end + v + 4),
                            None => {
                                if let Some(v) = row_xml[c_open_end..].find("/>") {
                                    let e = c_open_end + v + 2;
                                    (e, e)
                                } else {
                                    break;
                                }
                            }
                        };
                        let inner = &row_xml[c_open_end..c_end];
                        let is_str = open_tag.contains("t=\"s\"");
                        let is_inline = open_tag.contains("t=\"inlineStr\"");
                        let val = if is_inline {
                            tag_texts(inner, "t").join("")
                        } else if let Some(v_rel) = inner.find("<v>") {
                            let v_start = v_rel + 3;
                            let v_end = inner[v_start..]
                                .find("</v>")
                                .map(|x| v_start + x)
                                .unwrap_or(inner.len());
                            let raw = decode_xml_entities(&inner[v_start..v_end]);
                            if is_str {
                                raw.parse::<usize>()
                                    .ok()
                                    .and_then(|idx| shared.get(idx).cloned())
                                    .unwrap_or(raw)
                            } else {
                                raw
                            }
                        } else {
                            String::new()
                        };
                        cells.push(val);
                        cpos = next_pos;
                        if cpos >= row_xml.len() {
                            break;
                        }
                    }
                    if cells.iter().any(|c| !c.is_empty()) {
                        out.push_str(&cells.join("\t"));
                        out.push('\n');
                    }
                    pos = if row_end > row_start { row_end } else { row_open_end };
                    if pos >= xml.len() {
                        break;
                    }
                }
            }
            ("xlsx".to_string(), out.trim_end().to_string())
        }
        "pptx" => {
            let file = File::open(&path).map_err(AppError::from)?;
            let mut ar = zip::ZipArchive::new(file)
                .map_err(|e| AppError::new("ARCHIVE_ERROR", format!("无法读取演示文稿: {}", e)))?;
            let mut slides: Vec<(usize, String)> = Vec::new();
            for i in 0..ar.len() {
                if let Ok(f) = ar.by_index(i) {
                    let n = f.name().to_string();
                    if n.starts_with("ppt/slides/slide") && n.ends_with(".xml") {
                        let num = n
                            .trim_start_matches("ppt/slides/slide")
                            .trim_end_matches(".xml")
                            .parse::<usize>()
                            .unwrap_or(0);
                        slides.push((num, n));
                    }
                }
            }
            slides.sort_by_key(|(n, _)| *n);
            let mut out = String::new();
            for (idx, (num, name)) in slides.iter().enumerate() {
                let xml = read_zip_entry(&path, name)?;
                let texts: Vec<String> = tag_texts(&xml, "a:t")
                    .into_iter()
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty())
                    .collect();
                if idx > 0 {
                    out.push('\n');
                }
                out.push_str(&format!("[Slide {}]\n{}\n", num, texts.join("\n")));
            }
            ("pptx".to_string(), out.trim_end().to_string())
        }
        _ => {
            return Err(AppError::new(
                "INVALID_ARGS",
                "仅支持预览 docx / xlsx / pptx 文档",
            ))
        }
    };
    let truncated = content.chars().count() > 200_000;
    let content = if truncated {
        content.chars().take(200_000).collect()
    } else {
        content
    };
    Ok(OfficePreview {
        kind,
        content,
        truncated,
    })
}

#[cfg(target_os = "macos")]
fn plist_value_to_string(v: &plist::Value) -> String {
    match v {
        plist::Value::String(s) => s.trim().to_string(),
        plist::Value::Integer(i) => i.to_string(),
        plist::Value::Real(f) => {
            if (*f - f.round()).abs() < 0.0001 {
                format!("{}", f.round() as i64)
            } else {
                format!("{:.3}", f).trim_end_matches('0').trim_end_matches('.').to_string()
            }
        }
        plist::Value::Boolean(b) => b.to_string(),
        plist::Value::Array(arr) => arr
            .iter()
            .map(plist_value_to_string)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        plist::Value::Date(d) => format!("{:?}", d),
        _ => String::new(),
    }
}

#[cfg(target_os = "macos")]
fn media_metadata_macos(path: &Path) -> Vec<MetaItem> {
    use std::process::Command;
    let out = match Command::new("/usr/bin/mdls")
        .arg("-plist")
        .arg("-")
        .arg(path)
        .output()
    {
        Ok(o) if o.status.success() => o.stdout,
        _ => return Vec::new(),
    };
    let value = match plist::Value::from_reader(Cursor::new(out)) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let Some(dict) = value.as_dictionary() else {
        return Vec::new();
    };
    let get = |k: &str| -> Option<String> {
        dict.get(k).map(plist_value_to_string).filter(|s| !s.is_empty())
    };
    let mut items = Vec::new();
    let w = get("kMDItemPixelWidth");
    let h = get("kMDItemPixelHeight");
    if let (Some(w), Some(h)) = (w, h) {
        items.push(MetaItem {
            label: "尺寸".into(),
            value: format!("{} × {}", w, h),
        });
    }
    if let Some(dur) = get("kMDItemDurationSeconds") {
        if let Ok(secs) = dur.parse::<f64>() {
            let total = secs.round() as u64;
            let h = total / 3600;
            let m = (total % 3600) / 60;
            let s = total % 60;
            let text = if h > 0 {
                format!("{}:{:02}:{:02}", h, m, s)
            } else {
                format!("{:02}:{:02}", m, s)
            };
            items.push(MetaItem {
                label: "时长".into(),
                value: text,
            });
        }
    }
    let map: &[(&str, &str)] = &[
        ("kMDItemAcquisitionMake", "相机品牌"),
        ("kMDItemAcquisitionModel", "相机型号"),
        ("kMDItemLensModel", "镜头"),
        ("kMDItemFNumber", "光圈"),
        ("kMDItemExposureTimeSeconds", "快门"),
        ("kMDItemISOSpeed", "ISO"),
        ("kMDItemFocalLength", "焦距"),
        ("kMDItemVideoBitRate", "视频码率"),
        ("kMDItemAudioBitRate", "音频码率"),
        ("kMDItemAudioSampleRate", "采样率"),
        ("kMDItemAudioChannelCount", "声道数"),
        ("kMDItemCodecs", "编码"),
        ("kMDItemTitle", "标题"),
        ("kMDItemAuthors", "艺术家"),
        ("kMDItemAlbum", "专辑"),
    ];
    for (key, label) in map {
        if let Some(val) = get(key) {
            items.push(MetaItem {
                label: (*label).into(),
                value: val,
            });
        }
    }
    items
}

#[cfg(not(target_os = "macos"))]
fn media_metadata_fallback(path: &Path) -> Vec<MetaItem> {
    let mut items = Vec::new();
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    // 只需读取文件头判断图片尺寸，避免对大型视频/图片整文件读入内存
    let mut data = Vec::new();
    if let Ok(file) = File::open(path) {
        let _ = file.take(4 * 1024 * 1024).read_to_end(&mut data);
    }
    let mut dims: Option<(u32, u32)> = None;
    if ext == "png" && data.len() > 24 {
        let w = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
        let h = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
        dims = Some((w, h));
    } else if ext == "gif" && data.len() > 10 {
        let w = u16::from_le_bytes([data[6], data[7]]) as u32;
        let h = u16::from_le_bytes([data[8], data[9]]) as u32;
        dims = Some((w, h));
    } else if ext == "bmp" && data.len() > 26 {
        let w = i32::from_le_bytes([data[18], data[19], data[20], data[21]]).abs() as u32;
        let h = i32::from_le_bytes([data[22], data[23], data[24], data[25]]).abs() as u32;
        dims = Some((w, h));
    } else if (ext == "jpg" || ext == "jpeg") && data.len() > 4 {
        let mut i = 2usize;
        while i + 9 < data.len() {
            if data[i] != 0xff {
                i += 1;
                continue;
            }
            let marker = data[i + 1];
            if marker == 0xd8 || marker == 0xd9 || (0xd0..=0xd7).contains(&marker) {
                i += 2;
                continue;
            }
            let len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
            if (0xc0..=0xc3).contains(&marker) && i + 9 < data.len() {
                let h = u16::from_be_bytes([data[i + 5], data[i + 6]]) as u32;
                let w = u16::from_be_bytes([data[i + 7], data[i + 8]]) as u32;
                dims = Some((w, h));
                break;
            }
            if len < 2 {
                break;
            }
            i += 2 + len;
        }
    }
    if let Some((w, h)) = dims {
        items.push(MetaItem {
            label: "尺寸".into(),
            value: format!("{} × {}", w, h),
        });
    }
    items
}

pub fn media_metadata(raw_path: &str) -> Result<Vec<MetaItem>, AppError> {
    let path = resolve_input(raw_path);
    if !path.exists() {
        return Err(AppError::new("NOT_FOUND", "文件不存在"));
    }
    #[cfg(target_os = "macos")]
    {
        Ok(media_metadata_macos(&path))
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(media_metadata_fallback(&path))
    }
}

fn guess_mime(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        "avif" => "image/avif",
        _ => "application/octet-stream",
    }
}

fn is_text_preview_name(name: &str) -> bool {
    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    matches!(
        ext.as_str(),
        "txt" | "md" | "json" | "xml" | "csv" | "tsv" | "log" | "yml" | "yaml" | "js" | "ts"
            | "css" | "html" | "htm" | "ini" | "conf" | "sh" | "py" | "rs" | "c" | "h" | "java"
            | "go" | "sql"
    )
}

fn is_image_preview_name(name: &str) -> bool {
    let ext = name.rsplit('.').next().unwrap_or("").to_lowercase();
    matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "ico" | "avif"
    )
}

pub fn archive_preview_entry(
    raw_archive: &str,
    entry_name: &str,
    password: Option<&str>,
) -> Result<ArchiveEntryPreview, AppError> {
    let _archive_path = resolve_input(raw_archive);
    // 解压单个条目到临时目录后读取预览，统一支持 zip/tar/gz/7z/rar/加密包
    let tmp_dir = std::env::temp_dir().join(format!(
        "fm-archive-preview-{}-{}",
        std::process::id(),
        crate::fs_util::now_millis()
    ));
    fs::create_dir_all(&tmp_dir).map_err(AppError::from)?;
    let extract_res = crate::archive::extract_silent(
        raw_archive,
        &tmp_dir.to_string_lossy(),
        Some(vec![entry_name.to_string()]),
        password,
    );
    if let Err(e) = extract_res {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(e);
    }
    // 找到解压出的文件（压缩包内可能含目录层级）
    let mut found: Option<PathBuf> = None;
    let direct = tmp_dir.join(entry_name);
    if direct.is_file() {
        found = Some(direct);
    } else {
        for entry in walkdir::WalkDir::new(&tmp_dir).into_iter().flatten() {
            if entry.file_type().is_file() {
                let rel = entry
                    .path()
                    .strip_prefix(&tmp_dir)
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                if rel == entry_name || entry_name.ends_with(&format!("/{}", rel)) || rel.ends_with(entry_name) {
                    found = Some(entry.path().to_path_buf());
                    break;
                }
            }
        }
    }
    let Some(file_path) = found else {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(AppError::new("NOT_FOUND", "无法读取压缩包内的该条目"));
    };
    let md = fs::metadata(&file_path).map_err(AppError::from)?;
    if md.len() > 20 * 1024 * 1024 {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Ok(ArchiveEntryPreview {
            kind: "too_large".into(),
            content: Some("条目过大，暂不支持直接预览".into()),
            data_url: None,
        });
    }
    let mut data = Vec::new();
    File::open(&file_path)
        .map_err(AppError::from)?
        .read_to_end(&mut data)
        .map_err(AppError::from)?;
    let _ = fs::remove_dir_all(&tmp_dir);

    if is_image_preview_name(entry_name) {
        let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
        return Ok(ArchiveEntryPreview {
            kind: "image".into(),
            content: None,
            data_url: Some(format!("data:{};base64,{}", guess_mime(entry_name), b64)),
        });
    }
    if is_text_preview_name(entry_name) {
        let text = String::from_utf8_lossy(&data);
        let mut content: String = text.chars().take(100_000).collect();
        if text.chars().count() > 100_000 {
            content.push_str("\n…（内容过长，已截断）");
        }
        return Ok(ArchiveEntryPreview {
            kind: "text".into(),
            content: Some(content),
            data_url: None,
        });
    }
    Ok(ArchiveEntryPreview {
        kind: "binary".into(),
        content: Some(format!(
            "该条目暂不支持直接预览（{}）",
            crate::archive::human_size(md.len())
        )),
        data_url: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_lines_format_offsets() {
        let line = format_hex_line(0, b"Hello, WinFile!");
        assert!(line.starts_with("00000000"));
        assert!(line.contains("48 65 6C 6C 6F"));
        assert!(line.ends_with("|Hello, WinFile!|"));
    }

    #[test]
    fn same_volume_checks_temp() {
        let dir = std::env::temp_dir().join(format!("fm-vol-{}", crate::fs_util::now_millis()));
        fs::create_dir_all(&dir).unwrap();
        let f = dir.join("a.txt");
        fs::write(&f, "x").unwrap();
        assert!(paths_same_volume(
            &[f.to_string_lossy().to_string()],
            &dir.to_string_lossy()
        ));
        fs::remove_dir_all(&dir).unwrap();
    }
}
