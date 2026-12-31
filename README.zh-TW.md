# WinFile（Windows 風格檔案管理器）

[English](README.md) | [简体中文](README.zh-CN.md) | 繁體中文 | [Français](README.fr.md) | [Deutsch](README.de.md) | [Italiano](README.it.md) | [Español](README.es.md) | [日本語](README.ja.md) | [한국어](README.ko.md)

一款支援 macOS、Linux 與 Windows、操作方式與體驗貼近 Windows 檔案總管的檔案管理器。後端採用 Rust + Tauri 2，並透過平台抽象層適配各系統；三個平台的安裝套件均由 GitHub Actions 建置。

## 功能

### 視窗、分頁與窗格
- 多個分頁、多個視窗、工作階段還原（分頁、路徑、視窗位置與大小）
- 分頁右鍵選單：複製分頁、重新整理、關閉目前 / 其他 / 左側 / 右側 / 全部分頁
- 「所有分頁」下拉選單（`Ctrl+Shift+A` / `Cmd+Shift+A`），可快速切換分頁
- 雙窗格模式：兩側獨立導覽、可拖曳調整分隔線，並可在窗格間拖曳移動檔案
- 開啟新視窗、全螢幕、記住視窗狀態

### 導覽與側邊欄
- Windows 風格的麵包屑路徑列，可下拉選擇同層/子資料夾
- `Ctrl+L` / `Alt+D` 編輯完整路徑；支援 `~`、相對路徑與路徑補全
- 上一頁 / 下一頁 / 上一層 / 重新整理（`F5`），含瀏覽紀錄
- 快速存取：主目錄、桌面、文件、下載、圖片、影片、音樂、應用程式、共享、垃圾桶；可釘選自訂資料夾
- 「共享」虛擬檢視：列出透過 macOS 檔案共享（`sharing -l`）分享的資料夾
- 「位置」區段：iCloud 雲碟、自動探索的 OneDrive / Google Drive / Dropbox 資料夾，以及網路位置（`/Volumes`）
- 延遲載入的資料夾樹狀結構；磁碟/卷宗列表含容量條與退出功能

### 檔案列表
- 詳細資訊檢視（欄位顯示/隱藏、欄寬自動調整與可拖曳調整、點擊欄位標題排序）
- 圖示檢視（小 / 中 / 大 / 特大圖示）
- 依名稱 / 修改時間 / 建立時間 / 類型 / 大小排序，支援升冪/降冪、自然排序、資料夾優先、按資料夾記憶排序方式
- 屬性篩選：名稱正規表示式、副檔名、檔案種類、修改/建立日期（今天、7 天內、30 天內、今年、指定年月、自訂範圍）、大小範圍
- 即時篩選與遞迴搜尋（可取消，並顯示所在位置）
- 顯示/隱藏隱藏檔案（顯示時以淡化樣式呈現）、顯示/隱藏副檔名
- 圖片 / 影片 / PDF 縮圖（透過 `qlmanage` 產生並快取）
- 大型資料夾的虛擬捲動；狀態列顯示項目數、選取數量/大小、卷宗資訊
- 即時目錄監看，可同時監看多個資料夾/窗格

### 檔案操作
- 新增資料夾、新增文字文件、就地重新命名、批次重新命名（前綴/後綴/副檔名/編號/範本/正規表示式取代）
- 複製、剪下、貼上、複製路徑、複製為多種格式、複製到 / 移動到、傳送到、建立符號連結
- 衝突處理：取代 / 略過 / 兩者皆保留（自動重新命名），可套用至全部
- 背景傳輸佇列：進度、速度、暫停/繼續/取消
- 移至垃圾桶、永久刪除、垃圾桶瀏覽（還原/永久清除/清空）
- 復原/重做與操作紀錄面板（可在設定中停用紀錄）
- 重複檔案尋找（依大小分組 + SHA-256 內容雜湊）
- 屬性：大小、磁碟使用量、項目數、Finder 標籤與註解、修改時間、SHA-256 / SHA-1 / MD5
- 透過原生 `NSPasteboard` 與系統剪貼簿互通檔案
- 切換隱藏 / 唯讀屬性

### 壓縮檔
- ZIP / TAR / TAR.GZ / TGZ / GZ / 7Z / RAR / 分卷壓縮檔（`.001`）
- 瀏覽壓縮檔項目（大小、壓縮後大小、修改時間、加密標記）
- 解壓縮全部 / 所選項目 / 至指定資料夾
- 加密壓縮檔：ZIP（AES-256）與 7z / rar 密碼輸入與驗證，密碼錯誤時可重試
- 壓縮為 ZIP / 7Z，支援密碼、分卷大小與自訂檔名
- ZIP 原地新增/移除檔案（僅限未加密壓縮檔）
- 7z / rar / 分卷支援需要本機已安裝 `7zz`（7-Zip CLI）

### 預覽與 Quick Look
- 右側預覽窗格：圖片縮放/旋轉、文字/程式碼、Markdown（以 DOMPurify 清理）、PDF、音訊/影片
- 按 `Space` 開啟系統 Quick Look

### 實用工具與遠端連線
- 磁碟空間分析：選擇資料夾或磁碟後按需掃描，可逐層展開子資料夾，查看大型檔案、空資料夾與目錄佔用；刪除後直接更新目前結果，無需重新掃描
- 垃圾清理：掃描暫存檔案、應用程式快取、日誌與當機報告；可選掃描桌面、文件、下載中的個人文件垃圾（預設不勾選）；支援展開資料夾逐項勾選；可移至回收筒或永久清理；清理後直接更新結果，不自動重新掃描
- 清理白名單：可手動新增要忽略的資料夾/檔案路徑，支援 `~`（使用者主目錄）以及萬用字元 `*`（單層任意字元）、`**`（多層目錄）、`?`（單一字元）
- 遠端連線：支援 SFTP / FTP / FTPS / SMB / Rsync 及可選 SOCKS5/HTTP 代理；密碼儲存在系統鑰匙圈中，僅在實際使用對應遠端連線時讀取；只有存在已開啟的遠端分頁時才建立並保持連線，關閉所有相關分頁後即釋放連線

### 外觀、語言與快速鍵
- 淺色 / 深色 / 跟隨系統，可自訂強調色
- 介面字型與字型大小（小 / 標準 / 大 / 特大）、密度（標準 / 緊湊）
- 工具列樣式：現代命令列 / Win10 Ribbon 功能區
- 介面語言：跟隨系統（預設）/ 简体中文 / 繁體中文 / English / Français / Deutsch / Italiano / Español / 日本語 / 한국어，切換後立即套用
- 按鍵配置預設：Windows（Ctrl）/ macOS（Cmd）
- 快速鍵一覽與自訂快速鍵（衝突偵測、單項/全部重設）
- 細捲軸

### 系統整合
- 系統匣（單色範本圖示）與全域快速鍵 `Cmd+Shift+F` 顯示/隱藏視窗
- 原生 macOS 選單列（應用程式、檔案、編輯、顯示、視窗、輔助說明），切換語言時重建，包含系統「服務」子選單
- 透過原生 `NSDraggingSession` 將檔案拖曳到 Finder / 其他應用程式；支援從 Finder 拖入與視窗間拖放
- 完全磁碟存取權限偵測與引導；重新啟動應用程式的輔助功能
- 透過 `tauri-plugin-updater` + `tauri-plugin-process` 自動更新

## 已知限制

- macOS（`.dmg` / `.app`）、Linux（`.deb` / `.rpm` / AppImage）與 Windows（NSIS `.exe` 安裝套件）均由 GitHub Actions 建置。
- 檢視/解壓縮/建立 7z、rar 與分卷壓縮檔需要 `7zz`；RAR 僅支援讀取/解壓縮；ZIP 原地編輯會拒絕加密壓縮檔。
- 原生拖出與跨視窗拖放依賴 macOS `NSDraggingSession`；目前拖入本應用程式的其他視窗時會以複製方式處理。
- 應用程式選單包含系統服務子選單，但本應用程式本身未註冊為 Finder 右鍵選單的服務提供者。
- 翻譯於執行階段套用至介面；少數後端錯誤訊息或動態組合的字串可能仍為中文。
- 垃圾桶由本應用程式自建的紀錄檔（`~/Library/Application Support/win-file-manager/trash-journal.json`）支援，不會列出由 Finder 刪除的項目。
- 本應用程式未啟用沙盒；存取桌面、文件、下載等受保護資料夾時可能需要「完全磁碟存取」權限。
- 本應用程式採用 ad-hoc 簽章；重新安裝後，macOS 可能會要求重新授予完全磁碟存取權限。

## 自動更新說明

已整合 `tauri-plugin-updater` + `tauri-plugin-process`：

- 啟動時靜默檢查更新；有新版本時提示（稍後 / 忽略此版本 / 立即更新）
- 「關於 WinFile」→「軟體更新」支援手動檢查、下載進度、安裝與重新啟動

發布與更新流程：

- 更新端點：`https://github.com/qq476605474/win-file-manager/releases/latest/download/latest.json`
- 已設定專用簽章金鑰組：公鑰存放於 `src-tauri/tauri.conf.json`（`plugins.updater.pubkey`）；私鑰保存在本機 `internal/win-file-manager.key`（不提交），並設定為儲存庫 Secret `TAURI_SIGNING_PRIVATE_KEY`
- 推送 `v*` 標籤時，GitHub Actions 會以 `--config src-tauri/tauri.updater.conf.json` 建置，產生更新程式成品、`.sig` 簽章與 `latest.json`，並上傳至 Release
- 發布新版本：更新 `package.json` / `src-tauri/tauri.conf.json` 中的 `version`，提交後推送新的 `vX.Y.Z` 標籤；已安裝的舊版本會透過更新端點取得更新

## 技術堆疊

- **外殼 / 後端**：Tauri 2 + Rust（`notify`、`sysinfo`、`walkdir`、`zip` / `tar` / `flate2`）
- **前端**：Vue 3 + TypeScript + Vite + Pinia
- **介面**：Naive UI + `@vicons/fluent` 圖示
- **測試**：Rust 單元測試 + Vitest

## 開發與建置

```bash
npm install
npm run desktop:dev        # 啟動 Tauri + Vite 開發模式
npm run desktop:build      # 建置 macOS .app / .dmg
npm test                   # 前端 Vitest
npm run build              # 前端型別檢查 + 建置
cd src-tauri && cargo test # Rust 單元測試
```

開發期間在瀏覽器開啟 `http://localhost:1420` 會啟用介面預覽 Mock（`src/services/mockTauri.ts`，僅於開發模式動態載入，不會包含在正式建置中）。

## 專案結構

```
src/                       Vue 3 前端
  components/              介面元件
  stores/                  Pinia 狀態（settings / fs / transfer / ui / pane）
  services/                Tauri invoke 封裝、回饋訊息、開發用 Mock
  utils/                   排序、格式化、路徑、字型、快速鍵、i18n、批次重新命名
  styles/main.css          主題變數與版面樣式
src-tauri/src/             Rust 後端
  fs_util.rs               目錄列表、麵包屑、驗證、檔案屬性
  platform.rs              平台抽象（macOS + Windows/Linux 預留實作）
  transfer.rs              複製/移動、衝突策略、進度、暫停/取消
  archive.rs               壓縮檔瀏覽、解壓縮、壓縮、加密、ZIP 編輯
  tools.rs                 雜湊、重複檔案、隱藏/唯讀、Finder 標籤/註解、時間
  trash.rs                 垃圾桶紀錄與還原
  history.rs               復原 / 重做 / 操作紀錄
  search.rs                遞迴搜尋
  disk_usage.rs            磁碟空間分析
  cleaner.rs               垃圾掃描、清理規則與白名單
  remote.rs                SFTP / FTP / FTPS / SMB / Rsync 連線與傳輸
  compare.rs               資料夾與文字比對
  menu.rs                  原生選單列與在地化
  commands.rs              Tauri 命令
  lib.rs / state.rs        應用程式初始化、系統匣、全域快速鍵、共用狀態
tests/                     Vitest 單元測試
```

## 作者

- 作者：qq476605474
- GitHub：<https://github.com/qq476605474>
- Bilibili：<https://space.bilibili.com/29222259>