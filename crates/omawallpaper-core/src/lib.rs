//! OMA-Wallpaper core logic: folder scanning, random pick, change history
//! (for "previous wallpaper"), desktop-environment detection, the KDE
//! Plasma script and other-DE command plans, Lorem Picsum URLs, settings
//! and autostart file handling.
//!
//! No process is spawned here — the Tauri layer runs the commands this
//! crate plans, and only when the user pressed a button or explicitly
//! turned the schedule on (schedule is OFF by default).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Hard cap for one folder scan, so a huge photo tree cannot eat memory.
pub const SCAN_CAP: usize = 20_000;
/// How many past wallpapers are remembered for "previous".
pub const HISTORY_CAP: usize = 50;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    /// Folder with the user's own photos.
    pub folder: String,
    /// Also look into subfolders when scanning.
    pub recursive: bool,
    /// Scheduled changing. OFF until the user turns it on in Settings.
    pub schedule_enabled: bool,
    /// Minutes between scheduled changes (1..=1440).
    pub interval_min: u32,
    /// What the schedule uses: "folder" or "online".
    pub schedule_source: String,
    /// Online photo size (Lorem Picsum).
    pub online_width: u32,
    pub online_height: u32,
    pub theme: String,
    pub lang: String,
    /// Start on login. Only registered when the user toggles it on.
    pub autostart: bool,
    #[serde(default)] pub favorites: Vec<String>,
    #[serde(default)] pub excluded: Vec<String>,
    #[serde(default)] pub follow_symlinks: bool,
    #[serde(default = "default_avoid")] pub avoid_recent: u32,
    #[serde(default = "default_fill")] pub fill_mode: String,
}
fn default_avoid()->u32{10}
fn default_fill()->String{"fill".into()}

impl Default for Settings {
    fn default() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let pictures = PathBuf::from(&home).join("Pictures");
        Self {
            folder: if pictures.is_dir() {
                pictures.display().to_string()
            } else {
                home
            },
            recursive: true,
            schedule_enabled: false,
            interval_min: 30,
            schedule_source: "folder".into(),
            online_width: 1920,
            online_height: 1080,
            theme: "caramel".into(),
            lang: "en".into(),
            autostart: false, favorites: vec![], excluded: vec![], follow_symlinks:false, avoid_recent:10, fill_mode:"fill".into(),
        }
    }
}

impl Settings {
    /// Clamp/validate values coming from the UI or an old state file.
    pub fn normalize(&mut self) {
        self.interval_min = self.interval_min.clamp(1, 1440);
        self.online_width = self.online_width.clamp(320, 7680);
        self.online_height = self.online_height.clamp(240, 4320);
        if self.schedule_source != "online" {
            self.schedule_source = "folder".into();
        }
        if self.lang != "ko" {
            self.lang = "en".into();
        }
        if self.theme.trim().is_empty() { self.theme = "caramel".into(); }
        self.avoid_recent=self.avoid_recent.min(50);
        if !matches!(self.fill_mode.as_str(),"fill"|"fit"|"stretch"|"center"|"tile") { self.fill_mode="fill".into(); }
        self.favorites.sort(); self.favorites.dedup(); self.excluded.sort(); self.excluded.dedup();
    }
}

/// One applied wallpaper.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Entry {
    pub path: String,
    /// "folder" (user's photo) or "online" (Lorem Picsum download).
    pub source: String,
    /// Credit line for online photos, e.g. "Photo by X · Lorem Picsum".
    #[serde(default)]
    pub credit: String,
    /// Page where the online photo came from (Unsplash page via Picsum).
    #[serde(default)]
    pub credit_url: String,
    pub at: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Store {
    pub settings: Settings,
    /// Applied wallpapers, oldest first. `index` points at the current one;
    /// entries after it are "forward" entries kept after going back.
    pub history: Vec<Entry>,
    pub index: Option<usize>,
    /// Unix seconds of the last successful change (schedule timer base).
    #[serde(default)]
    pub last_changed_at: i64,
}

impl Store {
    pub fn current(&self) -> Option<&Entry> {
        self.index.and_then(|i| self.history.get(i))
    }

    pub fn can_next(&self)->bool{matches!(self.index,Some(i) if i+1<self.history.len())}
    pub fn next_entry(&self)->Option<&Entry>{self.index.and_then(|i|self.history.get(i+1))}
    pub fn commit_next(&mut self,at:i64){if self.can_next(){self.index=self.index.map(|i|i+1);self.last_changed_at=at;}}
    pub fn can_previous(&self) -> bool {
        matches!(self.index, Some(i) if i > 0)
    }

    /// Record a newly applied wallpaper. Forward entries (from an earlier
    /// "previous") are dropped, like a browser history.
    pub fn apply(&mut self, entry: Entry) {
        if let Some(i) = self.index {
            self.history.truncate(i + 1);
        }
        self.last_changed_at = entry.at;
        self.history.push(entry);
        if self.history.len() > HISTORY_CAP {
            let drop = self.history.len() - HISTORY_CAP;
            self.history.drain(0..drop);
        }
        self.index = Some(self.history.len() - 1);
    }

    /// The entry "previous" would go back to, without moving yet.
    pub fn previous_entry(&self) -> Option<&Entry> {
        match self.index {
            Some(i) if i > 0 => self.history.get(i - 1),
            _ => None,
        }
    }

    /// Move the current pointer one step back. Call only after the
    /// previous wallpaper was actually applied successfully.
    pub fn commit_previous(&mut self, at: i64) {
        if let Some(i) = self.index {
            if i > 0 {
                self.index = Some(i - 1);
                self.last_changed_at = at;
            }
        }
    }

    /// Forget one history entry (e.g. its file was deleted). Keeps the
    /// current pointer valid.
    pub fn forget(&mut self, path: &str) {
        let cur = self.index;
        let mut removed_before = 0usize;
        let mut pos = 0usize;
        self.history.retain(|e| {
            let keep = e.path != path;
            if !keep {
                if let Some(c) = cur {
                    if pos < c {
                        removed_before += 1;
                    }
                }
            }
            pos += 1;
            keep
        });
        self.index = match cur {
            Some(c) => {
                let c = c.saturating_sub(removed_before);
                if self.history.is_empty() {
                    None
                } else {
                    Some(c.min(self.history.len() - 1))
                }
            }
            None => None,
        };
    }
}

// ---------- folder scanning / random pick ----------

pub fn is_image_file(path: &Path) -> bool {
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => matches!(
            ext.to_ascii_lowercase().as_str(),
            "jpg" | "jpeg" | "png" | "webp" | "bmp" | "gif" | "avif"
        ),
        None => false,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ScanResult {
    pub files: Vec<String>,
    pub truncated: bool,
    #[serde(default)] pub unreadable: Vec<String>,
}

/// List image files in `folder` (optionally recursive). Symlinked
/// directories are not followed, so link loops cannot hang the scan.
/// Hidden directories (".cache" etc.) are skipped.
pub fn scan_folder(folder: &str, recursive: bool) -> ScanResult { scan_folder_opts(folder,recursive,false) }
pub fn scan_folder_opts(folder:&str,recursive:bool,follow_symlinks:bool)->ScanResult{
 let root=PathBuf::from(folder); let mut out=ScanResult::default();
 if !root.is_dir(){out.unreadable.push(folder.into());return out;}
 // BFS level by level: cap is shared fairly across folders instead of first folder filling it.
 let mut level=vec![root]; let mut seen=std::collections::HashSet::new();
 while !level.is_empty(){
  let mut next=Vec::new(); let mut buckets:Vec<Vec<String>>=Vec::new();
  for dir in level{
   let canon=std::fs::canonicalize(&dir).unwrap_or(dir.clone());
   if !seen.insert(canon){continue;}
   match std::fs::read_dir(&dir){Ok(entries)=>{
     let mut bucket=Vec::new();
     for entry in entries.flatten(){
       let path=entry.path(); let ft=match entry.file_type(){Ok(f)=>f,Err(_)=>continue};
       let is_dir=ft.is_dir()||(follow_symlinks&&ft.is_symlink()&&path.is_dir());
       let is_file=ft.is_file()||(follow_symlinks&&ft.is_symlink()&&path.is_file());
       if is_dir&&recursive{let name=entry.file_name().to_string_lossy().to_string(); if !name.starts_with('.'){next.push(path);}}
       else if is_file&&is_image_file(&path){bucket.push(path.display().to_string());}
     }
     bucket.sort(); buckets.push(bucket);
   }Err(_)=>{if out.unreadable.len()<100{out.unreadable.push(dir.display().to_string());}}}
  }
  // round-robin across folders at this level
  let mut i=0; loop{let mut any=false; for b in &buckets{if i<b.len(){any=true; if out.files.len()>=SCAN_CAP{out.truncated=true;out.files.sort();return out;} out.files.push(b[i].clone());}} if !any{break;} i+=1;}
  level=next;
 }
 out.files.sort(); out
}
pub fn pick_avoiding(files:&[String],exclude:&[String],seed:u64)->Option<String>{
 let cand:Vec<&String>=files.iter().filter(|f|!exclude.contains(f)).collect();
 if cand.is_empty(){return pick_random(files,"",seed);}
 let mut st=seed; Some(cand[(xorshift64(&mut st)%cand.len() as u64) as usize].clone())
}
pub fn valid_online_url(u:&str)->bool{
 u.starts_with("https://picsum.photos/")||u.starts_with("https://unsplash.com/")||u=="https://picsum.photos"
}
pub fn valid_picsum_id(id:&str)->bool{!id.is_empty()&&id.len()<=12&&id.chars().all(|c|c.is_ascii_alphanumeric())}

/// Small deterministic PRNG (xorshift64*) — enough for picking a photo,
/// no extra crate needed. Seed it from time + pid in the Tauri layer.
pub fn xorshift64(state: &mut u64) -> u64 {
    let mut x = *state;
    if x == 0 {
        x = 0x9E37_79B9_7F4A_7C15;
    }
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

/// Pick a random file, avoiding `exclude` (the current wallpaper) when
/// there is more than one choice.
pub fn pick_random(files: &[String], exclude: &str, seed: u64) -> Option<String> {
    if files.is_empty() {
        return None;
    }
    if files.len() == 1 {
        return Some(files[0].clone());
    }
    let mut state = seed;
    for _ in 0..16 {
        let i = (xorshift64(&mut state) % files.len() as u64) as usize;
        if files[i] != exclude {
            return Some(files[i].clone());
        }
    }
    files.iter().find(|f| f.as_str() != exclude).cloned()
}

// ---------- desktop environment / wallpaper commands ----------

/// Detect the desktop from XDG_CURRENT_DESKTOP / DESKTOP_SESSION values.
/// Returns one of: kde, gnome, xfce, cinnamon, mate, lxqt, sway,
/// hyprland, unknown.
pub fn de_from_env(xdg_current_desktop: &str, desktop_session: &str) -> String {
    let s = format!(
        "{}:{}",
        xdg_current_desktop.to_ascii_lowercase(),
        desktop_session.to_ascii_lowercase()
    );
    let has = |needle: &str| s.split(':').any(|part| part.contains(needle));
    if has("kde") || has("plasma") {
        "kde".into()
    } else if has("cinnamon") {
        "cinnamon".into()
    } else if has("mate") {
        "mate".into()
    } else if has("xfce") {
        "xfce".into()
    } else if has("lxqt") {
        "lxqt".into()
    } else if has("hyprland") {
        "hyprland".into()
    } else if has("sway") {
        "sway".into()
    } else if has("gnome") || has("unity") || has("pantheon") || has("budgie") {
        "gnome".into()
    } else {
        "unknown".into()
    }
}

/// Percent-encode a filesystem path into a file:// URL (UTF-8 bytes).
pub fn file_url(path: &str) -> String {
    let mut out = String::from("file://");
    for b in path.bytes() {
        let c = b as char;
        if c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.' | '~') {
            out.push(c);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn js_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Plasma shell script that sets the image wallpaper on every desktop
/// (all screens / activities). FillMode etc. are left as the user set them.
/// Run via: qdbus org.kde.plasmashell /PlasmaShell \
///   org.kde.PlasmaShell.evaluateScript <script>
pub fn kde_apply_script(path: &str) -> String {
    let url = js_string(&file_url(path));
    format!(
        "var ds = desktops();\n\
         for (var i = 0; i < ds.length; i++) {{\n\
         \x20 var d = ds[i];\n\
         \x20 d.wallpaperPlugin = \"org.kde.image\";\n\
         \x20 d.currentConfigGroup = [\"Wallpaper\", \"org.kde.image\", \"General\"];\n\
         \x20 d.writeConfig(\"Image\", {url});\n\
         }}\n\
         \"omawallpaper-ok:\" + ds.length;"
    )
}

/// Plasma shell script that reads back the first desktop's Image value,
/// used to verify a change really landed.
pub fn kde_read_script() -> String {
    "var ds = desktops();\n\
     if (ds.length === 0) { \"omawallpaper-none\"; } else {\n\
     \x20 var d = ds[0];\n\
     \x20 d.currentConfigGroup = [\"Wallpaper\", \"org.kde.image\", \"General\"];\n\
     \x20 \"omawallpaper-image:\" + d.readConfig(\"Image\");\n\
     }"
    .to_string()
}

/// Command plan for non-KDE desktops: a list of argv vectors to run in
/// order. Empty means "no known persistent method" (caller then tries a
/// temporary X11 setter and says so). XFCE is handled by the caller
/// because its property names must be enumerated first.
pub fn de_commands(de: &str, path: &str) -> Vec<Vec<String>> {
    let url = file_url(path);
    let v = |parts: &[&str]| parts.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    match de {
        "gnome" => vec![
            v(&[
                "gsettings",
                "set",
                "org.gnome.desktop.background",
                "picture-uri",
                &url,
            ]),
            v(&[
                "gsettings",
                "set",
                "org.gnome.desktop.background",
                "picture-uri-dark",
                &url,
            ]),
        ],
        "cinnamon" => vec![v(&[
            "gsettings",
            "set",
            "org.cinnamon.desktop.background",
            "picture-uri",
            &url,
        ])],
        "mate" => vec![v(&[
            "gsettings",
            "set",
            "org.mate.background",
            "picture-filename",
            path,
        ])],
        "lxqt" => vec![v(&[
            "pcmanfm-qt",
            "--set-wallpaper",
            path,
            "--wallpaper-mode=zoom",
        ])],
        "sway" => vec![v(&["swaymsg", "output", "*", "bg", path, "fill"])],
        "hyprland" => vec![
            v(&["hyprctl", "hyprpaper", "preload", path]),
            v(&["hyprctl", "hyprpaper", "wallpaper", &format!(",{path}")]),
        ],
        _ => vec![],
    }
}

/// Human-readable install hint for the tool a desktop needs.
/// `arch` picks pacman wording, otherwise apt (Ubuntu/Xubuntu).
pub fn install_hint(de: &str, arch: bool) -> String {
    let (apt, pacman) = match de {
        "kde" => (
            "sudo apt install qdbus-qt5 plasma-workspace",
            "sudo pacman -S qt6-tools plasma-workspace",
        ),
        "gnome" | "cinnamon" | "mate" => (
            "sudo apt install libglib2.0-bin",
            "sudo pacman -S glib2",
        ),
        "xfce" => ("sudo apt install xfconf", "sudo pacman -S xfconf"),
        "lxqt" => ("sudo apt install pcmanfm-qt", "sudo pacman -S pcmanfm-qt"),
        "sway" => ("sudo apt install sway", "sudo pacman -S sway"),
        "hyprland" => ("sudo apt install hyprpaper", "sudo pacman -S hyprpaper"),
        _ => ("sudo apt install feh", "sudo pacman -S feh"),
    };
    if arch {
        pacman.into()
    } else {
        apt.into()
    }
}

// ---------- Lorem Picsum (online photos, no API key) ----------

/// Metadata for a seeded random photo: author + source page for credit.
pub fn picsum_info_url(seed: u64) -> String {
    format!("https://picsum.photos/seed/oma{seed}/info")
}

/// Direct image URL for a known Picsum photo id at the wanted size.
pub fn picsum_image_url(id: &str, width: u32, height: u32) -> String {
    format!("https://picsum.photos/id/{id}/{width}/{height}")
}

/// Seeded image URL (fallback when the info request fails).
pub fn picsum_seed_url(seed: u64, width: u32, height: u32) -> String {
    format!("https://picsum.photos/seed/oma{seed}/{width}/{height}")
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PicsumInfo {
    pub id: String,
    #[serde(default)]
    pub author: String,
    /// Original photo page (Unsplash), shown as the credit link.
    #[serde(default)]
    pub url: String,
}

pub fn parse_picsum_info(json: &str) -> Option<PicsumInfo> {
    let info: PicsumInfo = serde_json::from_str(json).ok()?;
    if !valid_picsum_id(&info.id) { None } else { Some(info) }
}

pub fn credit_line(info: &PicsumInfo) -> String {
    if info.author.trim().is_empty() {
        "Lorem Picsum (picsum.photos)".into()
    } else {
        format!("Photo by {} · Lorem Picsum", info.author.trim())
    }
}

/// JPEG/PNG magic check for a downloaded file, so an HTML error page is
/// never set as wallpaper.
pub fn looks_like_image(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xD8, 0xFF]) // JPEG
        || bytes.starts_with(b"\x89PNG\r\n\x1a\n") // PNG
        || (bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP")
}

// ---------- storage ----------

pub fn data_dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_DATA_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x).join("omawallpaper");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/omawallpaper")
}

pub fn load_store(dir: &Path) -> Store {
    let path = dir.join("state.json");
    let mut store: Store = std::fs::read_to_string(&path).ok().and_then(|s|serde_json::from_str(&s).ok())
      .or_else(||std::fs::read_to_string(dir.join("state.json.bak")).ok().and_then(|s|serde_json::from_str(&s).ok()))
      .unwrap_or_default();
    store.settings.normalize();
    if let Some(i) = store.index {
        if store.history.is_empty() {
            store.index = None;
        } else if i >= store.history.len() {
            store.index = Some(store.history.len() - 1);
        }
    }
    store
}

pub fn save_store(dir: &Path, store: &Store) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::create_dir_all(dir.join("online"))?;
    let path = dir.join("state.json");
    let tmp = dir.join("state.json.tmp");
    let json = serde_json::to_string(store).unwrap_or_else(|_| "{}".into());
    if path.exists(){let _=std::fs::copy(&path,dir.join("state.json.bak"));}
    {use std::io::Write; let mut f=std::fs::File::create(&tmp)?; f.write_all(json.as_bytes())?; f.sync_all()?;}
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

// ---------- autostart (.desktop, only when the user toggles it) ----------

pub fn autostart_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config/autostart/omawallpaper.desktop")
}

pub fn autostart_enabled(path: &Path) -> bool {
    match std::fs::read_to_string(path) {
        Ok(s) => !s
            .lines()
            .any(|l| l.trim().eq_ignore_ascii_case("Hidden=true")),
        Err(_) => false,
    }
}

pub fn set_autostart(path: &Path, enabled: bool, exec: &str) -> std::io::Result<()> {
    if enabled {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let body = format!(
            "[Desktop Entry]\nType=Application\nName=OMA-Wallpaper\n\
             Comment=Wallpaper changer (schedule only runs if you turned it on)\n\
             Exec=\"{exec}\"\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
        );
        std::fs::write(path, body)
    } else {
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        }
    }
}
