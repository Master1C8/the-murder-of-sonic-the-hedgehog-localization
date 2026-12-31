use super::*;
use flate2::read::ZlibDecoder;
use std::io::Read;
use std::process::Command;

pub const ASM: &str = "Managed/Assembly-CSharp.dll";
pub const MARK: &str = "StreamingAssets/VNRevival/active-locale.txt";
pub const DIR: &str = "StreamingAssets/VNRevival";
const RUNTIME: &str = "Managed/VNRevival.Runtime.dll";
const LICENSE: &str = "StreamingAssets/VNRevival/Fonts/OFL-1.1.txt";

#[derive(Deserialize)]
struct Resource {
    offset: usize,
    length: usize,
    size: usize,
    sha: String,
}
#[derive(Deserialize)]
pub struct Language {
    pub code: String,
    pub label: String,
    font: String,
}
#[derive(Deserialize)]
pub struct Index {
    pub languages: Vec<Language>,
    pub original: String,
    pub patched: String,
    entries: BTreeMap<String, Resource>,
    bank: String,
    platform: String,
}

pub fn index() -> &'static Index {
    static INDEX: LazyLock<Index> = LazyLock::new(|| {
        #[cfg(windows)]
        let bytes = include_bytes!("../../.build/native/windows/index.json");
        #[cfg(not(windows))]
        let bytes = include_bytes!("../../.build/native/macos/index.json");
        serde_json::from_slice(bytes).expect("compiled manifest")
    });
    &INDEX
}

pub fn hash(hex: &str) -> Hash {
    let mut out = [0; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).expect("compiled SHA-256");
    }
    out
}

#[cfg(windows)]
fn resource() -> Result<Vec<u8>> {
    use windows_sys::Win32::System::LibraryLoader::*;
    // SAFETY: the immutable resource is backed by our loaded module for this call.
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let entry = FindResourceW(module, 102usize as *const u16, 10usize as *const u16);
        ensure(!entry.is_null(), "Missing embedded languages")?;
        let size = SizeofResource(module, entry);
        let loaded = LoadResource(module, entry);
        ensure(
            !loaded.is_null() && size > 0,
            "Cannot load embedded languages",
        )?;
        let data = LockResource(loaded);
        ensure(!data.is_null(), "Cannot read embedded languages")?;
        Ok(std::slice::from_raw_parts(data.cast::<u8>(), size as usize).to_vec())
    }
}
#[cfg(not(windows))]
fn resource() -> Result<Vec<u8>> {
    let exe = std::env::current_exe()?;
    let contents = exe.parent().and_then(Path::parent).ok_or(Error::State)?;
    Ok(fs::read(contents.join("Resources/Languages.vnr"))?)
}

pub struct Bank<'a> {
    pub index: &'a Index,
    data: Vec<u8>,
}
impl Bank<'static> {
    pub fn load() -> Result<Self> {
        let os = if cfg!(windows) { "windows" } else { "macos" };
        ensure(index().platform == os, "Wrong platform")?;
        Self::new(index(), resource()?)
    }
}
impl<'a> Bank<'a> {
    pub fn new(index: &'a Index, data: Vec<u8>) -> Result<Self> {
        ensure(
            index.languages.len() == 30 && sha256(&data) == hash(&index.bank),
            "Damaged language archive. Download the installer again.",
        )?;
        Ok(Self { index, data })
    }
    fn unpack(&self, key: &str) -> Result<Vec<u8>> {
        let r = self.index.entries.get(key).ok_or(Error::State)?;
        let blob = self
            .data
            .get(r.offset..r.offset + r.length)
            .ok_or(Error::State)?;
        let mut bytes = Vec::with_capacity(r.size);
        ZlibDecoder::new(blob)
            .take(r.size as u64 + 1)
            .read_to_end(&mut bytes)?;
        ensure(bytes.len() == r.size && sha256(&bytes) == hash(&r.sha), key)?;
        Ok(bytes)
    }
    pub fn patch(&self, source: &[u8]) -> Result<Vec<u8>> {
        let i = self.index;
        if sha256(source) != hash(&i.original) {
            return Err(Error::Incompatible(ASM.into()));
        }
        let tmp = tempfile::tempdir()?;
        let tool = write_tool(tmp.path(), &self.unpack("tool")?)?;
        fs::write(tmp.path().join("original"), source)?;
        fs::write(tmp.path().join("patch"), self.unpack("delta")?)?;
        decode(&tool, tmp.path(), hash(&i.patched))
    }
    pub fn selected(&self, locale: usize, patched: Vec<u8>) -> Result<BTreeMap<String, Vec<u8>>> {
        ensure(
            sha256(&patched) == hash(&self.index.patched),
            "Invalid patched assembly",
        )?;
        let lang = self.index.languages.get(locale).ok_or(Error::State)?;
        let mut output = BTreeMap::from([(file(ASM), patched)]);
        for (key, dest) in self.index.mapping(lang, false) {
            output.insert(file(&dest), self.unpack(&key)?);
        }
        ensure(
            output.len() == 7,
            "Expected seven files for a single language",
        )?;
        Ok(output)
    }
}

impl Index {
    fn mapping(&self, lang: &Language, all: bool) -> Vec<(String, String)> {
        let prefix = format!("{DIR}/Locales/{}.", lang.code);
        let mut mapped: Vec<_> = self
            .entries
            .keys()
            .filter(|p| p.starts_with("StreamingAssets/") || *p == RUNTIME)
            .filter(|p| {
                all || *p == RUNTIME || *p == LICENSE || **p == lang.font || p.starts_with(&prefix)
            })
            .map(|p| (p.clone(), p.clone()))
            .collect();
        mapped.push((format!("active/{}", lang.code), MARK.into()));
        mapped
    }
    pub fn expected(&self, locale: usize, all: bool) -> BTreeMap<String, Hash> {
        let mut map = BTreeMap::from([(file(ASM), hash(&self.patched))]);
        for (key, dest) in self.mapping(&self.languages[locale], all) {
            map.insert(file(&dest), hash(&self.entries[&key].sha));
        }
        map
    }
}

fn write_tool(dir: &Path, bytes: &[u8]) -> Result<PathBuf> {
    let path = dir.join(if cfg!(windows) {
        "xdelta3.exe"
    } else {
        "xdelta3"
    });
    fs::write(&path, bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?;
    }
    ensure(fs::read(&path)? == bytes, "Cannot verify xdelta3")?;
    Ok(path)
}

fn decode(tool: &Path, dir: &Path, pin: Hash) -> Result<Vec<u8>> {
    // Short relative paths also work with the older Windows helper on long Steam paths.
    let mut cmd = Command::new(tool);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let result = cmd
        .current_dir(dir)
        .env_remove("XDELTA")
        .args(["-d", "-s", "original", "patch", "output"])
        .output()?;
    ensure(
        result.status.success(),
        "Cannot apply the assembly patch. Check the Steam installation.",
    )?;
    let patched = fs::read(dir.join("output"))?;
    ensure(sha256(&patched) == pin, "Unexpected assembly output")?;
    Ok(patched)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archived_banks_and_all_language_plans() {
        for os in ["macos", "windows"] {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../.build/native")
                .join(os);
            let index: Index =
                serde_json::from_slice(&fs::read(root.join("index.json")).unwrap()).unwrap();
            let bank = Bank::new(&index, fs::read(root.join("Languages.vnr")).unwrap()).unwrap();
            for key in index.entries.keys() {
                bank.unpack(key).unwrap();
            }
            for (n, lang) in index.languages.iter().enumerate() {
                let expected = index.expected(n, false);
                assert_eq!(expected.len(), 7);
                assert_eq!(
                    expected[&file(MARK)],
                    sha256(format!("{}\n", lang.code).as_bytes())
                );
                assert_eq!(
                    expected.keys().filter(|p| p.contains("/Locales/")).count(),
                    2
                );
                assert!(expected.contains_key(&file(&lang.font)));
                assert_eq!(index.expected(n, true).len(), 74);
            }
            assert!(matches!(
                bank.patch(b"wrong version"),
                Err(Error::Incompatible(_))
            ));
            if os == "macos" && cfg!(target_os = "macos") {
                let dir = tempfile::tempdir().unwrap();
                let p = dir.path();
                let tool = write_tool(p, &bank.unpack("tool").unwrap()).unwrap();
                fs::write(p.join("original"), b"test assembly bytes").unwrap();
                fs::write(p.join("new"), b"patched test bytes").unwrap();
                assert!(
                    Command::new(&tool)
                        .current_dir(p)
                        .args(["-e", "-s", "original", "new", "patch"])
                        .status()
                        .unwrap()
                        .success()
                );
                assert_eq!(
                    decode(&tool, p, sha256(b"patched test bytes")).unwrap(),
                    b"patched test bytes"
                );
            }
        }
    }
}

#[cfg(test)]
mod installation {
    use super::*;
    #[test]
    fn install_and_switch_real_language_files_on_disposable_assemblies() {
        for os in ["macos", "windows"] {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            let lib = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../.build/native")
                .join(os);
            let mut idx: Index =
                serde_json::from_slice(&fs::read(lib.join("index.json")).unwrap()).unwrap();
            let hex = |v: &[u8]| {
                sha256(v)
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            };
            idx.original = hex(b"fixture");
            idx.patched = hex(b"localized");
            let bank = Bank::new(&idx, fs::read(lib.join("Languages.vnr")).unwrap()).unwrap();
            let assembly = root.join(file(ASM));
            fs::create_dir_all(assembly.parent().unwrap()).unwrap();
            fs::write(&assembly, b"fixture").unwrap();
            fs::write(root.join("anchor"), b"test").unwrap();
            let game = Game {
                id: PACKAGE.into(),
                build: "20535215".into(),
                anchor: "anchor".into(),
                anchor_hash: sha256(b"test"),
                originals: idx
                    .expected(0, true)
                    .into_keys()
                    .map(|p| {
                        let original = (p == file(ASM)).then(|| hash(&idx.original));
                        (p, original)
                    })
                    .collect(),
            };
            let app = Installer::new(root, game, || false).unwrap();
            for n in 0..30 {
                let files = bank.selected(n, b"localized".to_vec()).unwrap();
                install_files(&app, &idx, n, &files, |_| Control::Continue).unwrap();
                assert!(
                    matches!(app.status().unwrap(),Status::Installed(i) if i.mode==Mode::Single(idx.languages[n].code.clone()))
                );
                for path in idx.expected(n, true).keys() {
                    assert_eq!(
                        root.join(path).exists(),
                        files.contains_key(path),
                        "{os} {n} {path}"
                    );
                }
                assert_eq!(
                    fs::read(root.join(file(MARK))).unwrap(),
                    format!("{}\n", idx.languages[n].code).as_bytes()
                );
            }
            app.uninstall(|_| Control::Continue).unwrap();
            assert_eq!(fs::read(assembly).unwrap(), b"fixture");
            assert!(!root.join(file(DIR)).exists() && !root.join(".vnrevival").exists());
        }
    }
}
