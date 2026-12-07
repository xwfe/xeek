//! 九补丁下 `_merge` 修复后的行为；只用公开合成库。原版缺陷的复现见 merge_probe.rs。
mod merge_common;

use keepass::{
    config::KdfConfig,
    db::{fields, merge::MergeLog, EntryId, EntryMut, EntryRef, Value},
    Database,
};
use merge_common::{base, key, save_new, stamp};

fn reopen(db: &Database) -> Database {
    let mut bytes = Vec::new();
    db.save(&mut bytes, key()).unwrap();
    Database::open(&mut bytes.as_slice(), key()).unwrap()
}

/// 同一个库的两份独立副本，UUID 相同；`edit` 在分叉前作用于唯一的条目。
fn fork(edit: impl FnOnce(&mut EntryMut<'_>)) -> (Database, Database, EntryId) {
    let mut db = Database::new();
    db.config.kdf_config = KdfConfig::Aes { rounds: 1_000 };
    let id = db
        .root_mut()
        .add_entry()
        .edit(|e| {
            e.set_unprotected(fields::USERNAME, "base");
            edit(e);
        })
        .id();
    stamp(&mut db, id, 1);
    (reopen(&db), reopen(&db), id)
}

fn set(db: &mut Database, id: EntryId, name: &str, day: u32) {
    db.entry_mut(id)
        .unwrap()
        .set_unprotected(fields::USERNAME, name);
    stamp(db, id, day);
}

/// 先把当前版本存进历史再改，和客户端的一次普通编辑一样。
fn tracked(db: &mut Database, id: EntryId, name: &str, day: u32) {
    db.entry_mut(id).unwrap().edit_tracking(|e| {
        e.set_unprotected(fields::USERNAME, name);
    });
    stamp(db, id, day);
}

fn user(db: &Database, id: EntryId) -> String {
    db.entry(id).unwrap().get_username().unwrap().to_owned()
}

fn history(db: &Database, id: EntryId) -> Vec<String> {
    let entry = db.entry(id).unwrap();
    let versions = entry.history.as_ref().map(|h| h.get_entries().as_slice());
    versions
        .unwrap_or_default()
        .iter()
        .map(|version| version.get_username().unwrap().to_owned())
        .collect()
}

fn files(entry: &EntryRef<'_>) -> Vec<(String, Vec<u8>, bool)> {
    let mut result: Vec<_> = entry
        .attachments_named()
        .map(|(name, a)| (name.to_owned(), a.get().clone(), a.is_protected()))
        .collect();
    result.sort();
    result
}

/// 合并前后各存一份新文件，供 Python 独立 oracle 和官方 KeePass 同步对照读取。
fn merge_saved(case: &str, dest: &mut Database, source: &Database) -> MergeLog {
    save_new(dest, &format!("{case}-dest"));
    save_new(source, &format!("{case}-source"));
    let log = dest.merge(source).unwrap();
    let reopened = save_new(dest, &format!("{case}-merged"));
    save_new(&reopened, &format!("{case}-reopened"));
    log
}

/// 合并后的内存库和保存重开后的库都要满足同一断言。
fn stages(db: &Database, check: impl Fn(&Database)) {
    check(db);
    check(&reopen(db));
}

#[test]
fn newer_source_keeps_destination_version_in_history() {
    let (mut dest, id) = base();
    let (mut source, _) = base();
    stamp(&mut dest, id, 1);
    set(&mut source, id, "synthetic-source", 2);
    merge_saved("history", &mut dest, &source);
    stages(&dest, |db| {
        assert_eq!(user(db, id), "synthetic-source");
        assert_eq!(history(db, id), ["synthetic-official-base"]);
    });
}

#[test]
fn newer_source_attachment_is_applied() {
    let (mut dest, id) = base();
    let (mut source, _) = base();
    stamp(&mut dest, id, 1);
    source.entry_mut(id).unwrap().add_attachment(
        "source-only.txt",
        Value::unprotected(b"synthetic-source-attachment".to_vec()),
    );
    set(&mut source, id, "synthetic-source", 2);
    merge_saved("attachment", &mut dest, &source);
    stages(&dest, |db| {
        let entry = db.entry(id).unwrap();
        let file = entry.attachment_by_name("source-only.txt").unwrap();
        assert_eq!(file.get(), b"synthetic-source-attachment");
        assert!(entry
            .historical(0)
            .unwrap()
            .attachment_by_name("source-only.txt")
            .is_none());
    });
}

#[test]
fn losing_version_is_kept_once_whichever_side_merges() {
    let (mut dest, mut source, id) = fork(|_| {});
    set(&mut dest, id, "dest", 2);
    set(&mut source, id, "source", 3);
    let mut other = reopen(&source);
    other.merge(&dest).unwrap();
    merge_saved("loser", &mut dest, &source);
    for db in [&dest, &other] {
        stages(db, |db| {
            assert_eq!(user(db, id), "source");
            assert_eq!(history(db, id), ["dest"]);
        });
    }
    // 再合并同一来源不重复记历史
    let events = dest.merge(&source).unwrap().events;
    assert!(events.is_empty());
    dest.merge(&other).unwrap();
    assert_eq!(history(&dest, id), ["dest"]);
}

#[test]
fn history_is_oldest_first_and_interleaved_by_time() {
    let (mut dest, mut source, id) = fork(|_| {});
    tracked(&mut dest, id, "d2", 2);
    tracked(&mut dest, id, "d4", 4);
    tracked(&mut source, id, "s3", 3);
    tracked(&mut source, id, "s5", 5);
    assert_eq!(history(&dest, id), ["base", "d2"]);
    assert_eq!(history(&source, id), ["base", "s3"]);
    let mut other = reopen(&source);
    other.merge(&dest).unwrap();
    merge_saved("interleaved", &mut dest, &source);
    for db in [&dest, &other] {
        stages(db, |db| {
            assert_eq!(user(db, id), "s5");
            assert_eq!(history(db, id), ["base", "d2", "s3", "d4"]);
        });
    }
}

#[test]
fn newer_destination_keeps_its_order_and_the_source_version() {
    let (mut dest, mut source, id) = fork(|_| {});
    tracked(&mut source, id, "s2", 2);
    tracked(&mut source, id, "s3", 3);
    set(&mut dest, id, "d4", 4);
    merge_saved("newer-dest", &mut dest, &source);
    stages(&dest, |db| {
        assert_eq!(user(db, id), "d4");
        assert_eq!(history(db, id), ["base", "s2", "s3"]);
    });
}

#[test]
fn same_time_diverged_history_versions_are_both_kept_with_a_warning() {
    let (mut dest, mut source, id) = fork(|_| {});
    set(&mut dest, id, "d2", 2);
    tracked(&mut dest, id, "d3", 3);
    set(&mut source, id, "s2", 2);
    tracked(&mut source, id, "s4", 4);
    let log = merge_saved("same-time", &mut dest, &source);
    assert!(log.warnings.iter().any(|w| w.contains("have diverged")));
    stages(&dest, |db| {
        assert_eq!(user(db, id), "s4");
        assert_eq!(history(db, id), ["d2", "s2", "d3"]);
    });
}

#[test]
fn attachments_follow_their_versions_and_identical_content_is_shared() {
    let (mut dest, mut source, id) = fork(|e| {
        e.add_attachment("shared.txt", Value::unprotected(b"shared".to_vec()));
    });
    dest.entry_mut(id)
        .unwrap()
        .add_attachment("dest-only.txt", Value::protected(b"dest".to_vec()));
    set(&mut dest, id, "dest", 2);
    source
        .entry_mut(id)
        .unwrap()
        .add_attachment("source-only.txt", Value::unprotected(b"source".to_vec()));
    set(&mut source, id, "source", 3);
    merge_saved("versions", &mut dest, &source);
    stages(&dest, |db| {
        let entry = db.entry(id).unwrap();
        assert_eq!(
            files(&entry),
            [
                ("shared.txt".to_owned(), b"shared".to_vec(), false),
                ("source-only.txt".to_owned(), b"source".to_vec(), false),
            ]
        );
        assert_eq!(
            files(&entry.historical(0).unwrap()),
            [
                ("dest-only.txt".to_owned(), b"dest".to_vec(), true),
                ("shared.txt".to_owned(), b"shared".to_vec(), false),
            ]
        );
        assert_eq!(db.num_attachments(), 3);
    });
}

fn same_time_history_forks() -> (Database, Database, EntryId) {
    let (mut a, mut b, id) = fork(|_| {});
    tracked(&mut a, id, "d2", 2);
    tracked(&mut a, id, "d3", 3);
    tracked(&mut b, id, "s2", 2);
    tracked(&mut b, id, "s4", 4);
    (a, b, id)
}

#[test]
fn same_time_history_repeated_merge_is_noop() {
    let (mut a, b, id) = same_time_history_forks();
    a.merge(&b).unwrap();
    let expected = history(&a, id);
    for _ in 0..6 {
        let log = a.merge(&b).unwrap();
        assert!(log.events.is_empty());
        assert!(log.warnings.is_empty());
        stages(&a, |db| assert_eq!(history(db, id), expected));
    }
}

#[test]
fn same_time_history_converges_in_both_directions() {
    let (a, b, id) = same_time_history_forks();
    let (mut left, mut right) = (reopen(&a), reopen(&b));
    left.merge(&b).unwrap();
    right.merge(&a).unwrap();
    assert_eq!(history(&left, id), history(&right, id));
    for _ in 0..3 {
        let (old_left, old_right) = (reopen(&left), reopen(&right));
        left.merge(&old_right).unwrap();
        right.merge(&old_left).unwrap();
        for db in [&left, &right] {
            stages(db, |db| {
                assert_eq!(user(db, id), "s4");
                assert_eq!(history(db, id), ["base", "d2", "s2", "d3"]);
            });
        }
    }
}

#[test]
fn same_time_history_limit_does_not_evict_real_versions() {
    let (mut a, b, id) = same_time_history_forks();
    a.meta.history_max_items = Some(4);
    for _ in 0..12 {
        a.merge(&b).unwrap();
    }
    stages(&a, |db| {
        assert_eq!(history(db, id), ["base", "d2", "s2", "d3"]);
    });
}

#[test]
fn same_time_history_three_replicas_converge() {
    let (a, b, id) = same_time_history_forks();
    let mut c = reopen(&a);
    tracked(&mut c, id, "c5", 5);
    let (mut left, mut right) = (reopen(&c), reopen(&c));
    left.merge(&a).unwrap();
    left.merge(&b).unwrap();
    right.merge(&b).unwrap();
    right.merge(&a).unwrap();
    assert_eq!(history(&left, id), history(&right, id));
    let mut replicas = [reopen(&a), reopen(&b), reopen(&c)];
    for db in &mut replicas {
        db.merge(&left).unwrap();
    }
    for _ in 0..3 {
        let snapshots: Vec<_> = replicas.iter().map(reopen).collect();
        for db in &mut replicas {
            for source in &snapshots {
                db.merge(source).unwrap();
            }
            stages(db, |db| {
                assert_eq!(user(db, id), "c5");
                assert_eq!(history(db, id), ["base", "d2", "s2", "d3", "s4"]);
            });
        }
    }
}

#[test]
fn same_content_stored_twice_is_not_a_conflict() {
    let mut db = Database::new();
    db.config.kdf_config = KdfConfig::Aes { rounds: 1_000 };
    let mut ids = Vec::new();
    for name in ["first", "second"] {
        let id = db
            .root_mut()
            .add_entry()
            .edit(|e| {
                e.set_unprotected(fields::USERNAME, name);
                // 同一份内容各存一份：池里有两项，编号不同
                e.add_attachment("same.bin", Value::unprotected(vec![7]));
            })
            .id();
        stamp(&mut db, id, 1);
        ids.push(id);
    }
    let (mut dest, mut source) = (reopen(&db), reopen(&db));
    assert_eq!(dest.num_attachments(), 2);
    // 两份完全相同的副本：按编号比较会把第二条判成“内容变了但时间没变”而报错
    assert!(dest.merge(&source).unwrap().events.is_empty());
    assert_eq!(dest.num_attachments(), 2);
    tracked(&mut source, ids[1], "edited", 2);
    merge_saved("twice", &mut dest, &source);
    stages(&dest, |db| {
        assert_eq!(history(db, ids[1]), ["second"]);
        for id in &ids {
            let entry = db.entry(*id).unwrap();
            assert_eq!(files(&entry), [("same.bin".to_owned(), vec![7], false)]);
        }
        // 两个版本的文件相同，合并后都指向同一项；没人引用的那一项随之移除
        assert_eq!(db.num_attachments(), 1);
    });
}

#[test]
fn new_source_entry_brings_its_own_attachments_and_history() {
    let (mut dest, mut source, id) = fork(|_| {});
    // 两边的附件池各自从 0 编号：直接照搬编号会指到目的库的另一份内容
    dest.entry_mut(id)
        .unwrap()
        .add_attachment("dest.bin", Value::unprotected(vec![1]));
    stamp(&mut dest, id, 2);
    let new = source
        .root_mut()
        .add_entry()
        .edit(|e| {
            e.set_unprotected(fields::USERNAME, "new");
            e.add_attachment("new.bin", Value::unprotected(vec![2]));
        })
        .id();
    source.entry_mut(new).unwrap().edit_tracking(|e| {
        e.as_mut()
            .add_attachment("new.bin", Value::protected(vec![3]));
    });
    merge_saved("new-entry", &mut dest, &source);
    stages(&dest, |db| {
        let entry = db.entry(new).unwrap();
        assert_eq!(files(&entry), [("new.bin".to_owned(), vec![3], true)]);
        assert_eq!(
            files(&entry.historical(0).unwrap()),
            [("new.bin".to_owned(), vec![2], false)]
        );
        assert_eq!(
            files(&db.entry(id).unwrap()),
            [("dest.bin".to_owned(), vec![1], false)]
        );
        assert_eq!(db.num_attachments(), 3);
    });
}

#[test]
fn adopted_attachment_survives_owner_deletion_and_pool_id_reuse() {
    for history_only in [false, true] {
        let (mut dest, _, old) = fork(|e| {
            e.add_attachment("old.bin", Value::unprotected(vec![1]));
        });
        let replacement = dest.root_mut().add_entry().id();
        stamp(&mut dest, replacement, 1);
        let mut source = reopen(&dest);
        let adopted = source.root_mut().add_entry().edit(|e| {
            e.add_attachment("adopted.bin", Value::unprotected(vec![1]));
        }).id();
        if history_only {
            source.entry_mut(adopted).unwrap().edit_tracking(|e| {
                e.as_mut().remove_attachment_by_name("adopted.bin");
            });
        }
        source.entry_mut(old).unwrap().remove();
        source.deleted_objects.insert(old.uuid(), Some("2025-01-06T00:00:00".parse().unwrap()));
        source.entry_mut(replacement).unwrap()
            .add_attachment("replacement.bin", Value::unprotected(vec![2]));
        stamp(&mut source, replacement, 5);
        dest.merge(&source).unwrap();
        stages(&dest, |db| {
            assert!(db.entry(old).is_none());
            let entry = db.entry(adopted).unwrap();
            let version = if history_only { entry.historical(0).unwrap() } else { entry };
            assert_eq!(files(&version), [("adopted.bin".to_owned(), vec![1], false)]);
            assert_eq!(files(&db.entry(replacement).unwrap()),
                [("replacement.bin".to_owned(), vec![2], false)]);
            assert_eq!(db.num_attachments(), 2);
        });
    }
}

#[test]
fn reused_attachment_id_preserves_current_and_history_content() {
    let (mut dest, _, first) = fork(|e| {
        e.add_attachment("c.bin", Value::unprotected(vec![7]));
    });
    let second = dest.root_mut().add_entry().edit(|e| {
        e.add_attachment("c.bin", Value::unprotected(vec![7]));
    }).id();
    let edited = dest.root_mut().add_entry().id();
    stamp(&mut dest, second, 1);
    stamp(&mut dest, edited, 1);
    assert_eq!(dest.num_attachments(), 2);
    let mut source = reopen(&dest);
    source.entry_mut(second).unwrap().remove();
    source.deleted_objects.insert(second.uuid(), Some("2025-01-06T00:00:00".parse().unwrap()));
    source.entry_mut(edited).unwrap().add_attachment("d.bin", Value::unprotected(vec![9]));
    stamp(&mut source, edited, 2);
    tracked(&mut source, edited, "later", 3);
    dest.merge(&source).unwrap();
    stages(&dest, |db| {
        assert!(db.entry(second).is_none());
        assert_eq!(files(&db.entry(first).unwrap()), [("c.bin".to_owned(), vec![7], false)]);
        let entry = db.entry(edited).unwrap();
        assert_eq!(files(&entry), [("d.bin".to_owned(), vec![9], false)]);
        let snapshot = entry.history.as_ref().unwrap().get_entries().iter()
            .position(|version| version.times.last_modification == Some("2025-01-02T00:00:00".parse().unwrap())).unwrap();
        assert_eq!(files(&entry.historical(snapshot).unwrap()),
            [("d.bin".to_owned(), vec![9], false)]);
    });
}

#[test]
fn reused_attachment_id_does_not_hide_content_conflicts() {
    for same_time in [true, false] {
        let (mut dest, _, _) = fork(|e| {
            e.add_attachment("c.bin", Value::unprotected(vec![7]));
        });
        let removed = dest.root_mut().add_entry().edit(|e| {
            e.add_attachment("c.bin", Value::unprotected(vec![7]));
        }).id();
        let edited = dest.root_mut().add_entry().edit(|e| {
            e.add_attachment("d.bin", Value::unprotected(vec![7]));
        }).id();
        stamp(&mut dest, removed, 1);
        stamp(&mut dest, edited, 1);
        let mut source = reopen(&dest);
        source.entry_mut(removed).unwrap().remove();
        source.deleted_objects.insert(removed.uuid(), Some("2025-01-06T00:00:00".parse().unwrap()));
        source.entry_mut(edited).unwrap().add_attachment("d.bin", Value::unprotected(vec![9]));
        stamp(&mut source, edited, if same_time { 1 } else { 2 });
        let result = dest.merge(&source);
        if same_time {
            assert!(result.is_err());
            stages(&dest, |db| {
                assert!(db.entry(removed).is_some());
                assert_eq!(files(&db.entry(edited).unwrap()), [("d.bin".to_owned(), vec![7], false)]);
            });
        } else {
            result.unwrap();
            stages(&dest, |db| {
                let entry = db.entry(edited).unwrap();
                assert_eq!(files(&entry), [("d.bin".to_owned(), vec![9], false)]);
                assert_eq!(files(&entry.historical(0).unwrap()), [("d.bin".to_owned(), vec![7], false)]);
            });
        }
    }
}

#[test]
fn new_source_entry_history_obeys_destination_limits() {
    for versions in [0, 3] {
        for (items, bytes, retained) in [
            (Some(1), None, 1),
            (Some(0), None, 0),
            (None, Some(0), 0),
            (None, None, 3),
            (Some(-1), Some(-1), 3),
        ] {
            let (mut dest, mut source, _) = fork(|_| {});
            dest.meta.history_max_items = items;
            dest.meta.history_max_size = bytes;
            let id = source.root_mut().add_entry().edit(|e| {
                e.set_unprotected(fields::USERNAME, "v0");
                e.add_attachment("version.bin", Value::unprotected(vec![0]));
            }).id();
            stamp(&mut source, id, 2);
            for version in 1..=versions {
                source.entry_mut(id).unwrap().edit_tracking(|e| {
                    e.set_unprotected(fields::USERNAME, format!("v{version}"));
                    e.as_mut().add_attachment("version.bin", Value::unprotected(vec![version]));
                });
                stamp(&mut source, id, u32::from(version) + 2);
            }
            dest.merge(&source).unwrap();
            let kept = usize::from(versions).min(retained);
            let expected: Vec<_> = (usize::from(versions) - kept..usize::from(versions))
                .map(|version| format!("v{version}")).collect();
            stages(&dest, |db| {
                assert_eq!(history(db, id), expected);
                assert_eq!(user(db, id), format!("v{versions}"));
                assert_eq!(files(&db.entry(id).unwrap()),
                    [("version.bin".to_owned(), vec![versions], false)]);
                assert_eq!(db.num_attachments(), kept + 1);
            });
        }
    }
}

#[test]
fn custom_icon_references_are_rebuilt() {
    let (mut dest, mut source, id) = fork(|_| {});
    // 源库里图标只被历史第 0 版引用；合并后该版本排在第 1 位
    source
        .entry_mut(id)
        .unwrap()
        .set_icon_custom_new(vec![9, 9]);
    set(&mut source, id, "s2", 2);
    source.entry_mut(id).unwrap().edit_tracking(|e| {
        e.set_unprotected(fields::USERNAME, "s3");
        e.as_mut().set_icon_none();
    });
    stamp(&mut source, id, 3);
    tracked(&mut dest, id, "d4", 4);
    merge_saved("icon", &mut dest, &source);
    stages(&dest, |db| {
        assert_eq!(history(db, id), ["base", "s2", "s3"]);
        let entry = db.entry(id).unwrap();
        let icon = entry.historical(1).unwrap().custom_icon().unwrap().id();
        let icon = db.custom_icon(icon).unwrap();
        assert_eq!(icon.entries(false).count(), 0);
        let users: Vec<_> = icon
            .entries(true)
            .map(|version| version.get_username().unwrap().to_owned())
            .collect();
        assert_eq!(users, ["s2"]);
        assert_eq!(icon.groups().count(), 0);
    });
    // 删除图标靠反向引用找到版本；引用错了这里会留下悬空图标
    let icon = dest.iter_all_custom_icons().next().unwrap().id();
    dest.custom_icon_mut(icon).unwrap().remove();
    stages(&dest, |db| {
        let entry = db.entry(id).unwrap();
        assert!(entry.historical(1).unwrap().custom_icon().is_none());
        assert_eq!(db.num_custom_icons(), 0);
    });
}

#[test]
fn newer_source_times_are_taken() {
    let (mut dest, mut source, id) = fork(|_| {});
    set(&mut dest, id, "dest", 2);
    {
        let mut entry = source.entry_mut(id).unwrap();
        entry.times.expires = Some(true);
        entry.times.expiry = Some("2025-02-01T00:00:00".parse().unwrap());
    }
    set(&mut source, id, "source", 3);
    merge_saved("times", &mut dest, &source);
    stages(&dest, |db| {
        let entry = db.entry(id).unwrap();
        assert_eq!(entry.times.expires, Some(true));
        assert_eq!(
            entry.times.expiry,
            Some("2025-02-01T00:00:00".parse().unwrap())
        );
        assert_eq!(entry.historical(0).unwrap().times.expires, Some(false));
    });
}

#[test]
fn merged_history_respects_limits_and_drops_unreferenced_content() {
    let (mut dest, mut source, id) = fork(|e| {
        e.add_attachment("old.bin", Value::unprotected(vec![1]));
    });
    dest.meta.history_max_items = Some(1);
    for (db, name, day) in [(&mut dest, "d2", 2), (&mut source, "s3", 3)] {
        db.entry_mut(id).unwrap().edit_tracking(|e| {
            e.set_unprotected(fields::USERNAME, name);
            e.as_mut().remove_attachment_by_name("old.bin");
        });
        stamp(db, id, day);
    }
    assert_eq!(dest.num_attachments(), 1);
    merge_saved("limits", &mut dest, &source);
    stages(&dest, |db| {
        assert_eq!(user(db, id), "s3");
        assert_eq!(history(db, id), ["d2"]);
        assert_eq!(db.num_attachments(), 0);
    });
}

#[test]
fn deletions_and_moves_follow_the_later_change() {
    let mut db = Database::new();
    db.config.kdf_config = KdfConfig::Aes { rounds: 1_000 };
    let group = db.root_mut().add_group().id();
    let mut ids = Vec::new();
    for name in [
        "gone-in-dest",
        "back-from-source",
        "kept-in-dest",
        "gone-in-source",
        "moved",
    ] {
        let id = db
            .root_mut()
            .add_entry()
            .edit(|e| {
                e.set_unprotected(fields::USERNAME, name);
            })
            .id();
        stamp(&mut db, id, 1);
        db.entry_mut(id).unwrap().times.location_changed =
            Some("2025-01-01T00:00:00".parse().unwrap());
        ids.push(id);
    }
    let (mut dest, mut source) = (reopen(&db), reopen(&db));
    let delete = |db: &mut Database, id: EntryId, day: u32| {
        db.entry_mut(id).unwrap().remove();
        let time = format!("2025-01-{day:02}T00:00:00").parse().unwrap();
        db.deleted_objects.insert(id.uuid(), Some(time));
    };
    // 目的库删除晚于源的修改：不再加回
    set(&mut source, ids[0], "edited", 2);
    delete(&mut dest, ids[0], 3);
    // 目的库删除早于源的修改：连同历史加回
    delete(&mut dest, ids[1], 2);
    tracked(&mut source, ids[1], "edited", 3);
    // 源删除早于目的库的修改：保留
    delete(&mut source, ids[2], 2);
    set(&mut dest, ids[2], "edited", 3);
    // 源删除晚于目的库的修改：删除并带上墓碑
    set(&mut dest, ids[3], "edited", 2);
    delete(&mut source, ids[3], 3);
    // 源移动较晚：目的库跟随
    {
        let mut entry = source.entry_mut(ids[4]).unwrap();
        entry.move_to(group).unwrap();
        entry.times.location_changed = Some("2025-01-03T00:00:00".parse().unwrap());
    }
    merge_saved("deletions", &mut dest, &source);
    stages(&dest, |db| {
        assert!(db.entry(ids[0]).is_none());
        assert_eq!(user(db, ids[1]), "edited");
        assert_eq!(history(db, ids[1]), ["back-from-source"]);
        // 加回来的条目不能还留着墓碑，否则下一次同步又会删掉它
        assert!(!db.deleted_objects.contains_key(&ids[1].uuid()));
        assert_eq!(user(db, ids[2]), "edited");
        assert!(db.entry(ids[3]).is_none());
        assert!(db.deleted_objects.contains_key(&ids[3].uuid()));
        assert_eq!(db.entry(ids[4]).unwrap().parent().id(), group);
    });
}

#[test]
fn later_move_in_destination_is_not_a_content_conflict() {
    let (mut dest, mut source, id) = fork(|_| {});
    for db in [&mut dest, &mut source] {
        db.entry_mut(id).unwrap().times.location_changed =
            Some("2025-01-01T00:00:00".parse().unwrap());
    }
    tracked(&mut source, id, "s2", 2);
    let mut moved = reopen(&source);
    let group = moved.root_mut().add_group().id();
    {
        let mut entry = moved.entry_mut(id).unwrap();
        entry.move_to(group).unwrap();
        entry.times.location_changed = Some("2025-01-03T00:00:00".parse().unwrap());
    }
    // 只移动、内容和修改时间都没变：不是冲突，也不重复记历史
    moved.merge(&source).unwrap();
    assert_eq!(moved.entry(id).unwrap().parent().id(), group);
    assert_eq!(history(&moved, id), ["base"]);
    // 移动之后对方又改了内容：位置留在目的库，内容取较新的
    tracked(&mut source, id, "s4", 4);
    moved.merge(&source).unwrap();
    stages(&moved, |db| {
        assert_eq!(db.entry(id).unwrap().parent().id(), group);
        assert_eq!(user(db, id), "s4");
        assert_eq!(history(db, id), ["base", "s2"]);
    });
}

#[test]
fn failed_merge_leaves_destination_untouched() {
    let mut db = Database::new();
    db.config.kdf_config = KdfConfig::Aes { rounds: 1_000 };
    let mut ids = Vec::new();
    for index in 0..8 {
        let id = db
            .root_mut()
            .add_entry()
            .edit(|e| {
                e.set_unprotected(fields::USERNAME, format!("e{index}"));
            })
            .id();
        stamp(&mut db, id, 1);
        ids.push(id);
    }
    let (mut dest, mut source) = (reopen(&db), reopen(&db));
    for &id in &ids[1..] {
        tracked(&mut source, id, "source", 2);
    }
    // 改了内容却没更新修改时间：合并必须报错
    source
        .entry_mut(ids[0])
        .unwrap()
        .set_unprotected(fields::USERNAME, "untimed");
    let error = dest.merge(&source).unwrap_err();
    assert!(format!("{error:?}").contains("EntryModificationTimeNotUpdated"));
    for (index, &id) in ids.iter().enumerate() {
        assert_eq!(user(&dest, id), format!("e{index}"));
        assert!(history(&dest, id).is_empty());
    }
}

#[test]
fn three_replicas_converge_whatever_the_order() {
    let (a, b, id) = fork(|_| {});
    let c = reopen(&a);
    let (mut a, mut b, mut c) = (a, b, c);
    set(&mut a, id, "a2", 2);
    set(&mut b, id, "b3", 3);
    set(&mut c, id, "c4", 4);
    let state = |db: &Database| (user(db, id), history(db, id));
    let expected = ("c4".to_owned(), vec!["a2".to_owned(), "b3".to_owned()]);

    // a 先收齐，再回传
    let (mut a1, mut b1, mut c1) = (reopen(&a), reopen(&b), reopen(&c));
    a1.merge(&b1).unwrap();
    a1.merge(&c1).unwrap();
    b1.merge(&a1).unwrap();
    // c 的当前版本和 a 相同，只差历史：这一步也要把历史带过来
    merge_saved("relay", &mut c1, &a1);
    // 换一个顺序：c 先收齐，b 经 c 拿到 a 的版本，a 最后
    let (mut a2, mut b2, mut c2) = (reopen(&a), reopen(&b), reopen(&c));
    c2.merge(&a2).unwrap();
    c2.merge(&b2).unwrap();
    b2.merge(&c2).unwrap();
    a2.merge(&b2).unwrap();
    for db in [&a1, &b1, &c1, &a2, &b2, &c2] {
        stages(db, |db| assert_eq!(state(db), expected));
    }
}

#[test]
fn one_and_ten_thousand_entries_merge_time_is_reported() {
    for count in [1_000, 10_000] {
        let mut db = Database::new();
        db.config.kdf_config = KdfConfig::Aes { rounds: 1_000 };
        let mut ids = Vec::new();
        for index in 0..count {
            let id = db
                .root_mut()
                .add_entry()
                .edit(|e| {
                    e.set_unprotected(fields::USERNAME, format!("e{index}"));
                })
                .id();
            stamp(&mut db, id, 1);
            ids.push(id);
        }
        let changed = count / 10;
        let (mut dest, mut source) = (reopen(&db), reopen(&db));
        for &id in &ids[..changed] {
            tracked(&mut source, id, "edited", 2);
        }
        let started = std::time::Instant::now();
        let log = dest.merge(&source).unwrap();
        // 只报告，不设门槛：机器不同数字不同
        println!(
            "merge of {count} entries with {changed} changed: {} ms",
            started.elapsed().as_millis()
        );
        assert_eq!(log.events.len(), changed);
        assert_eq!(user(&dest, ids[0]), "edited");
        assert_eq!(history(&dest, ids[0]), ["e0"]);
        assert_eq!(user(&dest, ids[count - 1]), format!("e{}", count - 1));
    }
}
