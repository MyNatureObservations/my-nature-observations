use rusqlite::{Connection, ffi};

pub(super) fn copy<E: From<rusqlite::Error>>(
    source: &Connection,
    target: &mut Connection,
    mut point: impl FnMut(&str) -> Result<(), E>,
    step_result: impl Fn(i32) -> i32,
    finish_result: impl FnOnce(i32) -> i32,
) -> Result<(), E> {
    struct Backup(*mut ffi::sqlite3_backup);
    impl Drop for Backup {
        fn drop(&mut self) {
            if !self.0.is_null() {
                std::process::abort();
            }
        }
    }
    let raw = unsafe {
        ffi::sqlite3_backup_init(
            target.handle(),
            c"main".as_ptr(),
            source.handle(),
            c"main".as_ptr(),
        )
    };
    if raw.is_null() {
        return Err(rusqlite::Error::SqliteFailure(
            ffi::Error::new(unsafe { ffi::sqlite3_errcode(target.handle()) }),
            None,
        )
        .into());
    }
    let mut handle = Backup(raw);
    let result = loop {
        if let Err(e) = point("before-copy-step") {
            break Err(e);
        }
        let rc = unsafe { ffi::sqlite3_backup_step(handle.0, 1) };
        let rc = step_result(rc);
        if rc == ffi::SQLITE_DONE {
            break Ok(());
        }
        if rc != ffi::SQLITE_OK {
            break Err(rusqlite::Error::SqliteFailure(ffi::Error::new(rc), None).into());
        }
        if let Err(e) = point("copy-step") {
            break Err(e);
        }
    };
    let rc = unsafe { ffi::sqlite3_backup_finish(handle.0) };
    handle.0 = std::ptr::null_mut();
    let rc = finish_result(rc);
    if rc != ffi::SQLITE_OK {
        return Err(rusqlite::Error::SqliteFailure(ffi::Error::new(rc), None).into());
    }
    result
}
