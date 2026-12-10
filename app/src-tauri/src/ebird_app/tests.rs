use super::*;

fn enabled_connection() -> ConnectionPreference {
    ConnectionPreference(crate::bird_module::test_module(true))
}

fn prepare(
    state: &DatabaseState,
    module: &BirdModule,
    slots: &ImportState,
    generation: u32,
    visits: Vec<InputVisit>,
) -> Result<Comparison> {
    review_guarded(
        state,
        module,
        &enabled_connection(),
        slots,
        generation,
        slots.1.load(Ordering::Relaxed),
        visits,
    )
}

fn input(id: &str) -> InputVisit {
    InputVisit {
        submission_id: id.into(),
        rows: vec![
            [
                ("Submission ID", id),
                ("Common Name", "Synthetic bird"),
                ("Scientific Name", "Aves sp."),
                ("Count", "X"),
                ("Location ID", "L100"),
                ("Location", "Synthetic lake"),
                ("Latitude", "59"),
                ("Longitude", "18"),
                ("Date", "2026-11-23"),
                ("Time", "8:15 AM"),
                ("ML Catalog Numbers", "10001 10002"),
            ]
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect(),
        ],
    }
}
fn fixture() -> (tempfile::TempDir, DatabaseState, std::path::PathBuf) {
    let root = tempfile::TempDir::new().unwrap();
    let (state, path) = store::tests::fixture_at(&root.path().join("journal"));
    (root, state, path)
}
#[test]
fn confirmed_import_comparison_noop_status_cancel_and_stale_reviews() {
    let (_root, state, path) = fixture();
    let module = crate::bird_module::test_module(true);
    let slots = ImportState::default();
    let search = SearchState::default();
    let original = std::fs::read(&path).unwrap();
    let review = prepare(
        &state,
        &module,
        &slots,
        1,
        vec![input("S100"), input("S101")],
    )
    .unwrap();
    assert!(review.changes.iter().all(|c| c.kind == "new"));
    assert_eq!(std::fs::read(&path).unwrap(), original);
    cancel_guarded(&module, &enabled_connection(), &slots, &review.operation_id).unwrap();
    assert!(
        confirm_guarded(
            &state,
            &module,
            &enabled_connection(),
            &search,
            &slots,
            1,
            &review.operation_id
        )
        .is_err()
    );
    assert_eq!(
        status(&state, &module, &slots, 1, &review.operation_id).unwrap(),
        "unknown"
    );
    assert_eq!(std::fs::read(&path).unwrap(), original);
    let review = prepare(
        &state,
        &module,
        &slots,
        1,
        vec![input("S100"), input("S101")],
    )
    .unwrap();
    confirm(&state, &module, &search, &slots, 1, &review.operation_id).unwrap();
    // Lost response: resolve the same operation, never apply it again.
    assert_eq!(
        status(&state, &module, &slots, 1, &review.operation_id).unwrap(),
        "committed"
    );
    assert!(confirm(&state, &module, &search, &slots, 1, &review.operation_id).is_err());
    let bytes = std::fs::read(&path).unwrap();
    let review = prepare(&state, &module, &slots, 1, vec![input("S100")]).unwrap();
    assert_eq!(
        review
            .changes
            .iter()
            .filter(|c| c.kind == "retained")
            .count(),
        1
    );
    assert_eq!(
        review
            .changes
            .iter()
            .filter(|c| c.kind == "unchanged")
            .count(),
        1
    );
    confirm(&state, &module, &search, &slots, 1, &review.operation_id).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let mut change = input("S100");
    change.rows[0].insert("Count".into(), "4".into());
    let review = prepare(&state, &module, &slots, 1, vec![change.clone()]).unwrap();
    assert_eq!(review.changes[0].kind, "changed");
    confirm_guarded(
        &state,
        &module,
        &enabled_connection(),
        &search,
        &slots,
        1,
        &review.operation_id,
    )
    .unwrap();
    let review = prepare(&state, &module, &slots, 1, vec![change]).unwrap();
    assert_eq!(review.changes[0].kind, "unchanged");
    crate::ebird_persistence::import(&state, &search, &module, 1, &[input("S102")]).unwrap();
    let before = std::fs::read(&path).unwrap();
    assert_eq!(
        confirm(&state, &module, &search, &slots, 1, &review.operation_id).unwrap_err(),
        "ebird_review_stale"
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let review = prepare(&state, &module, &slots, 1, vec![input("S100")]).unwrap();
    state.maintenance().unwrap().advance_generation().unwrap();
    assert!(confirm(&state, &module, &search, &slots, 1, &review.operation_id).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
}
#[test]
fn expired_disabled_and_reenabled_reviews_cannot_write() {
    let (_root, state, path) = fixture();
    let module = crate::bird_module::test_module(true);
    assert!(ebird_connection_supported());
    let disabled_connection = ConnectionPreference(crate::bird_module::test_module(false));
    let slots = ImportState::default();
    let before = std::fs::read(&path).unwrap();
    assert_eq!(
        review_guarded(
            &state,
            &module,
            &disabled_connection,
            &slots,
            1,
            0,
            vec![input("S100")]
        )
        .err()
        .unwrap(),
        "bird_module_disabled"
    );
    let review = prepare(&state, &module, &slots, 1, vec![input("S100")]).unwrap();
    assert_eq!(
        confirm_guarded(
            &state,
            &module,
            &disabled_connection,
            &SearchState::default(),
            &slots,
            1,
            &review.operation_id
        )
        .unwrap_err(),
        "bird_module_disabled"
    );
    slots
        .0
        .lock()
        .unwrap()
        .get_mut(&review.operation_id)
        .unwrap()
        .expires = Instant::now() - Duration::from_secs(1);
    assert!(
        confirm(
            &state,
            &module,
            &SearchState::default(),
            &slots,
            1,
            &review.operation_id
        )
        .is_err()
    );
    assert!(
        prepare(
            &state,
            &crate::bird_module::test_module(false),
            &slots,
            1,
            vec![input("S100")]
        )
        .is_err()
    );
    let review = prepare(&state, &module, &slots, 1, vec![input("S100")]).unwrap();
    slots.invalidate().unwrap();
    assert_eq!(
        review_guarded(
            &state,
            &module,
            &enabled_connection(),
            &slots,
            1,
            0,
            vec![input("S100")]
        )
        .err()
        .unwrap(),
        "ebird_review_stale"
    );
    assert!(
        confirm(
            &state,
            &module,
            &SearchState::default(),
            &slots,
            1,
            &review.operation_id
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn confirmed_import_with_foreign_photo_metadata_reopens_and_survives_both_archive_paths() {
    use std::{
        fs::File,
        sync::{Arc, atomic::AtomicBool},
    };
    let (root, state, path) = fixture();
    let module = crate::bird_module::test_module(true);
    let slots = ImportState::default();
    let search = SearchState::default();
    let connection = enabled_connection();
    // Both photo tables must validate even though these original paths are only metadata.
    let foreign = if cfg!(windows) {
        "/home/synthetic/photos/Lake å.png"
    } else {
        r"C:\Users\Synthetic\Pictures\Lake å.png"
    };
    let photos = |db: &Connection| {
        ["journal_image_assets", "bird_row_photos"].map(|table| {
            db.query_row(
                &format!("SELECT original_path, preview FROM {table}"),
                [],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?)),
            )
            .unwrap()
        })
    };
    let db = crate::database::open_existing(&path).unwrap();
    let before = photos(&db);
    db.execute(
        "UPDATE journal_image_assets SET original_path=?1",
        [foreign],
    )
    .unwrap();
    db.execute("UPDATE bird_row_photos SET original_path=?1", [foreign])
        .unwrap();
    db.close().unwrap();
    std::fs::remove_file(root.path().join("disposable-original.png")).unwrap();
    let expected_photos = before.map(|(_, preview)| (foreign.to_owned(), preview));
    let review = review_guarded(
        &state,
        &module,
        &connection,
        &slots,
        1,
        0,
        vec![input("S100"), input("S101")],
    )
    .unwrap();
    confirm_guarded(
        &state,
        &module,
        &connection,
        &search,
        &slots,
        1,
        &review.operation_id,
    )
    .unwrap();
    // Simulate an uncertain commit reply; status proves content without replaying writes.
    slots
        .0
        .lock()
        .unwrap()
        .get_mut(&review.operation_id)
        .unwrap()
        .status = "uncertain".into();
    assert_eq!(
        status(&state, &module, &slots, 1, &review.operation_id).unwrap(),
        "committed"
    );
    let connection = ConnectionPreference::load(root.path().join("bird-module-v1.json"));
    assert!(!connection.0.enabled());
    let flag = AtomicBool::new(false);
    let mut db =
        Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let expected = store::records(&db).unwrap();
    let proof = crate::storage_content::verify_v14(&mut db, &flag).unwrap();
    let backup = root.path().join("confirmed.mno-backup");
    let export = root.path().join("confirmed.mno-export");
    crate::backup::create_backup(&db, &backup, crate::backup::BackupKind::Manual).unwrap();
    crate::open_export::export(&mut db, &export, &flag).unwrap();
    drop(db);
    let reopened = crate::database::open_existing(&path).unwrap();
    assert_eq!(store::records(&reopened).unwrap(), expected);
    assert_eq!(photos(&reopened), expected_photos);
    drop(reopened);
    let restored =
        crate::backup::restore::prepare_candidate(&backup, Arc::new(AtomicBool::new(false)))
            .unwrap();
    assert_eq!(
        store::records(restored.source().unwrap()).unwrap(),
        expected
    );
    assert_eq!(photos(restored.source().unwrap()), expected_photos);
    assert_eq!(
        crate::storage_content::verified_snapshot_v14(restored.source().unwrap(), &flag).unwrap(),
        proof
    );
    let imported = crate::open_import::build_for_schema13(
        &mut File::open(export).unwrap(),
        root.path(),
        &flag,
        14,
    )
    .unwrap();
    let db = crate::database::open_existing(imported.path()).unwrap();
    assert_eq!(store::records(&db).unwrap(), expected);
    assert_eq!(photos(&db), expected_photos);
    assert_eq!(imported.proof().sha256, proof.sha256);
    assert!(!connection.0.enabled());
}

#[test]
fn connection_defaults_off_and_is_isolated_from_bird_and_production_preferences() {
    let root = tempfile::tempdir().unwrap();
    let dev = crate::bird_module::preference_path(root.path(), "dev");
    let production = crate::bird_module::preference_path(root.path(), "production");
    let bird = BirdModule::load(dev.clone());
    let connection = ConnectionPreference::load(dev.clone());
    let slots = ImportState::default();
    assert!(connection.command().is_err());
    bird.set(true, || Ok(())).unwrap();
    assert!(connection.command().is_err());
    connection.0.set(true, || slots.invalidate()).unwrap();
    assert!(ConnectionPreference::load(dev.clone()).0.enabled());
    assert!(!ConnectionPreference::load(production).0.enabled());
    bird.set(false, || slots.invalidate()).unwrap();
    assert!(bird.command().is_err());
    assert!(connection.0.enabled());
    bird.set(true, || slots.invalidate()).unwrap();
    assert!(ConnectionPreference::load(dev).0.enabled());
}

#[cfg(windows)]
#[test]
fn ebird_import_uses_windows_selected_generation() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("journal");
    let (state, path) = store::tests::fixture_at(&root);
    let legacy = root.join("mno.sqlite");
    let selection = root.join("generation-selection.json");
    let legacy_before = std::fs::read(&legacy).unwrap();
    let selection_before = std::fs::read(&selection).unwrap();
    assert_eq!(
        path.parent().unwrap().parent().unwrap(),
        root.join("generations").canonicalize().unwrap()
    );
    let module = crate::bird_module::test_module(true);
    let connection = enabled_connection();
    let slots = ImportState::default();
    let search = SearchState::default();
    let visits = vec![input("S100"), input("S101")];
    let review = |generation, epoch| {
        review_guarded(
            &state,
            &module,
            &connection,
            &slots,
            generation,
            epoch,
            visits.clone(),
        )
    };
    let commit = |review: &Comparison| {
        confirm_guarded(
            &state,
            &module,
            &connection,
            &search,
            &slots,
            review.generation,
            &review.operation_id,
        )
    };
    let active_before = std::fs::read(&path).unwrap();
    let first = review(1, 0).unwrap();
    assert_eq!(first.changes.len(), 2);
    assert!(first.changes.iter().all(|change| change.kind == "new"));
    assert_eq!(std::fs::read(&path).unwrap(), active_before);
    assert_eq!(commit(&first).unwrap(), "committed");
    let active_saved = std::fs::read(&path).unwrap();
    assert_ne!(active_saved, active_before);
    let repeat = review(1, 0).unwrap();
    assert_eq!(repeat.changes.len(), 2);
    assert!(
        repeat
            .changes
            .iter()
            .all(|change| change.kind == "unchanged")
    );
    assert_eq!(commit(&repeat).unwrap(), "committed");
    assert_eq!(std::fs::read(&path).unwrap(), active_saved);

    let invalidated = review(1, 0).unwrap();
    slots.invalidate().unwrap();
    assert_eq!(commit(&invalidated).unwrap_err(), "ebird_review_expired");
    let stale = review(1, 1).unwrap();
    state.set_generation_for_test(2);
    assert_eq!(
        commit(&stale).unwrap_err(),
        crate::database_state::GENERATION_CONFLICT
    );
    assert_eq!(std::fs::read(&path).unwrap(), active_saved);
    drop(state);

    let reopened = DatabaseState::default();
    assert_eq!(reopened.initialize_startup(&root).unwrap(), path);
    let db = crate::database::open_existing(&reopened.ready_database_path().unwrap()).unwrap();
    let records = store::records(&db).unwrap();
    assert_eq!(
        records
            .iter()
            .filter(|r| matches!(r, Record::Visit { .. }))
            .count(),
        2
    );
    assert_eq!(
        records
            .iter()
            .filter(|r| matches!(r, Record::Row { active: true, .. }))
            .count(),
        2
    );
    assert_eq!(std::fs::read(selection).unwrap(), selection_before);
    assert_eq!(std::fs::read(legacy).unwrap(), legacy_before);
}

#[test]
fn disable_waits_for_admitted_commit_and_reenable_rejects_old_review_and_picker() {
    let (root, state, path) = fixture();
    let module = crate::bird_module::test_module(true);
    let connection = ConnectionPreference::load(root.path().join("bird-module-v1.json"));
    let slots = ImportState::default();
    connection.0.set(true, || slots.invalidate()).unwrap();
    let epoch = slots.1.load(Ordering::Relaxed);
    let review = prepare(&state, &module, &slots, 1, vec![input("S100")]).unwrap();
    let unused = prepare(&state, &module, &slots, 1, vec![input("S101")]).unwrap();
    let search = SearchState::default();
    std::thread::scope(|scope| {
        let (admitted, started) = std::sync::mpsc::channel();
        let permit = connection.command().unwrap();
        let (setting, reviews) = (&connection, &slots);
        let disable = scope.spawn(move || {
            admitted.send(()).unwrap();
            setting.0.set(false, || reviews.invalidate()).unwrap();
        });
        started.recv().unwrap();
        confirm(&state, &module, &search, &slots, 1, &review.operation_id).unwrap();
        assert!(slots.check_epoch(epoch).is_ok());
        drop(permit);
        disable.join().unwrap();
    });
    assert!(connection.command().is_err());
    let saved = std::fs::read(&path).unwrap();
    assert_eq!(
        store::records(&crate::database::open_existing(&path).unwrap())
            .unwrap()
            .iter()
            .filter(|record| matches!(record, Record::Visit { .. }))
            .count(),
        1
    );
    connection.0.set(true, || slots.invalidate()).unwrap();
    assert!(slots.check_epoch(epoch).is_err());
    assert!(confirm(&state, &module, &search, &slots, 1, &unused.operation_id).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), saved);
}
