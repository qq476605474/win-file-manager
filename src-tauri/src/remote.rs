use crate::fs_util::AppError;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use crate::transfer::FailedItem;
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

/* ---------------- 连接配置存储 ---------------- */

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteConnection {
    pub id: String,
    pub name: String,
    pub protocol: String, // sftp | ftp | ftps | smb
    pub host: String,
    pub port: u16,
    pub username: String,
    #[serde(default, skip_serializing)]
    pub password: String,
    #[serde(default)]
    pub share: String,
    #[serde(default)]
    pub root: String,
    #[serde(default)]
    pub timeout_seconds: u32,
    #[serde(default)]
    pub proxy_type: String,
    #[serde(default)]
    pub proxy_host: String,
    #[serde(default)]
    pub proxy_port: u16,
    #[serde(default)]
    pub proxy_username: String,
    #[serde(default, skip_serializing)]
    pub proxy_password: String,
    #[serde(default)]
    pub has_password: bool,
    #[serde(default)]
    pub has_proxy_password: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteConnectionInput {
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    pub protocol: String,
    pub host: String,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub share: String,
    #[serde(default)]
    pub root: String,
    #[serde(default)]
    pub timeout_seconds: Option<u32>,
    #[serde(default)]
    pub proxy_type: Option<String>,
    #[serde(default)]
    pub proxy_host: Option<String>,
    #[serde(default)]
    pub proxy_port: Option<u16>,
    #[serde(default)]
    pub proxy_username: Option<String>,
    #[serde(default)]
    pub proxy_password: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteConnectionPublic {
    pub id: String,
    pub name: String,
    pub protocol: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub has_password: bool,
    pub share: String,
    pub root: String,
    pub timeout_seconds: u32,
    pub proxy_type: String,
    pub proxy_host: String,
    pub proxy_port: u16,
    pub proxy_username: String,
    pub has_proxy_password: bool,
}

impl RemoteConnection {
    pub fn timeout_secs(&self) -> u32 {
        if self.timeout_seconds == 0 {
            15
        } else {
            self.timeout_seconds.clamp(1, 600)
        }
    }

    pub fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.timeout_secs() as u64)
    }

    pub fn has_proxy(&self) -> bool {
        matches!(self.proxy_type.as_str(), "socks5" | "http") && !self.proxy_host.is_empty()
    }

    fn public(&self) -> RemoteConnectionPublic {
        RemoteConnectionPublic {
            id: self.id.clone(),
            name: self.name.clone(),
            protocol: self.protocol.clone(),
            host: self.host.clone(),
            port: self.port,
            username: self.username.clone(),
            has_password: self.has_password || !self.password.is_empty(),
            share: self.share.clone(),
            root: self.root.clone(),
            timeout_seconds: self.timeout_secs(),
            proxy_type: if self.proxy_type.is_empty() {
                "none".to_string()
            } else {
                self.proxy_type.clone()
            },
            proxy_host: self.proxy_host.clone(),
            proxy_port: self.proxy_port,
            proxy_username: self.proxy_username.clone(),
            has_proxy_password: self.has_proxy_password || !self.proxy_password.is_empty(),
        }
    }

    fn default_port(&self) -> u16 {
        if self.port != 0 {
            return self.port;
        }
        match self.protocol.as_str() {
            "sftp" => 22,
            "ftp" => 21,
            "ftps" => 21,
            "smb" => 445,
            "rsync" => 873,
            _ => 0,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteEntry {
    pub name: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub modified: i64,
    pub extension: String,
    pub readonly: bool,
}

fn err(code: &str, msg: impl Into<String>) -> AppError {
    AppError::new(code, msg.into())
}

fn ext_of(name: &str) -> String {
    match name.rfind('.') {
        Some(i) if i > 0 => name[i + 1..].to_lowercase(),
        _ => String::new(),
    }
}

fn clean_rel(p: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let normalized = p.replace('\\', "/");
    for comp in normalized.split('/') {
        match comp {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            c => parts.push(c.to_string()),
        }
    }
    if parts.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", parts.join("/"))
    }
}

/// 虚拟路径（相对于连接 root）转服务器上的绝对/相对路径
fn combine_root(root: &str, rel: &str) -> String {
    let r = root.trim().trim_end_matches('/');
    let rel = clean_rel(rel);
    let rel_trim = rel.trim_start_matches('/');
    if rel_trim.is_empty() {
        if r.is_empty() {
            "/".to_string()
        } else if r.starts_with('/') {
            r.to_string()
        } else {
            format!("/{}", r)
        }
    } else if r.is_empty() {
        format!("/{}", rel_trim)
    } else if r.starts_with('/') {
        format!("{}/{}", r, rel_trim)
    } else {
        format!("/{}/{}", r, rel_trim)
    }
}

fn parent_rel(rel: &str) -> String {
    let clean = clean_rel(rel);
    if clean == "/" {
        return "/".to_string();
    }
    match clean.rfind('/') {
        Some(0) | None => "/".to_string(),
        Some(i) => clean[..i].to_string(),
    }
}

fn join_rel(dir: &str, name: &str) -> String {
    let d = clean_rel(dir);
    if d == "/" {
        format!("/{}", name)
    } else {
        format!("{}/{}", d.trim_end_matches('/'), name)
    }
}

fn connections_path(data_dir: &Path) -> PathBuf {
    data_dir.join("remote-connections.json")
}

/* ---------------- 系统钥匙串 / 凭据存储 ---------------- */

const KEYCHAIN_SERVICE: &str = "win-file-manager.remote";

fn fallback_secrets_path(data_dir: &Path) -> PathBuf {
    data_dir.join("remote-fallback-secrets.json")
}

fn read_fallback_secrets(data_dir: &Path) -> HashMap<String, String> {
    fs::read_to_string(fallback_secrets_path(data_dir))
        .ok()
        .and_then(|t| serde_json::from_str::<HashMap<String, String>>(&t).ok())
        .unwrap_or_default()
}

fn write_fallback_secrets(data_dir: &Path, map: &HashMap<String, String>) -> Result<(), AppError> {
    fs::create_dir_all(data_dir).map_err(AppError::from)?;
    let path = fallback_secrets_path(data_dir);
    if map.is_empty() {
        let _ = fs::remove_file(&path);
        return Ok(());
    }
    let text = serde_json::to_string_pretty(map).map_err(|e| err("IO_ERROR", e.to_string()))?;
    fs::write(&path, text).map_err(AppError::from)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn secret_key(id: &str, field: &str) -> String {
    format!("{}:{}", id, field)
}

fn keyring_entry(id: &str, field: &str) -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new(KEYCHAIN_SERVICE, &secret_key(id, field))
}

/// 优先存入系统钥匙串（macOS Keychain / Windows Credential Manager / Linux Secret Service）；
/// 仅当系统钥匙串不可用（例如无桌面环境的 CI）时退回本地 600 权限凭据文件。
fn secret_set(data_dir: &Path, id: &str, field: &str, value: &str) -> Result<(), AppError> {
    let key = secret_key(id, field);
    if value.is_empty() {
        if let Ok(entry) = keyring_entry(id, field) {
            let _ = entry.delete_credential();
        }
        let mut map = read_fallback_secrets(data_dir);
        if map.remove(&key).is_some() {
            let _ = write_fallback_secrets(data_dir, &map);
        }
        return Ok(());
    }
    let keychain_ok = keyring_entry(id, field)
        .and_then(|entry| entry.set_password(value))
        .is_ok();
    if keychain_ok {
        let mut map = read_fallback_secrets(data_dir);
        if map.remove(&key).is_some() {
            let _ = write_fallback_secrets(data_dir, &map);
        }
        return Ok(());
    }
    let mut map = read_fallback_secrets(data_dir);
    map.insert(key, value.to_string());
    write_fallback_secrets(data_dir, &map)
}

fn secret_get(data_dir: &Path, id: &str, field: &str) -> String {
    if let Ok(entry) = keyring_entry(id, field) {
        if let Ok(pw) = entry.get_password() {
            if !pw.is_empty() {
                return pw;
            }
        }
    }
    read_fallback_secrets(data_dir)
        .remove(&secret_key(id, field))
        .unwrap_or_default()
}

fn secret_delete(data_dir: &Path, id: &str, field: &str) {
    if let Ok(entry) = keyring_entry(id, field) {
        let _ = entry.delete_credential();
    }
    let key = secret_key(id, field);
    let mut map = read_fallback_secrets(data_dir);
    if map.remove(&key).is_some() {
        let _ = write_fallback_secrets(data_dir, &map);
    }
}

fn load_meta(data_dir: &Path) -> Vec<RemoteConnection> {
    let path = connections_path(data_dir);
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let mut list: Vec<RemoteConnection> = serde_json::from_str::<Vec<RemoteConnection>>(&text).unwrap_or_default();
    let mut migrated = false;
    for conn in list.iter_mut() {
        // 旧版本明文密码迁移到系统钥匙串；正常启动不读取钥匙串，避免未使用的连接弹出密码/授权框
        if !conn.password.is_empty() {
            let _ = secret_set(data_dir, &conn.id, "password", &conn.password);
            conn.has_password = true;
            migrated = true;
        }
        if !conn.proxy_password.is_empty() {
            let _ = secret_set(data_dir, &conn.id, "proxyPassword", &conn.proxy_password);
            conn.has_proxy_password = true;
            migrated = true;
        }
    }
    if migrated {
        let _ = save_internal(data_dir, &list);
    }
    list
}

/// 仅在真正使用某个远程连接时，才读取该连接的钥匙串密码
fn hydrate_connection(data_dir: &Path, mut conn: RemoteConnection) -> RemoteConnection {
    if conn.password.is_empty() {
        conn.password = secret_get(data_dir, &conn.id, "password");
    }
    if conn.proxy_password.is_empty() {
        conn.proxy_password = secret_get(data_dir, &conn.id, "proxyPassword");
    }
    conn
}

fn load_connection(data_dir: &Path, id: &str) -> Option<RemoteConnection> {
    load_meta(data_dir)
        .into_iter()
        .find(|c| c.id == id)
        .map(|c| hydrate_connection(data_dir, c))
}

fn save_internal(data_dir: &Path, list: &[RemoteConnection]) -> Result<(), AppError> {
    fs::create_dir_all(data_dir).map_err(AppError::from)?;
    let path = connections_path(data_dir);
    let text = serde_json::to_string_pretty(list).map_err(|e| err("IO_ERROR", e.to_string()))?;
    fs::write(&path, text).map_err(AppError::from)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn list_connections(data_dir: &Path) -> Vec<RemoteConnectionPublic> {
    // 只返回配置元数据，不读取任何连接密码（不会触发钥匙串/密码提示）
    load_meta(data_dir).iter().map(|c| c.public()).collect()
}

pub fn save_connection(
    data_dir: &Path,
    input: RemoteConnectionInput,
) -> Result<RemoteConnectionPublic, AppError> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(err("INVALID_ARGS", "连接名称不能为空"));
    }
    if input.host.trim().is_empty() {
        return Err(err("INVALID_ARGS", "主机地址不能为空"));
    }
    let protocol = input.protocol.to_lowercase();
    if !matches!(protocol.as_str(), "sftp" | "ftp" | "ftps" | "smb" | "rsync") {
        return Err(err("INVALID_ARGS", "不支持的远程协议"));
    }
    if (protocol == "smb" || protocol == "rsync") && input.share.trim().is_empty() {
        return Err(err("INVALID_ARGS", "SMB / Rsync 连接需要填写共享或模块名称"));
    }
    let mut list = load_meta(data_dir);
    let existing_idx = input
        .id
        .as_ref()
        .and_then(|id| list.iter().position(|c| &c.id == id));
    let id = input
        .id
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| existing_idx.map(|i| list[i].id.clone()))
        .unwrap_or_else(|| format!("rc-{}", crate::fs_util::now_millis()));
    let old_password = existing_idx
        .map(|i| {
            let id = &list[i].id;
            let meta_pw = list[i].password.clone();
            if !meta_pw.is_empty() {
                meta_pw
            } else {
                secret_get(data_dir, id, "password")
            }
        })
        .unwrap_or_default();
    let password = match input.password {
        Some(p) if !p.is_empty() => p,
        _ => old_password,
    };
    let old_proxy_password = existing_idx
        .map(|i| {
            let id = &list[i].id;
            let meta_pw = list[i].proxy_password.clone();
            if !meta_pw.is_empty() {
                meta_pw
            } else {
                secret_get(data_dir, id, "proxyPassword")
            }
        })
        .unwrap_or_default();
    let proxy_type = input
        .proxy_type
        .unwrap_or_else(|| "none".to_string())
        .to_lowercase();
    let proxy_type = if matches!(proxy_type.as_str(), "socks5" | "http") {
        proxy_type
    } else {
        "none".to_string()
    };
    let proxy_host = input.proxy_host.unwrap_or_default().trim().to_string();
    let proxy_port = input.proxy_port.unwrap_or(0);
    if proxy_type != "none" && (proxy_host.is_empty() || proxy_port == 0) {
        return Err(err("INVALID_ARGS", "启用代理时需要填写代理地址和端口"));
    }
    let proxy_password = match input.proxy_password {
        Some(p) if !p.is_empty() => p,
        _ => old_proxy_password,
    };
    let timeout_seconds = input
        .timeout_seconds
        .unwrap_or(15)
        .clamp(1, 600);
    let has_password = !password.is_empty();
    let has_proxy_password = !proxy_password.is_empty();
    let conn = RemoteConnection {
        id: id.clone(),
        name,
        protocol,
        host: input.host.trim().to_string(),
        port: input.port.unwrap_or(0),
        username: input.username.trim().to_string(),
        password,
        share: input.share.trim().trim_matches('/').to_string(),
        root: input.root.trim().to_string(),
        timeout_seconds,
        proxy_type,
        proxy_host,
        proxy_port,
        proxy_username: input.proxy_username.unwrap_or_default().trim().to_string(),
        has_password,
        has_proxy_password,
        proxy_password,
    };
    secret_set(data_dir, &conn.id, "password", &conn.password)?;
    secret_set(data_dir, &conn.id, "proxyPassword", &conn.proxy_password)?;
    if let Some(i) = existing_idx {
        list[i] = conn.clone();
    } else {
        list.push(conn.clone());
    }
    save_internal(data_dir, &list)?;
    Ok(conn.public())
}

pub fn delete_connection(data_dir: &Path, id: &str) -> Result<(), AppError> {
    let mut list = load_meta(data_dir);
    list.retain(|c| c.id != id);
    secret_delete(data_dir, id, "password");
    secret_delete(data_dir, id, "proxyPassword");
    save_internal(data_dir, &list)
}

pub fn duplicate_connection(
    data_dir: &Path,
    id: &str,
) -> Result<RemoteConnectionPublic, AppError> {
    let mut list = load_meta(data_dir);
    let Some(src) = list.iter().find(|c| c.id == id).cloned() else {
        return Err(err("NOT_FOUND", "远程连接不存在"));
    };
    let src = hydrate_connection(data_dir, src);
    let base_name = src.name.clone();
    let mut name = format!("{} 副本", base_name);
    let mut n = 2;
    while list.iter().any(|c| c.name == name) {
        name = format!("{} 副本 {}", base_name, n);
        n += 1;
    }
    let mut copy = src;
    copy.id = format!("rc-{}", crate::fs_util::now_millis());
    copy.name = name;
    let _ = secret_set(data_dir, &copy.id, "password", &copy.password);
    let _ = secret_set(data_dir, &copy.id, "proxyPassword", &copy.proxy_password);
    let out = copy.public();
    list.push(copy);
    save_internal(data_dir, &list)?;
    Ok(out)
}

fn get_conn(data_dir: &Path, id: &str) -> Result<RemoteConnection, AppError> {
    load_connection(data_dir, id).ok_or_else(|| err("NOT_FOUND", "远程连接不存在"))
}

/* ---------------- 超时与代理（SOCKS5 / HTTP CONNECT） ---------------- */

#[derive(Clone, Debug)]
struct NetConfig {
    timeout: std::time::Duration,
    proxy_type: String,
    proxy_host: String,
    proxy_port: u16,
    proxy_username: String,
    proxy_password: String,
}

impl RemoteConnection {
    fn net_config(&self) -> NetConfig {
        NetConfig {
            timeout: self.timeout(),
            proxy_type: if self.has_proxy() {
                self.proxy_type.clone()
            } else {
                "none".to_string()
            },
            proxy_host: self.proxy_host.clone(),
            proxy_port: self.proxy_port,
            proxy_username: self.proxy_username.clone(),
            proxy_password: self.proxy_password.clone(),
        }
    }
}

fn resolve_socket(host: &str, port: u16) -> std::io::Result<std::net::SocketAddr> {
    use std::net::ToSocketAddrs;
    let mut addrs = (host, port).to_socket_addrs()?;
    addrs
        .next()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "无法解析主机地址"))
}

fn apply_stream_timeout(stream: &std::net::TcpStream, timeout: std::time::Duration) {
    if !timeout.is_zero() {
        let _ = stream.set_read_timeout(Some(timeout));
        let _ = stream.set_write_timeout(Some(timeout));
    } else {
        let _ = stream.set_read_timeout(None);
        let _ = stream.set_write_timeout(None);
    }
}

fn proxy_tunnel(
    cfg: &NetConfig,
    target_host: &str,
    target_port: u16,
) -> std::io::Result<std::net::TcpStream> {
    use std::io::{Read, Write};
    use std::net::{IpAddr, TcpStream};
    let proxy_addr = resolve_socket(&cfg.proxy_host, cfg.proxy_port)?;
    let mut stream = TcpStream::connect_timeout(&proxy_addr, cfg.timeout)?;
    apply_stream_timeout(&stream, cfg.timeout);
    if cfg.proxy_type == "socks5" {
        let use_auth = !cfg.proxy_username.is_empty();
        let methods: Vec<u8> = if use_auth {
            vec![0x05, 0x02, 0x00, 0x02]
        } else {
            vec![0x05, 0x01, 0x00]
        };
        stream.write_all(&methods)?;
        let mut resp = [0u8; 2];
        stream.read_exact(&mut resp)?;
        if resp[0] != 0x05 {
            return Err(std::io::Error::other("SOCKS5 代理响应无效"));
        }
        if resp[1] == 0x02 {
            let u = cfg.proxy_username.as_bytes();
            let p = cfg.proxy_password.as_bytes();
            if u.len() > 255 || p.len() > 255 {
                return Err(std::io::Error::other("SOCKS5 代理用户名或密码过长"));
            }
            let mut auth = Vec::with_capacity(3 + u.len() + p.len());
            auth.push(0x01);
            auth.push(u.len() as u8);
            auth.extend_from_slice(u);
            auth.push(p.len() as u8);
            auth.extend_from_slice(p);
            stream.write_all(&auth)?;
            let mut ar = [0u8; 2];
            stream.read_exact(&mut ar)?;
            if ar[1] != 0x00 {
                return Err(std::io::Error::other("SOCKS5 代理认证失败"));
            }
        } else if resp[1] != 0x00 {
            return Err(std::io::Error::other("SOCKS5 代理不支持当前认证方式"));
        }
        let mut req = vec![0x05u8, 0x01, 0x00];
        if let Ok(ip) = target_host.parse::<IpAddr>() {
            match ip {
                IpAddr::V4(v4) => {
                    req.push(0x01);
                    req.extend_from_slice(&v4.octets());
                }
                IpAddr::V6(v6) => {
                    req.push(0x04);
                    req.extend_from_slice(&v6.octets());
                }
            }
        } else {
            let h = target_host.as_bytes();
            if h.len() > 255 {
                return Err(std::io::Error::other("目标主机名过长"));
            }
            req.push(0x03);
            req.push(h.len() as u8);
            req.extend_from_slice(h);
        }
        req.extend_from_slice(&target_port.to_be_bytes());
        stream.write_all(&req)?;
        let mut head = [0u8; 4];
        stream.read_exact(&mut head)?;
        if head[0] != 0x05 || head[1] != 0x00 {
            return Err(std::io::Error::other(format!(
                "SOCKS5 连接目标失败（错误码 {}）",
                head[1]
            )));
        }
        match head[3] {
            0x01 => {
                let mut skip = [0u8; 6];
                stream.read_exact(&mut skip)?;
            }
            0x04 => {
                let mut skip = [0u8; 18];
                stream.read_exact(&mut skip)?;
            }
            0x03 => {
                let mut l = [0u8; 1];
                stream.read_exact(&mut l)?;
                let mut skip = vec![0u8; l[0] as usize + 2];
                stream.read_exact(&mut skip)?;
            }
            _ => return Err(std::io::Error::other("SOCKS5 代理地址类型无效")),
        }
        return Ok(stream);
    }

    let mut req = format!(
        "CONNECT {}:{} HTTP/1.1\r\nHost: {}:{}\r\nProxy-Connection: Keep-Alive\r\n",
        target_host, target_port, target_host, target_port
    );
    if !cfg.proxy_username.is_empty() || !cfg.proxy_password.is_empty() {
        let token = base64::engine::general_purpose::STANDARD
            .encode(format!("{}:{}", cfg.proxy_username, cfg.proxy_password));
        req.push_str(&format!("Proxy-Authorization: Basic {}\r\n", token));
    }
    req.push_str("\r\n");
    stream.write_all(req.as_bytes())?;
    let mut buf = Vec::with_capacity(256);
    let mut byte = [0u8; 1];
    loop {
        stream.read_exact(&mut byte)?;
        buf.push(byte[0]);
        if buf.len() > 16 * 1024 {
            return Err(std::io::Error::other("代理响应头过长"));
        }
        if buf.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let head = String::from_utf8_lossy(&buf);
    let first = head.lines().next().unwrap_or("");
    let ok = first
        .split_whitespace()
        .nth(1)
        .map(|c| c.starts_with('2'))
        .unwrap_or(false);
    if !ok {
        return Err(std::io::Error::other(format!(
            "HTTP 代理 CONNECT 失败: {}",
            first.trim()
        )));
    }
    Ok(stream)
}

fn connect_via_cfg(
    cfg: &NetConfig,
    host: &str,
    port: u16,
) -> std::io::Result<std::net::TcpStream> {
    use std::net::TcpStream;
    if cfg.proxy_type == "socks5" || cfg.proxy_type == "http" {
        return proxy_tunnel(cfg, host, port);
    }
    let addr = resolve_socket(host, port)?;
    let stream = TcpStream::connect_timeout(&addr, cfg.timeout)?;
    apply_stream_timeout(&stream, cfg.timeout);
    Ok(stream)
}

fn connect_tcp(
    conn: &RemoteConnection,
    host: &str,
    port: u16,
) -> Result<std::net::TcpStream, AppError> {
    let cfg = conn.net_config();
    connect_via_cfg(&cfg, host, port)
        .map_err(|e| err("REMOTE_ERROR", format!("连接失败或超时: {}", e)))
}

/// 本地 TCP 转发器：把 smb / rsync 等不支持代理的协议通过 SOCKS5/HTTP 代理转发
fn local_forward_port(
    conn: &RemoteConnection,
    target_host: &str,
    target_port: u16,
) -> Result<u16, AppError> {
    use std::collections::HashMap;
    use std::net::TcpListener;
    use std::sync::{Mutex, OnceLock};
    static MAP: OnceLock<Mutex<HashMap<String, u16>>> = OnceLock::new();
    let key = format!(
        "{}|{}|{}|{}|{}|{}:{}",
        conn.proxy_type,
        conn.proxy_host,
        conn.proxy_port,
        conn.proxy_username,
        conn.proxy_password,
        target_host,
        target_port
    );
    let map = MAP.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = map.lock() {
        if let Some(p) = guard.get(&key) {
            return Ok(*p);
        }
    }
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| err("IO_ERROR", format!("启动本地代理转发失败: {}", e)))?;
    let local_port = listener
        .local_addr()
        .map_err(|e| err("IO_ERROR", e.to_string()))?
        .port();
    let cfg = conn.net_config();
    let th = target_host.to_string();
    let tp = target_port;
    std::thread::spawn(move || {
        for incoming in listener.incoming() {
            let Ok(mut client) = incoming else { continue };
            let cfg = cfg.clone();
            let th = th.clone();
            std::thread::spawn(move || {
                let Ok(mut upstream) = connect_via_cfg(&cfg, &th, tp) else {
                    return;
                };
                let Ok(mut c2) = client.try_clone() else { return };
                let Ok(mut u2) = upstream.try_clone() else { return };
                let t1 = std::thread::spawn(move || {
                    let _ = std::io::copy(&mut client, &mut upstream);
                    let _ = upstream.shutdown(std::net::Shutdown::Write);
                });
                let _ = std::io::copy(&mut u2, &mut c2);
                let _ = c2.shutdown(std::net::Shutdown::Write);
                let _ = t1.join();
            });
        }
    });
    if let Ok(mut guard) = map.lock() {
        guard.insert(key, local_port);
    }
    Ok(local_port)
}

/* ---------------- SFTP ---------------- */

fn sftp_connect(conn: &RemoteConnection) -> Result<(ssh2::Session, ssh2::Sftp), AppError> {
    let tcp = connect_tcp(conn, &conn.host, conn.default_port())?;
    let mut sess = ssh2::Session::new().map_err(|e| err("REMOTE_ERROR", e.to_string()))?;
    sess.set_tcp_stream(tcp);
    sess.set_timeout(conn.timeout_secs().saturating_mul(1000));
    sess.handshake().map_err(|e| err("REMOTE_ERROR", format!("SSH 握手失败或超时: {}", e)))?;
    sess.userauth_password(&conn.username, &conn.password)
        .map_err(|e| err("REMOTE_AUTH", format!("SFTP 认证失败或超时: {}", e)))?;
    if !sess.authenticated() {
        return Err(err("REMOTE_AUTH", "SFTP 认证失败"));
    }
    let sftp = sess.sftp().map_err(|e| err("REMOTE_ERROR", format!("SFTP 初始化失败: {}", e)))?;
    Ok((sess, sftp))
}

fn sftp_list(conn: &RemoteConnection, rel: &str) -> Result<Vec<RemoteEntry>, AppError> {
    let (_sess, sftp) = sftp_connect(conn)?;
    let target = combine_root(&conn.root, rel);
    let items = sftp
        .readdir(Path::new(&target))
        .map_err(|e| err("REMOTE_ERROR", format!("读取远程目录失败: {}", e)))?;
    let mut out = Vec::new();
    for (path, stat) in items {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if name.is_empty() || name == "." || name == ".." {
            continue;
        }
        out.push(RemoteEntry {
            extension: ext_of(&name),
            is_dir: stat.is_dir(),
            is_symlink: stat.file_type().is_symlink(),
            size: stat.size.unwrap_or(0),
            modified: stat.mtime.map(|v| v as i64 * 1000).unwrap_or(0),
            readonly: stat
                .perm
                .map(|p| p & 0o222 == 0)
                .unwrap_or(false),
            name,
        });
    }
    Ok(out)
}

fn sftp_create_dir(conn: &RemoteConnection, rel: &str) -> Result<(), AppError> {
    let (_sess, sftp) = sftp_connect(conn)?;
    let target = combine_root(&conn.root, rel);
    sftp.mkdir(Path::new(&target), 0o755)
        .map_err(|e| err("REMOTE_ERROR", format!("创建远程文件夹失败: {}", e)))
}

fn sftp_rename(conn: &RemoteConnection, rel: &str, new_name: &str) -> Result<(), AppError> {
    let (_sess, sftp) = sftp_connect(conn)?;
    let from = combine_root(&conn.root, rel);
    let to_rel = join_rel(&parent_rel(rel), new_name);
    let to = combine_root(&conn.root, &to_rel);
    sftp.rename(Path::new(&from), Path::new(&to), None)
        .map_err(|e| err("REMOTE_ERROR", format!("远程重命名失败: {}", e)))
}

fn sftp_delete_one(sftp: &ssh2::Sftp, path: &Path) -> Result<(), AppError> {
    let stat = sftp
        .lstat(path)
        .map_err(|e| err("REMOTE_ERROR", format!("读取远程项目失败: {}", e)))?;
    if stat.is_dir() {
        let items = sftp
            .readdir(path)
            .map_err(|e| err("REMOTE_ERROR", format!("读取远程目录失败: {}", e)))?;
        for (child, _) in items {
            let name = child
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if name == "." || name == ".." || name.is_empty() {
                continue;
            }
            sftp_delete_one(sftp, &child)?;
        }
        sftp.rmdir(path)
            .map_err(|e| err("REMOTE_ERROR", format!("删除远程文件夹失败: {}", e)))
    } else {
        sftp.unlink(path)
            .map_err(|e| err("REMOTE_ERROR", format!("删除远程文件失败: {}", e)))
    }
}

fn sftp_delete(conn: &RemoteConnection, rels: &[String]) -> Result<(), AppError> {
    let (_sess, sftp) = sftp_connect(conn)?;
    for rel in rels {
        let path = combine_root(&conn.root, rel);
        sftp_delete_one(&sftp, Path::new(&path))?;
    }
    Ok(())
}

fn sftp_upload_one(sftp: &ssh2::Sftp, local: &Path, remote: &Path) -> Result<(), AppError> {
    let md = fs::metadata(local).map_err(AppError::from)?;
    if md.is_dir() {
        let _ = sftp.mkdir(remote, 0o755);
        for item in fs::read_dir(local).map_err(AppError::from)? {
            let item = item.map_err(AppError::from)?;
            let child_remote = remote.join(item.file_name());
            sftp_upload_one(sftp, &item.path(), &child_remote)?;
        }
    } else {
        let mut src = fs::File::open(local).map_err(AppError::from)?;
        let mut dst = sftp
            .create(remote)
            .map_err(|e| err("REMOTE_ERROR", format!("创建远程文件失败: {}", e)))?;
        std::io::copy(&mut src, &mut dst)
            .map_err(|e| err("REMOTE_ERROR", format!("上传失败: {}", e)))?;
    }
    Ok(())
}

fn sftp_upload(conn: &RemoteConnection, local_paths: &[String], rel_dir: &str) -> Result<(), AppError> {
    let (_sess, sftp) = sftp_connect(conn)?;
    let dest = combine_root(&conn.root, rel_dir);
    let _ = sftp.mkdir(Path::new(&dest), 0o755);
    for lp in local_paths {
        let local = Path::new(lp);
        let Some(name) = local.file_name() else { continue };
        let remote = Path::new(&dest).join(name);
        sftp_upload_one(&sftp, local, &remote)?;
    }
    Ok(())
}

fn sftp_download_one(sftp: &ssh2::Sftp, remote: &Path, local: &Path) -> Result<(), AppError> {
    let stat = sftp
        .lstat(remote)
        .map_err(|e| err("REMOTE_ERROR", format!("读取远程项目失败: {}", e)))?;
    if stat.is_dir() {
        fs::create_dir_all(local).map_err(AppError::from)?;
        let items = sftp
            .readdir(remote)
            .map_err(|e| err("REMOTE_ERROR", format!("读取远程目录失败: {}", e)))?;
        for (child, _) in items {
            let name = child
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if name.is_empty() || name == "." || name == ".." {
                continue;
            }
            sftp_download_one(sftp, &child, &local.join(&name))?;
        }
    } else {
        if let Some(parent) = local.parent() {
            fs::create_dir_all(parent).map_err(AppError::from)?;
        }
        let mut src = sftp
            .open(remote)
            .map_err(|e| err("REMOTE_ERROR", format!("打开远程文件失败: {}", e)))?;
        let mut dst = fs::File::create(local).map_err(AppError::from)?;
        std::io::copy(&mut src, &mut dst)
            .map_err(|e| err("REMOTE_ERROR", format!("下载失败: {}", e)))?;
    }
    Ok(())
}

fn sftp_download(conn: &RemoteConnection, rels: &[String], local_dir: &str) -> Result<(), AppError> {
    let (_sess, sftp) = sftp_connect(conn)?;
    let dest = Path::new(local_dir);
    fs::create_dir_all(dest).map_err(AppError::from)?;
    for rel in rels {
        let remote = combine_root(&conn.root, rel);
        let name = clean_rel(rel)
            .trim_start_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("item")
            .to_string();
        sftp_download_one(&sftp, Path::new(&remote), &dest.join(name))?;
    }
    Ok(())
}

fn sftp_fetch_temp(conn: &RemoteConnection, rel: &str, cache_dir: &Path) -> Result<String, AppError> {
    let (_sess, sftp) = sftp_connect(conn)?;
    let remote = combine_root(&conn.root, rel);
    let name = clean_rel(rel)
        .trim_start_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("file")
        .to_string();
    let dir = cache_dir.join("remote-cache").join(&conn.id);
    fs::create_dir_all(&dir).map_err(AppError::from)?;
    let local = dir.join(&name);
    sftp_download_one(&sftp, Path::new(&remote), &local)?;
    Ok(crate::fs_util::normalize_display_path(&local))
}

/* ---------------- FTP / FTPS ---------------- */

type FtpClient = suppaftp::NativeTlsFtpStream;

fn ftp_connect(conn: &RemoteConnection) -> Result<FtpClient, AppError> {
    let port = conn.default_port();
    let stream = connect_tcp(conn, &conn.host, port)?;
    let cfg = conn.net_config();
    let mut ftp = FtpClient::connect_with_stream(stream)
        .map_err(|e| err("REMOTE_ERROR", format!("FTP 连接或响应超时: {}", e)))?;
    let passive_cfg = cfg.clone();
    ftp = ftp.passive_stream_builder(move |addr| {
        connect_via_cfg(&passive_cfg, &addr.ip().to_string(), addr.port())
            .map_err(suppaftp::FtpError::ConnectionError)
    });
    if conn.protocol == "ftps" {
        let connector = native_tls::TlsConnector::builder()
            .danger_accept_invalid_certs(true)
            .build()
            .map_err(|e| err("REMOTE_ERROR", e.to_string()))?;
        ftp = ftp
            .into_secure(suppaftp::NativeTlsConnector::from(connector), &conn.host)
            .map_err(|e| err("REMOTE_ERROR", format!("FTPS 握手失败: {}", e)))?;
    }
    ftp.login(&conn.username, &conn.password)
        .map_err(|e| err("REMOTE_AUTH", format!("FTP 登录失败: {}", e)))?;
    let _ = ftp.transfer_type(suppaftp::types::FileType::Binary);
    Ok(ftp)
}

fn ftp_cwd_path(conn: &RemoteConnection, rel: &str) -> String {
    combine_root(&conn.root, rel)
}

fn ftp_cwd(ftp: &mut FtpClient, path: &str) -> Result<(), AppError> {
    ftp.cwd(path)
        .map_err(|e| err("REMOTE_ERROR", format!("切换远程目录失败: {}", e)))
}

fn ftp_list(conn: &RemoteConnection, rel: &str) -> Result<Vec<RemoteEntry>, AppError> {
    use std::time::UNIX_EPOCH;
    use suppaftp::list::{File as FtpListFile, ListParser};
    let mut ftp = ftp_connect(conn)?;
    let path = ftp_cwd_path(conn, rel);
    ftp_cwd(&mut ftp, &path)?;
    let lines = match ftp.mlsd(None) {
        Ok(v) if !v.is_empty() => v,
        _ => ftp
            .list(None)
            .map_err(|e| err("REMOTE_ERROR", format!("读取远程目录失败: {}", e)))?,
    };
    let mut out = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        let parsed: Option<FtpListFile> = if trimmed.contains("type=") {
            ListParser::parse_mlsd(trimmed).ok()
        } else {
            ListParser::parse_posix(trimmed)
                .or_else(|_| ListParser::parse_dos(trimmed))
                .or_else(|_| ListParser::parse_mlsd(trimmed))
                .ok()
        };
        let Some(f) = parsed else { continue };
        let name = f.name().to_string();
        if name.is_empty() || name == "." || name == ".." {
            continue;
        }
        let modified = f
            .modified()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        out.push(RemoteEntry {
            extension: ext_of(&name),
            is_dir: f.is_directory(),
            is_symlink: f.is_symlink(),
            size: if f.is_directory() { 0 } else { f.size() as u64 },
            modified,
            readonly: false,
            name,
        });
    }
    let _ = ftp.quit();
    Ok(out)
}

fn ftp_create_dir(conn: &RemoteConnection, rel: &str) -> Result<(), AppError> {
    let mut ftp = ftp_connect(conn)?;
    let path = ftp_cwd_path(conn, rel);
    ftp.mkdir(&path)
        .map_err(|e| err("REMOTE_ERROR", format!("创建远程文件夹失败: {}", e)))?;
    let _ = ftp.quit();
    Ok(())
}

fn ftp_rename(conn: &RemoteConnection, rel: &str, new_name: &str) -> Result<(), AppError> {
    let mut ftp = ftp_connect(conn)?;
    let from = ftp_cwd_path(conn, rel);
    let to = ftp_cwd_path(conn, &join_rel(&parent_rel(rel), new_name));
    ftp.rename(&from, &to)
        .map_err(|e| err("REMOTE_ERROR", format!("远程重命名失败: {}", e)))?;
    let _ = ftp.quit();
    Ok(())
}

fn ftp_delete_path(ftp: &mut FtpClient, conn: &RemoteConnection, rel: &str) -> Result<(), AppError> {
    let is_dir = ftp_list(conn, rel).is_ok();
    if is_dir {
        let entries = ftp_list(conn, rel).unwrap_or_default();
        for e in entries {
            ftp_delete_path(ftp, conn, &join_rel(rel, &e.name))?;
        }
        let path = ftp_cwd_path(conn, rel);
        ftp.rmdir(&path)
            .map_err(|e| err("REMOTE_ERROR", format!("删除远程文件夹失败: {}", e)))?;
    } else {
        let parent = ftp_cwd_path(conn, &parent_rel(rel));
        let name = clean_rel(rel)
            .trim_start_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_string();
        ftp_cwd(ftp, &parent)?;
        ftp.rm(&name)
            .map_err(|e| err("REMOTE_ERROR", format!("删除远程文件失败: {}", e)))?;
    }
    Ok(())
}

fn ftp_delete(conn: &RemoteConnection, rels: &[String]) -> Result<(), AppError> {
    let mut ftp = ftp_connect(conn)?;
    for rel in rels {
        ftp_delete_path(&mut ftp, conn, rel)?;
    }
    let _ = ftp.quit();
    Ok(())
}

fn ftp_upload(
    conn: &RemoteConnection,
    local_paths: &[String],
    rel_dir: &str,
) -> Result<(), AppError> {
    let mut ftp = ftp_connect(conn)?;
    fn upload_one(
        ftp: &mut FtpClient,
        conn: &RemoteConnection,
        local: &Path,
        rel_dir: &str,
    ) -> Result<(), AppError> {
        let md = fs::metadata(local).map_err(AppError::from)?;
        let name = local
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "item".to_string());
        let dest_rel = join_rel(rel_dir, &name);
        if md.is_dir() {
            let dest_path = ftp_cwd_path(conn, &dest_rel);
            let _ = ftp.mkdir(&dest_path);
            for item in fs::read_dir(local).map_err(AppError::from)? {
                let item = item.map_err(AppError::from)?;
                upload_one(ftp, conn, &item.path(), &dest_rel)?;
            }
        } else {
            let parent = ftp_cwd_path(conn, rel_dir);
            ftp_cwd(ftp, &parent)?;
            let mut file = fs::File::open(local).map_err(AppError::from)?;
            ftp.put_file(&name, &mut file)
                .map_err(|e| err("REMOTE_ERROR", format!("上传失败: {}", e)))?;
        }
        Ok(())
    }
    let dir = ftp_cwd_path(conn, rel_dir);
    let _ = ftp.mkdir(&dir);
    for lp in local_paths {
        upload_one(&mut ftp, conn, Path::new(lp), rel_dir)?;
    }
    let _ = ftp.quit();
    Ok(())
}

fn ftp_download_one(
    ftp: &mut FtpClient,
    conn: &RemoteConnection,
    rel: &str,
    local: &Path,
) -> Result<(), AppError> {
    if let Ok(entries) = ftp_list(conn, rel) {
        fs::create_dir_all(local).map_err(AppError::from)?;
        for e in entries {
            ftp_download_one(ftp, conn, &join_rel(rel, &e.name), &local.join(&e.name))?;
        }
        return Ok(());
    }
    let parent = ftp_cwd_path(conn, &parent_rel(rel));
    let name = clean_rel(rel)
        .trim_start_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string();
    ftp_cwd(ftp, &parent)?;
    if let Some(p) = local.parent() {
        fs::create_dir_all(p).map_err(AppError::from)?;
    }
    let mut out = fs::File::create(local).map_err(AppError::from)?;
    ftp.retr(&name, |reader| {
        std::io::copy(reader, &mut out).map(|_| ()).map_err(|e| {
            suppaftp::FtpError::ConnectionError(e)
        })
    })
    .map_err(|e| err("REMOTE_ERROR", format!("下载失败: {}", e)))?;
    Ok(())
}

fn ftp_download(
    conn: &RemoteConnection,
    rels: &[String],
    local_dir: &str,
) -> Result<(), AppError> {
    let mut ftp = ftp_connect(conn)?;
    let dest = Path::new(local_dir);
    fs::create_dir_all(dest).map_err(AppError::from)?;
    for rel in rels {
        let name = clean_rel(rel)
            .trim_start_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("item")
            .to_string();
        ftp_download_one(&mut ftp, conn, rel, &dest.join(name))?;
    }
    let _ = ftp.quit();
    Ok(())
}

fn ftp_fetch_temp(conn: &RemoteConnection, rel: &str, cache_dir: &Path) -> Result<String, AppError> {
    let mut ftp = ftp_connect(conn)?;
    let name = clean_rel(rel)
        .trim_start_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("file")
        .to_string();
    let dir = cache_dir.join("remote-cache").join(&conn.id);
    fs::create_dir_all(&dir).map_err(AppError::from)?;
    let local = dir.join(&name);
    ftp_download_one(&mut ftp, conn, rel, &local)?;
    let _ = ftp.quit();
    Ok(crate::fs_util::normalize_display_path(&local))
}

/* ---------------- SMB ---------------- */

async fn smb_close_resource(res: smb::Resource) {
    match res {
        smb::Resource::File(f) => {
            let _ = f.close().await;
        }
        smb::Resource::Directory(d) => {
            let _ = d.close().await;
        }
        _ => {}
    }
}

fn smb_rt() -> &'static tokio::runtime::Runtime {
    use std::sync::OnceLock;
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("create tokio runtime for smb")
    })
}

fn smb_err(e: impl std::fmt::Display) -> AppError {
    let msg = e.to_string();
    if msg.to_lowercase().contains("logon")
        || msg.to_lowercase().contains("auth")
        || msg.to_lowercase().contains("access_denied")
        || msg.to_lowercase().contains("access denied")
    {
        err("REMOTE_AUTH", format!("SMB 认证失败: {}", msg))
    } else {
        err("REMOTE_ERROR", format!("SMB 操作失败: {}", msg))
    }
}

async fn smb_connect(conn: &RemoteConnection) -> Result<(smb::Client, smb::UncPath), AppError> {
    use std::str::FromStr;
    let mut config = smb::ClientConfig::default();
    config.connection.auth_methods.kerberos = false;
    config.connection.auth_methods.ntlm = true;
    config.connection.timeout = Some(conn.timeout());
    let share = conn.share.trim().trim_matches('/');
    if share.is_empty() {
        return Err(err("INVALID_ARGS", "SMB 共享名称不能为空"));
    }
    let (connect_host, local_port) = if conn.has_proxy() {
        let lp = local_forward_port(conn, &conn.host, conn.default_port())?;
        ("127.0.0.1".to_string(), Some(lp))
    } else {
        (conn.host.clone(), None)
    };
    config.connection.port = local_port.or(if conn.port != 0 { Some(conn.port) } else { None });
    let client = smb::Client::new(config);
    let unc = smb::UncPath::from_str(&format!(r"\\{}\{}", connect_host, share)).map_err(smb_err)?;
    client
        .share_connect(&unc, &conn.username, conn.password.clone())
        .await
        .map_err(smb_err)?;
    Ok((client, unc))
}

fn smb_path(conn: &RemoteConnection, share: &smb::UncPath, rel: &str) -> smb::UncPath {
    let r = conn.root.trim().trim_matches('/');
    let rel_clean = clean_rel(rel);
    let rel_trim = rel_clean.trim_start_matches('/');
    let combined = match (r.is_empty(), rel_trim.is_empty()) {
        (true, true) => String::new(),
        (false, true) => r.to_string(),
        (true, false) => rel_trim.to_string(),
        (false, false) => format!("{}/{}", r, rel_trim),
    };
    if combined.is_empty() {
        share.clone()
    } else {
        share.clone().with_path(&combined)
    }
}

fn smb_rel_in_share(conn: &RemoteConnection, rel: &str) -> String {
    let r = conn.root.trim().trim_matches('/');
    let rel_clean = clean_rel(rel);
    let rel_trim = rel_clean.trim_start_matches('/');
    match (r.is_empty(), rel_trim.is_empty()) {
        (true, true) => String::new(),
        (false, true) => r.to_string(),
        (true, false) => rel_trim.to_string(),
        (false, false) => format!("{}/{}", r, rel_trim),
    }
}

fn smb_list(conn: &RemoteConnection, rel: &str) -> Result<Vec<RemoteEntry>, AppError> {
    smb_rt().block_on(smb_list_async(conn, rel))
}

async fn smb_list_async(conn: &RemoteConnection, rel: &str) -> Result<Vec<RemoteEntry>, AppError> {
    use futures_util::StreamExt;
    use smb::{Directory, FileCreateArgs, FileDirectoryInformation};
    use std::sync::Arc;
    use std::time::{SystemTime, UNIX_EPOCH};
    {
        let (client, share) = smb_connect(conn).await?;
        let path = smb_path(conn, &share, rel);
        let directory = client
            .create_file(&path, &FileCreateArgs::make_list_dir())
            .await
            .map_err(smb_err)?
            .unwrap_dir();
        let directory = Arc::new(directory);
        let mut stream = Directory::query::<FileDirectoryInformation>(&directory, "*")
            .await
            .map_err(smb_err)?;
        let mut out = Vec::new();
        while let Some(item) = stream.next().await {
            let e = item.map_err(smb_err)?;
            let name = e.file_name.to_string();
            if name.is_empty() || name == "." || name == ".." {
                continue;
            }
            let modified = SystemTime::from(e.last_write_time)
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            out.push(RemoteEntry {
                extension: ext_of(&name),
                is_dir: e.file_attributes.directory(),
                is_symlink: false,
                size: if e.file_attributes.directory() { 0 } else { e.end_of_file },
                modified,
                readonly: e.file_attributes.readonly(),
                name,
            });
        }
        let _ = directory.close().await;
        let _ = client.close().await;
        Ok(out)
    }
}

fn smb_create_dir(conn: &RemoteConnection, rel: &str) -> Result<(), AppError> {
    use smb::{CreateOptions, FileAttributes, FileCreateArgs};
    smb_rt().block_on(async {
        let (client, share) = smb_connect(conn).await?;
        let path = smb_path(conn, &share, rel);
        let args = FileCreateArgs::make_create_new(
            FileAttributes::new().with_directory(true),
            CreateOptions::new().with_directory_file(true),
        );
        let res = client.create_file(&path, &args).await.map_err(smb_err)?;
        smb_close_resource(res).await;
        let _ = client.close().await;
        Ok(())
    })
}

fn smb_rename(conn: &RemoteConnection, rel: &str, new_name: &str) -> Result<(), AppError> {
    use smb::binrw_util::prelude::SizedWideString;
    use smb::{FileAccessMask, FileCreateArgs, FileRenameInformation};
    smb_rt().block_on(async {
        let (client, share) = smb_connect(conn).await?;
        let path = smb_path(conn, &share, rel);
        let args = FileCreateArgs::make_open_existing(
            FileAccessMask::new().with_delete(true).with_generic_read(true),
        );
        let file = client
            .create_file(&path, &args)
            .await
            .map_err(smb_err)?
            .unwrap_file();
        let target_rel = join_rel(&parent_rel(rel), new_name);
        let target_in_share = smb_rel_in_share(conn, &target_rel);
        file.set_info(FileRenameInformation {
            replace_if_exists: true.into(),
            root_directory: 0,
            file_name: SizedWideString::from(target_in_share.as_str()),
        })
        .await
        .map_err(smb_err)?;
        let _ = file.close().await;
        let _ = client.close().await;
        Ok(())
    })
}

async fn smb_delete_path(
    client: &smb::Client,
    share: &smb::UncPath,
    conn: &RemoteConnection,
    rel: &str,
    is_dir: bool,
) -> Result<(), AppError> {
    use smb::{CreateOptions, FileAccessMask, FileCreateArgs};
    let path = smb_path(conn, share, rel);
    let mut args = FileCreateArgs::make_open_existing(
        FileAccessMask::new().with_delete(true).with_generic_read(true),
    );
    if is_dir {
        args = args.with_options(CreateOptions::new().with_directory_file(true));
    }
    let res = client.create_file(&path, &args).await.map_err(smb_err)?;
    match res {
        smb::Resource::Directory(d) => {
            // Directory also supports set_info through Deref to ResourceHandle? use mark_for_deletion via ResourceHandle? 
            // ResourceHandle methods are on Resource enum wrapper; Directory derefs to ResourceHandle.
            // Reopen through client for deletion using tree? Simpler use OpenExisting Dir handle method.
            // Directory is a resource; call mark_for_deletion through handle deref.
            let arc = d;
            arc.mark_for_deletion().await.map_err(smb_err)?;
            let _ = arc.close().await;
        }
        smb::Resource::File(f) => {
            f.mark_for_deletion().await.map_err(smb_err)?;
            let _ = f.close().await;
        }
        _ => {}
    }
    Ok(())
}

fn smb_delete(conn: &RemoteConnection, rels: &[String]) -> Result<(), AppError> {
    use futures_util::StreamExt;
    use smb::{Directory, FileCreateArgs, FileDirectoryInformation};
    use std::sync::Arc;
    smb_rt().block_on(async {
        let (client, share) = smb_connect(conn).await?;
        async fn delete_rec(
            client: &smb::Client,
            share: &smb::UncPath,
            conn: &RemoteConnection,
            rel: &str,
            is_dir: bool,
        ) -> Result<(), AppError> {
            if is_dir {
                let path = smb_path(conn, share, rel);
                let directory = client
                    .create_file(&path, &FileCreateArgs::make_list_dir())
                    .await
                    .map_err(smb_err)?
                    .unwrap_dir();
                let directory = Arc::new(directory);
                let mut children = Vec::new();
                if let Ok(mut stream) =
                    Directory::query::<FileDirectoryInformation>(&directory, "*").await
                {
                    while let Some(item) = stream.next().await {
                        if let Ok(e) = item {
                            let name = e.file_name.to_string();
                            if !name.is_empty() && name != "." && name != ".." {
                                children.push((name, e.file_attributes.directory()));
                            }
                        }
                    }
                }
                let _ = directory.close().await;
                for (name, child_dir) in children {
                    let child_rel = join_rel(rel, &name);
                    Box::pin(delete_rec(client, share, conn, &child_rel, child_dir)).await?;
                }
            }
            smb_delete_path(client, share, conn, rel, is_dir).await
        }
        for rel in rels {
            // detect type via listing
            let is_dir = smb_list_async(conn, rel).await.is_ok();
            delete_rec(&client, &share, conn, rel, is_dir).await?;
        }
        let _ = client.close().await;
        Ok(())
    })
}

#[async_recursion::async_recursion]
async fn smb_upload_one(
    client: &smb::Client,
    share: &smb::UncPath,
    conn: &RemoteConnection,
    local: &Path,
    dest_rel: &str,
) -> Result<(), AppError> {
    use smb::{CreateOptions, FileAttributes, FileCreateArgs, WriteAt};
    let md = fs::metadata(local).map_err(AppError::from)?;
    if md.is_dir() {
        let args = FileCreateArgs::make_create_new(
            FileAttributes::new().with_directory(true),
            CreateOptions::new().with_directory_file(true),
        );
        let path = smb_path(conn, share, dest_rel);
        if let Ok(res) = client.create_file(&path, &args).await {
            smb_close_resource(res).await;
        }
        for item in fs::read_dir(local).map_err(AppError::from)? {
            let item = item.map_err(AppError::from)?;
            let name = item.file_name().to_string_lossy().to_string();
            let child_rel = join_rel(dest_rel, &name);
            smb_upload_one(client, share, conn, &item.path(), &child_rel).await?;
        }
    } else {
        let args = FileCreateArgs::make_create_new(Default::default(), Default::default());
        let path = smb_path(conn, share, dest_rel);
        let file = client
            .create_file(&path, &args)
            .await
            .map_err(smb_err)?
            .unwrap_file();
        let mut src = fs::File::open(local).map_err(AppError::from)?;
        let mut buf = vec![0u8; 256 * 1024];
        let mut offset = 0u64;
        loop {
            let n = src.read(&mut buf).map_err(AppError::from)?;
            if n == 0 {
                break;
            }
            file.write_at(&buf[..n], offset).await.map_err(smb_err)?;
            offset += n as u64;
        }
        let _ = file.close().await;
    }
    Ok(())
}

fn smb_upload(conn: &RemoteConnection, local_paths: &[String], rel_dir: &str) -> Result<(), AppError> {
    use smb::{CreateOptions, FileAttributes, FileCreateArgs};
    smb_rt().block_on(async {
        let (client, share) = smb_connect(conn).await?;
        let dir_path = smb_path(conn, &share, rel_dir);
        let args = FileCreateArgs::make_create_new(
            FileAttributes::new().with_directory(true),
            CreateOptions::new().with_directory_file(true),
        );
        if let Ok(res) = client.create_file(&dir_path, &args).await {
            smb_close_resource(res).await;
        }
        for lp in local_paths {
            let local = Path::new(lp);
            let Some(name) = local.file_name().map(|n| n.to_string_lossy().to_string()) else {
                continue;
            };
            let dest_rel = join_rel(rel_dir, &name);
            smb_upload_one(&client, &share, conn, local, &dest_rel).await?;
        }
        let _ = client.close().await;
        Ok(())
    })
}

#[async_recursion::async_recursion]
async fn smb_download_one(
    client: &smb::Client,
    share: &smb::UncPath,
    conn: &RemoteConnection,
    rel: &str,
    local: &Path,
) -> Result<(), AppError> {
    use smb::{FileAccessMask, FileCreateArgs, ReadAt};
    if let Ok(entries) = smb_list_async(conn, rel).await {
        fs::create_dir_all(local).map_err(AppError::from)?;
        for e in entries {
            smb_download_one(client, share, conn, &join_rel(rel, &e.name), &local.join(&e.name)).await?;
        }
        return Ok(());
    }
    if let Some(parent) = local.parent() {
        fs::create_dir_all(parent).map_err(AppError::from)?;
    }
    let path = smb_path(conn, share, rel);
    let args = FileCreateArgs::make_open_existing(FileAccessMask::new().with_generic_read(true));
    let file = client
        .create_file(&path, &args)
        .await
        .map_err(smb_err)?
        .unwrap_file();
    let mut out = fs::File::create(local).map_err(AppError::from)?;
    let mut buf = vec![0u8; 256 * 1024];
    let mut offset = 0u64;
    loop {
        let n = file.read_at(&mut buf, offset).await.map_err(smb_err)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(AppError::from)?;
        offset += n as u64;
    }
    let _ = file.close().await;
    Ok(())
}

fn smb_download(conn: &RemoteConnection, rels: &[String], local_dir: &str) -> Result<(), AppError> {
    let dest = Path::new(local_dir);
    smb_rt().block_on(async {
        let (client, share) = smb_connect(conn).await?;
        fs::create_dir_all(dest).map_err(AppError::from)?;
        for rel in rels {
            let name = clean_rel(rel)
                .trim_start_matches('/')
                .rsplit('/')
                .next()
                .unwrap_or("item")
                .to_string();
            smb_download_one(&client, &share, conn, rel, &dest.join(name)).await?;
        }
        let _ = client.close().await;
        Ok(())
    })
}

fn smb_fetch_temp(conn: &RemoteConnection, rel: &str, cache_dir: &Path) -> Result<String, AppError> {
    let name = clean_rel(rel)
        .trim_start_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("file")
        .to_string();
    let dir = cache_dir.join("remote-cache").join(&conn.id);
    fs::create_dir_all(&dir).map_err(AppError::from)?;
    let local = dir.join(&name);
    smb_rt().block_on(async {
        let (client, share) = smb_connect(conn).await?;
        smb_download_one(&client, &share, conn, rel, &local).await?;
        let _ = client.close().await;
        Ok::<(), AppError>(())
    })?;
    Ok(crate::fs_util::normalize_display_path(&local))
}

/* ---------------- Rsync（通过 rsync daemon 协议，仅浏览/上传/下载） ---------------- */

fn rsync_bin() -> String {
    for c in ["/usr/bin/rsync", "/opt/homebrew/bin/rsync", "/usr/local/bin/rsync"] {
        if Path::new(c).exists() {
            return c.to_string();
        }
    }
    "rsync".to_string()
}

fn rsync_module(conn: &RemoteConnection) -> String {
    conn.share.trim().trim_matches('/').to_string()
}

fn rsync_rel_url_path(conn: &RemoteConnection, rel: &str) -> String {
    let root = conn.root.trim().trim_matches('/');
    let rel = clean_rel(rel);
    let rel_trim = rel.trim_start_matches('/');
    match (root.is_empty(), rel_trim.is_empty()) {
        (true, true) => String::new(),
        (false, true) => format!("{}/", root),
        (true, false) => rel_trim.to_string(),
        (false, false) => format!("{}/{}", root, rel_trim),
    }
}

fn rsync_endpoint(conn: &RemoteConnection) -> Result<(String, u16), AppError> {
    if conn.has_proxy() {
        let port = local_forward_port(conn, &conn.host, conn.default_port())?;
        Ok(("127.0.0.1".to_string(), port))
    } else {
        Ok((conn.host.clone(), conn.default_port()))
    }
}

fn rsync_url_with(conn: &RemoteConnection, rel: &str, host: &str, port: u16) -> String {
    let module = rsync_module(conn);
    let path = rsync_rel_url_path(conn, rel);
    let mut url = format!("rsync://{}@{}:{}/{}/", conn.username, host, port, module);
    if !path.is_empty() {
        url.push_str(path.trim_end_matches('/'));
        if rel.ends_with('/') || path.ends_with('/') {
            url.push('/');
        }
    }
    url
}

fn rsync_url(conn: &RemoteConnection, rel: &str) -> Result<String, AppError> {
    let (host, port) = rsync_endpoint(conn)?;
    Ok(rsync_url_with(conn, rel, &host, port))
}

fn run_rsync(conn: &RemoteConnection, args: &[String]) -> Result<String, AppError> {
    run_rsync_ctl(conn, args, None)
}

fn run_rsync_ctl(
    conn: &RemoteConnection,
    args: &[String],
    control: Option<&AtomicU8>,
) -> Result<String, AppError> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let mut cmd = Command::new(rsync_bin());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(crate::win::CREATE_NO_WINDOW);
    }
    cmd.env("LC_ALL", "C");
    cmd.env("RSYNC_PASSWORD", &conn.password);
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    for a in args {
        cmd.arg(a);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| err("REMOTE_ERROR", format!("无法执行 rsync: {}", e)))?;
    let mut out_pipe = child.stdout.take();
    let mut err_pipe = child.stderr.take();
    let out_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(p) = out_pipe.as_mut() {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    });
    let err_thread = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(p) = err_pipe.as_mut() {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    });
    let started = std::time::Instant::now();
    let timeout = conn.timeout();
    let status = loop {
        if let Some(ctrl) = control {
            let v = ctrl.load(Ordering::SeqCst);
            if v == 2 {
                let _ = child.kill();
                let _ = child.wait();
                let _ = out_thread.join();
                let _ = err_thread.join();
                return Err(err("CANCELLED", "任务已取消"));
            }
            if v == 1 {
                std::thread::sleep(Duration::from_millis(60));
                continue;
            }
        }
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if started.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = out_thread.join();
                    let _ = err_thread.join();
                    return Err(err(
                        "REMOTE_ERROR",
                        format!("Rsync 操作超时（{} 秒）", conn.timeout_secs()),
                    ));
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = out_thread.join();
                let _ = err_thread.join();
                return Err(err("REMOTE_ERROR", format!("Rsync 执行失败: {}", e)));
            }
        }
    };
    let stdout = out_thread.join().unwrap_or_default();
    let stderr = err_thread.join().unwrap_or_default();
    let out_s = String::from_utf8_lossy(&stdout).to_string();
    let err_s = String::from_utf8_lossy(&stderr).to_string();
    if !status.success() {
        let msg = format!("{}\n{}", err_s, out_s);
        let lower = msg.to_lowercase();
        if lower.contains("auth failed") || lower.contains("password") || lower.contains("access denied") {
            return Err(err("REMOTE_AUTH", format!("Rsync 认证失败: {}", msg.trim())));
        }
        return Err(err("REMOTE_ERROR", format!("Rsync 操作失败: {}", msg.trim())));
    }
    Ok(out_s)
}

fn rsync_list(conn: &RemoteConnection, rel: &str) -> Result<Vec<RemoteEntry>, AppError> {
    let base = rsync_url(conn, rel)?;
    let url = if rel.ends_with('/') || rsync_rel_url_path(conn, rel).is_empty() {
        base
    } else {
        format!("{}/", base.trim_end_matches('/'))
    };
    let out = run_rsync(conn, &["--list-only".into(), url])?;
    let mut entries = Vec::new();
    for line in out.lines() {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let mut parts = t.split_whitespace();
        let Some(perm) = parts.next() else { continue };
        let Some(size_raw) = parts.next() else { continue };
        let Some(date) = parts.next() else { continue };
        let Some(time) = parts.next() else { continue };
        let name = parts.collect::<Vec<_>>().join(" ");
        if name.is_empty() || name == "." || name == ".." {
            continue;
        }
        let is_dir = perm.starts_with('d');
        let size = size_raw.replace(',', "").parse::<u64>().unwrap_or(0);
        let modified = parse_ymd_hm_millis(date, time).unwrap_or(0);
        entries.push(RemoteEntry {
            extension: ext_of(&name),
            is_dir,
            is_symlink: perm.starts_with('l'),
            size: if is_dir { 0 } else { size },
            modified,
            readonly: false,
            name,
        });
    }
    Ok(entries)
}

fn parse_ymd_hm_millis(date: &str, time: &str) -> Option<i64> {
    let dp: Vec<i64> = date.split('/').filter_map(|x| x.parse().ok()).collect();
    let tp: Vec<i64> = time.split(':').filter_map(|x| x.parse().ok()).collect();
    if dp.len() < 3 || tp.len() < 3 {
        return None;
    }
    let (y, m, d) = (dp[0], dp[1], dp[2]);
    let y2 = y - if m <= 2 { 1 } else { 0 };
    let era = if y2 >= 0 { y2 } else { y2 - 399 } / 400;
    let yoe = y2 - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some((days * 86400 + tp[0] * 3600 + tp[1] * 60 + tp[2]) * 1000)
}

fn rsync_unsupported(action: &str) -> Result<(), AppError> {
    Err(err(
        "UNSUPPORTED",
        format!("Rsync 协议不支持{}，请使用 SFTP / FTP / SMB 连接完成该操作", action),
    ))
}

fn rsync_upload(conn: &RemoteConnection, local_paths: &[String], rel_dir: &str) -> Result<(), AppError> {
    let dest = {
        let base = rsync_url(conn, rel_dir)?;
        format!("{}/", base.trim_end_matches('/'))
    };
    for lp in local_paths {
        let local = Path::new(lp);
        if !local.exists() {
            continue;
        }
        let name = local
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        if local.is_dir() {
            let src = format!("{}/", lp.trim_end_matches('/'));
            let target = format!("{}{}/", dest, name);
            run_rsync(
                conn,
                &["-a".into(), "--no-perms".into(), src, target],
            )?;
        } else {
            run_rsync(
                conn,
                &["-a".into(), "--no-perms".into(), lp.clone(), dest.clone()],
            )?;
        }
    }
    Ok(())
}

fn rsync_download(conn: &RemoteConnection, rels: &[String], local_dir: &str) -> Result<(), AppError> {
    fs::create_dir_all(local_dir).map_err(AppError::from)?;
    for rel in rels {
        let url = rsync_url(conn, rel)?;
        run_rsync(
            conn,
            &["-a".into(), "--no-perms".into(), url, format!("{}/", local_dir.trim_end_matches('/'))],
        )?;
    }
    Ok(())
}

fn rsync_fetch_temp(conn: &RemoteConnection, rel: &str, cache_dir: &Path) -> Result<String, AppError> {
    let name = clean_rel(rel)
        .trim_start_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("file")
        .to_string();
    let dir = cache_dir.join("remote-cache").join(&conn.id);
    fs::create_dir_all(&dir).map_err(AppError::from)?;
    let local = dir.join(&name);
    let url = rsync_url(conn, rel)?;
    run_rsync(
        conn,
        &["-a".into(), "--no-perms".into(), url, local.to_string_lossy().to_string()],
    )?;
    Ok(crate::fs_util::normalize_display_path(&local))
}

/* ---------------- 远程传输任务（进度 / 取消 / 重试 / 断点续传） ---------------- */

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RemoteTransferRequest {
    pub id: String,
    pub op: String, // upload | download
    pub paths: Vec<String>,
    pub dest: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RemoteTransferProgress {
    pub task_id: String,
    pub kind: String,
    pub status: String,
    pub op: String,
    pub connection_id: String,
    pub connection_name: String,
    pub protocol: String,
    pub current_name: String,
    pub index: usize,
    pub total: usize,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub speed: f64,
    pub error: Option<String>,
    pub dest: String,
    pub done_items: usize,
    pub failed_items: usize,
    pub failed: Vec<FailedItem>,
}

struct RemoteCtx {
    app: AppHandle,
    task_id: String,
    connection_id: String,
    connection_name: String,
    protocol: String,
    op: String,
    control: Arc<AtomicU8>,
    dest: String,
    total_items: usize,
    index: usize,
    current_name: String,
    bytes_done: u64,
    bytes_total: u64,
    done_items: usize,
    failed_items: usize,
    failed: Vec<FailedItem>,
    started: Instant,
    last_emit: Instant,
    paused_emitted: bool,
}

impl RemoteCtx {
    fn emit(&mut self, status: &str, error: Option<String>) {
        let elapsed = self.started.elapsed().as_secs_f64().max(0.001);
        let speed = self.bytes_done as f64 / elapsed;
        let payload = RemoteTransferProgress {
            task_id: self.task_id.clone(),
            kind: "remote".to_string(),
            status: status.to_string(),
            op: self.op.clone(),
            connection_id: self.connection_id.clone(),
            connection_name: self.connection_name.clone(),
            protocol: self.protocol.clone(),
            current_name: self.current_name.clone(),
            index: self.index,
            total: self.total_items,
            bytes_done: self.bytes_done,
            bytes_total: self.bytes_total,
            speed,
            error,
            dest: self.dest.clone(),
            done_items: self.done_items,
            failed_items: self.failed_items,
            failed: self.failed.clone(),
        };
        let _ = self.app.emit("remote-transfer-progress", payload);
        self.last_emit = Instant::now();
    }

    fn maybe_emit(&mut self, status: &str) {
        if self.last_emit.elapsed().as_millis() >= 80 {
            self.emit(status, None);
        }
    }

    fn check(&mut self) -> Result<(), AppError> {
        loop {
            let v = self.control.load(Ordering::SeqCst);
            if v == 2 {
                return Err(err("CANCELLED", "任务已取消"));
            }
            if v == 1 {
                if !self.paused_emitted {
                    self.paused_emitted = true;
                    self.emit("paused", None);
                }
                std::thread::sleep(Duration::from_millis(50));
                continue;
            }
            if self.paused_emitted {
                self.paused_emitted = false;
                self.emit("running", None);
            }
            return Ok(());
        }
    }

    fn begin_item(&mut self, index: usize, name: &str) {
        self.index = index;
        self.current_name = name.to_string();
        self.emit("running", None);
    }

    fn add_bytes(&mut self, n: u64) -> Result<(), AppError> {
        self.check()?;
        self.bytes_done += n;
        self.maybe_emit("running");
        Ok(())
    }

    fn item_done(&mut self) {
        self.done_items += 1;
        self.emit("running", None);
    }

    fn item_failed(&mut self, source: &str, name: &str, message: &str) {
        self.failed_items += 1;
        self.failed.push(FailedItem {
            source: source.to_string(),
            name: name.to_string(),
            error: message.to_string(),
        });
        self.emit("running", None);
    }
}

fn local_path_size(p: &Path) -> u64 {
    let Ok(md) = fs::symlink_metadata(p) else {
        return 0;
    };
    if md.file_type().is_symlink() {
        return 0;
    }
    if md.is_dir() {
        let mut t = 0u64;
        if let Ok(rd) = fs::read_dir(p) {
            for it in rd.flatten() {
                t += local_path_size(&it.path());
            }
        }
        t
    } else {
        md.len()
    }
}

fn list_conn(conn: &RemoteConnection, rel: &str) -> Result<Vec<RemoteEntry>, AppError> {
    match conn.protocol.as_str() {
        "sftp" => sftp_list(conn, rel),
        "ftp" | "ftps" => ftp_list(conn, rel),
        "smb" => smb_list(conn, rel),
        "rsync" => rsync_list(conn, rel),
        p => Err(err("INVALID_ARGS", format!("不支持的协议: {}", p))),
    }
}

fn estimate_remote_total(conn: &RemoteConnection, rels: &[String]) -> u64 {
    let mut groups: HashMap<String, Vec<String>> = HashMap::new();
    for rel in rels {
        let parent = parent_rel(rel);
        let name = clean_rel(rel)
            .trim_start_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_string();
        groups.entry(parent).or_default().push(name);
    }
    let mut total = 0u64;
    for (parent, names) in groups {
        if let Ok(entries) = list_conn(conn, &parent) {
            for e in entries {
                if names.contains(&e.name) {
                    total += e.size;
                }
            }
        }
    }
    total
}

/* ---- SFTP 任务 ---- */

fn sftp_upload_one_ctx(
    sftp: &ssh2::Sftp,
    local: &Path,
    remote: &Path,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    let md = fs::metadata(local).map_err(AppError::from)?;
    if md.is_dir() {
        let _ = sftp.mkdir(remote, 0o755);
        let mut items: Vec<_> = fs::read_dir(local)
            .map_err(AppError::from)?
            .filter_map(|x| x.ok())
            .collect();
        items.sort_by_key(|e| e.file_name());
        for item in items {
            ctx.check()?;
            let child_remote = remote.join(item.file_name());
            sftp_upload_one_ctx(sftp, &item.path(), &child_remote, ctx)?;
        }
        return Ok(());
    }
    let total = md.len();
    let remote_size = sftp.stat(remote).ok().and_then(|s| s.size).unwrap_or(0);
    let mut src = fs::File::open(local).map_err(AppError::from)?;
    let mut dst;
    if remote_size > 0 && remote_size < total {
        use std::io::{Seek, SeekFrom};
        src.seek(SeekFrom::Start(remote_size))
            .map_err(AppError::from)?;
        dst = sftp
            .open_mode(
                remote,
                ssh2::OpenFlags::WRITE | ssh2::OpenFlags::APPEND | ssh2::OpenFlags::CREATE,
                0o644,
                ssh2::OpenType::File,
            )
            .map_err(|e| err("REMOTE_ERROR", format!("打开远程文件失败: {}", e)))?;
        ctx.add_bytes(remote_size)?;
    } else {
        dst = sftp
            .create(remote)
            .map_err(|e| err("REMOTE_ERROR", format!("创建远程文件失败: {}", e)))?;
    }
    let mut buf = vec![0u8; 512 * 1024];
    loop {
        ctx.check()?;
        let n = src.read(&mut buf).map_err(AppError::from)?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n])
            .map_err(|e| err("REMOTE_ERROR", format!("上传失败: {}", e)))?;
        ctx.add_bytes(n as u64)?;
    }
    Ok(())
}

fn sftp_upload_task(
    conn: &RemoteConnection,
    local_paths: &[String],
    rel_dir: &str,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    let (_sess, sftp) = sftp_connect(conn)?;
    let dest = combine_root(&conn.root, rel_dir);
    let _ = sftp.mkdir(Path::new(&dest), 0o755);
    for (i, lp) in local_paths.iter().enumerate() {
        ctx.check()?;
        let local = Path::new(lp);
        let Some(name) = local.file_name().map(|n| n.to_string_lossy().to_string()) else {
            continue;
        };
        ctx.begin_item(i, &name);
        let remote = Path::new(&dest).join(&name);
        match sftp_upload_one_ctx(&sftp, local, &remote, ctx) {
            Ok(()) => ctx.item_done(),
            Err(e) if e.code == "CANCELLED" => return Err(e),
            Err(e) => ctx.item_failed(lp, &name, &e.message),
        }
    }
    Ok(())
}

fn sftp_download_one_ctx(
    sftp: &ssh2::Sftp,
    remote: &Path,
    local: &Path,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    let stat = sftp
        .lstat(remote)
        .map_err(|e| err("REMOTE_ERROR", format!("读取远程项目失败: {}", e)))?;
    if stat.is_dir() {
        fs::create_dir_all(local).map_err(AppError::from)?;
        let mut items = sftp
            .readdir(remote)
            .map_err(|e| err("REMOTE_ERROR", format!("读取远程目录失败: {}", e)))?;
        items.sort_by(|a, b| a.0.cmp(&b.0));
        for (child, _) in items {
            let name = child
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if name.is_empty() || name == "." || name == ".." {
                continue;
            }
            ctx.check()?;
            sftp_download_one_ctx(sftp, &child, &local.join(&name), ctx)?;
        }
        return Ok(());
    }
    if let Some(parent) = local.parent() {
        fs::create_dir_all(parent).map_err(AppError::from)?;
    }
    let remote_size = stat.size.unwrap_or(0);
    let local_size = fs::metadata(local)
        .map(|m| if m.is_file() { m.len() } else { 0 })
        .unwrap_or(0);
    if remote_size > 0 && local_size == remote_size {
        ctx.add_bytes(remote_size)?;
        return Ok(());
    }
    let mut src = sftp
        .open(remote)
        .map_err(|e| err("REMOTE_ERROR", format!("打开远程文件失败: {}", e)))?;
    let mut dst;
    if local_size > 0 && local_size < remote_size {
        use std::fs::OpenOptions;
        use std::io::{Seek, SeekFrom};
        src.seek(SeekFrom::Start(local_size))
            .map_err(|e| err("REMOTE_ERROR", format!("定位远程文件失败: {}", e)))?;
        dst = OpenOptions::new()
            .append(true)
            .open(local)
            .map_err(AppError::from)?;
        ctx.add_bytes(local_size)?;
    } else {
        dst = fs::File::create(local).map_err(AppError::from)?;
    }
    let mut buf = vec![0u8; 512 * 1024];
    loop {
        ctx.check()?;
        let n = src.read(&mut buf).map_err(AppError::from)?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n]).map_err(AppError::from)?;
        ctx.add_bytes(n as u64)?;
    }
    Ok(())
}

fn sftp_download_task(
    conn: &RemoteConnection,
    rels: &[String],
    local_dir: &str,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    let (_sess, sftp) = sftp_connect(conn)?;
    let dest = Path::new(local_dir);
    fs::create_dir_all(dest).map_err(AppError::from)?;
    for (i, rel) in rels.iter().enumerate() {
        ctx.check()?;
        let remote = combine_root(&conn.root, rel);
        let name = clean_rel(rel)
            .trim_start_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("item")
            .to_string();
        ctx.begin_item(i, &name);
        match sftp_download_one_ctx(&sftp, Path::new(&remote), &dest.join(&name), ctx) {
            Ok(()) => ctx.item_done(),
            Err(e) if e.code == "CANCELLED" => return Err(e),
            Err(e) => ctx.item_failed(rel, &name, &e.message),
        }
    }
    Ok(())
}

/* ---- FTP / FTPS 任务 ---- */

struct CtxReader<'a, R: Read> {
    inner: R,
    ctx: &'a mut RemoteCtx,
}

impl<'a, R: Read> Read for CtxReader<'a, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.ctx
            .check()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.message))?;
        let n = self.inner.read(buf)?;
        if n > 0 {
            self.ctx
                .add_bytes(n as u64)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.message))?;
        }
        Ok(n)
    }
}

fn ftp_upload_one_ctx(
    ftp: &mut FtpClient,
    conn: &RemoteConnection,
    local: &Path,
    rel_dir: &str,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    let md = fs::metadata(local).map_err(AppError::from)?;
    let name = local
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "item".to_string());
    let dest_rel = join_rel(rel_dir, &name);
    if md.is_dir() {
        let dest_path = ftp_cwd_path(conn, &dest_rel);
        let _ = ftp.mkdir(&dest_path);
        let mut items: Vec<_> = fs::read_dir(local)
            .map_err(AppError::from)?
            .filter_map(|x| x.ok())
            .collect();
        items.sort_by_key(|e| e.file_name());
        for item in items {
            ctx.check()?;
            ftp_upload_one_ctx(ftp, conn, &item.path(), &dest_rel, ctx)?;
        }
        return Ok(());
    }
    let parent = ftp_cwd_path(conn, rel_dir);
    ftp_cwd(ftp, &parent)?;
    let mut file = fs::File::open(local).map_err(AppError::from)?;
    let mut reader = CtxReader { inner: &mut file, ctx };
    let res = ftp.put_file(&name, &mut reader);
    drop(reader);
    if let Err(e) = res {
        if ctx.control.load(Ordering::SeqCst) == 2 {
            return Err(err("CANCELLED", "任务已取消"));
        }
        return Err(err("REMOTE_ERROR", format!("上传失败: {}", e)));
    }
    Ok(())
}

fn ftp_upload_task(
    conn: &RemoteConnection,
    local_paths: &[String],
    rel_dir: &str,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    let mut ftp = ftp_connect(conn)?;
    let dir = ftp_cwd_path(conn, rel_dir);
    let _ = ftp.mkdir(&dir);
    for (i, lp) in local_paths.iter().enumerate() {
        ctx.check()?;
        let local = Path::new(lp);
        let Some(name) = local.file_name().map(|n| n.to_string_lossy().to_string()) else {
            continue;
        };
        ctx.begin_item(i, &name);
        match ftp_upload_one_ctx(&mut ftp, conn, local, rel_dir, ctx) {
            Ok(()) => ctx.item_done(),
            Err(e) if e.code == "CANCELLED" => return Err(e),
            Err(e) => ctx.item_failed(lp, &name, &e.message),
        }
    }
    let _ = ftp.quit();
    Ok(())
}

fn ftp_download_one_ctx(
    ftp: &mut FtpClient,
    conn: &RemoteConnection,
    rel: &str,
    local: &Path,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    if let Ok(entries) = ftp_list(conn, rel) {
        fs::create_dir_all(local).map_err(AppError::from)?;
        for e in entries {
            ctx.check()?;
            ftp_download_one_ctx(ftp, conn, &join_rel(rel, &e.name), &local.join(&e.name), ctx)?;
        }
        return Ok(());
    }
    let parent = ftp_cwd_path(conn, &parent_rel(rel));
    let name = clean_rel(rel)
        .trim_start_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string();
    ftp_cwd(ftp, &parent)?;
    if let Some(p) = local.parent() {
        fs::create_dir_all(p).map_err(AppError::from)?;
    }
    let mut out = fs::File::create(local).map_err(AppError::from)?;
    let result = ftp.retr(&name, |reader| {
        let mut buf = vec![0u8; 256 * 1024];
        loop {
            ctx.check()
                .map_err(|e| suppaftp::FtpError::ConnectionError(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    e.message,
                )))?;
            let n = reader.read(&mut buf).map_err(suppaftp::FtpError::ConnectionError)?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])
                .map_err(suppaftp::FtpError::ConnectionError)?;
            ctx.add_bytes(n as u64)
                .map_err(|e| suppaftp::FtpError::ConnectionError(std::io::Error::new(
                    std::io::ErrorKind::Other,
                    e.message,
                )))?;
        }
        Ok(())
    });
    if let Err(e) = result {
        if ctx.control.load(Ordering::SeqCst) == 2 {
            return Err(err("CANCELLED", "任务已取消"));
        }
        return Err(err("REMOTE_ERROR", format!("下载失败: {}", e)));
    }
    Ok(())
}

fn ftp_download_task(
    conn: &RemoteConnection,
    rels: &[String],
    local_dir: &str,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    let mut ftp = ftp_connect(conn)?;
    let dest = Path::new(local_dir);
    fs::create_dir_all(dest).map_err(AppError::from)?;
    for (i, rel) in rels.iter().enumerate() {
        ctx.check()?;
        let name = clean_rel(rel)
            .trim_start_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("item")
            .to_string();
        ctx.begin_item(i, &name);
        match ftp_download_one_ctx(&mut ftp, conn, rel, &dest.join(&name), ctx) {
            Ok(()) => ctx.item_done(),
            Err(e) if e.code == "CANCELLED" => return Err(e),
            Err(e) => ctx.item_failed(rel, &name, &e.message),
        }
    }
    let _ = ftp.quit();
    Ok(())
}

/* ---- SMB 任务 ---- */

#[async_recursion::async_recursion]
async fn smb_upload_one_ctx(
    client: &smb::Client,
    share: &smb::UncPath,
    conn: &RemoteConnection,
    local: &Path,
    dest_rel: &str,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    use smb::{CreateOptions, FileAttributes, FileCreateArgs, WriteAt};
    let md = fs::metadata(local).map_err(AppError::from)?;
    if md.is_dir() {
        let args = FileCreateArgs::make_create_new(
            FileAttributes::new().with_directory(true),
            CreateOptions::new().with_directory_file(true),
        );
        let path = smb_path(conn, share, dest_rel);
        if let Ok(res) = client.create_file(&path, &args).await {
            smb_close_resource(res).await;
        }
        let mut items: Vec<_> = fs::read_dir(local)
            .map_err(AppError::from)?
            .filter_map(|x| x.ok())
            .collect();
        items.sort_by_key(|e| e.file_name());
        for item in items {
            ctx.check()?;
            let name = item.file_name().to_string_lossy().to_string();
            let child_rel = join_rel(dest_rel, &name);
            smb_upload_one_ctx(client, share, conn, &item.path(), &child_rel, ctx).await?;
        }
        return Ok(());
    }
    let args = FileCreateArgs::make_create_new(Default::default(), Default::default());
    let path = smb_path(conn, share, dest_rel);
    let file = client
        .create_file(&path, &args)
        .await
        .map_err(smb_err)?
        .unwrap_file();
    let mut src = fs::File::open(local).map_err(AppError::from)?;
    let mut buf = vec![0u8; 256 * 1024];
    let mut offset = 0u64;
    loop {
        ctx.check()?;
        let n = src.read(&mut buf).map_err(AppError::from)?;
        if n == 0 {
            break;
        }
        file.write_at(&buf[..n], offset).await.map_err(smb_err)?;
        offset += n as u64;
        ctx.add_bytes(n as u64)?;
    }
    let _ = file.close().await;
    Ok(())
}

async fn smb_upload_task(
    conn: &RemoteConnection,
    local_paths: &[String],
    rel_dir: &str,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    use smb::{CreateOptions, FileAttributes, FileCreateArgs};
    let (client, share) = smb_connect(conn).await?;
    let dir_path = smb_path(conn, &share, rel_dir);
    let args = FileCreateArgs::make_create_new(
        FileAttributes::new().with_directory(true),
        CreateOptions::new().with_directory_file(true),
    );
    if let Ok(res) = client.create_file(&dir_path, &args).await {
        smb_close_resource(res).await;
    }
    for (i, lp) in local_paths.iter().enumerate() {
        ctx.check()?;
        let local = Path::new(lp);
        let Some(name) = local.file_name().map(|n| n.to_string_lossy().to_string()) else {
            continue;
        };
        ctx.begin_item(i, &name);
        let dest_rel = join_rel(rel_dir, &name);
        match smb_upload_one_ctx(&client, &share, conn, local, &dest_rel, ctx).await {
            Ok(()) => ctx.item_done(),
            Err(e) if e.code == "CANCELLED" => {
                let _ = client.close().await;
                return Err(e);
            }
            Err(e) => ctx.item_failed(lp, &name, &e.message),
        }
    }
    let _ = client.close().await;
    Ok(())
}

#[async_recursion::async_recursion]
async fn smb_download_one_ctx(
    client: &smb::Client,
    share: &smb::UncPath,
    conn: &RemoteConnection,
    rel: &str,
    local: &Path,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    use smb::{FileAccessMask, FileCreateArgs, ReadAt};
    if let Ok(entries) = smb_list_async(conn, rel).await {
        fs::create_dir_all(local).map_err(AppError::from)?;
        for e in entries {
            ctx.check()?;
            smb_download_one_ctx(client, share, conn, &join_rel(rel, &e.name), &local.join(&e.name), ctx)
                .await?;
        }
        return Ok(());
    }
    if let Some(parent) = local.parent() {
        fs::create_dir_all(parent).map_err(AppError::from)?;
    }
    let path = smb_path(conn, share, rel);
    let args = FileCreateArgs::make_open_existing(FileAccessMask::new().with_generic_read(true));
    let file = client
        .create_file(&path, &args)
        .await
        .map_err(smb_err)?
        .unwrap_file();
    // SMB 支持按偏移读取：若本地已有部分文件则续传
    let local_size = fs::metadata(local)
        .map(|m| if m.is_file() { m.len() } else { 0 })
        .unwrap_or(0);
    let mut out = if local_size > 0 {
        use std::fs::OpenOptions;
        ctx.add_bytes(local_size)?;
        OpenOptions::new()
            .append(true)
            .open(local)
            .map_err(AppError::from)?
    } else {
        fs::File::create(local).map_err(AppError::from)?
    };
    let mut buf = vec![0u8; 256 * 1024];
    let mut offset = local_size;
    loop {
        ctx.check()?;
        let n = file.read_at(&mut buf, offset).await.map_err(smb_err)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(AppError::from)?;
        offset += n as u64;
        ctx.add_bytes(n as u64)?;
    }
    let _ = file.close().await;
    Ok(())
}

async fn smb_download_task(
    conn: &RemoteConnection,
    rels: &[String],
    local_dir: &str,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    let (client, share) = smb_connect(conn).await?;
    let dest = Path::new(local_dir);
    fs::create_dir_all(dest).map_err(AppError::from)?;
    for (i, rel) in rels.iter().enumerate() {
        ctx.check()?;
        let name = clean_rel(rel)
            .trim_start_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("item")
            .to_string();
        ctx.begin_item(i, &name);
        match smb_download_one_ctx(&client, &share, conn, rel, &dest.join(&name), ctx).await {
            Ok(()) => ctx.item_done(),
            Err(e) if e.code == "CANCELLED" => {
                let _ = client.close().await;
                return Err(e);
            }
            Err(e) => ctx.item_failed(rel, &name, &e.message),
        }
    }
    let _ = client.close().await;
    Ok(())
}

/* ---- Rsync 任务（支持 --partial 断点续传，按条目进度） ---- */

fn rsync_size_of(conn: &RemoteConnection, rel: &str) -> u64 {
    let parent = parent_rel(rel);
    let name = clean_rel(rel)
        .trim_start_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_string();
    list_conn(conn, &parent)
        .ok()
        .and_then(|entries| entries.into_iter().find(|e| e.name == name).map(|e| e.size))
        .unwrap_or(0)
}

fn rsync_upload_task(
    conn: &RemoteConnection,
    local_paths: &[String],
    rel_dir: &str,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    let dest = {
        let base = rsync_url(conn, rel_dir)?;
        format!("{}/", base.trim_end_matches('/'))
    };
    for (i, lp) in local_paths.iter().enumerate() {
        ctx.check()?;
        let local = Path::new(lp);
        let Some(name) = local.file_name().map(|n| n.to_string_lossy().to_string()) else {
            continue;
        };
        if !local.exists() {
            continue;
        }
        ctx.begin_item(i, &name);
        let args = if local.is_dir() {
            let src = format!("{}/", lp.trim_end_matches('/'));
            let target = format!("{}{}/", dest, name);
            vec!["-a".into(), "--no-perms".into(), "--partial".into(), src, target]
        } else {
            vec!["-a".into(), "--no-perms".into(), "--partial".into(), lp.clone(), dest.clone()]
        };
        let size = local_path_size(local);
        match run_rsync_ctl(conn, &args, Some(ctx.control.as_ref())) {
            Ok(_) => {
                if size > 0 {
                    ctx.add_bytes(size)?;
                }
                ctx.item_done();
            }
            Err(e) if e.code == "CANCELLED" => return Err(e),
            Err(e) => ctx.item_failed(lp, &name, &e.message),
        }
    }
    Ok(())
}

fn rsync_download_task(
    conn: &RemoteConnection,
    rels: &[String],
    local_dir: &str,
    ctx: &mut RemoteCtx,
) -> Result<(), AppError> {
    fs::create_dir_all(local_dir).map_err(AppError::from)?;
    for (i, rel) in rels.iter().enumerate() {
        ctx.check()?;
        let name = clean_rel(rel)
            .trim_start_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("item")
            .to_string();
        ctx.begin_item(i, &name);
        let url = rsync_url(conn, rel)?;
        let args = vec![
            "-a".into(),
            "--no-perms".into(),
            "--partial".into(),
            url,
            format!("{}/", local_dir.trim_end_matches('/')),
        ];
        let size = rsync_size_of(conn, rel);
        match run_rsync_ctl(conn, &args, Some(ctx.control.as_ref())) {
            Ok(_) => {
                if size > 0 {
                    ctx.add_bytes(size)?;
                }
                ctx.item_done();
            }
            Err(e) if e.code == "CANCELLED" => return Err(e),
            Err(e) => ctx.item_failed(rel, &name, &e.message),
        }
    }
    Ok(())
}

pub fn start_remote_transfer(
    app: AppHandle,
    tasks: Arc<Mutex<HashMap<String, Arc<AtomicU8>>>>,
    data_dir: &Path,
    req: RemoteTransferRequest,
) -> Result<String, AppError> {
    if req.op != "upload" && req.op != "download" {
        return Err(err("INVALID_OP", "不支持的远程传输操作"));
    }
    if req.paths.is_empty() {
        return Err(err("INVALID_ARGS", "没有选择文件"));
    }
    let conn = get_conn(data_dir, &req.id)?;
    let task_id = format!("r{}-{}", crate::fs_util::now_millis(), req.paths.len());
    let control = Arc::new(AtomicU8::new(0));
    tasks.lock().unwrap().insert(task_id.clone(), control.clone());
    let total_bytes = if req.op == "upload" {
        req.paths
            .iter()
            .map(|p| local_path_size(Path::new(p)))
            .sum::<u64>()
    } else {
        estimate_remote_total(&conn, &req.paths)
    };
    let app_handle = app.clone();
    let task_id_clone = task_id.clone();
    let paths = req.paths.clone();
    let dest = req.dest.clone();
    let op = req.op.clone();
    std::thread::spawn(move || {
        let now = Instant::now();
        let mut ctx = RemoteCtx {
            app: app_handle,
            task_id: task_id_clone.clone(),
            connection_id: conn.id.clone(),
            connection_name: conn.name.clone(),
            protocol: conn.protocol.clone(),
            op: op.clone(),
            control,
            dest: dest.clone(),
            total_items: paths.len(),
            index: 0,
            current_name: String::new(),
            bytes_done: 0,
            bytes_total: total_bytes,
            done_items: 0,
            failed_items: 0,
            failed: Vec::new(),
            started: now,
            last_emit: now,
            paused_emitted: false,
        };
        ctx.emit("running", None);
        let is_upload = op == "upload";
        let result = match conn.protocol.as_str() {
            "sftp" => {
                if is_upload {
                    sftp_upload_task(&conn, &paths, &dest, &mut ctx)
                } else {
                    sftp_download_task(&conn, &paths, &dest, &mut ctx)
                }
            }
            "ftp" | "ftps" => {
                if is_upload {
                    ftp_upload_task(&conn, &paths, &dest, &mut ctx)
                } else {
                    ftp_download_task(&conn, &paths, &dest, &mut ctx)
                }
            }
            "smb" => smb_rt().block_on(async {
                if is_upload {
                    smb_upload_task(&conn, &paths, &dest, &mut ctx).await
                } else {
                    smb_download_task(&conn, &paths, &dest, &mut ctx).await
                }
            }),
            "rsync" => {
                if is_upload {
                    rsync_upload_task(&conn, &paths, &dest, &mut ctx)
                } else {
                    rsync_download_task(&conn, &paths, &dest, &mut ctx)
                }
            }
            p => Err(err("INVALID_ARGS", format!("不支持的协议: {}", p))),
        };
        match result {
            Ok(()) => {
                let status = if ctx.failed_items > 0 { "error" } else { "done" };
                let error = if ctx.failed.is_empty() {
                    None
                } else {
                    Some(
                        ctx.failed
                            .iter()
                            .take(3)
                            .map(|f| format!("{}: {}", f.name, f.error))
                            .collect::<Vec<_>>()
                            .join("; "),
                    )
                };
                ctx.emit(status, error);
            }
            Err(e) if e.code == "CANCELLED" => {
                ctx.emit("cancelled", None);
            }
            Err(e) => {
                if ctx.failed_items == 0 && ctx.done_items == 0 {
                    for (i, p) in paths.iter().enumerate() {
                        let name = Path::new(p)
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| p.clone());
                        ctx.index = i;
                        ctx.failed_items += 1;
                        ctx.failed.push(FailedItem {
                            source: p.clone(),
                            name,
                            error: e.message.clone(),
                        });
                    }
                }
                ctx.emit("error", Some(e.message));
            }
        }
        tasks.lock().unwrap().remove(&task_id_clone);
    });
    Ok(task_id)
}

/* ---------------- 统一入口 ---------------- */

fn is_transient_error(e: &AppError) -> bool {
    if matches!(
        e.code.as_str(),
        "CANCELLED" | "UNSUPPORTED" | "INVALID_ARGS" | "INVALID_NAME" | "INVALID_OP"
            | "NOT_FOUND" | "NOT_A_DIRECTORY" | "REMOTE_AUTH"
    ) {
        return false;
    }
    let lower = e.message.to_lowercase();
    [
        "timed out",
        "timeout",
        "超时",
        "connection",
        "连接",
        "eof",
        "closed",
        "reset",
        "broken pipe",
        "已关闭",
        "断开",
    ]
    .iter()
    .any(|k| lower.contains(k))
}

/// 网络类瞬时错误自动重连并重试一次
fn with_retry<T, F: FnMut() -> Result<T, AppError>>(mut f: F) -> Result<T, AppError> {
    match f() {
        Ok(v) => Ok(v),
        Err(e) => {
            if is_transient_error(&e) {
                std::thread::sleep(Duration::from_millis(350));
                f()
            } else {
                Err(e)
            }
        }
    }
}

/// 轻量连接探测，用于连接保活与状态指示
pub fn ping_connection(data_dir: &Path, id: &str) -> Result<u64, AppError> {
    let conn = get_conn(data_dir, id)?;
    let started = Instant::now();
    match conn.protocol.as_str() {
        "sftp" => {
            let (_sess, _sftp) = sftp_connect(&conn)?;
        }
        "ftp" | "ftps" => {
            let mut ftp = ftp_connect(&conn)?;
            let _ = ftp.noop();
            let _ = ftp.quit();
        }
        "smb" => {
            smb_rt().block_on(async {
                let (client, _share) = smb_connect(&conn).await?;
                let _ = client.close().await;
                Ok::<(), AppError>(())
            })?;
        }
        "rsync" => {
            let (host, port) = rsync_endpoint(&conn)?;
            let addr = resolve_socket(&host, port).map_err(AppError::from)?;
            let _ = std::net::TcpStream::connect_timeout(&addr, conn.timeout())
                .map_err(AppError::from)?;
        }
        p => return Err(err("INVALID_ARGS", format!("不支持的协议: {}", p))),
    }
    Ok(started.elapsed().as_millis() as u64)
}

pub fn test_connection(data_dir: &Path, id: &str) -> Result<String, AppError> {
    let entries = list_dir(data_dir, id, "/")?;
    Ok(format!("{} 个条目", entries.len()))
}

pub fn list_dir(data_dir: &Path, id: &str, rel: &str) -> Result<Vec<RemoteEntry>, AppError> {
    let conn = get_conn(data_dir, id)?;
    with_retry(|| list_conn(&conn, rel))
}

pub fn create_dir(data_dir: &Path, id: &str, parent_rel: &str, name: &str) -> Result<(), AppError> {
    let conn = get_conn(data_dir, id)?;
    if name.trim().is_empty() {
        return Err(err("INVALID_ARGS", "文件夹名称不能为空"));
    }
    let rel = join_rel(parent_rel, name.trim());
    with_retry(|| match conn.protocol.as_str() {
        "sftp" => sftp_create_dir(&conn, &rel),
        "ftp" | "ftps" => ftp_create_dir(&conn, &rel),
        "smb" => smb_create_dir(&conn, &rel),
        "rsync" => rsync_unsupported("新建文件夹"),
        p => Err(err("INVALID_ARGS", format!("不支持的协议: {}", p))),
    })
}

pub fn rename(data_dir: &Path, id: &str, rel: &str, new_name: &str) -> Result<(), AppError> {
    let conn = get_conn(data_dir, id)?;
    if new_name.trim().is_empty() || new_name.contains('/') || new_name.contains('\\') {
        return Err(err("INVALID_NAME", "无效的名称"));
    }
    match conn.protocol.as_str() {
        "sftp" => sftp_rename(&conn, rel, new_name.trim()),
        "ftp" | "ftps" => ftp_rename(&conn, rel, new_name.trim()),
        "smb" => smb_rename(&conn, rel, new_name.trim()),
        "rsync" => rsync_unsupported("重命名"),
        p => Err(err("INVALID_ARGS", format!("不支持的协议: {}", p))),
    }
}

pub fn delete(data_dir: &Path, id: &str, rels: &[String]) -> Result<(), AppError> {
    let conn = get_conn(data_dir, id)?;
    with_retry(|| match conn.protocol.as_str() {
        "sftp" => sftp_delete(&conn, rels),
        "ftp" | "ftps" => ftp_delete(&conn, rels),
        "smb" => smb_delete(&conn, rels),
        "rsync" => rsync_unsupported("删除"),
        p => Err(err("INVALID_ARGS", format!("不支持的协议: {}", p))),
    })
}

pub fn upload(
    data_dir: &Path,
    id: &str,
    local_paths: &[String],
    rel_dir: &str,
) -> Result<(), AppError> {
    let conn = get_conn(data_dir, id)?;
    match conn.protocol.as_str() {
        "sftp" => sftp_upload(&conn, local_paths, rel_dir),
        "ftp" | "ftps" => ftp_upload(&conn, local_paths, rel_dir),
        "smb" => smb_upload(&conn, local_paths, rel_dir),
        "rsync" => rsync_upload(&conn, local_paths, rel_dir),
        p => Err(err("INVALID_ARGS", format!("不支持的协议: {}", p))),
    }
}

pub fn download(
    data_dir: &Path,
    id: &str,
    rels: &[String],
    local_dir: &str,
) -> Result<(), AppError> {
    let conn = get_conn(data_dir, id)?;
    match conn.protocol.as_str() {
        "sftp" => sftp_download(&conn, rels, local_dir),
        "ftp" | "ftps" => ftp_download(&conn, rels, local_dir),
        "smb" => smb_download(&conn, rels, local_dir),
        "rsync" => rsync_download(&conn, rels, local_dir),
        p => Err(err("INVALID_ARGS", format!("不支持的协议: {}", p))),
    }
}

pub fn fetch_temp(data_dir: &Path, id: &str, rel: &str) -> Result<String, AppError> {
    let conn = get_conn(data_dir, id)?;
    let cache_dir = data_dir;
    with_retry(|| match conn.protocol.as_str() {
        "sftp" => sftp_fetch_temp(&conn, rel, cache_dir),
        "ftp" | "ftps" => ftp_fetch_temp(&conn, rel, cache_dir),
        "smb" => smb_fetch_temp(&conn, rel, cache_dir),
        "rsync" => rsync_fetch_temp(&conn, rel, cache_dir),
        p => Err(err("INVALID_ARGS", format!("不支持的协议: {}", p))),
    })
}

#[allow(dead_code)]
fn _keep_parent_used(_: &str) -> String {
    parent_rel("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_not_stored_plaintext_and_roundtrip() {
        let data_dir = std::env::temp_dir().join(format!(
            "fm-remote-secret-test-{}",
            crate::fs_util::now_millis()
        ));
        fs::create_dir_all(&data_dir).unwrap();
        let saved = save_connection(
            &data_dir,
            RemoteConnectionInput {
                id: None,
                name: "Secret Test".to_string(),
                protocol: "sftp".to_string(),
                host: "127.0.0.1".to_string(),
                port: Some(22),
                username: "u".to_string(),
                password: Some("super-secret-password".to_string()),
                share: String::new(),
                root: String::new(),
                timeout_seconds: Some(15),
                proxy_type: None,
                proxy_host: None,
                proxy_port: None,
                proxy_username: None,
                proxy_password: Some("super-secret-proxy".to_string()),
            },
        )
        .unwrap();
        let text = fs::read_to_string(connections_path(&data_dir)).unwrap();
        assert!(!text.contains("super-secret-password"));
        assert!(!text.contains("super-secret-proxy"));
        // 列表只读元数据，不读取钥匙串密码
        let meta = load_meta(&data_dir);
        assert_eq!(meta.len(), 1);
        assert!(meta[0].password.is_empty());
        let list = list_connections(&data_dir);
        assert!(list[0].has_password);
        assert!(list[0].has_proxy_password);
        let loaded = get_conn(&data_dir, &saved.id).unwrap();
        assert_eq!(loaded.password, "super-secret-password");
        assert_eq!(loaded.proxy_password, "super-secret-proxy");
        let dup = duplicate_connection(&data_dir, &saved.id).unwrap();
        let copy = get_conn(&data_dir, &dup.id).unwrap();
        assert_eq!(copy.password, "super-secret-password");
        assert_eq!(copy.proxy_password, "super-secret-proxy");
        delete_connection(&data_dir, &saved.id).unwrap();
        delete_connection(&data_dir, &dup.id).unwrap();
        let _ = fs::remove_dir_all(&data_dir);
    }

    /// 实机联调测试；需要设置 WINFILE_REMOTE_HOST/USER/PASS 环境变量后手动运行：
    /// cargo test remote::tests::live_remote_smoke -- --ignored --nocapture
    #[test]
    #[ignore]
    fn live_remote_smoke() {
        let host = std::env::var("WINFILE_REMOTE_HOST").expect("WINFILE_REMOTE_HOST");
        let user = std::env::var("WINFILE_REMOTE_USER").expect("WINFILE_REMOTE_USER");
        let pass = std::env::var("WINFILE_REMOTE_PASS").expect("WINFILE_REMOTE_PASS");
        let data_dir = std::env::temp_dir().join(format!("fm-remote-test-{}", crate::fs_util::now_millis()));
        fs::create_dir_all(&data_dir).unwrap();
        let cases = [
            ("sftp", "SFTP", 22u16, "", "/home/zengjiangfeng/remote-test"),
            ("ftp", "FTP", 21u16, "", "/"),
            ("smb", "SMB", 445u16, "remote-test", ""),
            ("rsync", "Rsync", 873u16, "remote-test", ""),
        ];
        let local_src = data_dir.join("local-upload.txt");
        fs::write(&local_src, b"hello from winfile remote test\n").unwrap();
        let local_dl_dir = data_dir.join("downloaded");
        for (proto, name, port, share, root) in cases {
            let pubconn = save_connection(
                &data_dir,
                RemoteConnectionInput {
                    id: None,
                    name: name.to_string(),
                    protocol: proto.to_string(),
                    host: host.clone(),
                    port: Some(port),
                    username: user.clone(),
                    password: Some(pass.clone()),
                    share: share.to_string(),
                    root: root.to_string(),
                    timeout_seconds: std::env::var("WINFILE_REMOTE_TIMEOUT").ok().and_then(|v| v.parse().ok()).or(Some(15)),
                    proxy_type: Some(if std::env::var("WINFILE_REMOTE_PROXY").is_ok() {
                        std::env::var("WINFILE_REMOTE_PROXY_TYPE").unwrap_or_else(|_| "socks5".to_string())
                    } else {
                        "none".to_string()
                    }),
                    proxy_host: std::env::var("WINFILE_REMOTE_PROXY").ok().map(|v| v.rsplit_once(':').map(|(h,_)| h.to_string()).unwrap_or(v)),
                    proxy_port: std::env::var("WINFILE_REMOTE_PROXY").ok().and_then(|v| v.rsplit_once(':').and_then(|(_,p)| p.parse().ok())),
                    proxy_username: None,
                    proxy_password: None,
                },
            )
            .unwrap();
            let id = pubconn.id.clone();
            let root_entries = list_dir(&data_dir, &id, "/")
                .unwrap_or_else(|e| panic!("{}, 列目录失败: {:?}", proto, e));
            assert!(
                root_entries.iter().any(|e| e.name == "hello.txt"),
                "{} 未找到 hello.txt: {:?}",
                proto,
                root_entries.iter().map(|e| e.name.clone()).collect::<Vec<_>>()
            );
            if proto != "rsync" {
                create_dir(&data_dir, &id, "/", &format!("winfile-{}", proto))
                    .unwrap_or_else(|e| panic!("{}, 创建目录失败: {:?}", proto, e));
            }
            upload(
                &data_dir,
                &id,
                &[local_src.to_string_lossy().to_string()],
                &format!("/winfile-{}", proto),
            )
            .unwrap_or_else(|e| panic!("{}, 上传失败: {:?}", proto, e));
            let sub = list_dir(&data_dir, &id, &format!("/winfile-{}", proto))
                .unwrap_or_else(|e| panic!("{}, 列上传目录失败: {:?}", proto, e));
            assert!(sub.iter().any(|e| e.name == "local-upload.txt"), "{} 上传文件缺失", proto);
            let remote_file = format!("/winfile-{}/local-upload.txt", proto);
            let final_name = if proto == "rsync" {
                "local-upload.txt"
            } else {
                rename(&data_dir, &id, &remote_file, "renamed.txt")
                    .unwrap_or_else(|e| panic!("{}, 重命名失败: {:?}", proto, e));
                "renamed.txt"
            };
            let dl = local_dl_dir.join(proto);
            fs::create_dir_all(&dl).unwrap();
            download(
                &data_dir,
                &id,
                &[format!("/winfile-{}/{}", proto, final_name)],
                &dl.to_string_lossy(),
            )
            .unwrap_or_else(|e| panic!("{}, 下载失败: {:?}", proto, e));
            let got = fs::read(dl.join(final_name)).unwrap();
            assert_eq!(got, b"hello from winfile remote test\n", "{} 下载内容不一致", proto);
            let tmp = fetch_temp(&data_dir, &id, &format!("/winfile-{}/{}", proto, final_name))
                .unwrap_or_else(|e| panic!("{}, 临时下载失败: {:?}", proto, e));
            assert!(Path::new(&tmp).exists());
            if proto != "rsync" {
                delete(&data_dir, &id, &[format!("/winfile-{}", proto)])
                    .unwrap_or_else(|e| panic!("{}, 删除失败: {:?}", proto, e));
            }
            println!("{} 全部操作通过", proto);
        }
        let _ = fs::remove_dir_all(&data_dir);
    }
}
