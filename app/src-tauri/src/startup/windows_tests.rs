//! Real local-NTFS startup regressions. No installed app or personal data.
use super::*;
use crate::database_state::DatabaseState;
use std::{
    io::Write,
    os::windows::fs::OpenOptionsExt,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use tempfile::TempDir;
fn schema4_initializer(path: &Path, new: bool) -> Result<(), String> {
    if new {
        database::create_current_database(path)
    } else {
        database::initialize_database(path)
    }
}

// Keep the establishment and generation-protocol fixtures at their original schema.
fn initialize_legacy(state: &DatabaseState, root: &Path) -> Result<PathBuf, String> {
    migration_probe::with_initializer(schema4_initializer, || state.initialize_startup(root))
}

fn install_legacy(
    state: &DatabaseState,
    root: &Path,
    install: impl FnOnce(database::DataLocation) -> bool,
) -> Result<bool, crate::startup_error::Failure> {
    migration_probe::with_initializer(schema4_initializer, || {
        crate::install_journal_location(state, root, install)
    })
}

fn created() -> (TempDir, PathBuf) {
    let parent = TempDir::new().unwrap();
    let root = parent.path().join("app");
    let state = DatabaseState::default();
    initialize_legacy(&state, &root).unwrap();
    drop(state);
    (parent, root)
}
fn bytes(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut result = fs::read_dir(root)
        .unwrap()
        .map(|e| {
            let p = e.unwrap().path();
            let b = if p.file_name().unwrap() == LOCK {
                assert_eq!(fs::metadata(&p).unwrap().len(), 0);
                Vec::new()
            } else {
                fs::read(&p).unwrap()
            };
            (p, b)
        })
        .collect::<Vec<_>>();
    result.sort();
    result
}
#[test]
fn first_launch_nested_boundary_and_repeated_startup_validate_current_schema() {
    let parent = TempDir::new().unwrap();
    let root = parent.path().join("a/b/app");
    let mut boundary = established::windows::Boundary::capture(&root).unwrap();
    fs::create_dir_all(&root).unwrap();
    boundary.attach(&root.canonicalize().unwrap()).unwrap();
    let expected = parent.path().canonicalize().unwrap();
    let paths = boundary.paths();
    assert_eq!(paths.len(), 4);
    assert_eq!(paths.last().unwrap(), &expected);
    assert!(paths.iter().all(|p| p.starts_with(&expected)));
    drop(boundary);
    let root = parent.path().join("journal");
    let state = DatabaseState::default();
    let path = initialize_legacy(&state, &root).unwrap();
    database::initialize_database(&path).unwrap();
    assert!(state.operation(None).is_ok());
    assert!(DirectoryLease::acquire(&root).is_err());
    drop(state);
    let before = fs::read(&path).unwrap();
    for _ in 0..3 {
        let state = DatabaseState::default();
        assert_eq!(initialize_legacy(&state, &root).unwrap(), path);
        assert!(state.operation(None).is_ok());
    }
    assert_eq!(fs::read(path).unwrap(), before);
}
#[test]
fn existing_and_late_database_destinations_are_never_overwritten() {
    let parent = TempDir::new().unwrap();
    let root = parent.path().join("app");
    let result = initialize_with(
        &root,
        |p| fs::symlink_metadata(p),
        |path, new| {
            assert!(new);
            fs::write(path, b"concurrent creator").unwrap();
            database::create_current_database(path)
        },
    );
    assert!(result.is_err());
    assert_eq!(
        fs::read(root.join("mno.sqlite")).unwrap(),
        b"concurrent creator"
    );
    let state = DatabaseState::default();
    assert!(initialize_legacy(&state, &root).is_err());
    assert!(state.operation(None).is_err());
    assert_eq!(
        fs::read(root.join("mno.sqlite")).unwrap(),
        b"concurrent creator"
    );
}
#[test]
fn concurrent_startup_owner_is_excluded_and_data_is_preserved() {
    let parent = TempDir::new().unwrap();
    let root = parent.path().join("app");
    let owner = DatabaseState::default();
    let path = initialize_legacy(&owner, &root).unwrap();
    let before = fs::read(&path).unwrap();
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let other = DatabaseState::default();
                assert_eq!(
                    initialize_legacy(&other, &root).unwrap_err(),
                    "database_directory_in_use"
                );
                assert!(other.operation(None).is_err());
            })
            .join()
            .unwrap();
    });
    assert_eq!(fs::read(path).unwrap(), before);
    drop(owner);
    initialize_legacy(&DatabaseState::default(), &root).unwrap();
}
#[test]
fn corrupt_marker_database_and_missing_established_database_fail_without_changes() {
    for fault in ["marker", "database", "missing"] {
        let (_parent, root) = created();
        let path = root.join("mno.sqlite");
        match fault {
            "marker" => fs::write(root.join(established::NAME), b"partial marker").unwrap(),
            "database" => fs::write(&path, b"invalid SQLite").unwrap(),
            _ => fs::remove_file(&path).unwrap(),
        };
        let before = bytes(&root);
        let state = DatabaseState::default();
        assert!(initialize_legacy(&state, &root).is_err());
        assert!(state.operation(None).is_err());
        assert_eq!(bytes(&root), before);
        if fault == "missing" {
            assert!(!path.exists());
        }
    }
}
#[test]
fn sidecars_and_recovery_artifacts_still_block_without_cleanup() {
    for artifact in [
        "mno.sqlite-wal",
        "mno.sqlite-shm",
        "mno.sqlite-journal",
        "pending-restore.json",
    ] {
        let (_parent, root) = created();
        fs::write(root.join(artifact), b"preserved evidence").unwrap();
        fs::write(root.join("backup-sentinel"), b"backup").unwrap();
        let before = bytes(&root);
        let state = DatabaseState::default();
        assert!(initialize_legacy(&state, &root).is_err());
        assert!(state.operation(None).is_err());
        assert!(state.maintenance().is_err());
        assert_eq!(bytes(&root), before);
    }
}
#[test]
fn write_and_sync_failures_never_create_a_ready_or_replacement_journal() {
    use established::windows::{Fault, with_fault};
    for point in [Fault::MarkerWrite, Fault::FileFlush, Fault::DirectoryFlush] {
        let parent = TempDir::new().unwrap();
        let root = parent.path().join("app");
        let state = DatabaseState::default();
        assert!(with_fault(point, || initialize_legacy(&state, &root)).is_err());
        assert!(state.operation(None).is_err());
        assert!(!root.join("mno.sqlite").exists());
        let before = bytes(&root);
        let next = DatabaseState::default();
        assert!(initialize_legacy(&next, &root).is_err());
        assert_eq!(bytes(&root), before);
    }
}
#[test]
fn marker_publication_is_no_clobber_and_errors_preserve_published_evidence() {
    for after in [false, true] {
        let parent = TempDir::new().unwrap();
        let root = parent.path().join("app");
        let lease = DirectoryLease::acquire(&root).unwrap();
        assert!(
            established::windows::publish_with(&lease.root, &lease.boundary, |at| {
                if at == established::Point::BeforePublish && !after {
                    fs::write(root.join(established::NAME), b"foreign marker")?;
                }
                if at == established::Point::AfterPublish && after {
                    return Err(io::Error::from(io::ErrorKind::StorageFull));
                }
                Ok(())
            })
            .is_err()
        );
        let marker = fs::read(root.join(established::NAME)).unwrap();
        if after {
            assert!(established::read(&root).unwrap());
        } else {
            assert_eq!(marker, b"foreign marker");
        }
        drop(lease);
        let state = DatabaseState::default();
        assert!(initialize_legacy(&state, &root).is_err());
        assert!(!root.join("mno.sqlite").exists());
        assert_eq!(fs::read(root.join(established::NAME)).unwrap(), marker);
    }
}
#[test]
fn marker_sharing_denial_is_reported_without_changing_existing_journal() {
    let (_parent, root) = created();
    let _reader = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(root.join(established::NAME))
        .unwrap();
    let before = bytes(&root);
    let state = DatabaseState::default();
    let error = initialize_legacy(&state, &root).unwrap_err();
    assert!(error.contains("database_startup_io"), "{error}");
    assert!(state.operation(None).is_err());
    assert_eq!(bytes(&root), before);
}
#[test]
fn reparse_roots_and_nonlocal_paths_are_rejected_before_journal_creation() {
    let parent = TempDir::new().unwrap();
    let target = parent.path().join("target");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("preserve"), b"not touched").unwrap();
    let link = parent.path().join("junction");
    let output = Command::new("cmd.exe")
        .args(["/D", "/C", "mklink", "/J"])
        .arg(&link)
        .arg(&target)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(initialize_legacy(&DatabaseState::default(), &link).is_err());
    assert_eq!(fs::read_dir(&target).unwrap().count(), 1);
    assert_eq!(fs::read(target.join("preserve")).unwrap(), b"not touched");
    fs::remove_dir(link).unwrap();
    assert_eq!(
        established::windows::Boundary::capture(Path::new(r"\\unsupported-server\share\app"))
            .err()
            .unwrap()
            .kind(),
        io::ErrorKind::Unsupported
    );
}
#[test]
fn interruption_child() {
    let Some(root) = std::env::var_os("MNO_C5C_ROOT") else {
        return;
    };
    let root = PathBuf::from(root);
    let stage = std::env::var("MNO_C5C_STOP").unwrap();
    let lease = DirectoryLease::acquire(&root).unwrap();
    established::windows::publish_with(&lease.root, &lease.boundary, |point| {
        if (stage == "before-marker" && point == established::Point::BeforePublish)
            || (stage == "after-marker" && point == established::Point::AfterPublish)
        {
            std::process::exit(86);
        }
        Ok(())
    })
    .unwrap();
    let path = root.join("mno.sqlite");
    if stage == "partial" {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .unwrap();
        f.write_all(b"partial DB").unwrap();
        std::process::exit(86);
    }
    database::create_current_database(&path).unwrap();
    if stage == "created" {
        std::process::exit(86);
    }
    panic!("unknown stage");
}
#[test]
fn interrupted_initialization_blocks_ambiguity_and_can_validate_a_complete_database() {
    for stage in ["before-marker", "after-marker", "partial", "created"] {
        let parent = TempDir::new().unwrap();
        let root = parent.path().join("app");
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "startup::windows_tests::interruption_child",
                "--nocapture",
            ])
            .env("MNO_C5C_ROOT", &root)
            .env("MNO_C5C_STOP", stage)
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(15);
        let status = loop {
            if let Some(s) = child.try_wait().unwrap() {
                break s;
            }
            if Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("child timed out");
            }
            std::thread::yield_now();
        };
        assert_eq!(status.code(), Some(86));
        let before = bytes(&root);
        for _ in 0..2 {
            let state = DatabaseState::default();
            let result = initialize_legacy(&state, &root);
            if stage == "created" {
                let path = result.unwrap();
                database::initialize_database(&path).unwrap();
            } else {
                assert!(result.is_err());
                assert!(state.operation(None).is_err());
            }
        }
        assert_eq!(bytes(&root), before);
    }
}

#[test]
fn final_database_flush_sharing_failure_does_not_return_ready() {
    let parent = TempDir::new().unwrap();
    let root = parent.path().join("app");
    let mut held = None;
    let result = initialize_with(
        &root,
        |p| fs::symlink_metadata(p),
        |path, new| {
            assert!(new);
            database::create_current_database(path)?;
            held = Some(
                OpenOptions::new()
                    .read(true)
                    .share_mode(1)
                    .open(path)
                    .unwrap(),
            );
            Ok(())
        },
    );
    assert!(result.is_err());
    let before = bytes(&root);
    drop(held);
    let state = DatabaseState::default();
    let path = initialize_legacy(&state, &root).unwrap();
    database::initialize_database(&path).unwrap();
    assert_eq!(bytes(&root), before);
}

#[test]
fn independently_reopened_invalid_new_content_is_not_admitted() {
    let parent = TempDir::new().unwrap();
    let root = parent.path().join("app");
    let result = initialize_with(
        &root,
        |p| fs::symlink_metadata(p),
        |path, new| {
            assert!(new);
            database::create_current_database(path)?;
            let db = rusqlite::Connection::open(path).unwrap();
            db.execute("INSERT INTO journal_entries VALUES ('entry','2026-11-04','bad','invalid JSON',2,'created','updated')", []).unwrap();
            db.close().unwrap();
            Ok(())
        },
    );
    assert!(result.is_err());
    let before = bytes(&root);
    let state = DatabaseState::default();
    assert!(initialize_legacy(&state, &root).is_err());
    assert!(state.operation(None).is_err());
    assert_eq!(bytes(&root), before);
}

#[test]
fn unsafe_managed_layout_never_falls_back_to_legacy() {
    use super::generation_selection::{Phase, Record};
    for case in [
        "pending",
        "admitted",
        "wrong_schema",
        "missing",
        "corrupt",
        "version",
        "conflict",
        "interrupted",
        "sidecar",
        "hardlink",
        "missing_database",
        "junction",
    ] {
        let (temp, root) = created();
        let legacy = root.join("mno.sqlite");
        let original = fs::read(&legacy).unwrap();
        let generation = uuid::Uuid::new_v4();
        let generations = root.join("generations");
        fs::create_dir(&generations).unwrap();
        let selected = generations.join(generation.to_string());
        if case == "junction" {
            let target = temp.path().join("external");
            fs::create_dir(&target).unwrap();
            fs::write(target.join("journal.sqlite"), b"external sentinel").unwrap();
            assert!(
                Command::new("cmd")
                    .args(["/D", "/C", "mklink", "/J"])
                    .arg(&selected)
                    .arg(&target)
                    .output()
                    .unwrap()
                    .status
                    .success()
            );
        } else {
            fs::create_dir(&selected).unwrap();
        }
        let candidate = selected.join("journal.sqlite");
        match case {
            "hardlink" => fs::hard_link(&legacy, &candidate).unwrap(),
            "missing_database" | "junction" => (),
            "wrong_schema" => {
                database::create_current_database(&candidate).unwrap();
                let db = database::open_existing(&candidate).unwrap();
                db.pragma_update(None, "user_version", 3).unwrap();
                db.close().unwrap();
            }
            _ => fs::write(&candidate, b"opaque fixture: SQLite must never open this").unwrap(),
        }
        let record = Record::new(
            generation,
            if case == "admitted" {
                Phase::Admitted
            } else {
                Phase::Pending
            },
            if case == "wrong_schema" {
                use sha2::{Digest, Sha256};
                format!("{:x}", Sha256::digest(fs::read(&candidate).unwrap()))
            } else {
                "a".repeat(64)
            },
        );
        let mut bytes = record.encode().unwrap();
        match case {
            "corrupt" => bytes.truncate(4),
            "version" => {
                bytes = String::from_utf8(bytes)
                    .unwrap()
                    .replace("\"version\":1", "\"version\":2")
                    .into_bytes()
            }
            _ => (),
        }
        let head = root.join("generation-selection.json");
        if case != "missing" {
            fs::write(&head, &bytes).unwrap();
        }
        if case == "interrupted" {
            fs::write(root.join(".generation-selection-in-progress"), b"intent").unwrap();
        }
        if case == "conflict" {
            fs::write(root.join("pending-restore.json"), b"legacy evidence").unwrap();
        }
        let sidecar = selected.join("journal.sqlite-wal");
        if case == "sidecar" {
            fs::write(&sidecar, b"preserve WAL").unwrap();
        }
        let before_candidate = fs::read(&candidate).ok();
        let state = DatabaseState::default();
        let error = initialize_legacy(&state, &root).unwrap_err();
        let expected = match case {
            "pending" => "database_managed_verification_failed",
            "admitted" | "wrong_schema" => "database_managed_verification_failed",
            "interrupted" => "database_managed_publication_incomplete",
            _ => "database_managed_layout_invalid",
        };
        assert_eq!(error, expected, "{case}");
        assert!(state.ready_database_path().is_err());
        assert!(state.operation(None).is_err());
        assert_eq!(fs::read(&legacy).unwrap(), original);
        assert_eq!(fs::read(&candidate).ok(), before_candidate);
        if case != "missing" {
            assert_eq!(fs::read(head).unwrap(), bytes);
        }
        if case == "sidecar" {
            assert_eq!(fs::read(sidecar).unwrap(), b"preserve WAL");
        }
    }
}

#[test]
fn legacy_ready_uses_one_path_and_rejects_hardlinked_database() {
    let (_temp, root) = created();
    let state = DatabaseState::default();
    let path = initialize_legacy(&state, &root).unwrap();
    assert_eq!(path, root.canonicalize().unwrap().join("mno.sqlite"));
    assert_eq!(state.ready_database_path().unwrap(), path);
    assert!(fs::rename(&path, root.join("substitute.sqlite")).is_err());
    let original = fs::read(&path).unwrap();
    drop(state);
    let alias = root.join("alias.sqlite");
    fs::hard_link(&path, &alias).unwrap();
    let blocked = DatabaseState::default();
    assert!(initialize_legacy(&blocked, &root).is_err());
    assert!(blocked.ready_database_path().is_err());
    assert_eq!(fs::read(path).unwrap(), original);
    assert_eq!(fs::read(alias).unwrap(), original);
}

#[test]
fn admitted_generation_supplies_startup_location_and_reopens_after_edits() {
    managed_lifecycle(super::generation_selection::Phase::Admitted);
}

#[test]
fn pending_generation_acknowledges_before_ready_and_reopens_after_edits() {
    managed_lifecycle(super::generation_selection::Phase::Pending);
}

fn managed_lifecycle(initial_phase: super::generation_selection::Phase) {
    use super::generation_selection::{Phase, Record};
    let (_temp, root) = created();
    let legacy = root.join("mno.sqlite");
    let legacy_before = fs::read(&legacy).unwrap();
    let legacy_sidecar = root.join("mno.sqlite-wal");
    fs::write(&legacy_sidecar, b"previous journal evidence").unwrap();

    let generation = uuid::Uuid::new_v4();
    let directory = root.join("generations").join(generation.to_string());
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join("journal.sqlite");
    database::create_current_database(&path).unwrap();
    let db = database::open_existing(&path).unwrap();
    db.execute(
        "INSERT INTO journal_entries VALUES ('entry','2026-10-25','Before',?1,2,'created','updated')",
        [r#"{"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"Synthetic entry"}]}]}"#],
    ).unwrap();
    db.close().unwrap();
    let original = fs::read(&path).unwrap();
    use sha2::{Digest, Sha256};
    let digest = format!("{:x}", Sha256::digest(&original));
    let selection = Record::new(generation, initial_phase, digest.clone())
        .encode()
        .unwrap();
    let head = root.join("generation-selection.json");
    fs::write(&head, &selection).unwrap();

    let writer = OpenOptions::new().write(true).open(&path).unwrap();
    let blocked = DatabaseState::default();
    assert_eq!(
        install_legacy(&blocked, &root, |_| {
            panic!("blocked startup must not install DataLocation")
        }),
        Ok(true)
    );
    assert!(blocked.ready_database_path().is_err());
    drop(writer);
    // Blocked managed startup owns the lease until that process exits.
    assert!(DirectoryLease::acquire(&root).is_err());
    drop(blocked);

    for (expected, edit) in [("Before", true), ("After", false)] {
        let state = DatabaseState::default();
        let mut location = None;
        assert!(
            install_legacy(&state, &root, |value| {
                location = Some(value);
                true
            })
            .unwrap()
        );
        let resolved = path.canonicalize().unwrap();
        let location = location.unwrap();
        assert_eq!(state.ready_database_path().unwrap(), resolved);
        assert_eq!(location.path(), resolved);
        assert_eq!(
            Record::decode(&fs::read(&head).unwrap()).unwrap().phase,
            Phase::Admitted
        );
        assert!(!root.join(".generation-selection-in-progress").exists());
        assert!(initialize_legacy(&DatabaseState::default(), &root).is_err());
        assert!(fs::rename(&directory, directory.with_extension("moved")).is_err());
        assert!(fs::rename(&path, path.with_extension("moved")).is_err());

        let _operation = state.operation(None).unwrap();
        let db = database::open_existing(location.path()).unwrap();
        let title: String = db
            .query_row("SELECT title FROM journal_entries", [], |row| row.get(0))
            .unwrap();
        assert_eq!(title, expected);
        if edit {
            db.execute("UPDATE journal_entries SET title='After'", [])
                .unwrap();
        }
        db.close().unwrap();
    }

    assert_ne!(fs::read(path).unwrap(), original);
    assert_eq!(
        fs::read(head).unwrap(),
        Record::new(generation, Phase::Admitted, digest)
            .encode()
            .unwrap()
    );
    assert_eq!(fs::read(legacy).unwrap(), legacy_before);
    assert_eq!(
        fs::read(legacy_sidecar).unwrap(),
        b"previous journal evidence"
    );
}

#[test]
fn pending_admission_interruption_matrix_preserves_evidence_and_gates_ready() {
    use super::established::windows::managed_layout::{
        AdmissionPoint as Point, with_admission_fault,
    };
    use super::generation_selection::{Phase, Record};
    use sha2::{Digest, Sha256};

    for point in [
        Point::BeforeVerification,
        Point::Digest,
        Point::SqliteVerification,
        Point::BeforePublication,
        Point::Replaced,
        Point::BeforeAcknowledgement,
        Point::Acknowledged,
        Point::WritableOpen,
    ] {
        let (_temp, root) = created();
        let previous = root.join("mno.sqlite");
        let previous_bytes = fs::read(&previous).unwrap();
        let backup = root.join("backup.mno-backup");
        fs::write(&backup, b"backup sentinel").unwrap();
        let generation = uuid::Uuid::new_v4();
        let selected = root.join("generations").join(generation.to_string());
        fs::create_dir_all(&selected).unwrap();
        let path = selected.join("journal.sqlite");
        database::create_current_database(&path).unwrap();
        let candidate = fs::read(&path).unwrap();
        let record = Record::new(
            generation,
            Phase::Pending,
            format!("{:x}", Sha256::digest(&candidate)),
        );
        let head = root.join("generation-selection.json");
        fs::write(&head, record.encode().unwrap()).unwrap();

        let state = DatabaseState::default();
        with_admission_fault(point, || {
            assert_eq!(
                install_legacy(&state, &root, |_| {
                    panic!("interrupted admission must not install DataLocation")
                }),
                Ok(true),
                "{point:?}"
            );
        });
        assert!(state.operation(None).is_err());
        drop(state);
        let interrupted = matches!(point, Point::Replaced | Point::BeforeAcknowledgement);
        assert_eq!(
            root.join(".generation-selection-in-progress").is_file(),
            interrupted
        );
        let current = Record::decode(&fs::read(&head).unwrap()).unwrap();
        let admitted = interrupted || matches!(point, Point::Acknowledged | Point::WritableOpen);
        assert_eq!(
            current.phase,
            if admitted {
                Phase::Admitted
            } else {
                Phase::Pending
            }
        );
        assert_eq!(current.generation, record.generation);
        assert_eq!(current.candidate_sha256, record.candidate_sha256);
        let retry = DatabaseState::default();
        if interrupted {
            assert_eq!(
                initialize_legacy(&retry, &root).unwrap_err(),
                "database_managed_publication_incomplete"
            );
        } else {
            assert_eq!(
                initialize_legacy(&retry, &root).unwrap(),
                path.canonicalize().unwrap()
            );
        }
        assert_eq!(fs::read(path).unwrap(), candidate);
        assert_eq!(fs::read(previous).unwrap(), previous_bytes);
        assert_eq!(fs::read(backup).unwrap(), b"backup sentinel");
    }
}

fn restore_fixture(parent: &Path) -> PathBuf {
    let source = parent.join("source.sqlite");
    database::create_current_database(&source).unwrap();
    let archive = parent.join("restore.mno-backup");
    let connection = rusqlite::Connection::open(&source).unwrap();
    connection.execute(
        "INSERT INTO journal_entries VALUES ('restore-a','2026-10-01','Restored journal',?1,1,'created','updated')",
        [r#"{"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"Synthetic entry"}]}]}"#],
    ).unwrap();
    crate::backup::create_backup(&connection, &archive, crate::backup::BackupKind::Manual).unwrap();
    connection.close().unwrap();
    archive
}

#[test]
fn explicit_restore_publishes_pending_and_restarts_from_legacy_then_admitted() {
    let (parent, root) = created();
    let backup = restore_fixture(parent.path());
    let backup_bytes = fs::read(&backup).unwrap();
    let legacy = root.join("mno.sqlite");
    let legacy_bytes = fs::read(&legacy).unwrap();
    let mut previous = legacy.clone();
    for _ in 0..2 {
        let state = DatabaseState::default();
        let opened = initialize_legacy(&state, &root).unwrap();
        // Startup canonicalizes the root, while the fixture may use a DOS short path.
        let previous_identity = identity(&File::open(&previous).unwrap()).unwrap();
        assert_eq!(
            identity(&File::open(opened).unwrap()).unwrap(),
            previous_identity
        );
        let before = fs::read(&previous).unwrap();
        let (candidate, _) = crate::backup::restore::prepare_windows_backup(&backup, None).unwrap();
        let maintenance = state.maintenance().unwrap();
        maintenance.publish_windows_restore(&candidate).unwrap();
        drop(maintenance);
        assert_eq!(state.windows_restore_outcome(), Some(true));
        assert!(state.operation(None).is_err());
        assert!(DirectoryLease::acquire(&root).is_err());
        let head = fs::read(root.join("generation-selection.json")).unwrap();
        assert_eq!(
            generation_selection::Record::decode(&head).unwrap().phase,
            generation_selection::Phase::Pending
        );
        drop(state);
        let restarted = DatabaseState::default();
        let selected = initialize_legacy(&restarted, &root).unwrap();
        assert_ne!(
            identity(&File::open(&selected).unwrap()).unwrap(),
            previous_identity
        );
        assert!(selected.starts_with(root.canonicalize().unwrap().join("generations")));
        let db = crate::database::open_existing(&selected).unwrap();
        let title: String = db
            .query_row("SELECT title FROM journal_entries", [], |r| r.get(0))
            .unwrap();
        assert_eq!(title, "Restored journal");
        db.close().unwrap();
        assert!(restarted.operation(None).is_ok());
        assert_eq!(fs::read(&previous).unwrap(), before);
        assert_eq!(fs::read(&legacy).unwrap(), legacy_bytes);
        assert_eq!(fs::read(&backup).unwrap(), backup_bytes);
        previous = selected;
    }
}

#[test]
fn explicit_restore_interruption_preserves_legacy_and_backup_and_fails_closed() {
    use established::windows::managed_layout::{RestorePoint, with_restore_fault};
    for point in [
        RestorePoint::Namespace,
        RestorePoint::Copied,
        RestorePoint::Verified,
        RestorePoint::Replaced,
        RestorePoint::Acknowledged,
    ] {
        let (parent, root) = created();
        let backup = restore_fixture(parent.path());
        let backup_bytes = fs::read(&backup).unwrap();
        let state = DatabaseState::default();
        let legacy = initialize_legacy(&state, &root).unwrap();
        let legacy_bytes = fs::read(&legacy).unwrap();
        let (candidate, _) = crate::backup::restore::prepare_windows_backup(&backup, None).unwrap();
        let maintenance = state.maintenance().unwrap();
        assert!(
            with_restore_fault(point, || maintenance.publish_windows_restore(&candidate)).is_err()
        );
        drop(maintenance);
        assert_eq!(state.windows_restore_outcome(), Some(false));
        assert!(state.operation(None).is_err());
        drop(state);
        let restarted = DatabaseState::default();
        if point == RestorePoint::Acknowledged {
            assert_ne!(initialize_legacy(&restarted, &root).unwrap(), legacy);
        } else {
            assert!(initialize_legacy(&restarted, &root).is_err(), "{point:?}");
            assert!(restarted.operation(None).is_err());
        }
        assert_eq!(fs::read(&legacy).unwrap(), legacy_bytes);
        assert_eq!(fs::read(&backup).unwrap(), backup_bytes);
    }
}

#[test]
fn c11_schema13_interrupted_restore_handoff_preserves_the_selected_journal() {
    use established::windows::managed_layout::{
        AdmissionPoint, RestorePoint, with_admission_fault, with_restore_fault,
    };
    use generation_selection::{Phase, Record};

    for (point, recovery) in [
        (RestorePoint::Namespace, false),
        (RestorePoint::Copied, false),
        (RestorePoint::Replaced, true),
        (RestorePoint::Acknowledged, false),
    ] {
        let parent = TempDir::new().unwrap();
        let root = parent.path().join("app");
        let state = DatabaseState::default();
        let previous = state.initialize_startup(&root).unwrap();
        let previous_bytes = fs::read(&previous).unwrap();
        let legacy = root.join("mno.sqlite");
        let legacy_bytes = fs::read(&legacy).unwrap();
        let archive = restore_fixture(parent.path());
        let archive_bytes = fs::read(&archive).unwrap();
        let (candidate, _) =
            crate::backup::restore::prepare_windows_backup(&archive, None).unwrap();
        state
            .maintenance()
            .unwrap()
            .publish_windows_restore(&candidate)
            .unwrap();
        drop(state);

        let head = root.join("generation-selection.json");
        let pending = Record::decode(&fs::read(&head).unwrap()).unwrap();
        assert_eq!(pending.phase, Phase::Pending);
        let restored = root
            .join("generations")
            .join(&pending.generation)
            .join("journal.sqlite");
        let restored_bytes = fs::read(&restored).unwrap();
        let state = DatabaseState::default();
        assert!(
            with_admission_fault(AdmissionPoint::Acknowledged, || state
                .initialize_startup(&root))
            .is_err()
        );
        assert!(state.operation(None).is_err());
        let admitted = Record::decode(&fs::read(&head).unwrap()).unwrap();
        assert_eq!(
            (admitted.phase, admitted.generation),
            (Phase::Admitted, pending.generation)
        );
        drop(state);

        let state = DatabaseState::default();
        assert!(
            with_restore_fault(point, || state.initialize_startup(&root)).is_err(),
            "{point:?}"
        );
        assert!(state.operation(None).is_err());
        drop(state);
        let copies = restored
            .parent()
            .unwrap()
            .join("backups/bird-schema-upgrade");
        let mut attempts = fs::read_dir(&copies).unwrap();
        let retained = attempts
            .next()
            .unwrap()
            .unwrap()
            .path()
            .join("schema4.sqlite");
        assert!(attempts.next().is_none());
        assert_eq!(fs::read(&retained).unwrap(), restored_bytes);

        let restarted = DatabaseState::default();
        if recovery {
            assert!(restarted.initialize_startup(&root).is_err(), "{point:?}");
            assert!(restarted.windows_recovery_available());
            assert!(restarted.operation(None).is_err());
        } else {
            let active = restarted.initialize_startup(&root).unwrap();
            assert_ne!(active, previous);
            database::initialize_database(&active).unwrap();
            let db = database::open_existing(&active).unwrap();
            assert_eq!(
                db.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
                    .unwrap(),
                13
            );
            let entries: Vec<(String, String)> = db
                .prepare("SELECT id, title FROM journal_entries")
                .unwrap()
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            assert_eq!(entries, [("restore-a".into(), "Restored journal".into())]);
            db.close().unwrap();
        }
        assert_eq!(fs::read(restored).unwrap(), restored_bytes);
        assert_eq!(fs::read(retained).unwrap(), restored_bytes);
        assert_eq!(fs::read(previous).unwrap(), previous_bytes);
        assert_eq!(fs::read(legacy).unwrap(), legacy_bytes);
        assert_eq!(fs::read(archive).unwrap(), archive_bytes);
    }
}

#[test]
fn c11_schema13_namespace_without_selection_blocks_the_legacy_root() {
    use established::windows::managed_layout::{RestorePoint, with_restore_fault};

    let (legacy_parent, root) = created();
    let source = root.join("mno.sqlite");
    let fixture_archive = restore_fixture(legacy_parent.path());
    fs::copy(legacy_parent.path().join("source.sqlite"), &source).unwrap();
    let original = fs::read(&source).unwrap();
    let archive_bytes = fs::read(&fixture_archive).unwrap();
    let state = DatabaseState::default();
    assert!(
        with_restore_fault(RestorePoint::Namespace, || state.initialize_startup(&root)).is_err()
    );
    assert!(state.operation(None).is_err());
    drop(state);
    assert!(!root.join("generation-selection.json").exists());
    assert_eq!(fs::read_dir(root.join("generations")).unwrap().count(), 0);

    let restarted = DatabaseState::default();
    assert!(restarted.initialize_startup(&root).is_err());
    assert!(restarted.windows_recovery_available());
    assert!(restarted.operation(None).is_err());
    assert_eq!(fs::read(&source).unwrap(), original);
    let copies = root.join("backups/bird-schema-upgrade");
    let mut attempts = fs::read_dir(copies).unwrap();
    let retained = attempts
        .next()
        .unwrap()
        .unwrap()
        .path()
        .join("schema4.sqlite");
    assert!(attempts.next().is_none());
    assert_eq!(fs::read(retained).unwrap(), original);
    assert_eq!(fs::read(fixture_archive).unwrap(), archive_bytes);
}

#[test]
fn confirmed_recovery_supersedes_managed_failures_and_keeps_original_evidence() {
    use generation_selection::{Phase, Record};

    for case in [
        "missing",
        "malformed",
        "pending-missing",
        "pending",
        "admitted",
        "interrupted",
    ] {
        let (parent, root) = created();
        let backup = restore_fixture(parent.path());
        let backup_bytes = fs::read(&backup).unwrap();
        let (_, digest) = crate::backup::restore::prepare_windows_backup(&backup, None).unwrap();
        let legacy = root.join("mno.sqlite");
        fs::write(&legacy, b"damaged legacy").unwrap();
        let old = uuid::Uuid::new_v4();
        let generations = root.join("generations");
        let old_dir = generations.join(old.to_string());
        fs::create_dir_all(&old_dir).unwrap();
        let old_db = old_dir.join("journal.sqlite");
        let mut evidence = Vec::new();
        match case {
            "malformed" => evidence.push(("generation-selection.json", b"broken json".to_vec())),
            "pending-missing" | "pending" | "admitted" => {
                let phase = if case != "admitted" {
                    Phase::Pending
                } else {
                    Phase::Admitted
                };
                evidence.push((
                    "generation-selection.json",
                    Record::new(old, phase, "0".repeat(64)).encode().unwrap(),
                ));
                if case != "pending-missing" {
                    fs::write(&old_db, b"damaged selected database").unwrap();
                }
            }
            "interrupted" => {
                evidence.push(("generation-selection.json", b"old head".to_vec()));
                evidence.push((
                    ".generation-selection-staged",
                    b"interrupted bytes".to_vec(),
                ));
                evidence.push((".generation-selection-in-progress", b"old intent".to_vec()));
            }
            _ => {}
        }
        for (name, bytes) in &evidence {
            fs::write(root.join(name), bytes).unwrap();
        }

        let blocked = DatabaseState::default();
        assert!(initialize_legacy(&blocked, &root).is_err(), "{case}");
        assert!(DirectoryLease::acquire(&root).is_err());
        assert!(blocked.confirm_windows_recovery(&backup, None).is_err());
        assert!(
            blocked
                .confirm_windows_recovery(&backup, Some("changed"))
                .is_err()
        );
        for (name, bytes) in &evidence {
            assert_eq!(&fs::read(root.join(name)).unwrap(), bytes);
        }
        assert_eq!(fs::read_dir(&generations).unwrap().count(), 1);

        blocked
            .confirm_windows_recovery(&backup, Some(&digest))
            .unwrap();
        assert!(blocked.operation(None).is_err());
        assert!(
            blocked
                .confirm_windows_recovery(&backup, Some(&digest))
                .is_err()
        );
        let pending =
            Record::decode(&fs::read(root.join("generation-selection.json")).unwrap()).unwrap();
        assert_eq!(pending.phase, Phase::Pending);
        let saved = generations.join(format!("recovery-evidence-{}", pending.generation));
        for (name, bytes) in &evidence {
            assert_eq!(&fs::read(saved.join(name)).unwrap(), bytes);
        }
        drop(blocked);

        let restarted = DatabaseState::default();
        let path = initialize_legacy(&restarted, &root).unwrap();
        let connection = database::open_existing(&path).unwrap();
        assert_eq!(
            connection
                .execute(
                    "UPDATE journal_entries SET title = 'Recovered' WHERE id = 'restore-a'",
                    []
                )
                .unwrap(),
            1
        );
        connection.close().unwrap();
        drop(restarted);
        let reopened = DatabaseState::default();
        assert_eq!(initialize_legacy(&reopened, &root).unwrap(), path);
        let connection = database::open_existing(&path).unwrap();
        let title: String = connection
            .query_row(
                "SELECT title FROM journal_entries WHERE id = 'restore-a'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(title, "Recovered");
        connection.close().unwrap();
        assert_eq!(fs::read(&legacy).unwrap(), b"damaged legacy");
        if matches!(case, "pending" | "admitted") {
            assert_eq!(fs::read(old_db).unwrap(), b"damaged selected database");
        }
        assert_eq!(fs::read(&backup).unwrap(), backup_bytes);
    }
}

#[test]
fn interrupted_recovery_remains_blocked_and_allows_explicit_retry() {
    use established::windows::managed_layout::{
        AdmissionPoint, RestorePoint, with_admission_fault, with_restore_fault,
    };
    for point in [
        RestorePoint::Verified,
        RestorePoint::Evidence,
        RestorePoint::Replaced,
        RestorePoint::BeforeAcknowledgement,
    ] {
        let (parent, root) = created();
        let backup = restore_fixture(parent.path());
        let (_, digest) = crate::backup::restore::prepare_windows_backup(&backup, None).unwrap();
        fs::create_dir(root.join("generations")).unwrap();
        fs::write(root.join("generation-selection.json"), b"damaged head").unwrap();
        let state = DatabaseState::default();
        assert!(initialize_legacy(&state, &root).is_err());
        assert!(
            with_restore_fault(point, || state
                .confirm_windows_recovery(&backup, Some(&digest)))
            .is_err()
        );
        assert!(state.operation(None).is_err());
        assert!(root.join(".generation-selection-in-progress").exists());
        drop(state);
        let retry = DatabaseState::default();
        assert!(initialize_legacy(&retry, &root).is_err());
        retry
            .confirm_windows_recovery(&backup, Some(&digest))
            .unwrap();
        drop(retry);
        let failed_admission = DatabaseState::default();
        assert!(
            with_admission_fault(AdmissionPoint::BeforeVerification, || initialize_legacy(
                &failed_admission,
                &root
            ))
            .is_err()
        );
        assert!(failed_admission.operation(None).is_err());
        drop(failed_admission);
        assert!(initialize_legacy(&DatabaseState::default(), &root).is_ok());
    }
}

#[test]
fn recovery_rejects_shared_or_hardlinked_staging_evidence() {
    let (parent, root) = created();
    let backup = restore_fixture(parent.path());
    let (_, digest) = crate::backup::restore::prepare_windows_backup(&backup, None).unwrap();
    fs::create_dir(root.join("generations")).unwrap();
    let staged = root.join(".generation-selection-staged");
    fs::write(&staged, b"original staging evidence").unwrap();

    let state = DatabaseState::default();
    assert!(initialize_legacy(&state, &root).is_err());
    let competing = File::open(&staged).unwrap();
    assert!(
        state
            .confirm_windows_recovery(&backup, Some(&digest))
            .is_err()
    );
    drop(competing);
    assert!(!root.join("generation-selection.json").exists());

    let alias = root.join("staging-alias");
    fs::hard_link(&staged, &alias).unwrap();
    assert!(
        state
            .confirm_windows_recovery(&backup, Some(&digest))
            .is_err()
    );
    assert!(state.operation(None).is_err());
    assert!(!root.join("generation-selection.json").exists());
    for path in [staged, alias] {
        assert_eq!(fs::read(path).unwrap(), b"original staging evidence");
    }
}

#[test]
fn desktop_startup_routes_missing_selection_to_recovery_without_installing_journal() {
    let (_parent, root) = created();
    let legacy = root.join("mno.sqlite");
    let original = fs::read(&legacy).unwrap();

    let ready = DatabaseState::default();
    let mut installed = None;
    assert_eq!(
        install_legacy(&ready, &root, |location| {
            installed = Some(location);
            true
        }),
        Ok(true)
    );
    assert_eq!(installed.unwrap().path(), legacy.canonicalize().unwrap());
    assert!(!ready.windows_recovery_available());
    drop(ready);

    let generations = root.join("generations");
    fs::create_dir(&generations).unwrap();
    let blocked = DatabaseState::default();
    assert_eq!(
        install_legacy(&blocked, &root, |_| {
            panic!("Recovery must not install DataLocation")
        }),
        Ok(true)
    );
    assert!(blocked.windows_recovery_available());
    assert!(blocked.operation(None).is_err());
    assert!(DirectoryLease::acquire(&root).is_err());
    assert_eq!(fs::read(&legacy).unwrap(), original);
    assert_eq!(fs::read_dir(&generations).unwrap().count(), 0);
    drop(blocked);

    // A file at the managed namespace path cannot support Recovery.
    fs::remove_dir(&generations).unwrap();
    fs::write(&generations, b"unsupported layout").unwrap();
    let unsupported = DatabaseState::default();
    assert_eq!(
        install_legacy(&unsupported, &root, |_| {
            panic!("unsupported startup must not install DataLocation")
        }),
        Err(crate::startup_error::Failure::Unavailable)
    );
    assert!(!unsupported.windows_recovery_available());
    assert!(unsupported.operation(None).is_err());
    assert_eq!(fs::read(&legacy).unwrap(), original);
}
