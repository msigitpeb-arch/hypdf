use std::path::PathBuf;

pub fn fixtures(names: &[&str]) -> Vec<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    names.iter().map(|n| root.join(format!("{n}.pdf"))).collect()
}
