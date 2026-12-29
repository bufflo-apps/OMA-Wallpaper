use omawallpaper_core::*;
use std::path::Path;

#[test]
fn schedule_and_autostart_are_off_by_default() {
    let s = Settings::default();
    assert!(!s.schedule_enabled);
    assert!(!s.autostart);
    assert_eq!(s.lang, "en");
    assert_eq!(s.theme, "caramel");
}

#[test]
fn normalize_clamps_values() {
    let mut s = Settings {
        interval_min: 0,
        online_width: 10,
        online_height: 99999,
        schedule_source: "bogus".into(),
        lang: "fr".into(),
        ..Settings::default()
    };
    s.normalize();
    assert_eq!(s.interval_min, 1);
    assert_eq!(s.online_width, 320);
    assert_eq!(s.online_height, 4320);
    assert_eq!(s.schedule_source, "folder");
    assert_eq!(s.lang, "en");
}

#[test]
fn image_extensions() {
    assert!(is_image_file(Path::new("/a/b.JPG")));
    assert!(is_image_file(Path::new("/a/b.webp")));
    assert!(!is_image_file(Path::new("/a/b.txt")));
    assert!(!is_image_file(Path::new("/a/noext")));
}

#[test]
fn scan_finds_images_and_skips_hidden_dirs() {
    let dir = std::env::temp_dir().join(format!("omaw-test-{}", std::process::id()));
    let sub = dir.join("sub");
    let hidden = dir.join(".hidden");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::create_dir_all(&hidden).unwrap();
    std::fs::write(dir.join("a.jpg"), b"x").unwrap();
    std::fs::write(dir.join("b.txt"), b"x").unwrap();
    std::fs::write(sub.join("c.png"), b"x").unwrap();
    std::fs::write(hidden.join("d.jpg"), b"x").unwrap();

    let flat = scan_folder(dir.to_str().unwrap(), false);
    assert_eq!(flat.files.len(), 1);
    let deep = scan_folder(dir.to_str().unwrap(), true);
    assert_eq!(deep.files.len(), 2);
    assert!(!deep.truncated);
    let missing = scan_folder("/no/such/folder-oma", true);
    assert!(missing.files.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pick_random_avoids_current() {
    let files: Vec<String> = (0..5).map(|i| format!("/p/{i}.jpg")).collect();
    for seed in 1..200u64 {
        let picked = pick_random(&files, "/p/2.jpg", seed).unwrap();
        assert_ne!(picked, "/p/2.jpg");
    }
    assert_eq!(
        pick_random(&["/p/only.jpg".into()], "/p/only.jpg", 7).unwrap(),
        "/p/only.jpg"
    );
    assert!(pick_random(&[], "", 7).is_none());
}

#[test]
fn history_previous_and_forward_truncation() {
    let mut store = Store::default();
    let mk = |p: &str, at: i64| Entry {
        path: p.into(),
        source: "folder".into(),
        credit: String::new(),
        credit_url: String::new(),
        at,
    };
    assert!(!store.can_previous());
    store.apply(mk("/a.jpg", 1));
    store.apply(mk("/b.jpg", 2));
    store.apply(mk("/c.jpg", 3));
    assert_eq!(store.current().unwrap().path, "/c.jpg");
    assert_eq!(store.previous_entry().unwrap().path, "/b.jpg");
    store.commit_previous(4);
    assert_eq!(store.current().unwrap().path, "/b.jpg");
    assert_eq!(store.last_changed_at, 4);
    // Applying a new one after going back drops the forward entry /c.jpg.
    store.apply(mk("/d.jpg", 5));
    assert_eq!(store.current().unwrap().path, "/d.jpg");
    assert_eq!(store.history.len(), 3);
    assert_eq!(store.previous_entry().unwrap().path, "/b.jpg");
    // Forgetting a missing file keeps the pointer valid.
    store.forget("/a.jpg");
    assert_eq!(store.current().unwrap().path, "/d.jpg");
    assert_eq!(store.previous_entry().unwrap().path, "/b.jpg");
}

#[test]
fn de_detection() {
    assert_eq!(de_from_env("KDE", "plasma"), "kde");
    assert_eq!(de_from_env("GNOME", "gnome"), "gnome");
    assert_eq!(de_from_env("XFCE", "xfce"), "xfce");
    assert_eq!(de_from_env("X-Cinnamon", "cinnamon"), "cinnamon");
    assert_eq!(de_from_env("", ""), "unknown");
}

#[test]
fn file_url_encodes_spaces_and_hash() {
    assert_eq!(file_url("/home/a/my pic #1.jpg"), "file:///home/a/my%20pic%20%231.jpg");
}

#[test]
fn kde_script_sets_every_desktop_with_escaped_url() {
    let script = kde_apply_script("/home/a/\"quoted\".jpg");
    assert!(script.contains("desktops()"));
    assert!(script.contains("org.kde.image"));
    assert!(script.contains("file:///home/a/%22quoted%22.jpg"));
    assert!(kde_read_script().contains("readConfig"));
}

#[test]
fn other_de_commands() {
    let gnome = de_commands("gnome", "/p/a b.jpg");
    assert_eq!(gnome.len(), 2);
    assert!(gnome[0].contains(&"file:///p/a%20b.jpg".to_string()));
    assert_eq!(de_commands("mate", "/p/a.jpg")[0][4], "/p/a.jpg");
    assert!(de_commands("unknown", "/p/a.jpg").is_empty());
    assert!(install_hint("kde", false).contains("apt"));
    assert!(install_hint("kde", true).contains("pacman"));
}

#[test]
fn picsum_urls_and_credit() {
    assert_eq!(picsum_info_url(42), "https://picsum.photos/seed/oma42/info");
    assert_eq!(
        picsum_image_url("237", 1920, 1080),
        "https://picsum.photos/id/237/1920/1080"
    );
    let info = parse_picsum_info(
        r#"{"id":"237","author":"André Spieker","url":"https://unsplash.com/photos/x"}"#,
    )
    .unwrap();
    assert_eq!(credit_line(&info), "Photo by André Spieker · Lorem Picsum");
    assert!(parse_picsum_info("{}").is_none());
    assert!(parse_picsum_info("not json").is_none());
}

#[test]
fn downloaded_bytes_must_look_like_an_image() {
    assert!(looks_like_image(&[0xFF, 0xD8, 0xFF, 0xE0, 0, 0]));
    assert!(looks_like_image(b"\x89PNG\r\n\x1a\nrest"));
    assert!(!looks_like_image(b"<html>error</html>"));
}

#[test]
fn v4_avoid_and_url_validation() {
    let files: Vec<String> = (0..5).map(|i| format!("/p/{i}.jpg")).collect();
    for seed in 1..100u64 {
        let p = pick_avoiding(&files, &["/p/1.jpg".into(), "/p/2.jpg".into()], seed).unwrap();
        assert!(p != "/p/1.jpg" && p != "/p/2.jpg");
    }
    assert!(valid_online_url("https://picsum.photos/id/1/10/10"));
    assert!(!valid_online_url("file:///etc/passwd"));
    assert!(!valid_picsum_id("../etc"));
    let mut s = Settings::default(); s.avoid_recent = 999; s.fill_mode = "bogus".into(); s.normalize();
    assert_eq!(s.avoid_recent, 50); assert_eq!(s.fill_mode, "fill");
}
#[test]
fn v4_history_next() {
    let mut store = Store::default();
    for p in ["/a.jpg", "/b.jpg"] { store.apply(Entry { path: p.into(), source: "folder".into(), credit: String::new(), credit_url: String::new(), at: 1 }); }
    store.commit_previous(2); assert!(store.can_next());
    assert_eq!(store.next_entry().unwrap().path, "/b.jpg");
    store.commit_next(3); assert_eq!(store.current().unwrap().path, "/b.jpg");
}
