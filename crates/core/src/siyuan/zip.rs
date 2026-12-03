//! Unpacking a SiYuan .sy.zip export into a temporary import folder.

use std::io::{Cursor, Read};
use std::path::{Component, Path, PathBuf};

/// Read ordinary files without allowing names outside the import folder.
pub fn files(bytes: &[u8]) -> Result<Vec<(PathBuf, Vec<u8>)>, String> {
    let mut archive = ::zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("不是 zip 文件：{e}"))?;
    let mut out = vec![];
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|e| format!("zip 文件已损坏：{e}"))?;
        if !entry.is_file() { continue; }
        let name = entry.name().map_err(|e| format!("zip 文件已损坏：{e}"))?.replace('\\', "/");
        if name.contains('\0') { continue; }
        let rel = PathBuf::from(name);
        if rel.as_os_str().is_empty() || !rel.components().all(|c| matches!(c, Component::Normal(_))) { continue; }
        let size = entry.size();
        let mut bytes = vec![];
        entry.take(size.saturating_add(1)).read_to_end(&mut bytes).map_err(|e| format!("解压失败：{e}"))?;
        if bytes.len() as u64 != size { return Err("zip 文件已损坏".into()); }
        out.push((rel, bytes));
    }
    Ok(out)
}

/// `files` written out under `dir`.
pub fn unpack(zip: &[u8], dir: &Path) -> anyhow::Result<()> {
    for (rel, bytes) in files(zip).map_err(anyhow::Error::msg)? {
        let to = dir.join(rel);
        if let Some(p) = to.parent() { crate::vfs::create_dir_all(p)?; }
        crate::vfs::write(to, bytes)?;
    }
    Ok(())
}

/// A deflated export for tests.
pub fn pack(files: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write;
    let mut zip = ::zip::ZipWriter::new(Cursor::new(vec![]));
    let options = ::zip::write::SimpleFileOptions::default().compression_method(::zip::CompressionMethod::Deflated);
    for &(name, data) in files {
        zip.start_file(name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_packed_zip_unpacks_to_the_same_files_and_skips_escapes() {
        let zip = super::pack(&[("笔记本/a.sy", b"{\"x\":1}"), ("笔记本/assets/b.png", &[0u8; 300]), ("../evil", b"x")]);
        let got = super::files(&zip).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].0, std::path::PathBuf::from("笔记本/a.sy"));
        assert_eq!(got[0].1, b"{\"x\":1}");
        assert_eq!(got[1].1, vec![0u8; 300]);
        assert!(super::files(b"not a zip").is_err());
    }
}
