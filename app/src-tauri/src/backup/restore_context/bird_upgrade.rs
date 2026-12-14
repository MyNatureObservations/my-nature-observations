//! Startup-only additive schema upgrade under the caller's DirectoryLease.
//! Complete old and new databases exist before publication. Abandoned work
//! is retained under backups and never treated as startup authority.
use super::*;
#[cfg(not(windows))]
use crate::backup::pre_restore::durability::{self, SyncPoint};
use crate::storage_content::Proof;

type Result<T> = std::result::Result<T, String>;

fn error(e: impl std::fmt::Debug) -> String {
    format!("bird_schema_upgrade_failed: {e:?}")
}
fn close(db: Connection) {
    if db.close().is_err() {
        std::process::abort();
    }
}
#[derive(Default)]
struct Writer(Option<Connection>);
impl Drop for Writer {
    fn drop(&mut self) {
        if let Some(db) = self.0.take() {
            close(db);
        }
    }
}
fn no_sidecars(path: &Path) -> Result<()> {
    if crate::startup::artifacts::sidecars(path, &mut |p| fs::symlink_metadata(p)).map_err(error)? {
        return Err("bird_schema_upgrade_sidecar_present".into());
    }
    Ok(())
}
fn sync_file(path: &Path) -> Result<()> {
    #[cfg(windows)]
    return crate::startup::established::windows::sync_upgrade_file(path).map_err(error);
    #[cfg(not(windows))]
    durability::sync(SyncPoint::FinalFileBarrier, path).map_err(error)
}
fn sync_dir(path: &Path) -> Result<()> {
    #[cfg(windows)]
    return crate::startup::established::windows::pin_upgrade_directory(path)
        .and_then(|directory| directory.sync_all())
        .map_err(error);
    #[cfg(not(windows))]
    durability::sync(SyncPoint::Directory, path).map_err(error)
}
#[cfg(all(test, target_os = "macos"))]
fn verify(path: &Path, bird: bool) -> Result<Proof> {
    verify_for(path, if bird { 5 } else { 4 }, 4)
}
fn full(db: &mut Connection, schema: u32) -> Result<Proof> {
    let flag = AtomicBool::new(false);
    (match schema {
        4 => crate::storage_content::verify_v5(db, &flag),
        5 => crate::storage_content::verify_v6(db, &flag),
        6 => crate::storage_content::verify_v7(db, &flag),
        7 => crate::storage_content::verify_v8(db, &flag),
        8 => crate::storage_content::verify_v9(db, &flag),
        9 => crate::storage_content::verify_v10(db, &flag),
        10 => crate::storage_content::verify_v11(db, &flag),
        11 => crate::storage_content::verify_v12(db, &flag),
        13 => crate::storage_content::verify_v14(db, &flag),
        12 => crate::storage_content::verify_v13(db, &flag),
        _ => return Err("bird_schema_unsupported".into()),
    })
    .map_err(error)
}
fn preserved(db: &Connection, schema: u32) -> Result<Proof> {
    (if schema == 13 {
        crate::storage_content::verified_snapshot_v14(db, &AtomicBool::new(false))
    } else if schema == 12 {
        crate::storage_content::verified_snapshot_v13(db, &AtomicBool::new(false))
    } else if schema == 11 {
        crate::storage_content::verified_snapshot_v12(db, &AtomicBool::new(false))
    } else if schema == 10 {
        crate::storage_content::verified_snapshot_v11(db, &AtomicBool::new(false))
    } else if schema == 9 {
        crate::storage_content::verified_snapshot_v10(db, &AtomicBool::new(false))
    } else if schema == 8 {
        crate::storage_content::verified_snapshot_v9(db, &AtomicBool::new(false))
    } else if schema == 4 {
        crate::storage_content::verified_snapshot_v5(db, &AtomicBool::new(false))
    } else if schema == 7 {
        crate::storage_content::verified_snapshot_v8(db, &AtomicBool::new(false))
    } else if schema == 6 {
        crate::storage_content::verified_snapshot_v7(db, &AtomicBool::new(false))
    } else {
        crate::storage_content::verified_snapshot_v6(db, &AtomicBool::new(false))
    })
    .map_err(error)
}
fn verify_for(path: &Path, schema: u32, source: u32) -> Result<Proof> {
    no_sidecars(path)?;
    let mut active = ActiveDatabase::open(path).map_err(error)?;
    let result = (|| {
        let db = active.connection.as_mut().unwrap();
        full(db, schema)?;
        db.execute_batch("BEGIN").map_err(error)?;
        let p = preserved(db, source);
        db.execute_batch("ROLLBACK").map_err(error)?;
        p
    })();
    if active.close_inner().is_err() {
        std::process::abort();
    }
    result
}
// Called only after independent verification and checked SQLite closure.
#[cfg(not(windows))]
pub(crate) fn confirm(path: &Path) -> Result<()> {
    no_sidecars(path)?;
    sync_file(path)?;
    sync_dir(path.parent().ok_or("bird_schema_upgrade_parent_missing")?)
}
#[cfg(all(test, target_os = "macos"))]
pub(crate) fn initialize(path: &Path) -> Result<()> {
    initialize_with(path, |point, _| {
        #[cfg(test)]
        if std::env::var("MNO_BIRD_UPGRADE_CRASH").as_deref() == Ok(point) {
            std::process::exit(77);
        }
        let _ = point;
        Ok(())
    })
}
#[cfg(all(test, target_os = "macos"))]
pub(crate) fn initialize_current(path: &Path) -> Result<()> {
    initialize_to(path, 12, |point, _| {
        #[cfg(test)]
        if std::env::var("MNO_BIRD_UPGRADE_CRASH").as_deref() == Ok(point) {
            std::process::exit(77);
        }
        let _ = point;
        Ok(())
    })
}
#[cfg(all(test, target_os = "macos"))]
fn initialize_with(path: &Path, point: impl FnMut(&str, &Path) -> Result<()>) -> Result<()> {
    initialize_to(path, 5, point)
}
#[cfg(not(windows))]
fn initialize_to(
    path: &Path,
    target: u32,
    point: impl FnMut(&str, &Path) -> Result<()>,
) -> Result<()> {
    upgrade(
        path,
        target,
        point,
        |candidate, path, source, before, point| {
            fs::rename(candidate, path).map_err(error)?;
            point("after-publish", path)?;
            sync_dir(candidate.parent().unwrap())?;
            let root = path.parent().unwrap();
            point("publication-flush", root)?;
            sync_dir(root)?;
            sync_file(path)?;
            if verify_for(path, target, source)? != before {
                return Err("bird_schema_upgrade_content_changed".into());
            }
            point("verified", path)
        },
    )
}

fn upgrade(
    path: &Path,
    target: u32,
    mut point: impl FnMut(&str, &Path) -> Result<()>,
    publish: impl FnOnce(
        &Path,
        &Path,
        u32,
        Proof,
        &mut dyn FnMut(&str, &Path) -> Result<()>,
    ) -> Result<()>,
) -> Result<()> {
    no_sidecars(path)?;
    let mut active = ActiveDatabase::open(path).map_err(error)?;
    let canonical = active.path().to_owned();
    let path = canonical.as_path();
    let version = active
        .connection()
        .pragma_query_value::<u32, _>(None, "user_version", |r| r.get(0))
        .map_err(error);
    if version
        .as_ref()
        .is_ok_and(|v| *v != 4 && !(*v >= 5 && *v < target && *v <= 12))
    {
        if active.close_inner().is_err() {
            std::process::abort();
        }
        // Ordinary current-schema validation also re-establishes publication barriers
        // on retry after rename, while preserving startup error classification.
        version?;
        return crate::database::initialize_database(path);
    }
    // Work owns checked-close ordering even when an intermediate operation fails.
    let mut writer = Writer::default();
    let result = (|| {
        let source_schema = version?;
        let root = path.parent().ok_or("bird_schema_upgrade_parent_missing")?;
        let backups = root.join("backups");
        private::ensure_directory(&backups).map_err(error)?;
        #[cfg(windows)]
        let _backups_pin =
            crate::startup::established::windows::pin_upgrade_directory(&backups).map_err(error)?;
        let staging = backups.join("bird-schema-upgrade");
        private::ensure_directory(&staging).map_err(error)?;
        #[cfg(windows)]
        let _staging_pin =
            crate::startup::established::windows::pin_upgrade_directory(&staging).map_err(error)?;
        let directory = staging.join(uuid::Uuid::new_v4().to_string());
        private::ensure_directory(&directory).map_err(error)?;
        #[cfg(windows)]
        let _directory_pin =
            crate::startup::established::windows::pin_upgrade_directory(&directory)
                .map_err(error)?;
        sync_dir(&backups)?;
        sync_dir(&staging)?;
        sync_dir(root)?;
        let source = active.connection.as_mut().unwrap();
        full(source, source_schema)
            .map_err(|e| format!("database_content_validation_failed: {e}"))?;
        source.execute_batch("BEGIN").map_err(error)?;
        let before = preserved(source, source_schema)?;
        let candidate = directory.join("next.sqlite");
        drop(private::create_file(&candidate).map_err(error)?);
        writer.0 = Some(
            Connection::open_with_flags(
                &candidate,
                OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW,
            )
            .map_err(error)?,
        );
        let next = writer.0.as_mut().unwrap();
        next.execute_batch(
            "PRAGMA synchronous=EXTRA; PRAGMA fullfsync=ON; PRAGMA foreign_keys=ON;",
        )
        .map_err(error)?;
        super::sqlite_copy::copy::<rusqlite::Error>(source, next, |_| Ok(()), |rc| rc, |rc| rc)
            .map_err(error)?;
        point("copied", &candidate)?;
        if source_schema == 4 {
            crate::database::bird_schema::upgrade(next)?;
        }
        if source_schema < 6 && target >= 6 {
            crate::database::bird_visits::upgrade(next)?;
        }
        if source_schema < 7 && target >= 7 {
            crate::database::bird_visit_identity::upgrade(next)?;
        }
        if source_schema < 8 && target >= 8 {
            crate::database::bird_comments::upgrade(next)?;
        }
        if source_schema < 9 && target >= 9 {
            crate::database::bird_requests::upgrade(next)?;
        }
        if source_schema < 10 && target >= 10 {
            crate::database::bird_photos::upgrade(next)?;
        }
        if source_schema < 11 && target >= 11 {
            crate::database::bird_captions::upgrade(next)?;
        }
        if source_schema < 12 && target >= 12 {
            crate::database::bird_visit_weather::upgrade(next)?;
        }
        if source_schema < 13 && target >= 13 {
            crate::database::ebird_schema::upgrade(next)?;
        }
        point("upgraded", &candidate)?;
        full(next, target)?;
        next.execute_batch("BEGIN").map_err(error)?;
        let after = preserved(next, source_schema)?;
        next.execute_batch("ROLLBACK").map_err(error)?;
        if before != after {
            return Err("bird_schema_upgrade_content_changed".into());
        }
        active.ensure_current().map_err(error)?;
        close(writer.0.take().unwrap());
        if active.close_inner().is_err() {
            std::process::abort();
        }
        if verify_for(path, source_schema, source_schema)? != before
            || verify_for(&candidate, target, source_schema)? != before
        {
            return Err("bird_schema_upgrade_content_changed".into());
        }
        // Preserve an independent byte-identical source, after all SQLite
        // owners close. A retry or a later older-app write cannot mutate it.
        let retained = directory.join(format!("schema{source_schema}.sqlite"));
        {
            let mut input = private::open_retained(path).map_err(error)?;
            let mut output = private::create_file(&retained).map_err(error)?;
            std::io::copy(&mut input, &mut output).map_err(error)?;
            if !private::same_file(&input, path).map_err(error)? {
                return Err("bird_schema_upgrade_source_changed".into());
            }
        }
        if crate::backup::digest_file(&retained).map_err(error)?
            != crate::backup::digest_file(path).map_err(error)?
            || verify_for(&retained, source_schema, source_schema)? != before
        {
            return Err("bird_schema_upgrade_content_changed".into());
        }
        point("source-flush", &retained)?;
        sync_file(&retained)?;
        point("candidate-flush", &candidate)?;
        sync_file(&candidate)?;
        sync_dir(&directory)?;
        point("before-publish", &candidate)?;
        no_sidecars(path)?;
        no_sidecars(&candidate)?;
        if verify_for(path, source_schema, source_schema)? != before
            || verify_for(&candidate, target, source_schema)? != before
        {
            return Err("bird_schema_upgrade_content_changed".into());
        }
        publish(&candidate, path, source_schema, before, &mut point)
    })();
    if let Some(db) = writer.0.take() {
        close(db);
    }
    if active.connection.is_some() && active.close_inner().is_err() {
        std::process::abort();
    }
    result
}

#[cfg(all(test, target_os = "macos"))]
mod tests;

#[cfg(test)]
mod acceptance;
#[cfg(test)]
pub(crate) mod fixture;

#[cfg(all(test, target_os = "macos"))]
pub(crate) fn initialize_schema6(path: &Path) -> Result<()> {
    initialize_to(path, 6, |_, _| Ok(()))
}

#[cfg(all(test, target_os = "macos"))]
pub(crate) fn initialize_schema7(path: &Path) -> Result<()> {
    initialize_to(path, 7, |_, _| Ok(()))
}

#[cfg(all(test, target_os = "macos"))]
pub(crate) fn initialize_schema8(path: &Path) -> Result<()> {
    initialize_to(path, 8, |_, _| Ok(()))
}

#[cfg(all(test, target_os = "macos"))]
pub(crate) fn initialize_schema9(path: &Path) -> Result<()> {
    initialize_to(path, 9, |_, _| Ok(()))
}

#[cfg(all(test, target_os = "macos"))]
pub(crate) fn initialize_schema10(path: &Path) -> Result<()> {
    initialize_to(path, 10, |_, _| Ok(()))
}

#[cfg(all(test, target_os = "macos"))]
pub(crate) fn initialize_schema11(path: &Path) -> Result<()> {
    initialize_to(path, 11, |_, _| Ok(()))
}

// Ordinary Unix startup, after the directory lease and Recovery checkpoint.
#[cfg(not(windows))]
pub(crate) fn initialize_ebird(path: &Path) -> Result<()> {
    initialize_to(path, 13, startup_checkpoint)
}

fn startup_checkpoint(point: &str, _: &Path) -> Result<()> {
    #[cfg(test)]
    if std::env::var("MNO_BIRD_UPGRADE_CRASH").as_deref() == Ok(point) {
        std::process::exit(77);
    }
    let _ = point;
    Ok(())
}

#[cfg(windows)]
pub(crate) fn initialize_windows(
    path: &Path,
    publish: impl FnOnce(super::super::restore::WindowsCandidate) -> Result<()>,
) -> Result<()> {
    upgrade(
        path,
        13,
        startup_checkpoint,
        |candidate, path, source, before, point| {
            let pinned =
                super::super::restore::WindowsCandidate::from_upgrade(candidate).map_err(error)?;
            if verify_for(candidate, 13, source)? != before {
                return Err("bird_schema_upgrade_content_changed".into());
            }
            publish(pinned)?;
            point("after-publish", path)
        },
    )
}
