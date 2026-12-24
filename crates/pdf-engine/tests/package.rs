#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use std::process::Command;

use pdf_engine::package::Zip;

#[test]
fn windows_can_extract_the_zip() {
    let contents: Vec<u8> = (0..200_000_u32).flat_map(|n| (n % 977).to_le_bytes()).collect();
    let folder = std::env::temp_dir().join(format!("pdf-tools-zip-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let mut zip = Zip::default();
    zip.add("Berkas é.pdf", &contents).unwrap();
    zip.add("second.pdf", b"short").unwrap();
    std::fs::write(folder.join("a.zip"), zip.finish().unwrap()).unwrap();
    let status = Command::new("powershell")
        .args(["-NoProfile", "-Command", "Expand-Archive a.zip out"])
        .current_dir(&folder)
        .status()
        .unwrap();
    let extracted = std::fs::read(folder.join("out").join("Berkas é.pdf"));
    let second = std::fs::read(folder.join("out").join("second.pdf"));
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(status.success());
    assert!(extracted.unwrap() == contents);
    assert_eq!(second.unwrap(), b"short");
}
