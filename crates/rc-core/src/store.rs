//! On-disk stores: preferences, bookmarks and userscripts.
//!
//! Every write is atomic (temp file + rename) and every load falls back to
//! defaults instead of failing, so a corrupt JSON file can never stop the
//! browser from starting. This also fixes the Linux shell's old habit of
//! rewriting `prefs.json` with only the keys it happened to know about.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::{data_dir, SEARCH_ENGINES};

fn write_atomic(path: &PathBuf, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

// ---------------------------------------------------------------- preferences

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Prefs {
    /// Theme id from `themes::THEMES` (e.g. "light", "dark", "nord"). Any
    /// unknown value is repaired to the default on load.
    pub theme: String,
    /// Invert page colours with a filter (opt-in, off by default).
    pub force_dark: bool,
    /// Pin the fingerprint: UA override, WebGL/WebRTC shims, injected script.
    pub antifp: bool,
    /// Strict mode: WebGL contexts denied and WebRTC removed entirely, at the
    /// cost of breaking some sites. Off = coerce instead of remove.
    pub strict: bool,
    /// Keep cookies/cache on disk between launches. Off = InPrivate tabs
    /// (Private Session), on = Standard Session.
    pub keep_session: bool,
    /// Reopen the tabs from the previous run when it ended in a crash.
    pub restore_session: bool,
    /// User-defined search engines, in addition to the built-in list.
    pub engines: Vec<crate::features::CustomEngine>,
    pub show_bookmarks: bool,
    /// Search engine id from `SEARCH_ENGINES`.
    pub engine: String,
    pub find_case: bool,
    pub zoom: f64,
    /// Clear the web data store when the window closes (Private Session).
    pub autoclear: bool,
    /// Interface language: "auto" (follow the system), "en" or "zh-TW".
    pub lang: String,
    /// Custom accent colour ("#rrggbb"); empty = theme default.
    pub accent: String,
    /// Interface scale (font/toolbar size multiplier).
    pub ui_scale: f64,
    /// Show the home button in the toolbar.
    pub show_home: bool,
    /// Page the home button (and startup "homepage") opens; empty = new tab.
    pub homepage: String,
    /// On startup: "newtab", "restore" (previous tabs) or "homepage".
    pub startup: String,
    /// New-tab background: "theme", "ocean", "sunset", "forest", "grape", "mono".
    pub nt_bg: String,
    /// Show bookmark shortcuts on the new tab page.
    pub nt_shortcuts: bool,
    /// Built-in YouTube ad auto-skip (extensions like sBlock rely on Chrome
    /// APIs WebView2 does not provide, so the shell does it natively).
    pub yt_adblock: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: "light".to_string(),
            force_dark: false,
            antifp: true,
            strict: false,
            keep_session: false,
            restore_session: true,
            engines: Vec::new(),
            show_bookmarks: true,
            // Same default as the GTK build (HOME + search are Google).
            engine: "google".to_string(),
            find_case: false,
            zoom: 1.0,
            autoclear: true,
            lang: "auto".to_string(),
            accent: String::new(),
            ui_scale: 1.0,
            show_home: true,
            homepage: String::new(),
            startup: "newtab".to_string(),
            nt_bg: "theme".to_string(),
            nt_shortcuts: true,
            yt_adblock: true,
        }
    }
}

impl Prefs {
    pub fn path() -> PathBuf {
        data_dir().join("prefs.json")
    }

    pub fn load() -> Self {
        let mut p: Prefs = std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if !SEARCH_ENGINES.iter().any(|e| e.0 == p.engine) {
            p.engine = SEARCH_ENGINES[0].0.to_string();
        }
        if !crate::themes::known(&p.theme) {
            p.theme = crate::themes::DEFAULT_ID.to_string();
        }
        p.zoom = p.zoom.clamp(0.25, 5.0);
        p
    }

    pub fn save(&self) -> std::io::Result<()> {
        let s = serde_json::to_string_pretty(self)?;
        write_atomic(&Self::path(), s.as_bytes())
    }

    /// Resolve a search template, honouring custom engines.
    pub fn template_for(&self, id: &str) -> String {
        crate::features::resolve_template(id, &self.engines)
    }

    /// Whether the active theme is a dark theme. Resolves through the theme
    /// registry; always well-defined even if `theme` were somehow unknown.
    pub fn is_dark(&self) -> bool {
        crate::themes::resolve(&self.theme).is_dark
    }

    /// The active theme's palette. Well-defined for any `theme` value because
    /// the registry falls back to the default for unknown ids.
    pub fn palette(&self) -> crate::themes::Palette {
        crate::themes::resolve(&self.theme).palette
    }

    /// Read one setting by the name the UI uses. `None` means "no such key",
    /// so a typo cannot silently read as `false`.
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        Some(match key {
            "force_dark" => self.force_dark,
            "antifp" => self.antifp,
            "strict" => self.strict,
            "keep_session" => self.keep_session,
            "restore_session" => self.restore_session,
            "show_bookmarks" => self.show_bookmarks,
            "find_case" => self.find_case,
            "autoclear" => self.autoclear,
            "theme" => self.is_dark(),
            _ => return None,
        })
    }

    /// Numeric counterpart of [`Prefs::get_bool`].
    pub fn get_f64(&self, key: &str) -> Option<f64> {
        match key {
            "zoom" => Some(self.zoom),
            _ => None,
        }
    }

    /// Apply one setting coming from the UI. Unknown keys are ignored.
    pub fn set_json(&mut self, key: &str, value: &serde_json::Value) -> bool {
        let mut changed = true;
        match key {
            "theme" => {
                self.theme = match value.as_str() {
                    Some(id) if crate::themes::known(id) => id.to_string(),
                    _ => crate::themes::DEFAULT_ID.to_string(),
                }
            }
            "force_dark" => self.force_dark = value.as_bool().unwrap_or(self.force_dark),
            "antifp" => self.antifp = value.as_bool().unwrap_or(self.antifp),
            "strict" => self.strict = value.as_bool().unwrap_or(self.strict),
            "keep_session" => self.keep_session = value.as_bool().unwrap_or(self.keep_session),
            "restore_session" => {
                self.restore_session = value.as_bool().unwrap_or(self.restore_session)
            }
            "show_bookmarks" => {
                self.show_bookmarks = value.as_bool().unwrap_or(self.show_bookmarks)
            }
            "find_case" => self.find_case = value.as_bool().unwrap_or(self.find_case),
            "autoclear" => self.autoclear = value.as_bool().unwrap_or(self.autoclear),
            "engine" => {
                if let Some(id) = value.as_str() {
                    if SEARCH_ENGINES.iter().any(|e| e.0 == id) {
                        self.engine = id.to_string();
                    }
                }
            }
            "zoom" => self.zoom = value.as_f64().unwrap_or(self.zoom).clamp(0.25, 5.0),
            "accent" => {
                if let Some(c) = value.as_str() {
                    if c.is_empty()
                        || (c.len() == 7 && c.starts_with('#')
                            && c[1..].chars().all(|ch| ch.is_ascii_hexdigit()))
                    {
                        self.accent = c.to_string();
                    }
                }
            }
            "ui_scale" => self.ui_scale = value.as_f64().unwrap_or(self.ui_scale).clamp(0.8, 1.5),
            "show_home" => self.show_home = value.as_bool().unwrap_or(self.show_home),
            "homepage" => {
                if let Some(u) = value.as_str() {
                    self.homepage = u.trim().to_string();
                }
            }
            "startup" => {
                if let Some(id) = value.as_str() {
                    if ["newtab", "restore", "homepage"].contains(&id) {
                        self.startup = id.to_string();
                    }
                }
            }
            "nt_bg" => {
                if let Some(id) = value.as_str() {
                    if ["theme", "ocean", "sunset", "forest", "grape", "mono"].contains(&id) {
                        self.nt_bg = id.to_string();
                    }
                }
            }
            "nt_shortcuts" => {
                self.nt_shortcuts = value.as_bool().unwrap_or(self.nt_shortcuts)
            }
            "yt_adblock" => self.yt_adblock = value.as_bool().unwrap_or(self.yt_adblock),
            "lang" => {
                if let Some(id) = value.as_str() {
                    if ["auto", "en", "zh-TW"].contains(&id) {
                        self.lang = id.to_string();
                    }
                }
            }
            _ => changed = false,
        }
        changed
    }
}

// ------------------------------------------------------------------ bookmarks

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

pub fn bookmarks_path() -> PathBuf {
    data_dir().join("bookmarks.json")
}

pub fn load_bookmarks() -> Vec<Bookmark> {
    std::fs::read_to_string(bookmarks_path())
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<Bookmark>>(&s).ok())
        .unwrap_or_default()
}

pub fn save_bookmarks(items: &[Bookmark]) -> std::io::Result<()> {
    let s = serde_json::to_string_pretty(items)?;
    write_atomic(&bookmarks_path(), s.as_bytes())
}

// ---------------------------------------------------------------- userscripts

#[derive(Clone, Debug)]
pub struct Userscript {
    pub name: String,
    pub code: String,
}

pub fn userscript_dir() -> PathBuf {
    let d = data_dir().join("userscripts");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Paths of every installed userscript, sorted.
pub fn userscript_files() -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(userscript_dir()) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "js").unwrap_or(false))
        .collect();
    paths.sort();
    paths
}

/// Read every `.js` file in the userscript folder, sorted by name for a stable
/// injection order.
pub fn load_userscripts() -> Vec<Userscript> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(userscript_dir()) else {
        return out;
    };
    let mut paths: Vec<PathBuf> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "js").unwrap_or(false))
        .collect();
    paths.sort();
    for p in paths {
        if let (Ok(code), Some(name)) = (
            std::fs::read_to_string(&p),
            p.file_stem().map(|s| s.to_string_lossy().to_string()),
        ) {
            out.push(Userscript { name, code });
        }
    }
    out
}

/// Make an arbitrary string safe as a file name on Windows and Unix.
pub fn sanitize_filename(raw: &str) -> String {
    let mut s: String = raw
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    s = s.trim_matches(|c: char| c == '.' || c == ' ').to_string();
    if s.is_empty() {
        s = "download".to_string();
    }
    const RESERVED: &[&str] = &[
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let stem = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    if RESERVED.contains(&stem.as_str()) {
        s = format!("_{s}");
    }
    if s.chars().count() > 120 {
        s = s.chars().take(120).collect();
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefs_roundtrip_keeps_unrelated_keys() {
        // The old shell reset anti-fingerprinting whenever the theme changed.
        let mut p = Prefs {
            antifp: false,
            engine: "google".into(),
            ..Default::default()
        };
        p.set_json("theme", &serde_json::json!("dark"));
        assert_eq!(p.theme, "dark");
        assert!(
            !p.antifp,
            "toggling the theme must not reset anti-fingerprinting"
        );
        assert_eq!(p.engine, "google");
    }

    #[test]
    fn changing_one_setting_never_resets_the_others() {
        // The shell's old raw-JSON writer dropped every key it did not know,
        // so toggling the theme erased zoom, antifp and the cleanup setting.
        let mut p = Prefs {
            zoom: 1.3,
            antifp: false,
            autoclear: false,
            keep_session: true,
            ..Default::default()
        };
        p.set_json("theme", &serde_json::json!("dark"));
        assert_eq!(p.theme, "dark");
        assert_eq!(p.zoom, 1.3);
        assert!(!p.antifp);
        assert!(!p.autoclear);
        assert!(p.keep_session);

        p.set_json("force_dark", &serde_json::json!(true));
        assert_eq!(p.zoom, 1.3);
        assert!(!p.antifp);
    }

    #[test]
    fn getters_agree_with_setters_and_reject_unknown_keys() {
        let mut p = Prefs::default();
        assert_eq!(p.get_bool("autoclear"), Some(true));
        assert!(p.set_json("autoclear", &serde_json::json!(false)));
        assert_eq!(p.get_bool("autoclear"), Some(false));

        // "dark" is the shell's alias for the theme string, not a stored key.
        assert_eq!(p.get_bool("dark"), None);
        p.set_json("theme", &serde_json::json!("dark"));
        assert_eq!(p.get_bool("theme"), Some(true));

        assert_eq!(p.get_f64("zoom"), Some(1.0));
        assert_eq!(p.get_f64("nonsense"), None);
    }

    #[test]
    fn autoclear_survives_serialisation() {
        let p = Prefs {
            autoclear: false,
            ..Default::default()
        };
        let s = serde_json::to_string(&p).unwrap();
        let back: Prefs = serde_json::from_str(&s).unwrap();
        assert!(!back.autoclear);
    }

    #[test]
    fn prefs_reject_unknown_engine_and_theme() {
        let mut p = Prefs::default();
        p.set_json("engine", &serde_json::json!("not-a-thing"));
        assert_ne!(p.engine, "not-a-thing");
        p.set_json("theme", &serde_json::json!("chartreuse"));
        assert_eq!(p.theme, "light");
    }

    #[test]
    fn known_engine_is_accepted_and_survives_serialisation() {
        let mut p = Prefs::default();
        assert!(p.set_json("engine", &serde_json::json!("gronnfalk")));
        assert_eq!(p.engine, "gronnfalk");
        let back: Prefs = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.engine, "gronnfalk");
    }

    #[test]
    fn sanitize_blocks_traversal_and_reserved_names() {
        assert_eq!(sanitize_filename("../../evil.exe"), "_.._evil.exe");
        assert_eq!(sanitize_filename("a/b\\c.zip"), "a_b_c.zip");
        assert_eq!(sanitize_filename("CON.exe"), "_CON.exe");
        assert_eq!(sanitize_filename("   "), "download");
        assert_eq!(sanitize_filename("report.pdf"), "report.pdf");
    }

    #[test]
    fn bookmarks_serialize() {
        let b = vec![Bookmark {
            title: "A".into(),
            url: "https://a.test".into(),
        }];
        let s = serde_json::to_string(&b).unwrap();
        let back: Vec<Bookmark> = serde_json::from_str(&s).unwrap();
        assert_eq!(back, b);
    }
}

// ---------------------------------------------------------------- extensions

/// Chrome extensions live here: unpacked folders (with `manifest.json`), or
/// `.crx` / `.zip` packages that get unpacked on scan.
pub fn extensions_dir() -> PathBuf {
    let d = data_dir().join("extensions");
    let _ = std::fs::create_dir_all(&d);
    d
}

#[derive(Clone, Debug)]
pub struct ExtensionInfo {
    pub name: String,
    pub path: PathBuf,
    /// Toolbar popup page from the manifest, if any.
    pub popup: String,
}

/// Unpack any `.crx` / `.zip` dropped into the extensions folder, then list
/// every unpacked extension (a folder holding `manifest.json`).
pub fn scan_extensions() -> Vec<ExtensionInfo> {
    let dir = extensions_dir();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.filter_map(|e| e.ok()) {
            let p = e.path();
            let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase());
            if matches!(ext.as_deref(), Some("crx") | Some("zip")) {
                let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                let dest = dir.join(&stem);
                if !dest.join("manifest.json").exists() {
                    let _ = unpack_package(&p, &dest);
                }
            }
        }
    }
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.filter_map(|e| e.ok()) {
            let p = e.path();
            if p.is_dir() && p.join("manifest.json").exists() {
                out.push(ExtensionInfo {
                    name: manifest_name(&p),
                    popup: manifest_popup(&p),
                    path: p,
                });
            }
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

fn manifest_popup(dir: &PathBuf) -> String {
    let Ok(text) = std::fs::read_to_string(dir.join("manifest.json")) else {
        return String::new();
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else {
        return String::new();
    };
    for key in ["action", "browser_action", "page_action"] {
        if let Some(p) = v
            .get(key)
            .and_then(|a| a.get("default_popup"))
            .and_then(|p| p.as_str())
        {
            return p.to_string();
        }
    }
    String::new()
}

fn manifest_name(dir: &PathBuf) -> String {
    let fallback = dir.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let Ok(text) = std::fs::read_to_string(dir.join("manifest.json")) else { return fallback };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return fallback };
    match v.get("name").and_then(|n| n.as_str()) {
        // "__MSG_appName__" needs the _locales table; the folder name reads better than the key.
        Some(n) if !n.starts_with("__MSG_") && !n.is_empty() => n.to_string(),
        _ => fallback,
    }
}

/// Extract a `.crx` (zip with a Cr24 header) or plain `.zip` into `dest`.
fn unpack_package(pkg: &PathBuf, dest: &PathBuf) -> std::io::Result<()> {
    let bytes = std::fs::read(pkg)?;
    let zip_bytes: &[u8] = if bytes.starts_with(b"Cr24") && bytes.len() > 12 {
        // CRX3: magic, version, header length, header, then the zip.
        let header_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
        let start = 12 + header_len;
        if start >= bytes.len() {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "bad crx header"));
        }
        &bytes[start..]
    } else {
        &bytes
    };
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip_bytes))
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
    std::fs::create_dir_all(dest)?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))?;
        let Some(rel) = file.enclosed_name() else { continue };
        let out = dest.join(rel);
        if file.is_dir() {
            std::fs::create_dir_all(&out)?;
        } else {
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut buf = Vec::new();
            std::io::Read::read_to_end(&mut file, &mut buf)?;
            std::fs::write(&out, buf)?;
        }
    }
    Ok(())
}
