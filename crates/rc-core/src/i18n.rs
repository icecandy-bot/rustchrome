//! UI language: English and Traditional Chinese (Taiwan).
//!
//! The preference is `"auto"`, `"en"` or `"zh-TW"`; auto follows the system
//! locale the shell reports (zh-TW / zh-HK / zh-MO and other Traditional
//! Chinese locales resolve to `Tw`, everything else to `En`). Strings live in
//! one table so the HTML chrome, the generated pages and the shell notices
//! all read from the same source. `{name}` placeholders are filled by callers.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Tw,
}

impl Lang {
    /// Resolve the stored preference against the system locale name
    /// (e.g. `"zh-TW"` from `GetUserDefaultLocaleName`, or `$LANG`).
    pub fn resolve(pref: &str, system_locale: &str) -> Lang {
        match pref {
            "en" => Lang::En,
            "zh-TW" | "zh-tw" | "tw" => Lang::Tw,
            _ => {
                let l = system_locale.to_ascii_lowercase().replace('_', "-");
                if l.starts_with("zh-tw")
                    || l.starts_with("zh-hk")
                    || l.starts_with("zh-mo")
                    || l.contains("hant")
                {
                    Lang::Tw
                } else {
                    Lang::En
                }
            }
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Tw => "zh-TW",
        }
    }

    /// Value for the WebView2 `--accept-lang` switch, so sites serve the
    /// language the UI is in.
    pub fn accept_lang(self) -> &'static str {
        match self {
            Lang::En => "en-US,en",
            Lang::Tw => "zh-TW,zh;q=0.9,en;q=0.8",
        }
    }
}

/// `(key, English, 繁體中文)`. Taiwan Windows/Chrome terminology.
pub const STRINGS: &[(&str, &str, &str)] = &[
    // toolbar / tabs
    ("new_tab", "New tab", "新分頁"),
    ("new_tab_tip", "New tab (Ctrl+T)", "新分頁 (Ctrl+T)"),
    ("back", "Back", "上一頁"),
    ("back_tip", "Back (Alt+Left)", "上一頁 (Alt+左)"),
    ("forward", "Forward", "下一頁"),
    ("forward_tip", "Forward (Alt+Right)", "下一頁 (Alt+右)"),
    ("reload", "Reload", "重新載入"),
    ("reload_tip", "Reload (Ctrl+R)", "重新載入 (Ctrl+R)"),
    ("omnibox_ph", "Search {engine} or type a URL", "搜尋 {engine} 或輸入網址"),
    ("omnibox_label", "Address and search bar", "網址與搜尋列"),
    ("bookmark_tip", "Bookmark this tab (Ctrl+D)", "將此分頁加入書籤 (Ctrl+D)"),
    ("bookmark", "Bookmark", "書籤"),
    ("profile", "Profile", "個人資料"),
    ("menu_tip", "Customise and control RustChrome", "自訂及管理 RustChrome"),
    ("menu", "Menu", "選單"),
    ("close_tab", "Close tab", "關閉分頁"),
    // find bar
    ("find_ph", "Find in page", "在頁面中尋找"),
    ("find_prev", "Previous (Shift+Enter)", "上一個 (Shift+Enter)"),
    ("find_next", "Next (Enter)", "下一個 (Enter)"),
    ("close", "Close (Esc)", "關閉 (Esc)"),
    // menu
    ("reopen_closed", "Reopen closed tab", "重新開啟已關閉的分頁"),
    ("recently_closed", "Recently closed…", "最近關閉…"),
    ("search_tabs", "Search tabs…", "搜尋分頁…"),
    ("find_in_page", "Find in page…", "在頁面中尋找…"),
    ("zoom_in", "Zoom in", "放大"),
    ("zoom_out", "Zoom out", "縮小"),
    ("reset_zoom", "Reset zoom", "重設縮放比例"),
    ("downloads_folder", "Downloads folder", "下載資料夾"),
    ("bookmarks", "Bookmarks", "書籤"),
    ("extensions", "Extensions", "擴充功能"),
    ("privacy", "Privacy", "隱私權"),
    ("downloads", "Downloads", "下載項目"),
    ("new_identity", "New identity (clear cookies + site data)", "新身分（清除 Cookie 與網站資料）"),
    ("clear_on_exit", "Clear data on exit: {state}", "結束時清除資料：{state}"),
    ("antifp", "Anti-fingerprinting: {state}", "防指紋追蹤：{state}"),
    ("force_dark", "Force dark pages: {state}", "強制深色頁面：{state}"),
    ("theme_label", "Theme: {name}", "主題：{name}"),
    ("on", "on", "開"),
    ("off", "off", "關"),
    ("settings", "Settings…", "設定…"),
    ("quit", "Quit", "結束"),
    ("confirm_new_identity", "Clear cookies and site data and close every tab?", "要清除 Cookie 與網站資料，並關閉所有分頁嗎？"),
    // settings panel
    ("settings_title", "Settings", "設定"),
    ("language", "Language", "語言"),
    ("language_hint", "Interface language; auto follows Windows", "介面語言；自動會跟隨 Windows"),
    ("lang_auto", "Auto (system)", "自動（跟隨系統）"),
    ("search_engine", "Search engine", "搜尋引擎"),
    ("search_engine_hint", "Used by the address bar and the new tab page", "用於網址列與新分頁頁面"),
    ("strict_mode", "Strict mode", "嚴格模式"),
    ("strict_hint", "Deny WebGL and remove WebRTC entirely. Breaks some sites; off by default.", "封鎖 WebGL 並完全移除 WebRTC。會弄壞部分網站；預設關閉。"),
    ("userscripts", "Userscripts", "使用者指令碼"),
    ("open_folder", "Open folder", "開啟資料夾"),
    ("reload_btn", "Reload", "重新載入"),
    ("extensions_hint", "Chrome extensions (.crx / .zip / unpacked folders) load from this folder", "Chrome 擴充功能（.crx / .zip / 未封裝資料夾）會從這個資料夾載入"),
    ("session", "Session", "工作階段"),
    ("session_hint", "Private keeps nothing on disk; Standard keeps cookies and logins between launches (new tabs)", "私人模式不在磁碟保留任何資料；標準模式會保留 Cookie 與登入狀態（新分頁）"),
    ("session_private", "Private", "私人"),
    ("session_standard", "Standard", "標準"),
    ("restore_tabs", "Restore tabs after a crash", "當機後還原分頁"),
    ("restore_hint", "A clean exit closes them; only a crash brings them back", "正常結束會關閉分頁；只有當機才會還原"),
    ("bookmarks_hint", "Import Chrome's profile directly, or any Chrome/Firefox HTML export", "直接匯入 Chrome 設定檔，或任何 Chrome/Firefox 匯出的 HTML"),
    ("export", "Export", "匯出"),
    ("import", "Import", "匯入"),
    ("bm_path_ph", "Chrome profile (auto) or path to .html / Bookmarks", "Chrome 設定檔（自動）或 .html / Bookmarks 路徑"),
    ("site_rules", "Site rules", "網站規則"),
    ("site_rules_hint", "Everything is denied unless a rule allows it for that host", "除非規則允許該主機，否則一律封鎖"),
    ("rule_host_ph", "host, e.g. meet.example.com", "主機，例如 meet.example.com"),
    ("allow", "Allow", "允許"),
    ("deny", "Deny", "封鎖"),
    ("add", "Add", "新增"),
    ("remove", "Remove", "移除"),
    ("search_engines", "Search engines", "搜尋引擎"),
    ("search_engines_hint", "Template must contain {q}", "範本必須包含 {q}"),
    ("name_ph", "Name", "名稱"),
    ("downloads_folder_hint", "Where downloaded files land", "下載檔案存放位置"),
    // panels
    ("recently_closed_title", "Recently closed", "最近關閉"),
    ("nothing_closed", "Nothing closed yet.", "尚無已關閉的分頁。"),
    ("clear_list", "Clear list", "清除清單"),
    ("tabsearch_ph", "Search tabs by title or address", "以標題或網址搜尋分頁"),
    ("no_matching_tabs", "No matching tabs.", "沒有符合的分頁。"),
    ("downloads_title", "Downloads", "下載項目"),
    ("no_downloads", "No downloads yet.", "尚無下載項目。"),
    ("dl_done", "Done", "完成"),
    ("dl_failed", "Failed", "失敗"),
    ("cancel", "Cancel", "取消"),
    ("show_in_folder", "Show", "顯示"),
    ("downloaded", "Downloaded {name}", "已下載 {name}"),
    // new tab page
    ("nt_title", "New Tab", "新分頁"),
    ("nt_search_btn", "{engine} Search", "{engine} 搜尋"),
    ("nt_lucky", "I'm Feeling Lucky", "好手氣"),
    // error page
    ("err_title", "Can't be reached", "無法連上這個網站"),
    ("err_head", "This site can’t be reached", "無法連上這個網站"),
    ("err_body", "{url} could not be loaded.", "無法載入 {url}。"),
    ("err_hint", "Check the address, or your network connection, then try again.", "請檢查網址或網路連線，然後再試一次。"),
    // bookmarks page
    ("bm_empty", "No bookmarks yet — hit the star in the toolbar.", "尚無書籤 — 點工具列上的星號即可加入。"),
    ("bm_name", "Name", "名稱"),
    ("bm_url", "URL", "網址"),
    // extensions page
    ("ext_sub", "Chrome extensions load through WebView2's extension API. Userscripts run alongside them.", "Chrome 擴充功能透過 WebView2 的擴充功能 API 載入，使用者指令碼也會一併執行。"),
    ("ext_installed", "Installed extensions", "已安裝的擴充功能"),
    ("ext_none", "No extensions installed yet.", "尚未安裝任何擴充功能。"),
    ("ext_name", "Extension", "擴充功能"),
    ("ext_path", "Path", "路徑"),
    ("ext_add_head", "Add one:", "新增擴充功能："),
    ("ext_add_body", "put an unpacked extension folder (containing manifest.json), a .crx or a .zip into the folder below, then restart RustChrome or use Settings → Extensions → Reload. The Chrome Web Store cannot install directly into WebView2; download the .crx first (for example with a CRX downloader) and drop it in.", "將未封裝的擴充功能資料夾（內含 manifest.json）、.crx 或 .zip 放進下方資料夾，然後重新啟動 RustChrome，或用「設定 → 擴充功能 → 重新載入」。Chrome 線上應用程式商店無法直接安裝到 WebView2；請先下載 .crx（例如用 CRX 下載工具）再放進來。"),
    ("ext_scripts", "Userscripts", "使用者指令碼"),
    ("ext_script", "Script", "指令碼"),
    ("ext_no_scripts", "No userscripts installed yet.", "尚未安裝任何使用者指令碼。"),
    ("ext_script_add", "Drop a .js file into the userscripts folder, then use Settings → Userscripts → Reload.", "將 .js 檔案放進使用者指令碼資料夾，然後用「設定 → 使用者指令碼 → 重新載入」。"),
    ("ext_loaded", "Loaded {count} extension(s)", "已載入 {count} 個擴充功能"),
    ("ext_installing", "Downloading extension…", "正在下載擴充功能…"),
    ("ext_installed_ok", "Extension installed", "擴充功能安裝完成"),
    ("ext_install_failed", "Extension download failed", "擴充功能下載失敗"),
    ("ext_store_btn", "Add to RustChrome", "加到 RustChrome"),
    ("yt_adblock", "YouTube ad auto-skip", "YouTube 廣告自動跳過"),
    ("yt_adblock_hint", "Built in: clicks Skip, mutes and fast-forwards ads", "內建：自動按略過、靜音並快轉廣告"),
    ("ext_no_popup", "This extension has no toolbar popup", "這個擴充功能沒有工具列彈出頁"),
    ("ext_failed", "Extension failed to load: {name} ({error})", "擴充功能載入失敗：{name}（{error}）"),
    // notices
    ("notice_no_chrome_profile", "No Chrome profile found. Paste a bookmarks file path.", "找不到 Chrome 設定檔。請貼上書籤檔案路徑。"),
    ("notice_import_failed", "Import failed: {error}", "匯入失敗：{error}"),
    ("notice_export_failed", "Export failed: {error}", "匯出失敗：{error}"),
    ("notice_engine_template", "Search engine template must be an http(s) URL containing {q}", "搜尋引擎範本必須是包含 {q} 的 http(s) 網址"),
    ("notice_engine_added", "Added search engine {label}", "已新增搜尋引擎 {label}"),
    ("notice_rule_host", "Site rule needs a host name", "網站規則需要主機名稱"),
    ("notice_imported", "Imported {added} bookmark(s), skipped {skipped} duplicate(s) from {file}", "已從 {file} 匯入 {added} 個書籤，略過 {skipped} 個重複項目"),
    ("notice_exported", "Exported {count} bookmark(s) to {path}", "已匯出 {count} 個書籤至 {path}"),
    ("notice_rule_set", "{state} {kind} for {host}", "已{state} {host} 的 {kind}"),
    ("allowed", "Allowed", "允許"),
    ("denied", "Denied", "封鎖"),
    ("err_network", "Network error (status {status}).", "網路錯誤（狀態 {status}）。"),
    // customisation
    ("appearance", "Appearance", "外觀"),
    ("theme_pick", "Theme", "主題"),
    ("accent", "Accent colour", "強調色"),
    ("accent_hint", "Buttons, links and highlights", "按鈕、連結與醒目提示"),
    ("accent_default", "Theme default", "跟隨主題"),
    ("ui_scale", "Interface size", "介面大小"),
    ("bookmarks_bar", "Show bookmarks bar", "顯示書籤列"),
    ("home_button", "Show home button", "顯示首頁按鈕"),
    ("home", "Home", "首頁"),
    ("on_startup", "On startup", "啟動時"),
    ("startup_newtab", "Open the new tab page", "開啟新分頁頁面"),
    ("startup_restore", "Continue where you left off", "繼續上次未完成的工作"),
    ("startup_homepage", "Open my homepage", "開啟我的首頁"),
    ("homepage", "Homepage", "首頁"),
    ("homepage_ph", "https://example.com (empty = new tab page)", "https://example.com（空白 = 新分頁頁面）"),
    ("nt_page", "New tab page", "新分頁頁面"),
    ("nt_bg", "Background", "背景"),
    ("nt_bg_theme", "Theme", "跟隨主題"),
    ("nt_bg_ocean", "Ocean", "海洋"),
    ("nt_bg_sunset", "Sunset", "夕陽"),
    ("nt_bg_forest", "Forest", "森林"),
    ("nt_bg_grape", "Grape", "葡萄"),
    ("nt_bg_mono", "Mono", "單色"),
    ("nt_shortcuts", "Show bookmark shortcuts", "顯示書籤捷徑"),
    ("history", "History", "歷程記錄"),
    ("print", "Print…", "列印…"),
    ("find_case", "Match case", "區分大小寫"),
    // theme names
    ("theme_light", "Light", "淺色"),
    ("theme_dark", "Dark", "深色"),
    ("theme_graphite", "Graphite", "石墨"),
    ("theme_sepia", "Sepia", "復古"),
    ("theme_midnight", "Midnight", "午夜"),
    ("theme_nord", "Nord", "Nord"),
];

pub fn t(lang: Lang, key: &str) -> &'static str {
    for (k, en, tw) in STRINGS {
        if *k == key {
            return match lang {
                Lang::En => en,
                Lang::Tw => tw,
            };
        }
    }
    key_leak(key)
}

/// Unknown keys render as themselves; leak is bounded by the key set the
/// code actually asks for, and a test keeps every key in the table.
fn key_leak(key: &str) -> &'static str {
    Box::leak(key.to_string().into_boxed_str())
}

/// `t` with `{name}` placeholders filled from `(name, value)` pairs.
pub fn tf(lang: Lang, key: &str, args: &[(&str, &str)]) -> String {
    let mut s = t(lang, key).to_string();
    for (name, value) in args {
        s = s.replace(&format!("{{{name}}}"), value);
    }
    s
}

/// The whole table as a JSON object for the HTML chrome.
pub fn dict_json(lang: Lang) -> String {
    let map: std::collections::BTreeMap<&str, &str> = STRINGS
        .iter()
        .map(|(k, en, tw)| (*k, if lang == Lang::Tw { *tw } else { *en }))
        .collect();
    serde_json::to_string(&map).unwrap_or_else(|_| "{}".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_pref_and_locale() {
        assert_eq!(Lang::resolve("auto", "zh-TW"), Lang::Tw);
        assert_eq!(Lang::resolve("auto", "zh-HK"), Lang::Tw);
        assert_eq!(Lang::resolve("auto", "zh_CN.UTF-8"), Lang::En);
        assert_eq!(Lang::resolve("auto", "en-US"), Lang::En);
        assert_eq!(Lang::resolve("en", "zh-TW"), Lang::En);
        assert_eq!(Lang::resolve("zh-TW", "en-US"), Lang::Tw);
    }

    #[test]
    fn every_key_unique_and_translated() {
        let mut seen = std::collections::HashSet::new();
        for (k, en, tw) in STRINGS {
            assert!(seen.insert(k), "duplicate key {k}");
            assert!(!en.is_empty() && !tw.is_empty(), "empty string for {k}");
        }
    }
}
