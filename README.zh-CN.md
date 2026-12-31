# WinFile（Windows 风格文件管理器）

[English](README.md) | 简体中文 | [繁體中文](README.zh-TW.md) | [Français](README.fr.md) | [Deutsch](README.de.md) | [Italiano](README.it.md) | [Español](README.es.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

一款支持 macOS、Linux 与 Windows、交互与外观贴近 Windows 资源管理器的文件管理器。后端使用 Rust + Tauri 2，通过平台适配层适配各系统；三个平台的安装包均由 GitHub Actions 构建。

## 主要功能

### 窗口、标签页与多窗格
- 多标签页、多窗口、会话恢复（标签、路径、窗口位置与尺寸）
- 标签页右键菜单：复制、刷新、关闭当前 / 其他 / 左侧 / 右侧 / 全部
- “所有标签页”下拉入口（`Ctrl+Shift+A` / `Cmd+Shift+A`）快速切换标签
- 双栏模式：左右窗格独立导航、拖动分隔条调整比例、窗格间拖拽移动
- 关闭标签页/窗口状态记忆、新建窗口、全屏、窗口置顶

### 导航与侧边栏
- Windows 风格面包屑地址栏（每级可点击、可下拉选择同级/子目录）
- `Ctrl+L` / `Alt+D` 编辑完整路径，支持 `~`、相对路径与路径补全；长路径可滚动或点右侧编辑按钮
- 前进 / 后退 / 上一级 / 刷新（`F5`）、历史记录
- 快速访问：主目录、桌面、文稿、下载、图片、视频、音乐、应用程序、共享、回收站；支持固定自定义位置
- “共享”视图：汇总 macOS 文件共享设置中共享给其他人的目录
- “位置”分类：自动发现 iCloud 云盘、OneDrive / Google Drive / Dropbox 等云盘目录，以及网络位置（`/Volumes`）
- 目录树懒加载；磁盘/卷列表、容量显示与外置盘推出

### 文件列表与展示
- 详细信息视图（列显隐、列宽自适应与拖动记忆、点击排序）
- 图标视图（小 / 中 / 大 / 超大图标）
- 按名称 / 修改时间 / 创建时间 / 类型 / 大小排序，支持升降序、自然排序、文件夹优先、按目录记忆
- 属性筛选：名称正则、文件扩展名、文件种类、修改/创建日期（今天、最近 7 天、最近 30 天、最近一年、按年+月、自定义范围）、大小范围
- 即时过滤、递归搜索（可取消，显示所在位置）
- 显示/隐藏隐藏文件（隐藏文件弱化显示）、显示/隐藏扩展名
- 图片/视频/PDF 缩略图（`qlmanage` 生成并缓存）
- 虚拟滚动大目录、状态栏信息（项目数、选中数、选中大小、卷容量）
- 实时文件监听（支持同时监听多个目录/窗格），变更自动刷新

### 文件操作
- 新建文件夹、新建文本文档、就地重命名、批量重命名（前缀/后缀/扩展名/序号/模板/正则替换）
- 复制、剪切、粘贴、复制路径、复制为多种格式、复制到 / 移动到、发送到、创建符号链接
- 冲突处理：替换 / 跳过 / 保留两者（自动重命名），支持全部应用
- 后台传输队列：进度、速度、暂停 / 继续 / 取消
- 移动到回收站、永久删除、回收站浏览 / 还原 / 彻底删除 / 清空
- 撤销 / 重做与操作历史面板（可在设置中关闭记录）
- 重复文件查找（大小分组 + SHA-256 内容哈希）
- 属性对话框：大小、磁盘占用、包含项目数、Finder 标签与备注、修改时间、SHA-256 / SHA-1 / MD5 哈希
- 与系统剪贴板文件互通（原生 `NSPasteboard`）
- 隐藏 / 只读属性切换

### 压缩包
- 支持 ZIP / TAR / TAR.GZ / TGZ / GZ / 7Z / RAR / 分卷（`.001`）
- 浏览压缩包条目（大小、压缩后大小、修改时间、加密标记）
- 解压全部 / 解压所选 / 解压到指定目录
- 加密压缩包：ZIP（AES-256）与 7z / rar 密码输入与校验，错误密码可重试
- 压缩为 ZIP / 7Z，支持密码、分卷大小、自定义文件名
- ZIP 原地添加 / 删除文件（加密包拒绝原地编辑）
- 7z / rar / 分卷依赖本机 `7zz`（7-Zip CLI，自动查找 Homebrew 路径）

### 预览与 Quick Look
- 右侧预览窗格：图片缩放/旋转、文本/代码、Markdown（DOMPurify 清洗）、PDF、音视频
- 空格触发系统 Quick Look

### 实用工具与远程连接
- 磁盘空间分析：选择文件夹或磁盘后按需扫描，可逐级展开子目录，查看大文件、空文件夹与目录占用；删除后直接更新当前结果，无需重新扫描
- 垃圾清理：扫描临时文件、应用缓存、日志与崩溃报告；可选扫描桌面、文档、下载中的个人文档垃圾（默认不勾选）；支持展开文件夹逐项勾选；可移入回收站或永久清理；清理后直接更新结果，不自动重新扫描
- 清理白名单：可手动添加要忽略的文件夹/文件路径，支持 `~`（用户主目录）以及通配符 `*`（单层任意字符）、`**`（多级目录）、`?`（单个字符）
- 远程连接：支持 SFTP / FTP / FTPS / SMB / Rsync 及可选 SOCKS5/HTTP 代理；密码保存在系统钥匙串中，仅在真正使用对应远程连接时读取；只有存在已打开的远程标签页时才建立并保持连接，关闭所有相关标签页后即释放连接

### 外观、语言与快捷键
- 浅色 / 深色 / 跟随系统，主题色自定义
- 界面字体与字体大小（小 / 标准 / 大 / 特大），界面密度（标准 / 紧凑）
- 工具栏样式：现代命令栏 / Win10 Ribbon 功能区
- 界面语言：跟随系统（默认）/ 简体中文 / 繁體中文 / English / Français / Deutsch / Italiano / Español / 日本語 / 한국어，切换即时生效
- 键位方案：Windows 风格（Ctrl）/ macOS 风格（Cmd）
- 快捷键速查与自定义快捷键（冲突检测、单项/全部重置）
- 细滚动条样式

### 系统集成
- 系统托盘（单色模板图标）与全局快捷键 `Cmd+Shift+F` 显示/隐藏窗口
- 原生 macOS 菜单栏（应用、文件、编辑、视图、窗口、帮助），随语言切换重建，包含系统“服务”子菜单
- 拖出文件到 Finder / 其他应用（原生 `NSDraggingSession`），支持从 Finder 拖入与窗口间拖放
- 完全磁盘访问权限检测与引导、重启应用
- 自动更新（`tauri-plugin-updater` + `tauri-plugin-process`）

## 已知限制

- macOS（`.dmg` / `.app`）、Linux（`.deb` / `.rpm` / AppImage）与 Windows（NSIS `.exe` 安装包）安装包均由 GitHub Actions 构建。
- 7z / rar / 分卷的浏览、解压与创建依赖本机安装 `7zz`；RAR 仅支持查看与解压，不支持创建；ZIP 原地增删仅适用于未加密压缩包。
- 原生拖出到 Finder / 跨窗口拖放依赖 macOS `NSDraggingSession`，拖入本应用其他窗口当前按复制处理。
- 应用菜单包含系统 Services 子菜单，但未注册本应用作为 Finder 右键服务提供者。
- 多语言通过运行时 UI 翻译实现，极少数后端错误文本或动态拼接文案可能仍为中文。
- 回收站为本应用自建日志（`~/Library/Application Support/win-file-manager/trash-journal.json`），不展示 Finder 中删除的其他文件。
- 应用未开启沙盒；访问桌面、文稿、下载等受保护目录需要授予“完全磁盘访问权限”。
- 应用使用 ad-hoc 签名，重新安装后系统可能要求重新授权完全磁盘访问权限。

## 自动更新说明

已接入 `tauri-plugin-updater` + `tauri-plugin-process`：

- 启动时静默检查更新，发现新版本弹出提示（稍后更新 / 忽略当前版本 / 立即更新）
- “关于软件”中的“软件更新”支持手动检查、下载进度、安装并重启

发布更新说明：

- 更新源：`https://github.com/qq476605474/win-file-manager/releases/latest/download/latest.json`
- 已生成专用签名密钥对，公钥写入 `src-tauri/tauri.conf.json` 的 `plugins.updater.pubkey`；私钥保存在本地 `internal/win-file-manager.key`（不提交）并配置为仓库 Secret `TAURI_SIGNING_PRIVATE_KEY`
- GitHub Actions 在推送 `v*` 标签时调用 `--config src-tauri/tauri.updater.conf.json` 生成 updater 产物、`.sig` 签名和 `latest.json` 并上传到 Release
- 发布新版本时：提升 `package.json` / `src-tauri/tauri.conf.json` 中的 `version`，提交并推送新的 `vX.Y.Z` 标签即可；已安装的旧版本会在检查更新时获取到新版本

## 技术栈

- **壳 / 后端**：Tauri 2 + Rust（`notify` 文件监听、`sysinfo` 卷信息、`walkdir` 搜索、`zip` / `tar` / `flate2` 压缩包）
- **前端**：Vue 3 + TypeScript + Vite + Pinia
- **UI**：Naive UI + `@vicons/fluent` 图标
- **测试**：Rust 单元测试 + Vitest

## 开发与构建

```bash
npm install
npm run desktop:dev        # 启动开发模式（Tauri + Vite）
npm run desktop:build      # 构建 macOS .app / .dmg
npm test                   # 前端 Vitest
npm run build              # 前端类型检查 + 构建
cd src-tauri && cargo test # Rust 单元测试
```

开发模式下直接用浏览器打开 `http://localhost:1420` 会启用 UI 预览 Mock（`src/services/mockTauri.ts`，仅开发态动态加载，不进入生产包）。

## 目录结构

```
src/                       Vue 3 前端
  components/              界面组件
  stores/                  Pinia 状态（settings / fs / transfer / ui / pane）
  services/                Tauri invoke 封装、消息提示、开发态 Mock
  utils/                   排序、格式化、路径选择、字体、快捷键、i18n、批量重命名
  styles/main.css          主题变量与布局样式
src-tauri/src/             Rust 后端
  fs_util.rs               目录列举、面包屑、路径校验、文件属性
  platform.rs              平台适配（macOS 实现 + Windows/Linux 占位）
  transfer.rs              复制/移动、冲突策略、进度、暂停/取消
  archive.rs               压缩包浏览、解压、压缩、加密与 ZIP 编辑
  tools.rs                 哈希、重复文件、隐藏/只读、Finder 标签/备注、时间
  trash.rs                 回收站日志与还原
  history.rs               撤销 / 重做 / 操作历史
  search.rs                递归搜索
  disk_usage.rs            磁盘空间分析
  cleaner.rs               垃圾扫描、清理规则与白名单
  remote.rs                SFTP / FTP / FTPS / SMB / Rsync 连接与传输
  compare.rs               文件夹与文本对比
  menu.rs                  原生菜单栏与多语言菜单
  commands.rs              Tauri 命令
  lib.rs / state.rs        应用组装、托盘、全局快捷键与共享状态
tests/                     Vitest 前端单元测试
```

## 作者

- 作者：qq476605474
- GitHub：<https://github.com/qq476605474>
- B 站：<https://space.bilibili.com/29222259>