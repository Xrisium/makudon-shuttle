use makudon_shuttle::{
    archive::*,
    state::{self, Settings, Store, Theme},
};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    sync::atomic::AtomicBool,
};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};
fn cancel() -> AtomicBool {
    AtomicBool::new(false)
}
fn make_zip(path: &Path, items: &[(&str, &[u8])]) {
    let mut zip = ZipWriter::new(fs::File::create(path).unwrap());
    for (name, bytes) in items {
        let o = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        if name.ends_with('/') {
            zip.add_directory(*name, o).unwrap();
        } else {
            zip.start_file(*name, o).unwrap();
            zip.write_all(bytes).unwrap();
        }
    }
    zip.finish().unwrap();
}
#[test]
fn chinese_roundtrip_preserves_bytes_layout_empty_folders_and_sources() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("文稿源");
    let work = t.path().join("输出");
    fs::create_dir_all(root.join("空文件夹")).unwrap();
    fs::create_dir(&work).unwrap();
    let body = "\u{feff}# 文稿 🐱\r\n中文正文\r".as_bytes();
    fs::write(root.join("中文.md"), body).unwrap();
    fs::write(root.join("附件.pdf"), b"ignored").unwrap();
    let plan = scan_directory(&root, &cancel(), &|_, _| {}).unwrap();
    assert_eq!(plan.skipped, vec!["附件.pdf"]);
    let output = pack(&plan, &work, &cancel(), &|_, _| {}).unwrap();
    let inv = inspect(&output.path, &cancel(), &|_, _| {}).unwrap();
    assert_eq!(inv.documents, 1);
    assert_eq!(inv.folders, 1);
    assert_eq!(
        preview_text(&inv, "中文.md").unwrap(),
        "# 文稿 🐱\n中文正文\n"
    );
    let extracted = extract(&inv, &work, &cancel(), &|_, _| {}).unwrap();
    assert_eq!(fs::read(extracted.path.join("中文.md")).unwrap(), body);
    assert!(extracted.path.join("空文件夹").is_dir());
    assert_eq!(fs::read(root.join("中文.md")).unwrap(), body);
    let again = pack(&plan, &work, &cancel(), &|_, _| {}).unwrap();
    assert_ne!(output.path, again.path);
    let second = extract(&inv, &work, &cancel(), &|_, _| {}).unwrap();
    assert_ne!(extracted.path, second.path);
}
#[test]
fn image_roundtrip_and_unknown_entries() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("src");
    let work = t.path().join("out");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&work).unwrap();
    image::RgbaImage::new(2, 2)
        .save(root.join("图.png"))
        .unwrap();
    let plan = scan_directory(&root, &cancel(), &|_, _| {}).unwrap();
    let output = pack(&plan, &work, &cancel(), &|_, _| {}).unwrap();
    let inv = inspect(&output.path, &cancel(), &|_, _| {}).unwrap();
    assert_eq!(inv.images, 1);
    let extracted = extract(&inv, &work, &cancel(), &|_, _| {}).unwrap();
    assert_eq!(
        fs::read(root.join("图.png")).unwrap(),
        fs::read(extracted.path.join("图.png")).unwrap()
    );
    let zip = t.path().join("other.zip");
    make_zip(&zip, &[("test.md", b"ok"), ("other.bin", b"data")]);
    let inv = inspect(&zip, &cancel(), &|_, _| {}).unwrap();
    assert_eq!(inv.skipped, vec!["other.bin"]);
    let out = extract(&inv, &work, &cancel(), &|_, _| {}).unwrap();
    assert_eq!(fs::read(out.path.join("other.bin")).unwrap(), b"data");
}
#[test]
fn unsafe_names_are_rejected() {
    for p in [
        "../a.md",
        "/a.md",
        "C:/a.md",
        "a\\b.md",
        "a//b.md",
        "a/./b.md",
        "a/../b.md",
        "a\0.md",
    ] {
        assert!(checked_path(p, false).is_err(), "{p}");
    }
    for p in [
        "CON.md",
        "aux.txt",
        "a:b.md",
        "x./b.md",
        "COM1.txt",
        "x/LPT².md",
        "a?.md",
    ] {
        assert!(windows_path(p).is_err(), "{p}");
    }
    assert!(windows_path("文稿/console.md").is_ok());
}
#[test]
fn text_limits_utf8_and_normalization() {
    assert_eq!(
        normalized_text("\u{feff}a\r\nb\rc".as_bytes()).unwrap(),
        "a\nb\nc"
    );
    assert!(normalized_text(&[0xff]).is_err());
    assert!(normalized_text(b"a\0b").is_err());
    assert!(normalized_text(b"%PDF-1").is_err());
    assert!(normalized_text("中".repeat(100_001).as_bytes()).is_err());
    assert!(normalized_text("中".repeat(100_000).as_bytes()).is_ok());
}
#[test]
fn traversal_archive_does_not_escape() {
    let t = tempfile::tempdir().unwrap();
    let zip = t.path().join("bad.zip");
    make_zip(&zip, &[("../outside.md", b"bad")]);
    assert!(inspect(&zip, &cancel(), &|_, _| {}).is_err());
    assert!(!t.path().join("outside.md").exists());
}
#[test]
fn malformed_crc_is_rejected() {
    let t = tempfile::tempdir().unwrap();
    let zip = t.path().join("bad.zip");
    make_zip(&zip, &[("a.md", b"unique-body-marker")]);
    let mut bytes = fs::read(&zip).unwrap();
    let i = bytes
        .windows(18)
        .position(|b| b == b"unique-body-marker")
        .unwrap();
    bytes[i] = b'x';
    fs::write(&zip, bytes).unwrap();
    assert!(inspect(&zip, &cancel(), &|_, _| {}).is_err());
}
#[test]
fn windows_implicit_case_conflict_is_rejected_before_output() {
    let t = tempfile::tempdir().unwrap();
    let zip = t.path().join("case.zip");
    make_zip(&zip, &[("Foo/a.md", b"a"), ("foo/b.md", b"b")]);
    let inv = inspect(&zip, &cancel(), &|_, _| {}).unwrap();
    let work = t.path().join("out");
    fs::create_dir(&work).unwrap();
    assert!(extract(&inv, &work, &cancel(), &|_, _| {}).is_err());
    assert_eq!(fs::read_dir(work).unwrap().count(), 0);
}
#[test]
fn reserved_windows_name_can_be_inspected_but_not_extracted() {
    let t = tempfile::tempdir().unwrap();
    let zip = t.path().join("reserved.zip");
    make_zip(&zip, &[("CON.md", b"ok")]);
    let inv = inspect(&zip, &cancel(), &|_, _| {}).unwrap();
    assert!(!inv.warnings.is_empty());
    assert!(extract(&inv, t.path(), &cancel(), &|_, _| {}).is_err());
}
#[test]
fn file_folder_collision_is_rejected() {
    let t = tempfile::tempdir().unwrap();
    let zip = t.path().join("bad.zip");
    make_zip(&zip, &[("a.md", b"x"), ("a.md/b.md", b"y")]);
    assert!(inspect(&zip, &cancel(), &|_, _| {}).is_err());
}
#[test]
fn source_change_after_scan_is_rejected_and_staging_removed() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("src");
    let work = t.path().join("out");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&work).unwrap();
    fs::write(root.join("a.md"), b"before").unwrap();
    let plan = scan_directory(&root, &cancel(), &|_, _| {}).unwrap();
    fs::write(root.join("a.md"), b"after").unwrap();
    assert!(pack(&plan, &work, &cancel(), &|_, _| {}).is_err());
    assert_eq!(fs::read_dir(work).unwrap().count(), 0);
}
#[test]
fn zip_change_after_inspection_is_rejected() {
    let t = tempfile::tempdir().unwrap();
    let zip = t.path().join("a.zip");
    make_zip(&zip, &[("a.md", b"before")]);
    let inv = inspect(&zip, &cancel(), &|_, _| {}).unwrap();
    make_zip(&zip, &[("a.md", b"after")]);
    assert!(extract(&inv, t.path(), &cancel(), &|_, _| {}).is_err());
    assert!(preview_text(&inv, "a.md").is_err());
}
#[test]
fn cancellation_cleans_partial_output() {
    let t = tempfile::tempdir().unwrap();
    let zip = t.path().join("a.zip");
    make_zip(&zip, &[("a.md", b"one"), ("b.md", b"two")]);
    let inv = inspect(&zip, &cancel(), &|_, _| {}).unwrap();
    let work = t.path().join("out");
    fs::create_dir(&work).unwrap();
    let c = cancel();
    let result = extract(&inv, &work, &c, &|_, _| {
        c.store(true, std::sync::atomic::Ordering::Relaxed)
    });
    assert!(result.is_err());
    assert_eq!(fs::read_dir(&work).unwrap().count(), 0);
    assert!(inspect(&zip, &AtomicBool::new(true), &|_, _| {}).is_err());
}
#[test]
fn preview_is_bounded() {
    let t = tempfile::tempdir().unwrap();
    let zip = t.path().join("a.zip");
    let body = "中".repeat(20_000);
    make_zip(&zip, &[("a.md", body.as_bytes())]);
    let inv = inspect(&zip, &cancel(), &|_, _| {}).unwrap();
    let preview = preview_text(&inv, "a.md").unwrap();
    assert!(preview.contains("预览已截取"));
    assert!(preview.chars().count() < 12_100);
}
#[test]
fn oversized_text_and_invalid_image_rejected() {
    let t = tempfile::tempdir().unwrap();
    let zip = t.path().join("a.zip");
    make_zip(&zip, &[("a.md", &vec![b'a'; 1_048_577])]);
    assert!(inspect(&zip, &cancel(), &|_, _| {}).is_err());
    make_zip(&zip, &[("fake.png", b"not png")]);
    assert!(inspect(&zip, &cancel(), &|_, _| {}).is_err());
}
#[test]
fn symlink_archive_rejected() {
    let t = tempfile::tempdir().unwrap();
    let path = t.path().join("link.zip");
    let mut zip = ZipWriter::new(fs::File::create(&path).unwrap());
    zip.add_symlink("link.md", "target.md", SimpleFileOptions::default())
        .unwrap();
    zip.finish().unwrap();
    assert!(inspect(&path, &cancel(), &|_, _| {}).is_err());
}
#[test]
fn duplicate_archive_paths_rejected() {
    let t = tempfile::tempdir().unwrap();
    let path = t.path().join("dup.zip");
    make_zip(&path, &[("a.md", b"a"), ("b.md", b"b")]);
    let mut bytes = fs::read(&path).unwrap();
    for i in 0..bytes.len() - 4 {
        if &bytes[i..i + 4] == b"b.md" {
            bytes[i] = b'a';
        }
    }
    fs::write(&path, bytes).unwrap();
    assert!(inspect(&path, &cancel(), &|_, _| {}).is_err());
}
#[test]
fn archive_has_no_wrapper_and_preserves_modified_time() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path().join("src");
    let work = t.path().join("out");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&work).unwrap();
    fs::write(root.join("a.md"), b"body").unwrap();
    let modified = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
    fs::OpenOptions::new()
        .write(true)
        .open(root.join("a.md"))
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(modified))
        .unwrap();
    let plan = scan_directory(&root, &cancel(), &|_, _| {}).unwrap();
    let out = pack(&plan, &work, &cancel(), &|_, _| {}).unwrap();
    let mut zip = ZipArchive::new(fs::File::open(&out.path).unwrap()).unwrap();
    let mut e = zip.by_index(0).unwrap();
    assert_eq!(e.name(), "a.md");
    assert_eq!(e.last_modified().unwrap().year(), 2023);
    let mut data = String::new();
    e.read_to_string(&mut data).unwrap();
    assert_eq!(data, "body");
    drop(e);
    drop(zip);
    let inv = inspect(&out.path, &cancel(), &|_, _| {}).unwrap();
    let extracted = extract(&inv, &work, &cancel(), &|_, _| {}).unwrap();
    let actual = fs::metadata(extracted.path.join("a.md"))
        .unwrap()
        .modified()
        .unwrap();
    assert!(
        actual
            .duration_since(modified)
            .unwrap_or_else(|e| e.duration())
            .as_secs()
            < 2
    );
}
#[test]
fn config_lock_atomic_save_and_work_location() {
    let t = tempfile::tempdir().unwrap();
    let config = t.path().join("config");
    let (store, mut settings, _) = Store::at(config.clone()).unwrap();
    assert!(Store::at(config.clone()).is_err());
    let work = t.path().join("work");
    fs::create_dir(&work).unwrap();
    assert!(state::validate_work(&work, &config).is_ok());
    assert!(state::validate_work(&config, &config).is_err());
    let sub = config.join("data");
    fs::create_dir(&sub).unwrap();
    assert!(state::validate_work(&sub, &config).is_err());
    settings.theme = Theme::Sage;
    store.save(&settings).unwrap();
    store.save(&Settings::default()).unwrap();
    store.save(&settings).unwrap();
    drop(store);
    let (_, loaded, _) = Store::at(config).unwrap();
    assert_eq!(loaded.theme, Theme::Sage);
}
#[test]
fn corrupt_settings_are_preserved() {
    let t = tempfile::tempdir().unwrap();
    fs::write(t.path().join("settings.json"), b"bad json").unwrap();
    let (_, _, warning) = Store::at(t.path().to_owned()).unwrap();
    assert!(warning.is_some());
    let backup = fs::read_dir(t.path())
        .unwrap()
        .filter_map(Result::ok)
        .find(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("settings-unreadable-")
        })
        .unwrap();
    assert_eq!(fs::read(backup.path()).unwrap(), b"bad json");
}
