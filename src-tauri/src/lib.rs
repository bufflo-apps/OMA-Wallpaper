use base64::{engine::general_purpose::STANDARD, Engine as _};
use omawallpaper_core::{
    autostart_enabled, autostart_path, credit_line, data_dir, de_commands, de_from_env,
    file_url, install_hint, kde_apply_script, kde_read_script, load_store, looks_like_image,
    parse_picsum_info, pick_avoiding, valid_online_url, picsum_image_url, picsum_info_url, picsum_seed_url,
    save_store, scan_folder_opts, set_autostart, Entry, ScanResult, Settings, Store,
};
use serde::Serialize;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::Emitter;

struct AppState {
    store: Mutex<Store>,
    dir: PathBuf,
    /// Unix seconds when the next scheduled change is due; 0 = schedule off.
    /// The schedule only ever runs while this app is running and only when
    /// the user turned it on (default OFF).
    next_due: Mutex<i64>,
}

#[derive(Serialize, Clone)]
struct StateView {
    settings: Settings,
    current: Option<Entry>,
    can_previous: bool,
    can_next: bool,
    history: Vec<Entry>,
    de: String,
    /// How a change would be applied here, e.g. "KDE Plasma (qdbus)".
    method: String,
    /// Empty when the needed tool is present; otherwise an install hint.
    method_warning: String,
    autostart_on: bool,
    data_path: String,
    next_due_at: i64,
}

#[derive(Serialize, Clone)]
struct ChangeResult {
    /// changed_folder | changed_online | changed_file | previous | failed
    code: String,
    detail: String,
    method: String,
    entry: Option<Entry>,
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    nanos ^ ((std::process::id() as u64) << 32) ^ 0x51AB_C0DE_1234_5678
}

fn which(bin:&str)->bool{
 if bin.contains('/') {return PathBuf::from(bin).is_file();}
 std::env::var_os("PATH").map(|paths|std::env::split_paths(&paths).any(|d|d.join(bin).is_file())).unwrap_or(false)
}

fn is_arch() -> bool {
    which("pacman") && !which("apt")
}

fn detect_de() -> String {
    de_from_env(
        &std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
        &std::env::var("DESKTOP_SESSION").unwrap_or_default(),
    )
}

/// Run argv, returning stdout on success. Err text says whether the tool
/// is missing or exited non-zero (with its stderr, trimmed).
fn run_cmd(argv: &[String]) -> Result<String, String> {
    if argv.is_empty() {
        return Err("empty command".into());
    }
    match Command::new(&argv[0]).args(&argv[1..]).output() {
        Ok(out) if out.status.success() => {
            Ok(String::from_utf8_lossy(&out.stdout).to_string())
        }
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() {
                format!("{} exited with {}", argv[0], out.status)
            } else {
                format!("{}: {}", argv[0], err)
            })
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(format!("{} is not installed", argv[0]))
        }
        Err(e) => Err(format!("{}: {e}", argv[0])),
    }
}

fn qdbus_bin() -> Option<&'static str> {
    ["qdbus6", "qdbus", "qdbus-qt5"]
        .into_iter()
        .find(|b| which(b))
}

/// (method label, warning) for the detected desktop, for the UI badge.
fn method_info(de: &str) -> (String, String) {
    let hint = install_hint(de, is_arch());
    match de {
        "kde" => {
            if let Some(q) = qdbus_bin() {
                (format!("KDE Plasma ({q})"), String::new())
            } else if which("plasma-apply-wallpaperimage") {
                ("KDE Plasma (plasma-apply-wallpaperimage)".into(), String::new())
            } else {
                (
                    "KDE Plasma".into(),
                    format!("qdbus not found. Install it: {hint}"),
                )
            }
        }
        "gnome" | "cinnamon" | "mate" => {
            if which("gsettings") {
                (format!("{de} (gsettings)"), String::new())
            } else {
                (de.into(), format!("gsettings not found. Install it: {hint}"))
            }
        }
        "xfce" => {
            if which("xfconf-query") {
                ("XFCE (xfconf-query)".into(), String::new())
            } else {
                (de.into(), format!("xfconf-query not found. Install it: {hint}"))
            }
        }
        "lxqt" => {
            if which("pcmanfm-qt") {
                ("LXQt (pcmanfm-qt)".into(), String::new())
            } else {
                (de.into(), format!("pcmanfm-qt not found. Install it: {hint}"))
            }
        }
        "sway" => ("Sway (swaymsg)".into(), String::new()),
        "hyprland" => (
            "Hyprland (hyprpaper)".into(),
            "hyprpaper must be running for this to work.".into(),
        ),
        _ => {
            if which("feh") {
                (
                    "Unknown desktop — feh (this session only)".into(),
                    "Desktop not recognized. feh sets the wallpaper only until logout.".into(),
                )
            } else if which("xwallpaper") {
                (
                    "Unknown desktop — xwallpaper (this session only)".into(),
                    "Desktop not recognized. xwallpaper sets the wallpaper only until logout."
                        .into(),
                )
            } else {
                (
                    "Unknown desktop".into(),
                    format!("Desktop not recognized and no fallback setter found. Install feh: {hint}"),
                )
            }
        }
    }
}

fn apply_kde(path: &str) -> Result<String, String> {
    let mut errors: Vec<String> = Vec::new();
    if let Some(q) = qdbus_bin() {
        let argv: Vec<String> = vec![
            q.into(),
            "org.kde.plasmashell".into(),
            "/PlasmaShell".into(),
            "org.kde.PlasmaShell.evaluateScript".into(),
            kde_apply_script(path),
        ];
        match run_cmd(&argv) {
            Ok(_) => {
                // Read the value back to confirm it really landed.
                let read_argv: Vec<String> = vec![
                    q.into(),
                    "org.kde.plasmashell".into(),
                    "/PlasmaShell".into(),
                    "org.kde.PlasmaShell.evaluateScript".into(),
                    kde_read_script(),
                ];
                let file_name = PathBuf::from(path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let encoded_name = file_url(&file_name)
                    .trim_start_matches("file://")
                    .to_string();
                match run_cmd(&read_argv) {
                    Ok(out) if out.contains(&encoded_name) || out.contains(&file_name) => {
                        return Ok(format!("KDE Plasma ({q}, verified)"));
                    }
                    _ => return Ok(format!("KDE Plasma ({q})")),
                }
            }
            Err(e) => errors.push(e),
        }
    }
    if which("plasma-apply-wallpaperimage") {
        let argv = vec!["plasma-apply-wallpaperimage".to_string(), path.to_string()];
        match run_cmd(&argv) {
            Ok(_) => return Ok("KDE Plasma (plasma-apply-wallpaperimage)".into()),
            Err(e) => errors.push(e),
        }
    }
    Err(format!(
        "Could not set the KDE wallpaper. {}. Install hint: {}",
        if errors.is_empty() {
            "qdbus and plasma-apply-wallpaperimage are both missing".to_string()
        } else {
            errors.join("; ")
        },
        install_hint("kde", is_arch())
    ))
}

fn apply_xfce(path: &str) -> Result<String, String> {
    let list = run_cmd(&[
        "xfconf-query".into(),
        "-c".into(),
        "xfce4-desktop".into(),
        "-l".into(),
    ])
    .map_err(|e| format!("{e}. Install hint: {}", install_hint("xfce", is_arch())))?;
    let props: Vec<String> = list
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| l.contains("last-image"))
        .collect();
    if props.is_empty() {
        // No backdrop property yet: create the usual first-monitor one.
        run_cmd(&[
            "xfconf-query".into(),
            "-c".into(),
            "xfce4-desktop".into(),
            "-p".into(),
            "/backdrop/screen0/monitor0/workspace0/last-image".into(),
            "-n".into(),
            "-t".into(),
            "string".into(),
            "-s".into(),
            path.into(),
        ])?;
        return Ok("XFCE (xfconf-query, created backdrop property)".into());
    }
    let mut done = 0usize;
    let mut last_err = String::new();
    for prop in &props {
        match run_cmd(&[
            "xfconf-query".into(),
            "-c".into(),
            "xfce4-desktop".into(),
            "-p".into(),
            prop.clone(),
            "-s".into(),
            path.into(),
        ]) {
            Ok(_) => done += 1,
            Err(e) => last_err = e,
        }
    }
    if done == 0 {
        Err(format!("xfconf-query failed: {last_err}"))
    } else {
        Ok(format!("XFCE (xfconf-query, {done} backdrop(s))"))
    }
}

/// Apply `path` as the desktop wallpaper. Returns the method used.
fn apply_wallpaper(path: &str) -> Result<String, String> {
    if !PathBuf::from(path).is_file() {
        return Err(format!("Photo file not found: {path}"));
    }
    let de = detect_de();
    match de.as_str() {
        "kde" => apply_kde(path),
        "xfce" => apply_xfce(path),
        "gnome" | "cinnamon" | "mate" | "lxqt" | "sway" | "hyprland" => {
            let cmds = de_commands(&de, path);
            let mut method = format!("{de} ({})", cmds[0][0]);
            for (i, argv) in cmds.iter().enumerate() {
                match run_cmd(argv) {
                    Ok(_) => {}
                    Err(e) => {
                        if i == 0 {
                            return Err(format!(
                                "{e}. Install hint: {}",
                                install_hint(&de, is_arch())
                            ));
                        }
                        // e.g. GNOME picture-uri-dark on an old version:
                        // the light one already landed, keep going.
                        method = format!("{method} (partial: {e})");
                    }
                }
            }
            Ok(method)
        }
        _ => {
            if which("feh") {
                run_cmd(&["feh".into(), "--bg-fill".into(), path.into()])?;
                Ok("feh (temporary, this session only)".into())
            } else if which("xwallpaper") {
                run_cmd(&["xwallpaper".into(), "--zoom".into(), path.into()])?;
                Ok("xwallpaper (temporary, this session only)".into())
            } else {
                Err(format!(
                    "Desktop not recognized and no fallback setter (feh/xwallpaper) found. Install feh: {}",
                    install_hint("unknown", is_arch())
                ))
            }
        }
    }
}

fn persist(state: &AppState, store: &Store) {
    let _ = save_store(&state.dir, store);
}

fn reset_schedule_timer(state: &AppState) {
    let (enabled, interval) = {
        let store = state.store.lock().unwrap();
        (store.settings.schedule_enabled, store.settings.interval_min)
    };
    *state.next_due.lock().unwrap() = if enabled {
        now_secs() + (interval as i64) * 60
    } else {
        0
    };
}

fn view(state: &AppState) -> StateView {
    let store = state.store.lock().unwrap();
    let de = detect_de();
    let (method, method_warning) = method_info(&de);
    StateView {
        settings: store.settings.clone(),
        current: store.current().cloned(),
        can_previous: store.can_previous(), can_next: store.can_next(), history: store.history.clone(),
        de,
        method,
        method_warning,
        autostart_on: autostart_enabled(&autostart_path()),
        data_path: state.dir.join("state.json").display().to_string(),
        next_due_at: *state.next_due.lock().unwrap(),
    }
}

/// Download one Lorem Picsum photo (no API key) into the online folder.
fn download_online(state: &AppState) -> Result<Entry, String> {
    if !which("curl") {
        return Err(format!(
            "curl is not installed (needed for online photos). Install hint: {}",
            if is_arch() {
                "sudo pacman -S curl"
            } else {
                "sudo apt install curl"
            }
        ));
    }
    let (width, height) = {
        let store = state.store.lock().unwrap();
        (store.settings.online_width, store.settings.online_height)
    };
    let s = seed();
    // Metadata first, so the author/source credit can be shown.
    let info = run_cmd(&[
        "curl".into(),
        "-fsSL".into(),"--proto".into(),"=https".into(),"--max-filesize".into(),"1048576".into(),"--max-time".into(),"15".into(),"--".into(),
        picsum_info_url(s),
    ])
    .ok()
    .and_then(|json| parse_picsum_info(&json));
    let (url, credit, credit_url, file_name) = match &info {
        Some(info) => (
            picsum_image_url(&info.id, width, height),
            credit_line(info),
            info.url.clone(),
            format!("picsum-{}-{width}x{height}.jpg", info.id),
        ),
        None => (
            picsum_seed_url(s, width, height),
            "Lorem Picsum (picsum.photos)".into(),
            "https://picsum.photos".into(),
            format!("picsum-seed{s}-{width}x{height}.jpg"),
        ),
    };
    let online_dir = state.dir.join("online");
    std::fs::create_dir_all(&online_dir).map_err(|e| e.to_string())?;
    let dest = online_dir.join(&file_name);
    if !dest.is_file() {
        let tmp = online_dir.join(format!("{file_name}.part"));
        run_cmd(&[
            "curl".into(),
            "-fsSL".into(),"--proto".into(),"=https".into(),"--max-filesize".into(),"33554432".into(),"--max-time".into(),"60".into(),
            "-o".into(),
            tmp.display().to_string(),
            url.clone(),
        ])
        .map_err(|e| format!("Online photo download failed ({url}): {e}"))?;
        let bytes = std::fs::read(&tmp).map_err(|e| e.to_string())?;
        if bytes.len() < 5_000 || !looks_like_image(&bytes) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!(
                "Downloaded file from {url} is not a valid photo ({} bytes). Try again.",
                bytes.len()
            ));
        }
        std::fs::rename(&tmp, &dest).map_err(|e| e.to_string())?;
    }
    Ok(Entry {
        path: dest.display().to_string(),
        source: "online".into(),
        credit,
        credit_url,
        at: now_secs(),
    })
}

/// Keep the newest 30 downloaded photos plus any still in history.
fn prune_online(state: &AppState) {
    let online_dir = state.dir.join("online");
    let keep: Vec<String> = {
        let store = state.store.lock().unwrap();
        store.history.iter().map(|e| e.path.clone()).collect()
    };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&online_dir) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    files.push((
                        meta.modified().unwrap_or(std::time::UNIX_EPOCH),
                        entry.path(),
                    ));
                }
            }
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, path) in files.into_iter().skip(30) {
        if !keep.contains(&path.display().to_string()) {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn record_and_result(
    state: &AppState,
    code: &str,
    entry: Entry,
    method: String,
) -> ChangeResult {
    {
        let mut store = state.store.lock().unwrap();
        store.apply(entry.clone());
        persist(state, &store);
    }
    reset_schedule_timer(state);
    if entry.source == "online" {
        prune_online(state);
    }
    ChangeResult {
        code: code.into(),
        detail: entry.path.clone(),
        method,
        entry: Some(entry),
    }
}

/// The one change path used by buttons and by the (user-enabled) schedule.
/// source: "folder" | "online".
fn change_now(state: &AppState, source: &str) -> Result<ChangeResult, String> {
    if source == "online" {
        let entry = download_online(state)?;
        let method = apply_wallpaper(&entry.path)?;
        return Ok(record_and_result(state, "changed_online", entry, method));
    }
    let (folder, recursive, follow, excluded, avoid) = {
        let store = state.store.lock().unwrap();
        (
            store.settings.folder.clone(),
            store.settings.recursive,
            store.settings.follow_symlinks, store.settings.excluded.clone(),
            {let n=store.settings.avoid_recent as usize; let h=&store.history; h[h.len().saturating_sub(n)..].iter().map(|e|e.path.clone()).collect::<Vec<_>>()},
        )
    };
    let mut scan = scan_folder_opts(&folder, recursive, follow); scan.files.retain(|f|!excluded.contains(f));
    if scan.files.is_empty() {
        return Err(format!(
            "No photos found in folder: {folder} (looking for jpg/png/webp/bmp/gif/avif{})",
            if recursive { ", including subfolders" } else { "" }
        ));
    }
    let picked = pick_avoiding(&scan.files, &avoid, seed())
        .ok_or_else(|| "No photo could be picked.".to_string())?;
    let method = apply_wallpaper(&picked)?;
    let entry = Entry {
        path: picked,
        source: "folder".into(),
        credit: String::new(),
        credit_url: String::new(),
        at: now_secs(),
    };
    Ok(record_and_result(state, "changed_folder", entry, method))
}

fn change_to_path(state: &AppState, path: &str) -> Result<ChangeResult, String> {
    let method = apply_wallpaper(path)?;
    let entry = Entry {
        path: path.to_string(),
        source: "folder".into(),
        credit: String::new(),
        credit_url: String::new(),
        at: now_secs(),
    };
    Ok(record_and_result(state, "changed_file", entry, method))
}

fn go_previous(state: &AppState) -> Result<ChangeResult, String> {
    let entry = {
        let store = state.store.lock().unwrap();
        store
            .previous_entry()
            .cloned()
            .ok_or_else(|| "No previous wallpaper yet.".to_string())?
    };
    if !PathBuf::from(&entry.path).is_file() {
        let mut store = state.store.lock().unwrap();
        store.forget(&entry.path);
        persist(state, &store);
        return Err(format!(
            "Previous photo file is missing and was removed from history: {}. Press Previous again.",
            entry.path
        ));
    }
    let method = apply_wallpaper(&entry.path)?;
    {
        let mut store = state.store.lock().unwrap();
        store.commit_previous(now_secs());
        persist(state, &store);
    }
    reset_schedule_timer(state);
    Ok(ChangeResult {
        code: "previous".into(),
        detail: entry.path.clone(),
        method,
        entry: Some(entry),
    })
}

fn go_next(state:&AppState)->Result<ChangeResult,String>{
 let entry={let store=state.store.lock().unwrap();store.next_entry().cloned().ok_or_else(||"No next wallpaper.".to_string())?};
 let method=apply_wallpaper(&entry.path)?;
 {let mut store=state.store.lock().unwrap();store.commit_next(now_secs());persist(state,&store);}
 reset_schedule_timer(state);
 Ok(ChangeResult{code:"next".into(),detail:entry.path.clone(),method,entry:Some(entry)})
}
// ---------- Tauri commands ----------

#[tauri::command]
fn get_state(state: tauri::State<'_, Arc<AppState>>) -> StateView {
    view(&state)
}

#[tauri::command]
fn save_settings(
    state: tauri::State<'_, Arc<AppState>>,
    mut settings: Settings,
) -> Result<StateView, String> {
    settings.normalize();
    let want_autostart = settings.autostart;
    {
        let mut store = state.store.lock().unwrap();
        store.settings = settings;
        persist(&state, &store);
    }
    // Turning the schedule on starts the timer from now — the first
    // scheduled change happens one interval later, never immediately.
    reset_schedule_timer(&state);
    if want_autostart != autostart_enabled(&autostart_path()) {
        let exec = std::env::var("APPIMAGE")
            .ok()
            .filter(|v| !v.is_empty())
            .or_else(|| {
                std::env::current_exe()
                    .ok()
                    .map(|p| p.display().to_string())
            })
            .unwrap_or_else(|| "omawallpaper".into());
        set_autostart(&autostart_path(), want_autostart, &exec).map_err(|e| e.to_string())?;
    }
    Ok(view(&state))
}

#[tauri::command]
async fn scan_folder_cmd(folder:String,recursive:bool,follow_symlinks:Option<bool>) -> Result<ScanResult, String> {
    tauri::async_runtime::spawn_blocking(move || scan_folder_opts(&folder, recursive, follow_symlinks.unwrap_or(false)))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn change_now_cmd(
    state: tauri::State<'_, Arc<AppState>>,
    source: String,
) -> Result<ChangeResult, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || change_now(&state, &source))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn change_to_path_cmd(
    state: tauri::State<'_, Arc<AppState>>,
    path: String,
) -> Result<ChangeResult, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || change_to_path(&state, &path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn previous_cmd(
    state: tauri::State<'_, Arc<AppState>>,
) -> Result<ChangeResult, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || go_previous(&state))
        .await
        .map_err(|e| e.to_string())?
}

/// Folder picker via kdialog (KDE) or zenity. None = user cancelled.
/// Err = neither tool installed (the path can still be typed by hand).
#[tauri::command]
async fn pick_folder_cmd(current: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let start = if PathBuf::from(&current).is_dir() {
            current.clone()
        } else {
            std::env::var("HOME").unwrap_or_else(|_| ".".into())
        };
        if which("kdialog") {
            return match run_cmd(&[
                "kdialog".into(),
                "--getexistingdirectory".into(),
                start,
            ]) {
                Ok(out) => {
                    let p = out.trim().to_string();
                    Ok(if p.is_empty() { None } else { Some(p) })
                }
                Err(_) => Ok(None), // cancelled
            };
        }
        if which("zenity") {
            return match run_cmd(&[
                "zenity".into(),
                "--file-selection".into(),
                "--directory".into(),
                format!("--filename={start}/"),
            ]) {
                Ok(out) => {
                    let p = out.trim().to_string();
                    Ok(if p.is_empty() { None } else { Some(p) })
                }
                Err(_) => Ok(None), // cancelled
            };
        }
        Err(format!(
            "No folder picker found (kdialog/zenity). Type the folder path instead, or install: {}",
            if is_arch() {
                "sudo pacman -S kdialog"
            } else {
                "sudo apt install kdialog"
            }
        ))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    let ok = valid_online_url(&path) || PathBuf::from(&path).is_dir();
    if !ok { return Err("Refused to open untrusted path/URL".into()); }
    Command::new("xdg-open").arg("--")
        .arg(&path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("xdg-open: {e}"))
}

/// Preview image as a data URL. Skipped for very large files so the UI
/// stays light (the wallpaper itself is still applied from the file).
#[tauri::command]
fn preview_data(path: String) -> Option<String> {
    let meta = std::fs::metadata(&path).ok()?;
    if meta.len() > 4 * 1024 * 1024 {
        return None;
    }
    let mime = match PathBuf::from(&path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        _ => "image/jpeg",
    };
    let data = std::fs::read(&path).ok()?;
    Some(format!("data:{mime};base64,{}", STANDARD.encode(data)))
}

#[tauri::command]
async fn next_cmd(state:tauri::State<'_,Arc<AppState>>)->Result<ChangeResult,String>{
 let state=state.inner().clone(); tauri::async_runtime::spawn_blocking(move||go_next(&state)).await.map_err(|e|e.to_string())?
}
#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

pub fn run() {
    let dir = data_dir();
    let store = load_store(&dir);
    let schedule_on = store.settings.schedule_enabled;
    let interval = store.settings.interval_min;
    let state = Arc::new(AppState {
        store: Mutex::new(store),
        dir,
        // If the schedule was left on, the timer starts from launch:
        // no surprise change the moment the app opens.
        next_due: Mutex::new(if schedule_on {
            now_secs() + (interval as i64) * 60
        } else {
            0
        }),
    });
    let scheduler_state = state.clone();
    tauri::Builder::default()
        .manage(state)
        .setup(move |app| {
            let handle = app.handle().clone();
            let state = scheduler_state.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(30));
                let (enabled, source, interval) = {
                    let store = state.store.lock().unwrap();
                    (
                        store.settings.schedule_enabled,
                        store.settings.schedule_source.clone(),
                        store.settings.interval_min,
                    )
                };
                if !enabled {
                    continue;
                }
                let due = *state.next_due.lock().unwrap();
                if due == 0 || now_secs() < due {
                    continue;
                }
                // Claim this slot first so a slow download cannot double-fire.
                *state.next_due.lock().unwrap() = now_secs() + (interval as i64) * 60;
                let result = match change_now(&state, &source) {
                    Ok(r) => r,
                    Err(e) => ChangeResult {
                        code: "failed".into(),
                        detail: e,
                        method: String::new(),
                        entry: None,
                    },
                };
                let _ = handle.emit("wallpaper-result", result);
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            save_settings,
            scan_folder_cmd,
            change_now_cmd,
            change_to_path_cmd,
            previous_cmd,
            next_cmd,
            pick_folder_cmd,
            open_path,
            preview_data,
            quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running OMA-Wallpaper");
}
