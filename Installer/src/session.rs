use super::*;
use std::{
    ffi::{CStr, CString, c_char},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Default, Clone)]
struct View {
    copies: Vec<String>,
    selected: Option<usize>,
    language: Option<usize>,
    action: String,
    remove: bool,
    launch: bool,
    message: String,
    error: bool,
    busy: bool,
    log: Vec<String>,
    progress: String,
}
#[derive(Default)]
struct Model {
    copies: Vec<Copy>,
    selected: Option<usize>,
    manual: Option<usize>,
    name: String,
    system: Vec<String>,
    bank: Option<Bank<'static>>,
}
static MODEL: LazyLock<Mutex<Model>> = LazyLock::new(|| {
    #[cfg(windows)]
    let model = Model {
        name: std::env::current_exe()
            .ok()
            .and_then(|p| p.file_name()?.to_str().map(str::to_owned))
            .unwrap_or_default(),
        system: language::windows_languages(),
        ..Default::default()
    };
    #[cfg(not(windows))]
    let model = Model::default();
    Mutex::new(model)
});

/// Set the outer .app name and ordered OS preferences before the initial scan.
/// # Safety
/// Both arguments must be valid, NUL-terminated UTF-8 for this call.
#[cfg(target_os = "macos")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sonic_defaults(name: *const c_char, languages: *const c_char) {
    if name.is_null() || languages.is_null() {
        return;
    }
    // SAFETY: Swift provides two live C strings. Copy them before returning.
    let (name, languages) = unsafe { (CStr::from_ptr(name), CStr::from_ptr(languages)) };
    let mut model = MODEL.lock().unwrap();
    model.name = name.to_str().unwrap_or_default().to_owned();
    model.system = languages
        .to_str()
        .unwrap_or_default()
        .split(',')
        .map(String::from)
        .collect();
}
static VIEW: LazyLock<Mutex<View>> = LazyLock::new(Default::default);
static CANCEL: AtomicBool = AtomicBool::new(false);

fn log(view: &mut View, text: &str) {
    if view.log.len() >= 180 {
        view.log.remove(0);
    }
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    view.log.push(format!(
        "{:02}:{:02}:{:02} UTC  {text}",
        t / 3600 % 24,
        t / 60 % 60,
        t % 60
    ));
}
fn report(text: &str) {
    let mut view = VIEW.lock().unwrap();
    view.progress = text.into();
    log(&mut view, text);
}
fn progress(event: Progress) -> Control {
    report(&match event {
        Progress::Preparing => "Checking originals and free space".into(),
        Progress::Staged => "Verified backups and staged files".into(),
        Progress::Applied { completed, total } => format!("Applying files {completed} / {total}"),
        Progress::Verified => "Verified files".into(),
        Progress::Committed => "Transaction committed".into(),
        Progress::Restored { completed, total } => format!("Restoring {completed} / {total}"),
    });
    if CANCEL.load(Ordering::Acquire) {
        Control::Cancel
    } else {
        Control::Continue
    }
}
fn code(n: usize) -> Mode {
    Mode::Single(index().languages[n].code.clone())
}

impl Model {
    fn game(&self) -> Result<&Copy> {
        self.selected
            .and_then(|i| self.copies.get(i))
            .ok_or(Error::Invalid("Choose the registered Steam folder.".into()))
    }
    fn choice(&self, active: Option<usize>) -> Result<Option<usize>> {
        let codes: Vec<_> = index().languages.iter().map(|l| l.code.as_str()).collect();
        let system: Vec<_> = self.system.iter().map(String::as_str).collect();
        let installed = active
            .map(|i| codes.get(i).copied().ok_or(Error::State))
            .transpose()?;
        let proposal = language::suggest(&codes, installed, &self.name, &system)?;
        Ok(self.manual.or_else(|| proposal.map(|c| c.index)))
    }
    fn refresh(&mut self, requested: Option<&Path>) -> Result<()> {
        let previous = self.game().ok().cloned();
        let result = self.discover(requested);
        if previous.is_some() && previous.as_ref() != self.game().ok() {
            self.manual = None;
        }
        result
    }
    fn discover(&mut self, requested: Option<&Path>) -> Result<()> {
        self.selected = None;
        self.copies = scan();
        if let Some(path) = requested {
            self.selected = self.copies.iter().position(|g| g.accepts(path));
            ensure(
                self.selected.is_some(),
                "Select the Steam folder registered for App 2324650.",
            )?;
        } else if self.copies.len() == 1 {
            self.selected = Some(0);
        } else if let Some(path) = native::preference()
            .ok()
            .and_then(|f| fs::read(f).ok())
            .and_then(|b| serde_json::from_slice::<PathBuf>(&b).ok())
        {
            self.selected = self.copies.iter().position(|g| g.root == path);
        }
        Ok(())
    }

    fn evaluate(&self, v: &mut View) -> Result<()> {
        v.language = self.choice(None)?;
        if self.selected.is_none() {
            v.message = if self.copies.is_empty() {
                "Steam copy not found. Check the Steam library, then browse or rescan."
            } else {
                "Select a Steam copy to continue."
            }
            .into();
            return Ok(());
        }
        let game = self.game()?.clone();
        let app = game.installer()?;
        let status = app.status()?;
        if status == Status::Recover {
            v.message = "Interrupted operation. Recover before continuing.".into();
            v.action = "Recover".into();
            return Ok(());
        }
        let old = legacy::inspect(&game, &status)?;
        let mut active = old.as_ref().map(|p| p.locale);
        if let Status::Installed(info) | Status::Repair(info) = &status {
            ensure(
                info.version == VERSION && info.revision <= REVISION,
                "A newer or unknown translation is installed.",
            )?;
            active = Some(
                (0..30)
                    .find(|n| code(*n) == info.mode)
                    .ok_or(Error::State)?,
            );
        }
        v.language = self.choice(active)?;
        if old.is_some() {
            v.action = "Migrate".into();
        } else {
            app.original_bytes(&file(ASM))?;
            if status == Status::Absent {
                for path in index().expected(0, true).keys() {
                    if *path != file(ASM) && game.root.join(path).try_exists()? {
                        return Err(Error::Conflict(path.clone()));
                    }
                }
            }
            v.remove = active.is_some();
            v.action = match &status {
                Status::Absent => "Install",
                Status::Repair(_) => "Repair",
                Status::Installed(info) if info.revision < REVISION => "Update",
                Status::Installed(_) if active != v.language => "Change Language",
                Status::Installed(_) => {
                    v.launch = self.copies.len() == 1;
                    "Reinstall"
                }
                _ => return Err(Error::State),
            }
            .into();
        }
        if v.language.is_none() {
            v.action.clear();
            v.message = "Select a language to continue.".into();
            return Ok(());
        }
        v.message = format!(
            "Steam {} · {}",
            game.build,
            active
                .map(|n| format!("Installed {}", index().languages[n].label))
                .unwrap_or_else(|| "Ready to install".into())
        );
        if v.remove && self.copies.len() > 1 {
            v.message.push_str(". Launch your selected copy in Steam.");
        }
        Ok(())
    }
    fn snapshot(&self) -> View {
        let mut v = View {
            copies: self
                .copies
                .iter()
                .map(|g| g.root.display().to_string())
                .collect(),
            selected: self.selected,
            ..Default::default()
        };
        if let Err(e) = self.evaluate(&mut v) {
            v.error = true;
            v.message = e.to_string();
        }
        v
    }

    fn perform(&mut self, cmd: &str) -> Result<()> {
        if cmd == "scan" {
            return self.refresh(None);
        }
        if let Some(s) = cmd.strip_prefix("browse:") {
            return self.refresh(Some(Path::new(s)));
        }
        if let Some(s) = cmd.strip_prefix("copy:") {
            let i = s.parse::<usize>().map_err(|_| Error::State)?;
            let copy = self.copies.get(i).ok_or(Error::State)?.clone();
            return self.refresh(Some(&copy.root));
        }
        if let Some(s) = cmd.strip_prefix("locale:") {
            let n = s.parse::<usize>().map_err(|_| Error::State)?;
            ensure(n < index().languages.len(), "Select a language")?;
            self.manual = Some(n);
            return Ok(());
        }
        let game = self.game()?.clone();
        ensure(
            scan() == self.copies,
            "Steam libraries changed. Rescan before continuing.",
        )?;
        let view = self.snapshot();
        ensure(
            !view.error
                && !cmd.is_empty()
                && (cmd == view.action
                    || (cmd == "Uninstall" && view.remove)
                    || (cmd == "Launch" && view.launch)),
            "Installation changed. Rescan the game.",
        )?;
        let app = game.installer()?;
        let lang = view
            .language
            .map(|n| index().languages[n].code.as_str())
            .unwrap_or("unspecified");
        report(&format!("Steam {} · {} · {}", game.build, cmd, lang));
        if CANCEL.load(Ordering::Acquire) {
            return Err(Error::Cancelled);
        }
        match cmd {
            "Launch" => {
                let selected = view.language.ok_or(Error::State)?;
                ensure(
                    matches!(app.status()?,Status::Installed(i) if i.mode==code(selected)),
                    "Check installed language",
                )?;
                native::launch()?;
            }
            "Uninstall" => app.uninstall(progress)?,
            "Recover" => app.recover(progress)?,
            _ => {
                let selected = view.language.ok_or(Error::State)?;
                if self.bank.is_none() {
                    report("Verifying all embedded resources");
                    self.bank = Some(Bank::load()?);
                }
                let bank = self.bank.as_ref().ok_or(Error::State)?;
                if cmd == "Migrate" {
                    let prior = legacy::inspect(&game, &app.status()?)?.ok_or(Error::State)?;
                    report("Verifying the previous installation and its original backup");
                    prior.migrate(&game, &app)?;
                }
                report("Reconstructing the Unity assembly from the verified original");
                apply(&app, bank, selected, progress)?;
                ensure(
                    matches!(app.status()?,Status::Installed(i) if i.mode==code(selected)),
                    "Post-install verification failed",
                )?;
            }
        }
        self.manual = None;
        if native::remember(&game.root).is_err() {
            report("Could not remember this Steam copy");
        }
        Ok(())
    }
}

fn work(cmd: String) {
    let mut model = MODEL.lock().unwrap();
    let result = model.perform(&cmd);
    let mut view = model.snapshot();
    let mut current = VIEW.lock().unwrap();
    view.log = std::mem::take(&mut current.log);
    if let Err(error) = result {
        if !view.error {
            view.message = error.to_string();
        }
        view.error = true;
    }
    let message = if view.message.contains('/') || view.message.contains('\\') {
        if view.error {
            "File check failed. See the local status message."
        } else {
            "Check complete"
        }
    } else {
        &view.message
    };
    let details = message.to_owned();
    log(&mut view, &details);
    *current = view;
}

// Native clients copy each returned string before releasing it. Commands own
// their inputs and background work never retains a pointer to the caller.
/// # Safety
/// Pass a borrowed C string to command, and release each text allocation exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sonic_command(input: *const c_char) {
    if input.is_null() {
        return;
    }
    // SAFETY: native callers provide a live NUL-terminated UTF-8 string.
    let Ok(cmd) = unsafe { CStr::from_ptr(input) }.to_str() else {
        return;
    };
    if cmd == "cancel" {
        CANCEL.store(true, Ordering::Release);
        return;
    }
    let mut view = VIEW.lock().unwrap();
    if view.busy {
        return;
    }
    view.busy = true;
    view.progress = "Checking Steam and game files…".into();
    if view.log.is_empty() {
        log(
            &mut view,
            &format!(
                "VN Revival · Steam 2324650 · {VERSION} r{REVISION} · engine {ENGINE_VERSION} · {} {}",
                std::env::consts::OS,
                std::env::consts::ARCH
            ),
        );
    }
    CANCEL.store(false, Ordering::Release);
    let command = cmd.to_owned();
    if std::thread::Builder::new()
        .spawn(move || work(command))
        .is_err()
    {
        view.busy = false;
        view.error = true;
        view.message = "Could not start installer worker.".into();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn sonic_text(field: i32, n: usize) -> *mut c_char {
    let v = VIEW.lock().unwrap();
    let text = match field {
        0 => v.busy.to_string(),
        1 => v.copies.len().to_string(),
        2 => v.copies.get(n).cloned().unwrap_or_default(),
        3 => v.selected.map_or(-1, |i| i as i32).to_string(),
        4 => v.language.map_or(-1, |n| n as i32).to_string(),
        5 => index()
            .languages
            .get(n)
            .map(|l| l.label.clone())
            .unwrap_or_default(),
        6 => v.action.clone(),
        7 => v.remove.to_string(),
        8 => v.launch.to_string(),
        9 => v.error.to_string(),
        10 => {
            if v.busy {
                v.progress.clone()
            } else {
                v.message.clone()
            }
        }
        11 => v.log.join("\r\n"),
        _ => String::new(),
    };
    CString::new(text).unwrap_or_default().into_raw()
}
/// # Safety
/// Pass a borrowed C string to command, and release each text allocation exactly once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sonic_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: native clients release only a result of sonic_text, once.
        drop(unsafe { CString::from_raw(ptr) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_selection_and_manual_override() {
        let mut model = Model {
            system: vec!["en-US".into()],
            ..Default::default()
        };
        assert_eq!(model.snapshot().language, None);
        assert_eq!(model.snapshot().action, "");
        model.system.push("ru-RU".into());
        assert_eq!(model.choice(None).unwrap(), Some(1));
        for (n, lang) in index().languages.iter().enumerate() {
            for ext in ["exe", "app"] {
                model.name = format!("Game [{}].{ext}", lang.code);
                assert_eq!(model.snapshot().language, Some(n));
                assert_eq!(model.choice(Some(2)).unwrap(), Some(2));
                model.perform("locale:3").unwrap();
                assert_eq!(model.choice(Some(2)).unwrap(), Some(3));
                assert_eq!(model.snapshot().language, Some(3));
                model.manual = None;
            }
        }
        assert!(model.perform("locale:30").is_err());
    }
}
