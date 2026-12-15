//! App boundary for open import. Preview has no RecoverySession; activation is
//! deliberately latched until a separate startup. No SQLite candidate is retained.
use crate::{database_state::DatabaseState, open_import, restore_app::RestoreState};
use rusqlite::{Connection, OpenFlags};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
    sync::{Arc, Mutex, atomic::AtomicBool},
};
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
pub(crate) struct ImportState {
    selected: Mutex<Option<Choice>>,
}
struct Choice {
    token: String,
    original: File,
    // Anonymous private archive, not a SQLite candidate. External edits cannot
    // change the bytes that the user confirmed and activation will consume.
    archive: File,
    hash: String,
    generation: u32,
    source_format: u32,
    entry_count: u64,
    existing_place_count: u64,
    imported_place_count: u64,
    existing_setting_count: u64,
    imported_setting_count: u64,
    old_content: open_import::ContentProof,
    new_content: open_import::ContentProof,
}
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Error {
    Busy,
    InvalidPackage,
    Changed,
    Failed,
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    Unsupported,
}
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Mode {
    Ready,
    Recovery,
    Blocked,
    Unknown,
}
#[derive(Debug, Serialize)]
pub(crate) struct Selection {
    token: String,
    format_version: u32,
    entry_count: u64,
    existing_entry_count: u64,
    existing_place_count: u64,
    imported_place_count: u64,
    existing_setting_count: u64,
    imported_setting_count: u64,
}
#[derive(Debug, Serialize)]
pub(crate) struct ActivationResult {
    activated: bool,
    prepared: bool,
    error: Option<Error>,
    mode: Mode,
}
fn mode(state: &DatabaseState) -> Mode {
    if state.startup_recovery_pending() {
        Mode::Recovery
    } else if state.ready_database_path().is_ok() {
        Mode::Ready
    } else {
        Mode::Blocked
    }
}
fn digest(file: &mut File) -> Result<String, Error> {
    file.seek(SeekFrom::Start(0)).map_err(|_| Error::Failed)?;
    let mut hash = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        let n = file.read(&mut buffer).map_err(|_| Error::Failed)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    Ok(format!("{:x}", hash.finalize()))
}
fn place_count(path: &Path, private_candidate: bool) -> Result<u64, Error> {
    // The private candidate is created by this process under a TempDir. The
    // active path remains NOFOLLOW; tempdir's macOS /var alias need not be.
    let flags = if private_candidate {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW
    };
    let db = Connection::open_with_flags(path, flags).map_err(|_| Error::Failed)?;
    let count: i64 = db
        .query_row("SELECT count(*) FROM main.places", [], |r| r.get(0))
        .map_err(|_| Error::Failed)?;
    db.close().map_err(|_| Error::Failed)?;
    count.try_into().map_err(|_| Error::Failed)
}
fn setting_count(path: &Path, private_candidate: bool) -> Result<u64, Error> {
    let flags = if private_candidate {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW
    };
    let db = Connection::open_with_flags(path, flags).map_err(|_| Error::Failed)?;
    let count: i64 = db
        .query_row(
            "SELECT count(*) FROM main.weather_default_place",
            [],
            |row| row.get(0),
        )
        .map_err(|_| Error::Failed)?;
    db.close().map_err(|_| Error::Failed)?;
    count.try_into().map_err(|_| Error::Failed)
}
#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::backup::restore_context::activation::journal_proof;

#[cfg(windows)]
fn journal_proof(path: &Path) -> Result<open_import::ContentProof, Error> {
    let mut db = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )
    .map_err(|_| Error::Failed)?;
    let proof = open_import::verify_database_version(&mut db, &AtomicBool::new(false), 14)
        .map_err(|_| Error::Failed)?;
    db.close().map_err(|_| Error::Failed)?;
    Ok(proof)
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn prepare(state: &DatabaseState, path: &Path) -> Result<Choice, Error> {
    let active = state.ready_database_path().map_err(|_| Error::Busy)?;
    let permit = state.operation(None).map_err(|_| Error::Busy)?;
    let generation = permit.snapshot(()).generation;
    // This is only a preview. The authoritative check remains under Maintenance.
    let old_content = journal_proof(&active).map_err(|_| Error::Failed)?;
    let mut original = File::open(path).map_err(|_| Error::InvalidPackage)?;
    if !original
        .metadata()
        .map_err(|_| Error::InvalidPackage)?
        .is_file()
    {
        return Err(Error::InvalidPackage);
    }
    let mut archive = tempfile::tempfile().map_err(|_| Error::Failed)?;
    std::io::copy(&mut original, &mut archive).map_err(|_| Error::Failed)?;
    archive.flush().map_err(|_| Error::Failed)?;
    let hash = digest(&mut archive)?;
    if digest(&mut original)? != hash {
        return Err(Error::Changed);
    }
    let staging = tempfile::tempdir().map_err(|_| Error::Failed)?;
    let format = if open_import::is_v14(&mut archive).map_err(|_| Error::InvalidPackage)? {
        14
    } else if open_import::is_v13(&mut archive).map_err(|_| Error::InvalidPackage)? {
        13
    } else if open_import::is_v12(&mut archive).map_err(|_| Error::InvalidPackage)? {
        12
    } else if open_import::is_v11(&mut archive).map_err(|_| Error::InvalidPackage)? {
        11
    } else if open_import::is_v10(&mut archive).map_err(|_| Error::InvalidPackage)? {
        10
    } else if open_import::is_v9(&mut archive).map_err(|_| Error::InvalidPackage)? {
        9
    } else if open_import::is_v8(&mut archive).map_err(|_| Error::InvalidPackage)? {
        8
    } else if open_import::is_v7(&mut archive).map_err(|_| Error::InvalidPackage)? {
        7
    } else if open_import::is_v6(&mut archive).map_err(|_| Error::InvalidPackage)? {
        6
    } else if open_import::is_v5(&mut archive).map_err(|_| Error::InvalidPackage)? {
        5
    } else if open_import::is_v4(&mut archive).map_err(|_| Error::InvalidPackage)? {
        4
    } else if open_import::is_v3(&mut archive).map_err(|_| Error::InvalidPackage)? {
        3
    } else {
        0
    };
    if !matches!(format, 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14)
        && !state.permits_legacy_protocol_fixture()
    {
        return Err(Error::InvalidPackage);
    }
    let candidate = (if matches!(format, 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14)
        && old_content.version == 14
    {
        open_import::build_for_schema13(
            &mut archive,
            staging.path(),
            &AtomicBool::new(false),
            format,
        )
    } else if matches!(format, 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13) && old_content.version == 13 {
        open_import::build_for_schema12(
            &mut archive,
            staging.path(),
            &AtomicBool::new(false),
            format,
        )
    } else if matches!(format, 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12) && old_content.version == 12 {
        open_import::build_for_schema11(
            &mut archive,
            staging.path(),
            &AtomicBool::new(false),
            format,
        )
    } else if matches!(format, 5 | 6 | 7 | 8 | 9 | 10 | 11) && old_content.version == 11 {
        open_import::build_for_schema10(
            &mut archive,
            staging.path(),
            &AtomicBool::new(false),
            format,
        )
    } else if matches!(format, 5 | 6 | 7 | 8 | 9 | 10) && old_content.version == 10 {
        open_import::build_for_schema9(
            &mut archive,
            staging.path(),
            &AtomicBool::new(false),
            format,
        )
    } else if matches!(format, 5 | 6 | 7 | 8 | 9) && old_content.version == 9 {
        open_import::build_for_schema8(
            &mut archive,
            staging.path(),
            &AtomicBool::new(false),
            format,
        )
    } else if matches!(format, 5 | 6 | 7 | 8) && old_content.version == 8 {
        open_import::build_for_schema7(
            &mut archive,
            staging.path(),
            &AtomicBool::new(false),
            format,
        )
    } else if matches!(format, 5 | 6 | 7) && old_content.version == 7 {
        open_import::build_for_schema6(
            &mut archive,
            staging.path(),
            &AtomicBool::new(false),
            format,
        )
    } else if matches!(format, 5 | 6) && old_content.version == 6 {
        open_import::build_for_schema5(
            &mut archive,
            staging.path(),
            &AtomicBool::new(false),
            format,
        )
    } else if format == 6 {
        open_import::build_v6(&mut archive, staging.path(), &AtomicBool::new(false))
    } else if format == 5 {
        open_import::build_v5(&mut archive, staging.path(), &AtomicBool::new(false))
    } else if format == 4 {
        open_import::build_v4(&mut archive, staging.path(), &AtomicBool::new(false))
    } else if format == 3 {
        open_import::build_v3(&mut archive, staging.path(), &AtomicBool::new(false))
    } else if old_content.version == 2 {
        open_import::build_current(&mut archive, staging.path(), &AtomicBool::new(false))
    } else {
        open_import::build(&mut archive, staging.path(), &AtomicBool::new(false))
    })
    .map_err(|_| Error::InvalidPackage)?;
    let entry_count = candidate.entry_count;
    let new_content = candidate.proof().clone();
    // Keep unsupported cross-schema replacement explicit; never reinterpret a
    // schema-5 journal through an older content proof.
    if matches!(format, 5 | 6) && old_content.version != new_content.version {
        return Err(Error::InvalidPackage);
    }
    let existing_place_count = if old_content.version >= 3 {
        place_count(&active, false)?
    } else {
        0
    };
    let imported_place_count = if new_content.version >= 3 {
        place_count(candidate.path(), true)?
    } else {
        0
    };
    let existing_setting_count = if old_content.version >= 4 {
        setting_count(&active, false)?
    } else {
        0
    };
    let imported_setting_count = if new_content.version >= 4 {
        setting_count(candidate.path(), true)?
    } else {
        0
    };
    drop(candidate); // No prepared SQLite candidate survives the preview.
    if digest(&mut original)? != hash {
        return Err(Error::Changed);
    }
    Ok(Choice {
        token: uuid::Uuid::new_v4().to_string(),
        original,
        archive,
        hash,
        generation,
        source_format: if format == 0 {
            new_content.version
        } else {
            format
        },
        entry_count,
        existing_place_count,
        imported_place_count,
        existing_setting_count,
        imported_setting_count,
        old_content,
        new_content,
    })
}
impl ImportState {
    fn clear(&self) -> Result<(), Error> {
        self.selected.lock().map_err(|_| Error::Failed)?.take();
        Ok(())
    }
    fn cancel(&self, token: &str) -> Result<(), Error> {
        let mut selected = self.selected.lock().map_err(|_| Error::Failed)?;
        // Late cancellation belongs only to its own selection. Unknown and
        // already consumed tokens are harmless, idempotent no-ops.
        if selected
            .as_ref()
            .is_some_and(|choice| choice.token == token)
        {
            selected.take();
        }
        Ok(())
    }
    fn take(&self, token: &str) -> Result<Choice, Error> {
        let mut selected = self.selected.lock().map_err(|_| Error::Failed)?;
        if !selected
            .as_ref()
            .is_some_and(|choice| choice.token == token)
        {
            return Err(Error::Changed);
        }
        selected.take().ok_or(Error::Changed)
    }
}
#[derive(Debug, PartialEq, Eq)]
enum Success {
    Activated,
    Prepared,
}
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn activate(state: &DatabaseState, mut choice: Choice) -> Result<Success, Error> {
    let active = state.ready_database_path().map_err(|_| Error::Busy)?;
    let maintenance = state.maintenance().map_err(|_| Error::Busy)?;
    if maintenance.generation() != choice.generation {
        return Err(Error::Changed);
    }
    // Full byte comparison by SHA-256, before RecoverySession. Neither a pathname
    // nor metadata stands in for content identity. No descriptor clone/reopen.
    if digest(&mut choice.original)? != choice.hash || digest(&mut choice.archive)? != choice.hash {
        return Err(Error::Changed);
    }
    if choice.new_content.version == 14 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_schema13(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
            choice.source_format,
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    } else if choice.new_content.version == 13 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_schema12(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
            choice.source_format,
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    } else if choice.new_content.version == 12 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_schema11(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
            choice.source_format,
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    } else if choice.new_content.version == 11 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_schema10(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
            choice.source_format,
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    } else if choice.new_content.version == 10 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_schema9(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
            choice.source_format,
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    }
    if choice.new_content.version == 9 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_schema8(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
            choice.source_format,
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    }
    if choice.new_content.version == 8 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_schema7(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
            choice.source_format,
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    }
    if choice.new_content.version == 7 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_schema6(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
            choice.source_format,
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    }
    if choice.new_content.version == 6 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_schema5(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
            choice.source_format,
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    }
    if choice.new_content.version == 5 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_v5(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    }
    if choice.new_content.version == 4 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_v4(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    }
    if choice.new_content.version == 3 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        let activated = crate::backup::restore_context::activation::importing::activate_v3(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
        )
        .map_err(|_| Error::Failed)?;
        drop(activated);
        return Ok(Success::Activated);
    }
    if choice.old_content.entry_count > 0 || choice.old_content.version == 2 {
        if crate::backup::restore_context::activation::journal_proof(&active)
            .map_err(|_| Error::Failed)?
            != choice.old_content
        {
            return Err(Error::Changed);
        }
        crate::backup::restore_context::activation::prepare_replacement(
            &maintenance,
            &mut choice.archive,
            &choice.old_content,
            &choice.new_content,
            Arc::new(AtomicBool::new(false)),
        )
        .map_err(|_| Error::Failed)?;
        return Ok(Success::Prepared);
    }
    let activated = crate::backup::restore_context::activation::importing::activate(
        &maintenance,
        &mut choice.archive,
        Arc::new(AtomicBool::new(false)),
    )
    .map_err(|_| Error::Failed)?;
    drop(activated);
    Ok(Success::Activated) // V1 disk activation only. Never Ready in this process.
}
#[cfg(windows)]
fn activate(state: &DatabaseState, mut choice: Choice) -> Result<Success, Error> {
    let maintenance = state.maintenance().map_err(|_| Error::Busy)?;
    if maintenance.generation() != choice.generation
        || digest(&mut choice.original)? != choice.hash
        || digest(&mut choice.archive)? != choice.hash
    {
        return Err(Error::Changed);
    }
    let (root, path) = maintenance
        .windows_import_source()
        .map_err(|_| Error::Failed)?;
    if journal_proof(&path)? != choice.old_content {
        return Err(Error::Changed);
    }
    let staging =
        crate::backup::restore::private::PrivateDir::new(&root).map_err(|_| Error::Failed)?;
    let flag = AtomicBool::new(false);
    let incoming = open_import::build_for_schema13(
        &mut choice.archive,
        staging.path(),
        &flag,
        choice.source_format,
    )
    .map_err(|_| Error::InvalidPackage)?;
    if incoming.proof() != &choice.new_content {
        return Err(Error::Changed);
    }
    let candidate = crate::backup::restore::WindowsCandidate::from_upgrade(incoming.path())
        .map_err(|_| Error::Failed)?;
    if journal_proof(incoming.path())? != choice.new_content {
        return Err(Error::Changed);
    }
    let mut source = Connection::open_with_flags(
        &path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )
    .map_err(|_| Error::Failed)?;
    if open_import::verify_database_version(&mut source, &flag, 14).map_err(|_| Error::Failed)?
        != choice.old_content
    {
        return Err(Error::Changed);
    }
    crate::backup::protect_windows_import(
        &root,
        maintenance.operation_id(),
        &source,
        &choice.old_content,
    )
    .map_err(|_| Error::Failed)?;
    source.close().map_err(|_| Error::Failed)?;
    maintenance
        .windows_import_source()
        .map_err(|_| Error::Failed)?;
    maintenance
        .publish_windows_import(&candidate)
        .map_err(|_| Error::Failed)?;
    Ok(Success::Activated)
}

fn report(
    state: &DatabaseState,
    result: Result<Success, Error>,
    emit: impl FnOnce(),
) -> ActivationResult {
    let mode = mode(state);
    if mode != Mode::Ready {
        emit();
    }
    ActivationResult {
        activated: matches!(&result, Ok(Success::Activated)),
        prepared: matches!(&result, Ok(Success::Prepared)),
        error: result.err(),
        mode,
    }
}
#[tauri::command]
pub(crate) fn open_import_available() -> bool {
    cfg!(any(target_os = "macos", target_os = "linux", windows))
}

#[tauri::command]
pub(crate) async fn choose_open_import(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    dialog_title: String,
) -> Result<Option<Selection>, Error> {
    tauri::async_runtime::spawn_blocking(move || {
        let shared = app.state::<RestoreState>();
        let _busy = shared.reserve().map_err(|_| Error::Busy)?;
        let imports = app.state::<ImportState>();
        // Clearing is only for starting a new picker while holding the shared
        // reservation. No newer selection can be installed until it returns.
        imports.clear()?;
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        {
            let Some(file) = app
                .dialog()
                .file()
                .set_parent(&window)
                .set_title(&dialog_title)
                .add_filter(&dialog_title, &["mno-export"])
                .blocking_pick_file()
            else {
                return Ok(None);
            };
            let path = file.into_path().map_err(|_| Error::InvalidPackage)?;
            let choice = prepare(&app.state::<DatabaseState>(), &path)?;
            let selection = Selection {
                token: choice.token.clone(),
                format_version: choice.source_format,
                entry_count: choice.entry_count,
                existing_entry_count: choice.old_content.entry_count,
                existing_place_count: choice.existing_place_count,
                imported_place_count: choice.imported_place_count,
                existing_setting_count: choice.existing_setting_count,
                imported_setting_count: choice.imported_setting_count,
            };
            *imports.selected.lock().map_err(|_| Error::Failed)? = Some(choice);
            Ok(Some(selection))
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
        {
            let _ = (window, dialog_title);
            Err(Error::Unsupported)
        }
    })
    .await
    .map_err(|_| Error::Failed)?
}
#[tauri::command]
pub(crate) fn cancel_open_import(app: tauri::AppHandle, token: String) -> Result<(), Error> {
    let shared = app.state::<RestoreState>();
    let _busy = shared.reserve().map_err(|_| Error::Busy)?;
    app.state::<ImportState>().cancel(&token)
}
fn confirm(
    state: &DatabaseState,
    shared: &RestoreState,
    imports: &ImportState,
    token: &str,
    emit: impl FnOnce(),
) -> ActivationResult {
    // Querying mode while another activation holds Maintenance would block.
    let Ok(_busy) = shared.reserve() else {
        return ActivationResult {
            activated: false,
            prepared: false,
            error: Some(Error::Busy),
            mode: Mode::Unknown,
        };
    };
    let result = imports.take(token).and_then(|choice| {
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        {
            activate(state, choice)
        }
        #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
        {
            let _ = choice;
            Err(Error::Unsupported)
        }
    });
    report(state, result, emit)
}
#[tauri::command]
pub(crate) async fn activate_open_import(app: tauri::AppHandle, token: String) -> ActivationResult {
    tauri::async_runtime::spawn_blocking(move || {
        confirm(
            &app.state::<DatabaseState>(),
            &app.state::<RestoreState>(),
            &app.state::<ImportState>(),
            &token,
            || {
                let _ = app.emit("mno:database-mode-changed", ());
            },
        )
    })
    .await
    .unwrap_or(ActivationResult {
        activated: false,
        prepared: false,
        error: Some(Error::Failed),
        mode: Mode::Unknown,
    })
}
#[cfg(all(test, target_os = "macos"))]
mod tests;

#[cfg(all(test, windows))]
#[test]
fn windows_protects_admitted_root_and_generation_before_import() {
    use crate::backup::restore::prepare_windows_backup;
    let temp = tempfile::tempdir().unwrap();
    let source_root = temp.path().join("source");
    let (source, path) = crate::ebird_persistence::tests::stage4_fixture(&source_root);
    let mut db = crate::database::open_existing(&path).unwrap();
    let expected =
        open_import::verify_database_version(&mut db, &AtomicBool::new(false), 14).unwrap();
    let backup = temp.path().join("source.mno-backup");
    crate::backup::create_backup(&db, &backup, crate::backup::BackupKind::Manual).unwrap();
    db.close().unwrap();
    let mut db = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let archive = temp.path().join("source.mno-export");
    crate::open_export::export(&mut db, &archive, &AtomicBool::new(false)).unwrap();
    db.close().unwrap();
    drop(source);
    use crate::startup::established::windows::{
        with_import_ack_failure, with_protection_flush_failure,
    };
    use crate::startup::{test_file_identity as identity, test_selection_path as selected};
    use std::fs;

    fn only_child(dir: &Path) -> std::path::PathBuf {
        let mut files = fs::read_dir(dir).unwrap();
        let path = files.next().unwrap().unwrap().path();
        assert!(files.next().is_none());
        path
    }

    fn count(db: &Connection, id: &str) -> u32 {
        db.query_row(
            "SELECT count(*) FROM journal_entries WHERE id=?1",
            [id],
            |r| r.get(0),
        )
        .unwrap()
    }

    fn insert(path: &Path, id: &str) {
        let db = crate::database::open_existing(path).unwrap();
        db.execute(
            "INSERT INTO journal_entries VALUES(?1,'2026-12-13','Sentinel','{\"type\":\"doc\",\"content\":[{\"type\":\"paragraph\"}]}',2,'c','u')",
            [id],
        ).unwrap();
        db.close().unwrap();
    }

    // Ordinary fresh startup already migrated the root and selected a generation.
    // Use its closed, empty schema-13 database to seed a separate established root.
    let fresh = temp.path().join("fresh");
    let seed = DatabaseState::default().initialize_startup(&fresh).unwrap();
    assert!(fresh.join("backups").is_dir());
    assert!(
        only_child(&fresh.join("backups/bird-schema-upgrade"))
            .join("schema4.sqlite")
            .is_file()
    );
    assert_eq!(identity(&seed), identity(&selected(&fresh, false)));
    eprintln!("fresh: backups is a directory, schema4 retained, admitted {seed:?}");

    for (managed, id) in [(false, "root-sentinel"), (true, "generation-sentinel")] {
        let root = temp.path().join(id);
        let legacy = DatabaseState::default()
            .initialize_schema4_startup(&root)
            .unwrap();
        let root = root.canonicalize().unwrap();
        assert_eq!(legacy, root.join("mno.sqlite"));
        if managed {
            // Migrate a distinguishable root. Only edit the admitted copy afterwards.
            insert(&legacy, "root-sentinel");
        } else {
            fs::copy(&seed, &legacy).unwrap();
            insert(&legacy, id);
        }
        let root_bytes = fs::read(&legacy).unwrap();
        let root_identity = identity(&legacy);
        let state = DatabaseState::default();
        let active = state.initialize_startup(&root).unwrap();
        let head = root.join("generation-selection.json");
        let backups = root.join("backups");
        let protections = backups.join("pre-restore");
        let active_identity = identity(&active);
        let db = crate::database::open_existing(&active).unwrap();
        assert_eq!(
            db.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                .unwrap(),
            13
        );
        assert_eq!(count(&db, "root-sentinel"), 1);
        let prior = if managed {
            assert_eq!(active, selected(&root, false));
            assert_ne!(active_identity, root_identity);
            assert_eq!(
                db.execute(
                    "UPDATE journal_entries SET id=?1 WHERE id='root-sentinel'",
                    [id]
                )
                .unwrap(),
                1
            );
            Some(fs::read(&head).unwrap())
        } else {
            assert_eq!(active, legacy);
            assert_eq!(active_identity, root_identity);
            assert!(!head.try_exists().unwrap());
            assert!(!root.join("generations").try_exists().unwrap());
            None
        };
        assert_eq!(count(&db, id), 1);
        db.close().unwrap();
        let before = journal_proof(&active).unwrap();
        let active_bytes = fs::read(&active).unwrap();
        let retained = || {
            assert_eq!(identity(&legacy), root_identity);
            assert_eq!(fs::read(&legacy).unwrap(), root_bytes);
            assert_eq!(identity(&active), active_identity);
            assert_eq!(fs::read(&active).unwrap(), active_bytes);
            if managed {
                let copy = only_child(&backups.join("bird-schema-upgrade")).join("schema4.sqlite");
                assert_eq!(fs::read(copy).unwrap(), root_bytes);
            }
        };
        let unchanged = || {
            assert_eq!(state.ready_database_path().unwrap(), active);
            assert_eq!(state.windows_restore_outcome(), None);
            assert!(!state.windows_import_publishing());
            assert_eq!(journal_proof(&active).unwrap(), before);
            if let Some(bytes) = &prior {
                assert_eq!(fs::read(&head).unwrap(), *bytes);
                assert_eq!(active, selected(&root, false));
            } else {
                assert!(!head.try_exists().unwrap());
                assert!(!root.join("generations").try_exists().unwrap());
            }
            retained();
        };
        unchanged();
        eprintln!(
            "{id}: schema 13 Ready {active:?}, root {root_identity:?}, active {active_identity:?}"
        );

        let preview = || {
            let choice = prepare(&state, &archive).unwrap();
            assert_eq!(choice.old_content, before);
            assert_eq!(choice.new_content, expected);
            choice
        };
        if !managed {
            crate::backup::restore::WindowsCandidate::create_directory(&backups).unwrap();
        }
        let obstruction = File::create_new(&protections).unwrap();
        let obstruction_id = identity(&protections);
        drop(obstruction);
        assert!(protections.is_file());
        assert!(matches!(activate(&state, preview()), Err(Error::Failed)));
        unchanged();
        assert_eq!(identity(&protections), obstruction_id);
        fs::remove_file(&protections).unwrap();
        let choice = preview();
        let failure = with_protection_flush_failure(|| activate(&state, choice));
        assert!(matches!(failure, Err(Error::Failed)));
        unchanged();
        assert!(fs::read_dir(&protections).unwrap().next().is_none());
        eprintln!(
            "{id}: pre-restore obstruction and flush fault blocked publication, prior selection and files intact"
        );

        let choice = preview();
        let token = choice.token.clone();
        let imports = ImportState::default();
        *imports.selected.lock().unwrap() = Some(choice);
        let run = || confirm(&state, &RestoreState::default(), &imports, &token, || {});
        let result = if managed {
            with_import_ack_failure(run)
        } else {
            run()
        };
        assert!(matches!(imports.take(&token), Err(Error::Changed)));
        assert_eq!(result.activated, !managed);
        assert_eq!(result.error, managed.then_some(Error::Failed));
        assert_eq!(state.windows_restore_outcome(), Some(!managed));
        assert!(state.windows_import_publishing());
        assert!(state.operation(None).is_err());
        let pending = selected(&root, true);
        assert_ne!(pending, active);
        let protection = only_child(&protections);
        assert!(
            protection
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("pre-import-")
        );
        let saved = fs::read(&protection).unwrap();
        prepare_windows_backup(&protection, None).unwrap();
        let checked = crate::backup::restore::prepare_candidate(
            &protection,
            Arc::new(AtomicBool::new(false)),
        )
        .unwrap();
        let manifest = checked.manifest();
        assert_eq!(
            (manifest.format_version, manifest.database_schema_version),
            (14, 13)
        );
        let snapshot = checked.source().unwrap();
        assert_eq!(count(snapshot, id), 1);
        if managed {
            assert_eq!(count(snapshot, "root-sentinel"), 0);
        }
        let proof =
            crate::storage_content::verified_snapshot_v14(snapshot, &AtomicBool::new(false))
                .unwrap();
        assert_eq!(proof.sha256, before.sha256);
        assert_eq!(proof.entry_count, before.entry_count);
        drop(checked);
        retained();
        eprintln!(
            "{id}: verified protective Backup 14/13 {protection:?}, acknowledged={}, edits blocked, pending {pending:?}",
            !managed
        );
        drop(state);

        let reopened = DatabaseState::default();
        let imported = reopened.initialize_startup(&root).unwrap();
        assert_eq!(imported, pending);
        assert_eq!(selected(&root, false), imported);
        assert_eq!(journal_proof(&imported).unwrap(), expected);
        assert_eq!(fs::read(&protection).unwrap(), saved);
        retained();

        let (candidate, _) = prepare_windows_backup(&backup, None).unwrap();
        let maintenance = reopened.maintenance().unwrap();
        maintenance.publish_windows_restore(&candidate).unwrap();
        drop(maintenance);
        assert!(!reopened.windows_import_publishing());
        let next = selected(&root, true);
        assert_ne!(next, imported);
        drop(reopened);
        let restored = DatabaseState::default();
        assert_eq!(restored.initialize_startup(&root).unwrap(), next);
        assert_eq!(selected(&root, false), next);
        assert_eq!(journal_proof(&next).unwrap(), expected);
        assert_eq!(fs::read(&protection).unwrap(), saved);
        retained();
        eprintln!(
            "{id}: Import and manual Restore restarts admitted matching proofs, retained data unchanged"
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn linux_import_reopens_the_previewed_journal_after_verified_recovery() {
    use crate::backup::restore_context::activation::startup;
    let temp = tempfile::tempdir().unwrap();
    let (_source, source_path) =
        crate::ebird_persistence::tests::stage4_fixture(&temp.path().join("source"));
    let mut db =
        Connection::open_with_flags(&source_path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert!(db.is_readonly("main").unwrap() && db.is_autocommit());
    let source_proof = journal_proof(&source_path).unwrap();
    let archive = temp.path().join("source.mno-export");
    crate::open_export::export(&mut db, &archive, &AtomicBool::new(false)).unwrap();
    db.close().unwrap();
    let target = temp.path().join("target");
    let state = DatabaseState::default();
    let active = state.initialize_startup(&target).unwrap();
    let previous = journal_proof(&active).unwrap();
    let choice = prepare(&state, &archive).unwrap();
    assert_eq!(choice.old_content, previous);
    let proof = choice.new_content.clone();
    assert_eq!(proof, source_proof);
    assert_ne!(proof, previous);
    assert!(matches!(activate(&state, choice), Ok(Success::Activated)));
    assert!(state.operation(None).is_err());
    drop(state);
    let reopened = DatabaseState::default();
    assert!(reopened.initialize_startup(&target).is_err());
    assert!(reopened.operation(None).is_err());
    let marker = target.join("recovery/activation-v1.json");
    let record = std::fs::read(&marker).unwrap();
    // A genuine activation record cannot substitute for installation identity.
    let installation = target.join(".mno-initialized-v1.json");
    let saved = temp.path().join("saved-installation");
    std::fs::rename(&installation, &saved).unwrap();
    assert!(startup::status(&reopened).is_err());
    assert!(startup::run(&reopened, startup::Action::FinishNew).is_err());
    assert!(reopened.ready_database_path().is_err());
    assert!(reopened.operation(None).is_err());
    assert_eq!(std::fs::read(&marker).unwrap(), record);
    assert!(!installation.exists());
    std::fs::rename(&saved, &installation).unwrap();
    let view = startup::status(&reopened).unwrap();
    assert_eq!(view.operation, startup::Operation::Import);
    assert_eq!(view.phase, startup::Phase::NewInstalled);
    assert_eq!(view.actions, [startup::Action::FinishNew]);
    startup::run(&reopened, startup::Action::FinishNew).unwrap();
    assert!(!marker.exists());
    assert_eq!(reopened.ready_database_path().unwrap(), active);
    crate::backup::restore_context::activation::assert_protected_journal(&target, &previous);
    assert!(reopened.operation(None).is_ok());
    assert_eq!(
        journal_proof(&reopened.ready_database_path().unwrap()).unwrap(),
        proof,
    );
}
