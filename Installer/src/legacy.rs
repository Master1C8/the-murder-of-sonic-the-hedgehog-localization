use super::*;
const OLD: &str = "legacy-0.2.1";
const BACKUP: &str = "original-backup/Managed/Assembly-CSharp.dll";
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Receipt {
    schema_version: u32,
    #[serde(rename = "packageID")]
    package: String,
    active_language: Active,
    files: Vec<Row>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Active {
    site_locale: String,
    runtime_code: String,
}
#[derive(Deserialize)]
struct Row {
    path: String,
    #[serde(rename = "originalExisted")]
    original: bool,
    #[serde(rename = "originalSHA256")]
    source: Option<String>,
    #[serde(rename = "installedSHA256")]
    installed: String,
}
pub struct Prior {
    root: PathBuf,
    pub locale: usize,
    receipt: Option<Vec<u8>>,
    backup: Option<Vec<u8>>,
}

fn location(game: &Copy) -> Result<PathBuf> {
    #[cfg(windows)]
    {
        let raw = game.root.to_string_lossy();
        let path = raw.trim_start_matches(r"\\?\").to_lowercase();
        let id = sha256(path.as_bytes())[..8]
            .iter()
            .map(|n| format!("{n:02x}"))
            .collect::<String>();
        Ok(native::local()?.join("VNR/2324650").join(id))
    }
    #[cfg(not(windows))]
    {
        Ok(game.root.join(".vn-revival").join(PACKAGE))
    }
}

fn verify_receipt(bytes: &[u8], idx: &Index) -> Result<usize> {
    let old: Receipt =
        serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(bytes))
            .map_err(|_| Error::State)?;
    let active = old.active_language;
    ensure(
        old.schema_version == 1
            && old.package == PACKAGE
            && active.runtime_code == active.site_locale,
        "Unknown legacy receipt",
    )?;
    let n = idx
        .languages
        .iter()
        .position(|l| l.code == active.site_locale)
        .ok_or(Error::State)?;
    let mut expected = idx.expected(n, true);
    for item in old.files {
        let digest = expected.remove(&file(&item.path)).ok_or(Error::State)?;
        ensure(
            item.original == (item.path == ASM)
                && item.source.as_ref() == (item.path == ASM).then_some(&idx.original)
                && item.installed
                    == digest
                        .iter()
                        .map(|v| format!("{v:02x}"))
                        .collect::<String>(),
            "Legacy file inventory does not match this release",
        )?;
    }
    ensure(expected.is_empty(), "Incomplete legacy receipt")?;
    Ok(n)
}

pub fn inspect(game: &Copy, status: &Status) -> Result<Option<Prior>> {
    let base = game.root.join(".vn-revival");
    if base.try_exists()? {
        regular(&base)?;
    }
    for folder in ["windows-smoke-test", "dev-russian-runtime"] {
        ensure(
            !base.join(folder).try_exists()?,
            "Development patch detected. Restore its originals before continuing.",
        )?;
    }
    let root = location(game)?;
    if !root.try_exists()? {
        return Ok(None);
    }
    regular(&root)?;
    #[cfg(windows)]
    for parent in root.ancestors().skip(1).take(2) {
        regular(parent)?;
    }
    ensure(
        !root.join("transaction").try_exists()?,
        "Interrupted legacy installation. Recover the original installer first.",
    )?;
    let adopted = match status {
        Status::Installed(info) if info.engine == OLD => Some(info),
        Status::Absent => None,
        _ => return Err(Error::Conflict("Legacy installation data".into())),
    };
    for (name, allowed) in [
        ("", &["receipt.json", "original-backup"][..]),
        ("original-backup", &["Managed"][..]),
        ("original-backup/Managed", &["Assembly-CSharp.dll"][..]),
    ] {
        let dir = root.join(name);
        if dir.try_exists()? {
            regular(&dir)?;
            for entry in fs::read_dir(&dir)? {
                let item = entry?;
                ensure(
                    allowed.iter().any(|p| item.file_name() == *p),
                    "Unexpected file in legacy state. Preserve the backup and contact support.",
                )?;
                regular(&item.path())?;
            }
        }
    }
    let receipt = root
        .join("receipt.json")
        .try_exists()?
        .then(|| safe_read(&root, "receipt.json"))
        .transpose()?;
    let locale = if let Some(bytes) = &receipt {
        verify_receipt(bytes, index())?
    } else if let Some(info) = adopted {
        index()
            .languages
            .iter()
            .position(|l| info.mode == Mode::Single(l.code.clone()))
            .ok_or(Error::State)?
    } else {
        return Err(Error::State);
    };
    if let Some(info) = adopted {
        ensure(
            info.mode == Mode::Single(index().languages[locale].code.clone()),
            "Legacy selection mismatch",
        )?;
    }
    let backup = root
        .join(BACKUP)
        .try_exists()?
        .then(|| safe_read(&root, BACKUP))
        .transpose()?;
    if let Some(bytes) = &backup {
        ensure(
            sha256(bytes) == hash(&index().original),
            "Legacy backup checksum mismatch",
        )?;
    } else if adopted.is_none() {
        return Err(Error::Backup(ASM.into()));
    }
    Ok(Some(Prior {
        root,
        locale,
        receipt,
        backup,
    }))
}

impl Prior {
    pub fn migrate<F: Fn() -> bool>(&self, game: &Copy, app: &Installer<F>) -> Result<()> {
        let expected = index().expected(self.locale, true);
        if app.status()? == Status::Absent {
            let dirs = ["", "/Fonts", "/Locales"]
                .into_iter()
                .map(|tail| file(&format!("{DIR}{tail}")))
                .collect();
            let info = Installed {
                build: game.build.clone(),
                version: VERSION.into(),
                engine: OLD.into(),
                revision: 1,
                mode: Mode::Single(index().languages[self.locale].code.clone()),
            };
            app.adopt(
                info,
                &expected,
                &[(file(ASM), self.backup.clone().ok_or(Error::State)?)].into(),
                dirs,
            )?;
        }
        ensure(
            matches!(app.status()?,Status::Installed(info) if info.engine==OLD),
            "Legacy adoption needs recovery",
        )?;
        app.original_bytes(&file(ASM))?;
        // Import commits before retirement. An interrupted cleanup can resume
        // from the verified new receipt without trusting a partial old backup.
        for (name, data) in [(BACKUP, &self.backup), ("receipt.json", &self.receipt)] {
            if let Some(bytes) = data {
                ensure(
                    safe_read(&self.root, name)? == *bytes,
                    "Legacy data changed during migration",
                )?;
                fs::remove_file(self.root.join(name))?;
            }
        }
        for name in ["original-backup/Managed", "original-backup", ""] {
            let dir = self.root.join(name);
            if dir.try_exists()? {
                fs::remove_dir(dir)?;
            }
        }
        #[cfg(not(windows))]
        if fs::read_dir(game.root.join(".vn-revival"))?
            .next()
            .is_none()
        {
            fs::remove_dir(game.root.join(".vn-revival"))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_receipt_must_cover_every_pinned_path() {
        let idx = index();
        let rows=idx.expected(1,true).into_iter().map(|(p,sha)|{
            let name=p.strip_prefix(&format!("{DATA}/")).unwrap();
            serde_json::json!({"path":name,"originalExisted":name==ASM,"originalSHA256":(name==ASM).then_some(&idx.original),
                "installedSHA256":sha.iter().map(|b|format!("{b:02x}")).collect::<String>()})
        }).collect::<Vec<_>>();
        let mut receipt = serde_json::json!({"packageID":PACKAGE,"schemaVersion":1,"activeLanguage":{"siteLocale":"ru","runtimeCode":"ru"},"files":rows});
        assert_eq!(
            verify_receipt(&serde_json::to_vec(&receipt).unwrap(), idx).unwrap(),
            1
        );
        receipt["files"].as_array_mut().unwrap().pop();
        assert!(
            matches!(verify_receipt(&serde_json::to_vec(&receipt).unwrap(),idx),Err(Error::Invalid(s)) if s=="Incomplete legacy receipt")
        );
    }
}
