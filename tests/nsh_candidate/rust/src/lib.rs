//! K091–K093 合成实验的 `keex/vault` 模块。原生端在本进程里持有密码库（`native.rs`）；
//! Web 端把密码库留在 K070 的 Worker 里，这里只转发最小请求（`web.rs`）。
use std::sync::atomic::AtomicU32;

use nsh_core::prelude::*;

mod controls;
#[cfg(test)]
mod focus_contract;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::{host_revoke, VaultSession};
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
use web::VaultSession;

const SENTINEL: &str = "SYNTHETIC-K092-PRIVATE-BOUNDARY";

static NEXT_BINDING: AtomicU32 = AtomicU32::new(1);
const FIXTURE: &[u8] = include_bytes!("../../../fixtures/kdbx/v41-vault-edit2.kdbx");
const BUDGET: u64 = 128 * 1024 * 1024;
const LIMIT: u32 = 50;

fn fixture(sample: &str) -> Result<&'static [u8], String> {
    match sample {
        "baseline" => Ok(FIXTURE),
        "scale-1000" => Ok(include_bytes!(
            "../../../fixtures/kdbx/m41-scale-1000-small.kdbx"
        )),
        "scale-10000" => Ok(include_bytes!(
            "../../../fixtures/kdbx/m41-scale-10000-small.kdbx"
        )),
        _ => Err("INVALID_SAMPLE".into()),
    }
}

#[derive(Clone, JsObject)]
pub struct Ticket {
    pub binding: u32,
    pub epoch: u32,
}

#[derive(Clone, JsObject)]
pub struct Summary {
    pub id: String,
    pub title: String,
}

#[derive(Clone, JsObject)]
pub struct PageResult {
    pub rows: Vec<Summary>,
    pub core_ms: f64,
}

#[native_module("keex/vault")]
fn native(registry: &mut Registry) {
    registry.class::<VaultSession>();
}
