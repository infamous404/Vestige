//! Cleaning files on disk: the copy goes next to the original under a new name, the original
//! is never changed, an existing copy is never replaced, and (Windows) the copy keeps the
//! "from the internet" zone but not the web addresses.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use vestige_clean::{Action, Lang, clean, inspect, samples};

fn sha(bytes: &[u8]) -> Vec<u8> {
    // A cheap stand-in: the bytes themselves are compared (files are small).
    bytes.to_vec()
}

#[test]
fn copies_go_next_to_the_original_with_translated_names() {
    let dir = tempfile::tempdir().unwrap();
    let original = dir.path().join("photo.jpg");
    std::fs::write(&original, samples::jpeg()).unwrap();
    let before = sha(&std::fs::read(&original).unwrap());

    let first = clean(&original, Lang::En).unwrap();
    assert_eq!(first.path, dir.path().join("photo-clean.jpg"));
    let second = clean(&original, Lang::En).unwrap();
    assert_eq!(
        second.path,
        dir.path().join("photo-clean-2.jpg"),
        "an existing copy is never replaced"
    );
    let french = clean(&original, Lang::Fr).unwrap();
    assert_eq!(french.path, dir.path().join("photo-nettoye.jpg"));

    assert_eq!(
        sha(&std::fs::read(&original).unwrap()),
        before,
        "the original is unchanged"
    );
    assert_eq!(
        std::fs::read(&first.path).unwrap(),
        std::fs::read(&second.path).unwrap()
    );
    assert!(first.after.iter().all(|f| f.action != Action::Remove));
    // No temporary file is left behind.
    let names: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        names.iter().all(|n| !n.contains("vestige-tmp")),
        "{names:?}"
    );
}

#[test]
fn every_format_cleans_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    for (name, bytes) in [
        ("a.png", samples::png()),
        ("b.webp", samples::webp()),
        ("c.pdf", samples::pdf()),
        ("d.docx", samples::docx()),
        ("e.xlsx", samples::xlsx()),
        ("f.pptx", samples::pptx()),
        ("g.odt", samples::odt()),
        // Read box by box and copied, then patched in place.
        ("h.mp4", samples::mp4()),
        ("i.mov", samples::mov()),
        ("j.heic", samples::heic()),
    ] {
        let path = dir.path().join(name);
        std::fs::write(&path, &bytes).unwrap();
        let report = inspect(&path).unwrap();
        assert!(
            report.findings.iter().any(|f| f.action == Action::Remove),
            "{name}"
        );
        let done = clean(&path, Lang::En).unwrap();
        assert!(done.path.exists(), "{name}");
        if name.ends_with("mp4") || name.ends_with("mov") || name.ends_with("heic") {
            let copy = std::fs::read(&done.path).unwrap();
            assert_eq!(
                copy,
                vestige_clean::clean_bytes(&bytes, Lang::En).unwrap(),
                "{name}"
            );
        }
        assert_eq!(
            std::fs::read(&path).unwrap(),
            bytes,
            "{name} original unchanged"
        );
    }
}

#[test]
fn unreadable_or_odd_inputs_are_refused_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    let text = dir.path().join("notes.txt");
    std::fs::write(&text, "hello").unwrap();
    assert!(clean(&text, Lang::En).is_err());
    assert!(inspect(dir.path()).is_err(), "a folder is not a file");
    assert!(inspect(&dir.path().join("missing.jpg")).is_err());
    assert_eq!(
        std::fs::read_dir(dir.path()).unwrap().count(),
        1,
        "nothing written"
    );
}

#[test]
fn folders_give_their_top_level_files_only() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("b.jpg"), b"x").unwrap();
    std::fs::write(dir.path().join("a.png"), b"x").unwrap();
    std::fs::write(dir.path().join(".hidden"), b"x").unwrap();
    std::fs::create_dir(dir.path().join("sub")).unwrap();
    std::fs::write(dir.path().join("sub").join("c.jpg"), b"x").unwrap();
    let files = vestige_clean::folder_files(dir.path(), 200);
    let names: Vec<_> = files
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["a.png", "b.jpg"]);
    assert_eq!(vestige_clean::folder_files(dir.path(), 1).len(), 1);
}

/// Windows: the copy keeps `ZoneId` (Windows and Office still warn), not `HostUrl` or
/// `ReferrerUrl`.
#[cfg(windows)]
#[test]
fn the_copy_keeps_the_internet_zone_but_not_the_addresses() {
    let dir = tempfile::tempdir().unwrap();
    let original = dir.path().join("download.jpg");
    std::fs::write(&original, samples::jpeg()).unwrap();
    let mut stream = original.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    let mark = "[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=https://example.com/page\r\nHostUrl=https://download.example.com/file.jpg\r\n";
    if std::fs::write(&stream, mark).is_err() {
        // Not NTFS (no alternate streams): nothing to test here.
        return;
    }
    let report = inspect(&original).unwrap();
    let download: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.group == vestige_clean::Group::Download)
        .collect();
    assert!(download.iter().any(|f| f.field == "HostUrl"
        && f.value == "https://download.example.com/file.jpg"
        && f.action == Action::Remove));
    assert!(
        download
            .iter()
            .any(|f| f.field == "ZoneId" && f.action == Action::Keep)
    );

    let done = clean(&original, Lang::En).unwrap();
    let mut copy_stream = done.path.as_os_str().to_owned();
    copy_stream.push(":Zone.Identifier");
    let copied = std::fs::read_to_string(&copy_stream).unwrap();
    assert_eq!(copied, "[ZoneTransfer]\r\nZoneId=3\r\n");
    assert!(
        done.after
            .iter()
            .any(|f| f.field == "ZoneId" && f.action == Action::Keep)
    );
    assert!(!done.after.iter().any(|f| f.field == "HostUrl"));
    assert_eq!(
        std::fs::read_to_string(&stream).unwrap(),
        mark,
        "the original's mark is unchanged"
    );
}
