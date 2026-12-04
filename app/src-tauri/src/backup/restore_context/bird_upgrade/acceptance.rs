use super::*;
use crate::database_state::DatabaseState;

#[test]
fn c11_schema13_upgrades_each_intermediate_schema() {
    use crate::database::{
        bird_captions, bird_comments, bird_photos, bird_requests, bird_schema, bird_visit_identity,
        bird_visit_weather, bird_visits,
    };

    let temp = tempfile::TempDir::new().unwrap();
    let steps = [
        bird_schema::upgrade,
        bird_visits::upgrade,
        bird_visit_identity::upgrade,
        bird_comments::upgrade,
        bird_requests::upgrade,
        bird_photos::upgrade,
        bird_captions::upgrade,
        bird_visit_weather::upgrade,
    ];
    for (count, schema) in (1..=steps.len()).zip(5..=12) {
        let root = temp.path().join(format!("schema-{schema}"));
        fs::create_dir(&root).unwrap();
        let (source, _, _) = fixture::fixture(&root);
        let mut db = crate::database::open_existing(&source).unwrap();
        for migrate in &steps[..count] {
            migrate(&mut db).unwrap();
        }
        db.close().unwrap();
        let proof = verify_for(&source, schema, schema).unwrap();
        let before = fs::read(&source).unwrap();

        let state = DatabaseState::default();
        let active = state.initialize_startup(&root).unwrap();
        assert_eq!(
            verify_for(&active, 13, schema).unwrap(),
            proof,
            "schema {schema}"
        );
        let copies = root.join("backups/bird-schema-upgrade");
        let mut attempts = fs::read_dir(&copies).unwrap();
        let retained = attempts
            .next()
            .unwrap()
            .unwrap()
            .path()
            .join(format!("schema{schema}.sqlite"));
        assert!(attempts.next().is_none());
        assert_eq!(fs::read(&retained).unwrap(), before);
        let published = fs::read(&active).unwrap();
        drop(state);

        let restarted = DatabaseState::default();
        assert_eq!(restarted.initialize_startup(&root).unwrap(), active);
        assert_eq!(fs::read(active).unwrap(), published);
        assert_eq!(fs::read(retained).unwrap(), before);
        assert_eq!(fs::read_dir(copies).unwrap().count(), 1);
    }
}

#[test]
fn c11_schema13_fresh_journal_is_ready_only_at_schema13() {
    let temp = tempfile::TempDir::new().unwrap();
    let state = DatabaseState::default();
    let root = temp.path().join("fresh");
    let active = state.initialize_startup(&root).unwrap();
    verify_for(&active, 13, 13).unwrap();
    drop(state);
    let reopened = DatabaseState::default();
    assert_eq!(reopened.initialize_startup(&root).unwrap(), active);
}

#[test]
fn c11_schema13_startup_preserves_rich_schema4_journal_and_reopens() {
    let temp = tempfile::TempDir::new().unwrap();
    let root = temp.path().join("journal");
    fs::create_dir(&root).unwrap();
    let (source, original, proof) = fixture::fixture(&root);

    let state = DatabaseState::default();
    let active = state.initialize_startup(&root).unwrap();
    assert_eq!(verify_for(&active, 13, 4).unwrap(), proof);
    assert!(DatabaseState::default().initialize_startup(&root).is_err());
    #[cfg(windows)]
    {
        assert_ne!(source, active);
        assert_eq!(fs::read(&source).unwrap(), original);
    }
    #[cfg(not(windows))]
    assert_eq!(source.canonicalize().unwrap(), active);

    let copies = || {
        fs::read_dir(root.join("backups/bird-schema-upgrade"))
            .unwrap()
            .map(|entry| entry.unwrap().path().join("schema4.sqlite"))
            .collect::<Vec<_>>()
    };
    let retained = copies();
    assert_eq!(retained.len(), 1);
    assert_eq!(fs::read(&retained[0]).unwrap(), original);
    let db = crate::database::open_existing(&active).unwrap();
    db.execute(
        "UPDATE journal_entries SET title='Edited' WHERE id='entry'",
        [],
    )
    .unwrap();
    db.close().unwrap();
    drop(state);

    let reopened = DatabaseState::default();
    assert_eq!(reopened.initialize_startup(&root).unwrap(), active);
    let db = crate::database::open_existing(&active).unwrap();
    let title: String = db
        .query_row(
            "SELECT title FROM journal_entries WHERE id='entry'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(title, "Edited");
    db.close().unwrap();
    let mut readonly =
        Connection::open_with_flags(&active, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let backup = crate::backup::create_backup(
        &readonly,
        &temp.path().join("upgraded.mno-backup"),
        crate::backup::BackupKind::Manual,
    )
    .unwrap();
    let export = crate::open_export::export(
        &mut readonly,
        &temp.path().join("upgraded.mno-export"),
        &AtomicBool::new(false),
    )
    .unwrap();
    readonly.close().unwrap();
    assert_eq!(
        (backup.format_version, backup.database_schema_version),
        (14, 13)
    );
    assert_eq!(
        (export.format_version, export.database_schema_version),
        (14, 13)
    );
    assert_eq!(copies(), retained);
    assert_eq!(fs::read(&retained[0]).unwrap(), original);
}

#[cfg(windows)]
#[test]
fn c11_schema13_windows_restore_accepts_both_formats() {
    let temp = tempfile::TempDir::new().unwrap();
    let source_root = temp.path().join("source");
    fs::create_dir(&source_root).unwrap();
    let (source, original, proof) = fixture::fixture(&source_root);
    let old = temp.path().join("schema4.mno-backup");
    let new = temp.path().join("schema13.mno-backup");
    let db = crate::database::open_existing(&source).unwrap();
    crate::backup::create_backup(&db, &old, crate::backup::BackupKind::Manual).unwrap();
    db.close().unwrap();
    let source_state = DatabaseState::default();
    let migrated = source_state.initialize_startup(&source_root).unwrap();
    let db = crate::database::open_existing(&migrated).unwrap();
    crate::backup::create_backup(&db, &new, crate::backup::BackupKind::Manual).unwrap();
    db.close().unwrap();
    drop(source_state);

    let root = temp.path().join("restore-target");
    for (archive, format, schema) in [(&old, 5, 4), (&new, 14, 13)] {
        let state = DatabaseState::default();
        let previous = state.initialize_startup(&root).unwrap();
        verify_for(&previous, 13, 13).unwrap();
        let before = fs::read(&previous).unwrap();
        let (candidate, _) = crate::backup::restore::prepare_windows_backup(archive, None).unwrap();
        state
            .maintenance()
            .unwrap()
            .publish_windows_restore(&candidate)
            .unwrap();
        assert!(state.operation(None).is_err());
        drop(state);

        let reopened = DatabaseState::default();
        let active = reopened.initialize_startup(&root).unwrap();
        assert_ne!(active, previous);
        assert_eq!(fs::read(previous).unwrap(), before);
        assert_eq!(verify_for(&active, 13, 4).unwrap(), proof);
        if (format, schema) == (5, 4) {
            let generations = active.parent().unwrap().parent().unwrap();
            let retained_generation = fs::read_dir(generations)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .find(|generation| generation.join("backups/bird-schema-upgrade").is_dir())
                .unwrap();
            let backup_dir = retained_generation.join("backups/bird-schema-upgrade");
            let mut backups = fs::read_dir(backup_dir).unwrap();
            let backup = backups
                .next()
                .unwrap()
                .unwrap()
                .path()
                .join("schema4.sqlite");
            assert!(backups.next().is_none());
            let retained_database = retained_generation.join(active.file_name().unwrap());
            assert_eq!(verify_for(&retained_database, 4, 4).unwrap(), proof);
            assert_eq!(
                fs::read(backup).unwrap(),
                fs::read(retained_database).unwrap()
            );
        }
    }
    assert_eq!(fs::read(source).unwrap(), original);
}

#[test]
fn c11_schema13_process_interruption_preserves_source_before_and_after_publication() {
    use std::process::Command;
    const ROOT_VAR: &str = "MNO_C11_TEST_TEMP";
    const TOKEN_VAR: &str = "MNO_C11_TEST_TOKEN";
    if let Some(raw) = std::env::var_os(ROOT_VAR) {
        let parent = PathBuf::from(raw).canonicalize().unwrap();
        let system_temp = std::env::temp_dir().canonicalize().unwrap();
        assert_eq!(parent.parent(), Some(system_temp.as_path()));
        assert!(
            parent
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("mno-c11-crash-")
        );
        assert_eq!(
            fs::read_to_string(parent.join("synthetic-token")).unwrap(),
            std::env::var(TOKEN_VAR).unwrap()
        );
        DatabaseState::default()
            .initialize_startup(&parent.join("journal"))
            .unwrap();
        panic!("expected injected process interruption");
    }

    for (boundary, established) in [
        ("before-publish", true),
        ("after-publish", true),
        ("before-publish", false),
    ] {
        let temp = tempfile::Builder::new()
            .prefix("mno-c11-crash-")
            .tempdir()
            .unwrap();
        let root = temp.path().join("journal");
        let fixture = established.then(|| {
            fs::create_dir(&root).unwrap();
            fixture::fixture(&root)
        });
        let token = uuid::Uuid::new_v4().to_string();
        fs::write(temp.path().join("synthetic-token"), &token).unwrap();
        let test = concat!(
            module_path!(),
            "::c11_schema13_process_interruption_preserves_source_before_and_after_publication",
        )
        .split_once("::")
        .unwrap()
        .1;
        let result = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test, "--nocapture"])
            .env(ROOT_VAR, temp.path())
            .env(TOKEN_VAR, token)
            .env("MNO_BIRD_UPGRADE_CRASH", boundary)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(77), "{result:?}");
        if let Some((source, original, _)) = &fixture
            && boundary == "before-publish"
        {
            assert_eq!(&fs::read(source).unwrap(), original);
        }
        let state = DatabaseState::default();
        let active = state.initialize_startup(&root).unwrap();
        if let Some((_, original, proof)) = fixture {
            assert_eq!(verify_for(&active, 13, 4).unwrap(), proof);
            assert!(
                fs::read_dir(root.join("backups/bird-schema-upgrade"))
                    .unwrap()
                    .any(
                        |entry| fs::read(entry.unwrap().path().join("schema4.sqlite"))
                            .is_ok_and(|bytes| bytes == original)
                    )
            );
        } else {
            verify_for(&active, 13, 13).unwrap();
        }
    }
}
