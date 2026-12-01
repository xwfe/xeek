//! 原生宿主直调撤权：单独的测试进程，避免进程级撤权代数影响其他用例。

use keex_nsh_slice::{host_revoke, VaultSession};

#[test]
fn host_revoke_rejects_issued_tickets_until_relock() {
    let mut session = VaultSession::new();
    let mut other = VaultSession::new();
    let ticket = session.begin_unlock();
    let other_ticket = other.begin_unlock();
    assert_eq!(
        session.sensitive_error(ticket.clone()).unwrap_err(),
        "LOCKED_OR_BUSY"
    );
    host_revoke();
    assert_eq!(
        session.sensitive_error(ticket).unwrap_err(),
        "STALE_SESSION"
    );
    assert_eq!(
        other.sensitive_error(other_ticket).unwrap_err(),
        "STALE_SESSION"
    );
    let fresh = session.begin_unlock();
    assert_eq!(
        session.sensitive_error(fresh).unwrap_err(),
        "LOCKED_OR_BUSY"
    );
}
