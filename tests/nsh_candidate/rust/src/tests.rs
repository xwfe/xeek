use super::*;
use crate::FIXTURE;
use std::time::Instant;

const PASSWORD: &str = "keex-synthetic-V41-VAULT";

#[test]
fn receipt_rollback_after_two_pending_copies_does_not_leave_dangling_reference() {
    let session = VaultSession::new();
    let permit = OutputPermit {
        generation: session.generation.clone(), epoch: session.epoch,
        host: host_generation(), revocation: host_revocation(),
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-double-rollback-{}-{}", std::process::id(), session.binding
    ));
    fs::create_dir_all(&root).unwrap();
    let receipt = root.join("receipt-baseline.json");
    let first_copy = root.join("first.kdbx");
    let second_copy = root.join("second.kdbx");
    let first_receipt = serde_json::json!({"copy": "first.kdbx", "entry": "synthetic", "sample": "baseline"}).to_string();
    let second_receipt = serde_json::json!({"copy": "second.kdbx", "entry": "synthetic", "sample": "baseline"}).to_string();
    let mut first = permit.write_copy(&first_copy, b"first", || Ok(())).unwrap();
    first.commit(&permit, &receipt, first_receipt.as_bytes()).unwrap();
    let mut second = permit.write_copy(&second_copy, b"second", || Ok(())).unwrap();
    second.commit(&permit, &receipt, second_receipt.as_bytes()).unwrap();
    assert_eq!(first.rollback("STALE_SESSION".into()), "STALE_SESSION");
    assert!(!first_copy.exists());
    assert_eq!(fs::read(&receipt).unwrap(), second_receipt.as_bytes());
    assert_eq!(second.rollback("STALE_SESSION".into()), "STALE_SESSION");
    let state = (first_copy.exists(), second_copy.exists(), receipt.exists());
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(state, (false, false, false));
}

#[test]
fn receipt_rollback_restores_only_a_live_referenced_file() {
    for previous_kind in ["file", "missing", "directory"] {
        let session = VaultSession::new();
        let permit = OutputPermit {
            generation: session.generation.clone(), epoch: session.epoch,
            host: host_generation(), revocation: host_revocation(),
        };
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
            "target/test-previous-copy-{}-{}", std::process::id(), session.binding
        ));
        fs::create_dir_all(&root).unwrap();
        let previous_copy = root.join("previous.kdbx");
        match previous_kind {
            "file" => fs::write(&previous_copy, b"previous").unwrap(),
            "directory" => fs::create_dir(&previous_copy).unwrap(),
            _ => (),
        }
        let receipt = root.join("receipt-baseline.json");
        let previous = serde_json::json!({"copy": "previous.kdbx", "entry": "synthetic", "sample": "baseline"}).to_string();
        fs::write(&receipt, previous.as_bytes()).unwrap();
        let copy = root.join("new.kdbx");
        let mut pending = permit.write_copy(&copy, b"new", || Ok(())).unwrap();
        pending.commit(&permit, &receipt, br#"{"copy":"new.kdbx"}"#).unwrap();
        pending.discard().unwrap();
        let state = (copy.exists(), fs::read(&receipt).ok());
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(state, (false, if previous_kind == "file" { Some(previous.into_bytes()) } else { None }));
    }
}

#[test]
fn older_copy_rollback_preserves_newer_committed_receipt() {
    for old_receipt in [None, Some(b"original receipt".as_slice())] {
    for later_receipt in [None, Some(b"".as_slice()), Some(b"second receipt".as_slice())] {
        let session = VaultSession::new();
        let permit = OutputPermit {
            generation: session.generation.clone(), epoch: session.epoch,
            host: host_generation(), revocation: host_revocation(),
        };
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
            "target/test-overlap-{}-{}", std::process::id(), session.binding
        ));
        fs::create_dir_all(&root).unwrap();
        let receipt = root.join("receipt-baseline.json");
        if let Some(bytes) = old_receipt { fs::write(&receipt, bytes).unwrap(); }
        let first_copy = root.join("first.kdbx");
        let mut first = permit.write_copy(&first_copy, b"first", || Ok(())).unwrap();
        let gate = Arc::new(DeliveryGate::default());
        let worker_gate = gate.clone();
        let worker_permit = permit.clone();
        let worker_receipt = receipt.clone();
        let worker = std::thread::spawn(move || {
            first.commit(&worker_permit, &worker_receipt, b"first receipt").unwrap();
            worker_gate.pause();
            first.finish(&worker_permit)
        });
        gate.wait_entered().unwrap();
        let second_copy = root.join("second.kdbx");
        if let Some(bytes) = later_receipt {
            let mut second = permit.write_copy(&second_copy, b"second", || Ok(())).unwrap();
            second.commit(&permit, &receipt, bytes).unwrap();
            second.finish(&permit).unwrap();
        } else {
            fs::remove_file(&receipt).unwrap();
        }
        host_revoke();
        gate.release();
        assert_eq!(worker.join().unwrap(), Err("STALE_SESSION".into()));
        let state = (first_copy.exists(), second_copy.exists(), fs::read(&receipt).ok());
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(state, (false, later_receipt.is_some(), later_receipt.map(<[u8]>::to_vec)));
    }
    }
}

#[test]
fn atomic_receipt_rejects_before_rename_without_partial_output() {
    let session = VaultSession::new();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-atomic-failure-{}-{}", std::process::id(), session.binding
    ));
    fs::create_dir_all(&root).unwrap();
    let path = root.join("receipt.json");
    fs::write(&path, b"original").unwrap();
    let checks = std::cell::Cell::new(0);
    let result = atomic_receipt(&path, b"replacement", || {
        checks.set(checks.get() + 1);
        if checks.get() == 4 { Err("STALE_SESSION".into()) } else { Ok(()) }
    });
    assert_eq!(result, Err("STALE_SESSION".into()));
    assert_eq!(fs::read(&path).unwrap(), b"original");
    assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
    atomic_receipt(&path, b"", || Ok(())).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"");
    assert_eq!(atomic_receipt(&root.join("missing/receipt.json"), b"data", || Ok(())), Err("SAVE_IO".into()));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
#[cfg(unix)]
fn receipt_replacement_does_not_truncate_existing_inode() {
    let session = VaultSession::new();
    let permit = OutputPermit {
        generation: session.generation.clone(), epoch: session.epoch,
        host: host_generation(), revocation: host_revocation(),
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-atomic-{}-{}", std::process::id(), session.binding
    ));
    let copy = root.join("copy.kdbx");
    let mut pending = permit.write_copy(&copy, b"synthetic copy", || Ok(())).unwrap();
    let old = root.join("old.json");
    let receipt = root.join("receipt.json");
    fs::write(&old, b"original receipt").unwrap();
    fs::hard_link(&old, &receipt).unwrap();
    pending.commit(&permit, &receipt, b"replacement").unwrap();
    pending.finish(&permit).unwrap();
    let original = fs::read(&old).unwrap();
    assert_eq!(fs::read(&receipt).unwrap(), b"replacement");
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(original, b"original receipt");
}

#[test]
fn rollback_failure_preserves_stale_error_and_unrelated_files() {
    let session = VaultSession::new();
    let permit = OutputPermit {
        generation: session.generation.clone(), epoch: session.epoch,
        host: host_generation(), revocation: host_revocation(),
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-rollback-{}-{}", std::process::id(), session.binding
    ));
    let copy = root.join("new/copy.kdbx");
    let mut pending = permit.write_copy(&copy, b"synthetic copy", || Ok(())).unwrap();
    let sentinel = root.join("new/sentinel.txt");
    fs::write(&sentinel, b"unrelated").unwrap();
    host_revoke();
    let result = pending.commit(&permit, &root.join("receipt.json"), b"receipt");
    assert!(!copy.exists());
    assert_eq!(fs::read(&sentinel).unwrap(), b"unrelated");
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(result, Err("STALE_SESSION".into()));
}

#[test]
fn receipt_written_before_host_revocation_is_not_delivered() {
    for old_receipt in [None, Some(b"original receipt".as_slice())] {
        let session = VaultSession::new();
        let permit = OutputPermit {
            generation: session.generation.clone(), epoch: session.epoch,
            host: host_generation(), revocation: host_revocation(),
        };
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
            "target/test-receipt-{}-{}", std::process::id(), session.binding
        ));
        fs::create_dir_all(&root).unwrap();
        let receipt = root.join("receipt.json");
        if let Some(bytes) = old_receipt { fs::write(&receipt, bytes).unwrap(); }
        let copy = root.join("new/nested/copy.kdbx");
        let mut pending = permit.write_copy(&copy, b"synthetic copy", || Ok(())).unwrap();
        let gate = Arc::new(DeliveryGate::default());
        let worker_gate = gate.clone();
        let worker_receipt = receipt.clone();
        let worker = std::thread::spawn(move || {
            let result = pending.commit(&permit, &worker_receipt, b"new receipt");
            worker_gate.pause();
            result.and_then(|_| pending.finish(&permit))
        });
        gate.wait_entered().unwrap();
        assert_eq!(fs::read(&receipt).unwrap(), b"new receipt");
        host_revoke();
        gate.release();
        let result = worker.join().unwrap();
        let state = (copy.exists(), root.join("new").exists(), fs::read(&receipt).ok());
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(result, Err("STALE_SESSION".into()));
        assert_eq!(state, (false, false, old_receipt.map(<[u8]>::to_vec)));
    }
}

#[test]
fn preparing_copy_directory_rechecks_lock_and_host_revocation() {
    for revoke_host in [false, true] {
        let mut session = VaultSession::new();
        let permit = OutputPermit {
            generation: session.generation.clone(),
            epoch: session.epoch,
            host: host_generation(),
            revocation: host_revocation(),
        };
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
            "target/test-copy-{}-{}", std::process::id(), session.binding
        ));
        fs::create_dir_all(&dir).unwrap();
        let receipt = dir.join("receipt-baseline.json");
        fs::write(&receipt, b"original receipt").unwrap();
        let copy = dir.join("copy.kdbx");
        let result = permit.write_copy(&copy, b"synthetic copy", || {
            fs::create_dir_all(&dir)?;
            if revoke_host { host_revoke(); } else { session.lock(); }
            Ok(())
        }).map(|mut pending| pending.commit(&permit, &receipt, b"new receipt")).and_then(|result| result);
        let exists = copy.exists();
        let unchanged = fs::read(&receipt).unwrap() == b"original receipt";
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!((result, exists, unchanged), (Err("STALE_SESSION".into()), false, true), "host={revoke_host}");
    }
}

#[test]
fn copy_writer_handles_empty_bytes_collision_and_io_failure() {
    let mut session = VaultSession::new();
    let permit = OutputPermit {
        generation: session.generation.clone(),
        epoch: session.epoch,
        host: host_generation(),
        revocation: host_revocation(),
    };
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-writer-{}-{}", std::process::id(), session.binding
    ));
    fs::create_dir_all(&dir).unwrap();
    let copy = dir.join("copy.kdbx");
    let receipt = dir.join("receipt.json");
    for bytes in [b"synthetic copy".as_slice(), b"".as_slice()] {
        let mut pending = permit.write_copy(&copy, bytes, || Ok(())).unwrap();
        pending.commit(&permit, &receipt, b"receipt").unwrap();
        pending.finish(&permit).unwrap();
        assert_eq!(fs::read(&copy).unwrap(), bytes);
        assert_eq!(fs::read(&receipt).unwrap(), b"receipt");
        assert_eq!(permit.write_copy(&copy, b"replacement", || Ok(())).err().as_deref(), Some("SAVE_IO"));
        assert_eq!(fs::read(&copy).unwrap(), bytes);
        assert_eq!(fs::read(&receipt).unwrap(), b"receipt");
        fs::remove_file(&copy).unwrap();
    }
    assert_eq!(permit.write_copy(&copy, b"copy", || Ok(())).unwrap().commit(&permit, &dir, b"receipt"), Err("SAVE_IO".into()));
    assert!(!copy.exists());
    assert_eq!(fs::read(&receipt).unwrap(), b"receipt");
    session.lock();
    assert_eq!(permit.write_copy(&copy, b"copy", || panic!("stale preparation")).err().as_deref(), Some("STALE_SESSION"));
    assert!(!copy.exists());
    assert_eq!(fs::read(&receipt).unwrap(), b"receipt");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn completed_copy_is_discarded_if_lock_precedes_accept() {
    for revoke_host in [false, true] {
    for before_accept in [false, true] {
    for existing_directory in [false, true] {
    let mut session = VaultSession::new();
    let ticket = session.ticket();
    let permit = OutputPermit {
        generation: session.generation.clone(),
        epoch: session.epoch,
        host: host_generation(),
        revocation: host_revocation(),
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-completed-{}-{}", std::process::id(), session.binding
    ));
    fs::create_dir_all(&root).unwrap();
    let receipt = root.join("receipt.json");
    fs::write(&receipt, b"original receipt").unwrap();
    let dir = root.join("new/nested");
    if existing_directory { fs::create_dir_all(&dir).unwrap(); }
    let copy = dir.join("copy.kdbx");
    let mut pending = permit.write_copy(&copy, b"synthetic copy", || Ok(())).unwrap();
    assert!(copy.exists());
    assert_eq!(fs::read(&receipt).unwrap(), b"original receipt");
    if !before_accept { session.accept(&ticket, opened()).unwrap(); }
    if revoke_host { host_revoke(); } else { session.lock(); }
    if before_accept {
        assert_eq!(session.accept(&ticket, opened()).err().as_deref(), Some("STALE_SESSION"));
        pending.discard().unwrap();
    } else {
        assert_eq!(pending.commit(&permit, &receipt, b"new receipt"), Err("STALE_SESSION".into()));
    }
    let state = (copy.exists(), root.join("new").exists(), fs::read(&receipt).unwrap());
    fs::remove_dir_all(&root).unwrap();
    assert_eq!(state, (false, existing_directory, b"original receipt".to_vec()));
    }
    }
    }
}

#[test]
fn queued_copy_rejects_host_revocation_on_writer_thread() {
    let session = VaultSession::new();
    let permit = OutputPermit {
        generation: session.generation.clone(),
        epoch: session.epoch,
        host: host_generation(),
        revocation: host_revocation(),
    };
    host_revoke();
    let result = std::thread::spawn(move || permit.run(|| Ok("copy written"))).join().unwrap();
    assert_eq!(result, Err("STALE_SESSION".into()));
}

fn opened() -> Vault {
    Vault::open(FIXTURE, PASSWORD, None, BUDGET).unwrap()
}

#[test]
fn normal_page_search_field_edit_save() {
    let mut vault = opened();
    let page = vault.page("", 0, 2);
    assert_eq!(page.len(), 2);
    assert_ne!(page[0].id, vault.page("", 2, 2)[0].id);
    assert!(vault.page("impossible-title-k091", 0, 2).is_empty());
    assert!(vault.page("", usize::MAX, 2).is_empty());
    assert!(vault
        .page(&page[0].title, 0, 50)
        .iter()
        .any(|row| row.id == page[0].id));
    vault.field(&page[0].id, "UserName").unwrap();
    vault
        .set_username(&page[0].id, "synthetic-nsh-edit")
        .unwrap();
    let bytes = vault.save(PASSWORD, None).unwrap();
    let reopened = Vault::open(&bytes, PASSWORD, None, BUDGET).unwrap();
    assert_eq!(
        reopened.field(&page[0].id, "UserName").unwrap(),
        "synthetic-nsh-edit"
    );
}

#[test]
fn wrong_password_budget_and_missing_field() {
    assert!(Vault::open(FIXTURE, "wrong-synthetic", None, BUDGET).is_err());
    assert!(Vault::open(
        include_bytes!("../../../fixtures/kdbx/r41-argon2-huge.kdbx"),
        PASSWORD,
        None,
        1
    )
    .is_err());
    let vault = opened();
    let id = vault.page("", 0, 1).remove(0).id;
    assert!(vault.field(&id, "missing-k091").is_err());
    assert!(vault.field("not-a-uuid", "UserName").is_err());
}

#[test]
fn cancel_and_lock_reject_worker_completion_and_old_binding() {
    let mut session = VaultSession::new();
    let pending_unlock = session.begin_unlock();
    session.lock();
    assert_eq!(
        session.accept(&pending_unlock, opened()).err().unwrap(),
        "STALE_SESSION"
    );
    let ticket = session.ticket();
    session.accept(&ticket, opened()).unwrap();
    let worker_vault = session.take(&ticket).unwrap();
    assert_eq!(session.take(&ticket).err().unwrap(), "LOCKED_OR_BUSY");
    session.lock();
    assert_eq!(
        session.accept(&ticket, worker_vault).err().unwrap(),
        "STALE_SESSION"
    );
    assert!(session.vault.is_none());
    assert_eq!(
        VaultSession::new().check(&session.ticket()).err().unwrap(),
        "STALE_SESSION"
    );
}

#[test]
fn host_revoke_rejects_issued_tickets_without_lock_call() {
    let mut session = VaultSession::new();
    let ticket = session.begin_unlock();
    session.accept(&ticket, opened()).unwrap();
    host_revoke();
    assert_eq!(session.check(&ticket).unwrap_err(), "STALE_SESSION");
    let worker_vault = session.vault.take().unwrap();
    assert_eq!(
        session.accept(&ticket, worker_vault).err().unwrap(),
        "STALE_SESSION"
    );
    assert!(session.vault.is_none());
    let fresh = session.begin_unlock();
    assert_ne!(fresh.epoch, ticket.epoch);
    session.check(&fresh).unwrap();
    assert_eq!(session.check(&ticket).unwrap_err(), "STALE_SESSION");
}

#[test]
fn sample_switch_revokes_ticket_and_invalid_selection_is_rejected() {
    let mut session = VaultSession::new();
    let ticket = session.begin_unlock();
    session.accept(&ticket, opened()).unwrap();
    session.select_sample("scale-1000".into()).unwrap();
    assert_eq!(session.check(&ticket).unwrap_err(), "STALE_SESSION");
    assert!(session.vault.is_none());
    assert!(session.select_sample("../../unregistered".into()).is_err());
    assert_eq!(session.sample, "scale-1000");
}

#[test]
fn inactive_sessions_cannot_unlock_or_copy_and_errors_are_redacted() {
    let mut session = VaultSession::new();
    let ticket = session.begin_unlock();
    session.accept(&ticket, opened()).unwrap();
    assert_eq!(
        session.sensitive_error(ticket.clone()).unwrap_err(),
        "FIELD_NOT_FOUND"
    );
    session.copy_sentinel(ticket.clone()).unwrap();
    assert_eq!(session.clipboard_status(), "owned");
    session.set_active(false);
    assert_eq!(session.clipboard_status(), "empty");
    assert_eq!(session.check(&ticket).unwrap_err(), "STALE_SESSION");
    let pending = session.begin_unlock();
    assert_eq!(session.check(&pending).unwrap_err(), "SESSION_INACTIVE");
    assert!(session.copy_sentinel(pending).is_err());
    session.set_active(true);
    assert!(session.vault.is_none());
    assert_eq!(session.check(&ticket).unwrap_err(), "STALE_SESSION");
    assert!(session.arm_barrier("invalid".into()).is_err());
    session.arm_barrier("read".into()).unwrap();
    assert!(session.arm_barrier("save".into()).is_err());
    session.release_barrier();
    session.arm_barrier("save".into()).unwrap();
    session.release_barrier();
}

#[test]
fn synthetic_scale_measurements() {
    for (count, data, password) in [
        (
            1000,
            include_bytes!("../../../fixtures/kdbx/m41-scale-1000-small.kdbx").as_slice(),
            "keex-synthetic-M41-SCALE-1000-SMALL",
        ),
        (
            10000,
            include_bytes!("../../../fixtures/kdbx/m41-scale-10000-small.kdbx").as_slice(),
            "keex-synthetic-M41-SCALE-10000-SMALL",
        ),
    ] {
        let start = Instant::now();
        let vault = Vault::open(data, password, None, BUDGET).unwrap();
        let unlock = start.elapsed();
        let start = Instant::now();
        let first = vault.page("", 0, 50);
        let first_time = start.elapsed();
        let start = Instant::now();
        assert!(vault.page("impossible-title-k091", 0, 50).is_empty());
        let search = start.elapsed();
        assert_eq!(first.len(), 50);
        assert_eq!(vault.page("", 0, count + 100).len(), count);
        println!(
            "scale entries={count} unlock_ms={:.3} page50_ms={:.3} search_miss_ms={:.3}",
            unlock.as_secs_f64() * 1000.0,
            first_time.as_secs_f64() * 1000.0,
            search.as_secs_f64() * 1000.0
        );
    }
}
