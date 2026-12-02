//! Embed the files under assets/ that the app reads into the binary (see
//! src/assets.rs); SKIP lists the rest. The guides are core's (crates/core/build.rs).

use std::fmt::Write;
use std::path::Path;

fn main() {
    // The bundled emoji font is for Linux only: macOS and Windows have color emoji fonts GPUI draws.
    let linux = matches!(std::env::var("CARGO_CFG_TARGET_OS").as_deref(), Ok("linux" | "freebsd"));
    // Xiaolai (14 MB) is fetched the first time a board needs it (src/font_downloads.rs);
    // `embed-xiaolai` (with `devtools`) keeps it in for tests and screenshots. The
    // site's live demo never has it: boards there draw CJK with the fallbacks.
    let web = std::env::var("CARGO_CFG_TARGET_FAMILY").is_ok_and(|f| f.split(',').any(|f| f == "wasm"));
    let xiaolai = std::env::var_os("CARGO_FEATURE_EMBED_XIAOLAI").is_some() && !web;
    let skip: Vec<&str> = SKIP.iter().copied().chain((!linux).then_some("fonts/emoji/")).chain((!xiaolai).then_some("fonts/excalidraw/Xiaolai-Regular.ttf.zlib")).collect();
    embed("assets", "assets.rs", &skip);
    // rc.exe comes with the MSVC toolchain; the windows-gnu target is only type-checked (CI's quick job), never shipped.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") { windows_resources(); }
}

fn windows_resources() {
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let icon = root.join("assets/branding/app-icon.ico").to_string_lossy().replace('\\', "/");
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    // FILEVERSION and PRODUCTVERSION take four numbers; a release candidate's
    // `-rc.2` suffix belongs in the text fields below, since rc.exe rejects it.
    let mut numbers: Vec<&str> = version.split('-').next().unwrap_or(&version).split('.').collect();
    numbers.resize(4, "0");
    let numbers = numbers.join(",");
    let rc = format!(r#"1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "FileDescription", "Quiet\0"
      VALUE "FileVersion", "{version}\0"
      VALUE "ProductName", "Quiet\0"
      VALUE "ProductVersion", "{version}\0"
      VALUE "OriginalFilename", "quiet_md.exe\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#);
    let source = out.join("quiet-md.rc");
    let resource = out.join("quiet-md.res");
    std::fs::write(&source, rc).unwrap();
    let status = std::process::Command::new("rc.exe").arg("/nologo").arg("/fo").arg(&resource).arg(&source).status().expect("Windows SDK rc.exe is required; build from a Visual Studio developer shell");
    assert!(status.success(), "Windows resource compilation failed");
    println!("cargo:rustc-link-arg-bin=quiet_md={}", resource.display());
}

/// Files under assets/ the binary never reads: source art, the preview's dev
/// icon (scripts/preview.sh), the Windows icon (linked as a resource below and
/// used by the installer), themes (`include_str!` in src/themes.rs) and notes.
const SKIP: &[&str] = &["branding/hamster-source.png", "branding/quiet-q/", "branding/app-icon-dev.png", "branding/app-icon.ico", "themes/"];

fn embed(source: &str, output: &str, skip: &[&str]) {
    // Read at run time: a compile-time path goes stale when the checkout moves.
    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join(source);
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = vec![];
    collect(&root, &root, &mut files);
    files.retain(|(rel, _)| !skip.iter().any(|s| if s.ends_with('/') { rel.starts_with(s) } else { rel == s }));
    files.sort();
    let mut out = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for (rel, abs) in files {
        writeln!(out, "    ({rel:?}, include_bytes!({abs:?})),").unwrap();
    }
    out.push_str("];\n");
    let dest = Path::new(&std::env::var("OUT_DIR").unwrap()).join(output);
    std::fs::write(dest, out).unwrap();
}

fn collect(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(root, &p, out);
        } else {
            let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            out.push((rel, p.to_string_lossy().into_owned()));
        }
    }
}
