# RustChrome 繁體中文版

以 RustChrome v0.2.4 為基礎的修改版（Windows / WebView2）：

- **繁體中文介面**：自動跟隨 Windows 語言（zh-TW / zh-HK / zh-MO），也可在「設定 → 語言」手動切換繁體中文 / English。網站語言（Accept-Language 與 navigator.language）會跟隨介面語言。
- **Chrome 擴充功能**：透過 WebView2 的擴充功能 API 載入。將未封裝的擴充功能資料夾（內含 `manifest.json`）、`.crx` 或 `.zip` 放進 `%LOCALAPPDATA%\RustChrome\extensions`，重新啟動或用「設定 → 擴充功能 → 重新載入」即可。Chrome 線上應用程式商店無法直接安裝到 WebView2，請先下載 `.crx` 再放進資料夾。
- 使用者指令碼維持原有方式（`%LOCALAPPDATA%\RustChrome\userscripts`）。

原始專案：https://github.com/RustChrome/RustChrome（MIT）
