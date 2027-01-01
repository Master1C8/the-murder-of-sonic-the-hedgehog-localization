//! Steam-specific adapter for the standard 0.2.1 translation. All writes use vnr-core.
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::LazyLock,
};
use vnr_core::{
    discovery::{Catalog, Identifiers, steam_candidates},
    *,
};
mod legacy;
mod native;
mod payload;
mod session;
use payload::*;

const APP: u32 = 2324650;
const PACKAGE: &str = "fun.vnrevival.murder-of-sonic.languages";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const REVISION: u32 = if cfg!(windows) { 6 } else { 8 };
#[cfg(windows)]
const DATA: &str = "The Murder of Sonic The Hedgehog_Data";
#[cfg(windows)]
const EXE: &str = "The Murder of Sonic The Hedgehog.exe";
#[cfg(not(windows))]
const DATA: &str = "The Murder of Sonic The Hedgehog.app/Contents/Resources/Data";
#[cfg(not(windows))]
const EXE: &str =
    "The Murder of Sonic The Hedgehog.app/Contents/MacOS/The Murder of Sonic The Hedgehog";

fn ensure(ok: bool, reason: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Error::Invalid(reason.into()))
    }
}
fn file(name: &str) -> String {
    format!("{DATA}/{name}")
}

fn regular(path: &Path) -> Result<()> {
    let meta = path.symlink_metadata()?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure(
            meta.file_attributes() & 0x400 == 0,
            "Unexpected reparse point",
        )?;
    }
    ensure(
        meta.is_file() || meta.is_dir(),
        "Unexpected link or special file",
    )
}

fn safe_read(root: &Path, path: &str) -> Result<Vec<u8>> {
    let mut target = root.to_owned();
    for name in path.split('/') {
        ensure(
            !matches!(name, "" | "." | "..") && !name.contains([':', '\\']),
            "Invalid file path",
        )?;
        target.push(name);
        regular(&target)?;
    }
    Ok(fs::read(target)?)
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Copy {
    root: PathBuf,
    build: String,
}

fn find(catalog: &Catalog) -> Vec<Copy> {
    let mut found = BTreeMap::new();
    for candidate in steam_candidates(catalog, APP) {
        let Some(build) = candidate.build else {
            continue;
        };
        let mut roots = vec![candidate.root.clone()];
        if cfg!(windows) {
            roots.push(candidate.root.join("The Murder of Sonic The Hedgehog"));
        }
        for root in roots {
            if regular(&root).is_err() || !root.join(EXE).is_file() || !root.join(DATA).is_dir() {
                continue;
            }
            if let Ok(path) = root.canonicalize()
                && path.starts_with(&candidate.root)
            {
                found.insert(path, build.clone());
            }
        }
    }
    found
        .into_iter()
        .map(|(root, build)| Copy { root, build })
        .collect()
}

fn scan() -> Vec<Copy> {
    find(&Catalog::system(&Identifiers {
        steam: Some(APP),
        ..Default::default()
    }))
}

impl Copy {
    fn accepts(&self, path: &Path) -> bool {
        let Ok(p) = path.canonicalize() else {
            return false;
        };
        self.root == p
            || self.root.join(DATA) == p
            || self.root.join(EXE) == p
            || (!cfg!(windows) && self.root.join("The Murder of Sonic The Hedgehog.app") == p)
            || (cfg!(windows)
                && self.root.ends_with("The Murder of Sonic The Hedgehog")
                && self.root.parent() == Some(&p))
    }

    fn installer(&self) -> Result<Installer<impl Fn() -> bool + '_>> {
        ensure(
            self.root.canonicalize()? == self.root,
            "Game folder moved. Rescan Steam.",
        )?;
        let executable = safe_read(&self.root, EXE)?;
        ensure(!executable.is_empty(), "Missing Unity executable")?;
        #[cfg(not(windows))]
        ensure(
            sha256(&safe_read(&self.root, &file("app.info"))?)
                == hash("3c1fbd092e268badfb0e80ff8dedca711b6cc0b0a6fb859db1e03a3c4cc893d1"),
            "Unsupported Unity game identity",
        )?;
        let mut originals: BTreeMap<_, _> = index()
            .expected(0, true)
            .into_keys()
            .map(|p| (p, None))
            .collect();
        originals.insert(file(ASM), Some(hash(&index().original)));
        // The executable is the per-operation lock. The trusted compatibility pin
        // is the platform-specific assembly hash, independent of Steam build ID.
        Installer::new(
            &self.root,
            Game {
                id: PACKAGE.into(),
                build: self.build.clone(),
                anchor: EXE.into(),
                anchor_hash: sha256(&executable),
                originals,
            },
            || native::running(&self.root.join(EXE)),
        )
    }
}

fn apply<F: Fn() -> bool>(
    app: &Installer<F>,
    bank: &Bank<'_>,
    n: usize,
    progress: impl FnMut(Progress) -> Control,
) -> Result<()> {
    let source = app.original_bytes(&file(ASM))?;
    let bytes = bank.selected(n, bank.patch(&source)?)?;
    install_files(app, bank.index, n, &bytes, progress)
}

fn install_files<F: Fn() -> bool>(
    app: &Installer<F>,
    idx: &Index,
    n: usize,
    bytes: &BTreeMap<String, Vec<u8>>,
    progress: impl FnMut(Progress) -> Control,
) -> Result<()> {
    let pins = idx.expected(n, false);
    ensure(
        pins.keys().eq(bytes.keys()),
        "Incomplete language selection",
    )?;
    let code = idx.languages[n].code.as_str();
    let files = bytes
        .iter()
        .map(|(path, bytes)| FileSpec {
            path,
            locale: Some(code),
            hash: pins[path],
            bytes,
        })
        .collect();
    let package = Package {
        version: VERSION,
        revision: REVISION,
        locales: &[code],
        files,
    };
    app.install(&package, Mode::Single(code.into()), progress)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manual_selection_requires_the_matching_steam_manifest() {
        let d = tempfile::tempdir().unwrap();
        let apps = d.path().join("steamapps");
        let root = apps.join("common/Sonic 安装");
        fs::create_dir_all(root.join(EXE).parent().unwrap()).unwrap();
        fs::create_dir_all(root.join(DATA)).unwrap();
        fs::write(root.join(EXE), b"test").unwrap();
        let catalog = Catalog {
            steam: vec![d.path().to_owned()],
            ..Default::default()
        };
        assert!(find(&catalog).is_empty());
        for id in [42, APP] {
            fs::write(apps.join("appmanifest_2324650.acf"),format!(r#"AppState {{ "appid" "{id}" "installdir" "Sonic 安装" "buildid" "20535215" }}"#)).unwrap();
            let found = find(&catalog);
            assert_eq!(found.len(), usize::from(id == APP));
            if id == APP {
                assert!(found[0].accepts(&root));
                assert!(!found[0].accepts(d.path()));
            }
        }
    }
}

pub use session::{sonic_command, sonic_free, sonic_text};

// The current game page exposes a shared release number and per-platform
// download links. A changed archive alone does not attest a newer revision.
pub fn newer(html: &str) -> bool {
    let platform = if cfg!(windows) { "windows" } else { "macos" };
    let target = format!("href=\"/download/ru/the-murder-of-sonic-the-hedgehog/{platform}\"");
    let Some((_, body)) = html.split_once("data-game-translation-template=\"standard\"") else {
        return false;
    };
    let Some((header, _)) = body.split_once(&target) else {
        return false;
    };
    let Some((_, tail)) = header.split_once("<strong><bdi dir=\"ltr\">") else {
        return false;
    };
    let Some((value, rest)) = tail.split_once("</bdi></strong>") else {
        return false;
    };
    if rest.contains("<strong><bdi") {
        return false;
    }
    let parse = |v: &str| -> Option<[u32; 3]> {
        let mut parts = v.split('.');
        let mut out = [0; 3];
        for p in &mut out {
            let field = parts.next()?;
            if !field.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            *p = field.parse().ok()?;
        }
        parts.next().is_none().then_some(out)
    };
    matches!((parse(value),parse(VERSION)),(Some(public),Some(local)) if public>local)
}

/// # Safety
/// The pointer must reference a NUL-terminated UTF-8 response for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sonic_newer(input: *const std::ffi::c_char) -> bool {
    if input.is_null() {
        return false;
    }
    // SAFETY: borrowed only for the duration of this call.
    unsafe { std::ffi::CStr::from_ptr(input) }
        .to_str()
        .is_ok_and(newer)
}

#[test]
fn only_verified_newer_game_pages_notify() {
    let platform = if cfg!(windows) { "windows" } else { "macos" };
    let html = format!(
        r#"<main data-game-translation-template="standard"><strong><bdi dir="ltr">0.2.10</bdi></strong><a href="/download/ru/the-murder-of-sonic-the-hedgehog/{platform}">"#
    );
    assert!(newer(&html));
    for bad in ["0.2.1", "0.1.10", "0.2.1-r5", "unknown"] {
        assert!(!newer(&html.replace("0.2.10", bad)));
    }
    assert!(!newer(&html.replace(platform, "other")));
}
