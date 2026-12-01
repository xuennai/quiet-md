//! Reading regular files from GitHub's gzipped git archive.

use std::io::{self, Read};

/// Read archive entries into memory without extracting to the file system.
/// The sync engine applies its own path and library rules before writing.
pub fn files(gz: &[u8]) -> io::Result<Vec<(String, Vec<u8>)>> {
    let mut archive = tar::Archive::new(flate2::read::MultiGzDecoder::new(gz));
    let mut out = vec![];
    for entry in archive.entries()? {
        let mut entry = entry?;
        if !entry.header().entry_type().is_file() { continue; }
        let name = entry.path_bytes();
        let path = String::from_utf8_lossy(&name);
        let Some((_, relative)) = path.split_once('/').filter(|(_, rest)| !rest.is_empty()) else { continue };
        let relative = relative.to_string();
        let mut data = vec![];
        entry.read_to_end(&mut data)?;
        out.push((relative, data));
    }
    // Tar stops at its end marker. Read through gzip's trailer to check its
    // CRC and report a damaged download before handing any entries to sync.
    io::copy(&mut archive.into_inner(), &mut io::sink())?;
    Ok(out)
}

/// A tar archive of `files` under `top/`, long names through pax, the way
/// `git archive` writes them; and gzip of that. For tests.
#[cfg(test)]
pub fn build(top: &str, files: &[(&str, &[u8])]) -> Vec<u8> {
    fn header(name: &str, size: usize, kind: u8, prefix: &str) -> [u8; 512] {
        let mut h = [0u8; 512];
        h[..name.len()].copy_from_slice(name.as_bytes());
        h[100..107].copy_from_slice(b"0000644");
        h[124..135].copy_from_slice(format!("{size:011o}").as_bytes());
        h[156] = kind;
        h[257..263].copy_from_slice(b"ustar\0");
        h[263..265].copy_from_slice(b"00");
        h[345..345 + prefix.len()].copy_from_slice(prefix.as_bytes());
        h[148..156].copy_from_slice(b"        ");
        let sum: u32 = h.iter().map(|&b| b as u32).sum();
        h[148..155].copy_from_slice(format!("{sum:06o}\0").as_bytes());
        h
    }
    fn push(out: &mut Vec<u8>, data: &[u8]) {
        out.extend_from_slice(data);
        out.resize(out.len().div_ceil(512) * 512, 0);
    }
    let mut out = vec![];
    let comment = b"52 comment=0123456789012345678901234567890123456789\n";
    push(&mut out, &header("pax_global_header", comment.len(), b'g', ""));
    push(&mut out, comment);
    push(&mut out, &header(&format!("{top}/"), 0, b'5', ""));
    for (path, data) in files {
        let full = format!("{top}/{path}");
        // ustar: split at a slash into prefix and name, when one fits.
        let cut = full.match_indices('/').map(|(i, _)| i).find(|&i| i <= 155 && full.len() - i - 1 <= 100);
        if full.len() > 100 && let Some(cut) = cut {
            push(&mut out, &header(&full[cut + 1..], data.len(), b'0', &full[..cut]));
        } else if full.len() > 100 {
            let rec = format!(" path={full}\n");
            let mut n = rec.len() + 1;
            while format!("{n}{rec}").len() != n { n += 1 }
            let rec = format!("{n}{rec}");
            push(&mut out, &header("pax", rec.len(), b'x', ""));
            push(&mut out, rec.as_bytes());
            push(&mut out, &header("long", data.len(), b'0', ""));
        } else {
            push(&mut out, &header(&full, data.len(), b'0', ""));
        }
        push(&mut out, data);
    }
    out.extend_from_slice(&[0; 1024]);
    out
}

#[cfg(test)]
pub fn gzip(data: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut writer = flate2::GzBuilder::new().filename("repo.tar").write(Vec::new(), flate2::Compression::default());
    writer.write_all(data).unwrap();
    writer.finish().unwrap()
}

#[cfg(test)]
#[test]
fn damaged_gzip_is_refused() {
    let bytes = gzip(&build("repo", &[("note.md", b"content")]));
    assert_eq!(files(&bytes).unwrap(), [("note.md".into(), b"content".to_vec())]);
    let mut broken = bytes;
    let crc = broken.len() - 8;
    broken[crc] ^= 1;
    assert!(files(&broken).is_err());
}
