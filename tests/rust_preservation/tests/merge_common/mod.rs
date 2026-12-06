//! merge_fixed.rs 使用的已登记官方合成库输入。
use keepass::{db::EntryId, Database, DatabaseKey};
use std::{fs::OpenOptions, path::PathBuf};

pub fn key() -> DatabaseKey {
    DatabaseKey::new().with_password(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/password"
    )))
}

/// 写成新文件（不覆盖已有文件）再重开；文件留给 Python 独立 oracle 读取。
pub fn save_new(db: &Database, name: &str) -> Database {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("{name}.kdbx"));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    db.save(&mut file, key()).unwrap();
    drop(file);
    Database::open(&mut std::fs::File::open(path).unwrap(), key()).unwrap()
}

pub fn base() -> (Database, EntryId) {
    let db = Database::parse(
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/official.kdbx")),
        key(),
    )
    .unwrap();
    let id = EntryId::from_uuid(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/entry-id"))
            .parse()
            .unwrap(),
    );
    (db, id)
}

/// 固定修改时间：2025-01-`day`。
pub fn stamp(db: &mut Database, id: EntryId, day: u32) {
    db.entry_mut(id).unwrap().times.last_modification =
        Some(format!("2025-01-{day:02}T00:00:00").parse().unwrap());
}
