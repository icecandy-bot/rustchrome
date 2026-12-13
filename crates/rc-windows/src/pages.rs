//! Generated content pages: new tab, error, bookmarks and extensions.
//!
//! The new-tab page is a direct port of the GTK shell's `NEW_TAB_HTML`
//! (src/main.rs) including its dark-mode colour substitutions, so the two
//! builds open on the same page.

use rc_core::i18n::{self, Lang};
use rc_core::store::{Bookmark, ExtensionInfo};
use rc_core::{search_template, SEARCH_ENGINES};
use std::path::PathBuf;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The Google wordmark, letter by letter, exactly as the Linux build draws it.
fn wordmark() -> &'static str {
    r#"<div class="logo"><span style="color:#4285f4">G</span><span style="color:#ea4335">o</span><span style="color:#fbbc05">o</span><span style="color:#4285f4">g</span><span style="color:#34a853">l</span><span style="color:#ea4335">e</span></div>"#
}

pub fn new_tab_html(engine: &str, palette: &rc_core::themes::Palette, lang: Lang) -> String {
    let template = search_template(engine);
    let label = SEARCH_ENGINES
        .iter()
        .find(|e| e.0 == engine)
        .map(|e| e.1)
        .unwrap_or("Search");

    // Google keeps its wordmark; any other engine gets its name in the same slot.
    let logo = if engine == "google" {
        wordmark().to_string()
    } else {
        format!(r#"<div class="logo">&#8203;{}</div>"#, esc(label))
    };
    let search_label = i18n::tf(lang, "nt_search_btn", &[("engine", &esc(label))]);

    // The theme palette, expanded into the dimensions the page template takes:
    // (bg, fg, field, field_border, btn_bg, btn_fg, foot).
    let (bg, fg, field, field_border, btn_bg, btn_fg, foot) = palette.new_tab_colors();

    format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><title>{nt_title}</title><style>
*{{box-sizing:border-box}}
body{{margin:0;height:100vh;display:flex;flex-direction:column;align-items:center;justify-content:center;
font-family:arial,sans-serif;background:{bg};color:{fg}}}
.logo{{font-size:72px;letter-spacing:-4px;font-weight:500;margin-bottom:26px;user-select:none}}
form{{width:min(584px,86vw)}}
input{{width:100%;height:46px;background:{field};color:{fg};border:1px solid {field_border};border-radius:24px;padding:0 20px;font-size:16px;outline:none}}
input:hover,input:focus{{box-shadow:0 1px 6px rgba(32,33,36,.28);border-color:rgba(223,225,229,0)}}
.btns{{margin-top:28px;display:flex;gap:12px;justify-content:center}}
button{{background:{btn_bg};border:1px solid {btn_bg};border-radius:4px;color:{btn_fg};font-size:14px;
padding:10px 18px;cursor:pointer}}
button:hover{{box-shadow:0 1px 1px rgba(0,0,0,.1);border-color:{field_border}}}
.foot{{position:fixed;bottom:20px;font-size:12px;color:{foot}}}
a{{color:#1a73e8;text-decoration:none}}
</style></head><body>
{logo}
<form id="f"><input id="q" autofocus placeholder="{nt_ph}" autocomplete="off"></form>
<div class="btns"><button id="sb">{search_label}</button><button id="lucky">{nt_lucky}</button></div>
<div class="foot">RustChrome v{version} &middot; <a href="https://github.com/RustChrome/RustChrome">github</a></div>
<script>
const TEMPLATE = {template_json};
const ROOT = {root_json};
const q = document.getElementById('q');
function go(to){{ location.href = to; }}
document.getElementById('f').addEventListener('submit', (e) => {{
  e.preventDefault();
  const v = q.value.trim();
  if (!v) return;
  go(TEMPLATE.replace('{{q}}', encodeURIComponent(v)));
}});
document.getElementById('sb').addEventListener('click', () => {{
  const v = q.value.trim();
  if (!v) return;
  go(TEMPLATE.replace('{{q}}', encodeURIComponent(v)));
}});
document.getElementById('lucky').addEventListener('click', () => {{
  const v = q.value.trim();
  go(v ? ROOT + '/search?q=' + encodeURIComponent(v) : ROOT);
}});
</script>
</body></html>"#,
        version = env!("CARGO_PKG_VERSION"),
        nt_title = i18n::t(lang, "nt_title"),
        nt_ph = esc(&i18n::tf(lang, "omnibox_ph", &[("engine", label)])),
        nt_lucky = i18n::t(lang, "nt_lucky"),
        template_json = serde_json::to_string(template).unwrap_or_else(|_| "\"\"".into()),
        root_json = serde_json::to_string(
            template
                .split('/')
                .take(3)
                .collect::<Vec<_>>()
                .join("/")
                .as_str()
        )
        .unwrap_or_else(|_| "\"\"".into()),
    )
}

pub fn error_html(url: &str, message: &str, palette: &rc_core::themes::Palette, lang: Lang) -> String {
    let (bg, fg, sub, code_bg) = (
        palette.bg,
        palette.fg,
        palette.tab,
        palette.nt_btn, // sub=dim, code=btn surface
    );
    format!(
        r#"<!doctype html><html><head><meta charset="utf-8"><title>{err_title}</title>
<style>
body{{margin:0;height:100vh;display:flex;align-items:center;justify-content:center;
background:{bg};color:{fg};font-family:arial,sans-serif}}
div{{max-width:560px;padding:0 24px}}h2{{font-weight:400;margin:0 0 16px;font-size:22px}}
p{{color:{sub};line-height:1.6;font-size:14px}}
code{{background:{code_bg};padding:3px 6px;border-radius:4px;font-size:13px;word-break:break-all}}
</style></head><body><div>
<h2>{err_head}</h2>
<p>{err_body}</p>
<p><code>{url}</code></p>
<p>{message}</p>
<p>{err_hint}</p>
</div></body></html>"#,
        url = esc(url),
        message = esc(message),
        err_title = i18n::t(lang, "err_title"),
        err_head = i18n::t(lang, "err_head"),
        err_body = esc(&i18n::tf(lang, "err_body", &[("url", url)])),
        err_hint = i18n::t(lang, "err_hint"),
    )
}

/// Mirrors the GTK shell's `bookmarks_html` page.
pub fn bookmarks_html(items: &[Bookmark], lang: Lang) -> String {
    let mut rows = String::new();
    for b in items {
        rows.push_str(&format!(
            "<tr><td><a href=\"{url}\">{title}</a></td><td class=u>{url}</td></tr>",
            url = esc(&b.url),
            title = esc(&b.title),
        ));
    }
    if items.is_empty() {
        rows.push_str(
            &format!("<tr><td colspan=2 class=empty>{}</td></tr>", i18n::t(lang, "bm_empty")),
        );
    }
    format!(
        r#"<!doctype html><html><head><meta charset='utf-8'><title>{title}</title><style>
body{{font-family:system-ui,sans-serif;margin:40px;max-width:880px;background:#fff;color:#202124}}
h1{{font-weight:400;font-size:24px;margin:0 0 20px}}table{{border-collapse:collapse;width:100%;font-size:14px}}
td,th{{text-align:left;padding:10px 8px;border-bottom:1px solid #e8eaed}}
a{{color:#1a73e8;text-decoration:none}}a:hover{{text-decoration:underline}}
.u{{color:#5f6368;font-size:12px;font-family:monospace}}.empty{{color:#80868b}}
</style></head><body><h1>{title}</h1>
<table><tr><th>{name}</th><th>{url_h}</th></tr>{rows}</table></body></html>"#,
        title = i18n::t(lang, "bookmarks"),
        name = i18n::t(lang, "bm_name"),
        url_h = i18n::t(lang, "bm_url"),
    )
}

/// Extensions page: installed Chrome extensions plus userscripts.
pub fn extensions_html(
    exts: &[ExtensionInfo],
    ext_dir: &str,
    scripts: &[PathBuf],
    script_dir: &str,
    lang: Lang,
) -> String {
    let mut rows = String::new();
    for e in exts {
        rows.push_str(&format!(
            "<tr><td class=n>{}</td><td class=u>{}</td></tr>",
            esc(&e.name),
            esc(&e.path.display().to_string()),
        ));
    }
    if exts.is_empty() {
        rows.push_str(&format!(
            "<tr><td colspan=2 class=empty>{}</td></tr>",
            i18n::t(lang, "ext_none")
        ));
    }
    let mut script_rows = String::new();
    for f in scripts {
        script_rows.push_str(&format!(
            "<tr><td class=n>{}</td><td class=u>{}</td></tr>",
            esc(&f
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()),
            esc(&f.display().to_string()),
        ));
    }
    if scripts.is_empty() {
        script_rows.push_str(&format!(
            "<tr><td colspan=2 class=empty>{}</td></tr>",
            i18n::t(lang, "ext_no_scripts")
        ));
    }
    format!(
        r#"<!doctype html><html><head><meta charset='utf-8'><title>{title}</title><style>
body{{font-family:system-ui,sans-serif;margin:40px;max-width:820px;background:#fff;color:#202124}}
h1{{font-weight:400;font-size:24px;margin:0 0 4px}}h2{{font-weight:500;font-size:16px;margin:28px 0 8px}}
p.sub{{color:#5f6368;margin:0 0 24px;font-size:14px}}
table{{border-collapse:collapse;width:100%;font-size:14px}}
td,th{{text-align:left;padding:10px 8px;border-bottom:1px solid #e8eaed}}
.u{{color:#5f6368;font-family:monospace;font-size:12px}}
.empty{{color:#80868b}}code{{background:#f1f3f4;padding:2px 5px;border-radius:4px}}
.box{{border:1px solid #e8eaed;border-radius:10px;padding:16px 18px;margin-top:26px;font-size:14px;color:#3c4043;line-height:1.6}}
</style></head><body><h1>{title}</h1>
<p class=sub>{sub}</p>
<h2>{installed}</h2>
<table><tr><th>{ext_name}</th><th>{path_h}</th></tr>{rows}</table>
<div class=box><b>{add_head}</b> {add_body}<br><code>{ext_dir}</code></div>
<h2>{scripts_h}</h2>
<table><tr><th>{script_h}</th><th>{path_h}</th></tr>{script_rows}</table>
<div class=box>{script_add}<br><code>{script_dir}</code></div></body></html>"#,
        title = i18n::t(lang, "extensions"),
        sub = i18n::t(lang, "ext_sub"),
        installed = i18n::t(lang, "ext_installed"),
        ext_name = i18n::t(lang, "ext_name"),
        path_h = i18n::t(lang, "ext_path"),
        add_head = i18n::t(lang, "ext_add_head"),
        add_body = i18n::t(lang, "ext_add_body"),
        ext_dir = esc(ext_dir),
        scripts_h = i18n::t(lang, "ext_scripts"),
        script_h = i18n::t(lang, "ext_script"),
        script_add = i18n::t(lang, "ext_script_add"),
        script_dir = esc(script_dir),
    )
}
