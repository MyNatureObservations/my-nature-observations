use super::*;

#[test]
fn ordinary_restore_rejects_replaced_valid_archive_before_recovery() {
    use crate::backup::{BackupKind, create_backup, restore_context::activation::journal_proof};
    const CHILD: &str = "MNO_RESTORE_APPROVED_BYTES_TEST";
    let owned_root;
    let root = if let Some(path) = std::env::var_os(CHILD) {
        let path = PathBuf::from(path);
        assert!(
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("mno-approved-restore-")
        );
        assert_eq!(
            std::fs::canonicalize(path.parent().unwrap()).unwrap(),
            std::fs::canonicalize(std::env::temp_dir()).unwrap()
        );
        path
    } else {
        owned_root = tempfile::Builder::new()
            .prefix("mno-approved-restore-")
            .tempdir()
            .unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "restore_app::unix_tests::ordinary_restore_rejects_replaced_valid_archive_before_recovery",
            ])
            .env(CHILD, owned_root.path())
            .env("MNO_ACTIVATION_ROOT", owned_root.path())
            .env("MNO_ACTIVATION_MODE", "")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        return;
    };
    let state = DatabaseState::default();
    let active = state.initialize_startup(&root.join("data")).unwrap();
    let approved_proof = journal_proof(&active).unwrap();
    let db = crate::database::open_existing(&active).unwrap();
    let approved = root.join("approved.mno-backup");
    let other = root.join("other.mno-backup");
    create_backup(&db, &approved, BackupKind::Manual).unwrap();
    db.execute(
        "INSERT INTO journal_entries VALUES('replacement','2026-12-13','Replacement','{\"type\":\"doc\",\"content\":[{\"type\":\"paragraph\"}]}',2,'c','u')",
        [],
    ).unwrap();
    create_backup(&db, &other, BackupKind::Manual).unwrap();
    db.close().unwrap();
    let previous = journal_proof(&active).unwrap();
    assert_ne!(previous, approved_proof);
    let choice = validate_selection(&state, approved.clone()).unwrap();
    let (candidate, _) =
        crate::backup::restore::prepare_unix_snapshot(&approved, Some(&choice.hash)).unwrap();
    std::fs::rename(other, approved).unwrap();
    assert_eq!(activate_selection(&state, choice), Err(Error::Changed));
    assert_eq!(state.ready_database_path().unwrap(), active);
    assert_eq!(journal_proof(&active).unwrap(), previous);
    assert!(!active.parent().unwrap().join("recovery").exists());

    // A replacement after candidate preparation cannot reach the archive reader.
    let maintenance = state.maintenance().unwrap();
    let activated = crate::backup::restore_context::activation::activate_approved(
        &maintenance,
        candidate,
        std::sync::Arc::new(AtomicBool::new(false)),
    )
    .unwrap();
    drop(activated);
    drop(maintenance);
    assert!(state.operation(None).is_err());
    drop(state);
    let reopened = DatabaseState::default();
    let journal = active.parent().unwrap();
    assert!(reopened.initialize_startup(journal).is_err());
    use crate::backup::restore_context::activation::startup;
    startup::run(&reopened, startup::Action::FinishNew).unwrap();
    let ready = reopened.ready_database_path().unwrap();
    assert_eq!(journal_proof(&ready).unwrap(), approved_proof);
    let db = crate::database::open_existing(&ready).unwrap();
    let count: u32 = db
        .query_row("SELECT count(*) FROM journal_entries", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
}
