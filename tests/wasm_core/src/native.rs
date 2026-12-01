//! 原生的壳：C ABI，给 Dart FFI 和 Swift 用。约定：返回 0 成功；失败时 keex_last_error 给出原因。
//! 指针都由调用方保证有效；这里只有合成数据的实验，不是生产接口。
use crate::core::{https_host, kdf_memory_bytes, Caller, Login, Vault};
use std::{
    cell::RefCell,
    ffi::{c_char, CStr, CString},
    panic::{catch_unwind, AssertUnwindSafe},
    ptr, slice,
};

thread_local! {
    static LAST_ERROR: RefCell<CString> = RefCell::new(CString::default());
}

fn fail(message: String) -> i32 {
    let text = CString::new(message.replace('\0', " ")).unwrap_or_default();
    LAST_ERROR.with(|slot| *slot.borrow_mut() = text);
    1
}

/// panic 穿过 C ABI 是未定义行为，主程序也不该因为核心的一个错误被带走，所以都接住转成错误码。
/// 内存真的不够时 Rust 直接中止，接不住：这要靠打开前的预算检查和独立进程。
fn guarded(body: impl FnOnce() -> Result<(), String>) -> i32 {
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(Ok(())) => 0,
        Ok(Err(message)) => fail(message),
        Err(_) => fail("PANIC: core panicked".to_owned()),
    }
}

unsafe fn text<'a>(value: *const c_char) -> Result<&'a str, String> {
    CStr::from_ptr(value).to_str().map_err(|e| e.to_string())
}

/// 错误信息，属于当前线程，下一次调用前有效。
#[no_mangle]
pub extern "C" fn keex_last_error() -> *const c_char {
    LAST_ERROR.with(|slot| slot.borrow().as_ptr())
}

/// `budget` 是 KDF 内存预算（字节），0 表示不限。
///
/// # Safety
/// `data` 指向 `length` 字节，`password` 是 NUL 结尾的 UTF-8，`out` 可写。
#[no_mangle]
pub unsafe extern "C" fn keex_vault_open(data: *const u8, length: usize, password: *const c_char, budget: u64, out: *mut *mut Vault) -> i32 {
    guarded(|| {
        let vault = Vault::open(slice::from_raw_parts(data, length), text(password)?, None, budget)?;
        *out = Box::into_raw(Box::new(vault));
        Ok(())
    })
}

/// # Safety
/// `vault` 来自 keex_vault_open。返回的字符串用 keex_string_free 释放。
#[no_mangle]
pub unsafe extern "C" fn keex_vault_summary(vault: *const Vault) -> *mut c_char {
    CString::new((*vault).summary()).map_or(ptr::null_mut(), CString::into_raw)
}

/// # Safety
/// 指针要求同上。
#[no_mangle]
pub unsafe extern "C" fn keex_vault_set_username(vault: *mut Vault, entry: *const c_char, username: *const c_char) -> i32 {
    guarded(|| (*vault).set_username(text(entry)?, text(username)?))
}

/// # Safety
/// 指针要求同上。写出的字节用 keex_bytes_free 释放。
#[no_mangle]
pub unsafe extern "C" fn keex_vault_save(vault: *const Vault, password: *const c_char, out: *mut *mut u8, out_length: *mut usize) -> i32 {
    guarded(|| {
        let boxed = (*vault).save(text(password)?, None)?.into_boxed_slice();
        *out_length = boxed.len();
        *out = Box::into_raw(boxed).cast();
        Ok(())
    })
}

/// 只用来生成不同 KDF 参数的测试库。
///
/// # Safety
/// 指针要求同上。
#[no_mangle]
pub unsafe extern "C" fn keex_vault_set_kdf(vault: *mut Vault, name: *const c_char, memory_mib: u32, iterations: u32, parallelism: u32) -> i32 {
    guarded(|| (*vault).set_kdf(text(name)?, memory_mib, iterations, parallelism))
}

/// 返回字符串的接口：出错（含 panic）时返回空指针，原因在 keex_last_error。
fn guarded_text(body: impl FnOnce() -> Result<String, String>) -> *mut c_char {
    let mut value = ptr::null_mut();
    guarded(|| {
        value = CString::new(body()?).map_err(|e| e.to_string())?.into_raw();
        Ok(())
    });
    value
}

fn logins_json(logins: Vec<Login>) -> String {
    serde_json::Value::from_iter(logins.into_iter().map(|login| serde_json::json!({"id": login.id, "title": login.title, "username": login.username}))).to_string()
}

/// 文件头里写的 KDF 内存（字节），不解密。
///
/// # Safety
/// `data` 指向 `length` 字节。
#[no_mangle]
pub unsafe extern "C" fn keex_kdf_memory_bytes(data: *const u8, length: usize) -> u64 {
    kdf_memory_bytes(slice::from_raw_parts(data, length))
}

/// 原始 https 来源能用的登录候选，JSON：ID、标题、用户名。密码不在里面，选中后用 keex_vault_field 取。
///
/// # Safety
/// 指针要求同上。返回的字符串用 keex_string_free 释放。
#[no_mangle]
pub unsafe extern "C" fn keex_vault_web_logins(vault: *const Vault, origin: *const c_char) -> *mut c_char {
    guarded_text(|| Ok(logins_json((*vault).logins(&Caller::Web { origin: text(origin)? }))))
}

/// 页面 URL 使用显式 UTF-8 长度，不能在原文校验前按 NUL 截断。
///
/// # Safety
/// vault 来自 keex_vault_open；page_url 指向 length 字节，长度为 0 时可为空指针。
/// 返回字符串用 keex_string_free 释放。
#[no_mangle]
pub unsafe extern "C" fn keex_vault_page_logins(vault: *const Vault, page_url: *const u8, length: usize) -> *mut c_char {
    guarded_text(|| {
        let bytes = if length == 0 { &[] } else { slice::from_raw_parts(page_url, length) };
        let page_url = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
        Ok(logins_json((*vault).logins_for_page_url(page_url)))
    })
}

/// # Safety
/// 指针要求同上。返回的字符串用 keex_string_free 释放。
#[no_mangle]
pub unsafe extern "C" fn keex_vault_field(vault: *const Vault, entry: *const c_char, field: *const c_char) -> *mut c_char {
    guarded_text(|| (*vault).field(text(entry)?, text(field)?))
}

/// K008：给系统候选索引（Apple 的 ASCredentialIdentityStore）用的最小身份，JSON。
///
/// 密码身份是网站主机名、用户名和条目 ID；通行密钥身份另有 rpId、凭据 ID 和用户句柄（系统接口必填）。
/// 每一项都先用 logins / passkeys 复核过，所以回收站、空密码、非 https 地址和签不了名的记录不会进索引。
///
/// # Safety
/// 指针要求同上。返回的字符串用 keex_string_free 释放。
#[no_mangle]
pub unsafe extern "C" fn keex_vault_identities(vault: *const Vault) -> *mut c_char {
    guarded_text(|| {
        let vault = &*vault;
        let mut passwords = Vec::new();
        #[allow(unused_mut)]
        let mut passkeys: Vec<serde_json::Value> = Vec::new();
        for entry in vault.live_entries() {
            let id = entry.id().to_string();
            let hosts = entry.fields.keys().filter(|key| *key == "URL" || key.starts_with("KP2A_URL")).filter_map(|key| entry.get(key));
            for origin in hosts {
                let Some(host) = https_host(origin) else { continue };
                let origin = format!("https://{host}");
                if let Some(login) = vault.logins(&Caller::Web { origin: &origin }).into_iter().find(|login| login.id == id) {
                    passwords.push(serde_json::json!({"id": id, "host": host, "username": login.username}));
                }
            }
            #[cfg(feature = "passkey")]
            if let (Some(rp_id), Some(credential)) = (
                entry.get("KPEX_PASSKEY_RELYING_PARTY"),
                entry.get("KPEX_PASSKEY_GENERATED_USER_ID").or_else(|| entry.get("KPEX_PASSKEY_CREDENTIAL_ID")),
            ) {
                let request = serde_json::json!({"challenge": "AA", "rpId": rp_id}).to_string();
                let found = vault.passkeys(&format!("https://{rp_id}"), &request).unwrap_or_default();
                if let Some(login) = found.into_iter().find(|login| login.id == id) {
                    passkeys.push(serde_json::json!({
                        "id": id, "rpId": rp_id, "username": login.username, "credentialId": credential,
                        "userHandle": entry.get("KPEX_PASSKEY_USER_HANDLE").unwrap_or(""),
                    }));
                }
            }
        }
        Ok(serde_json::json!({"passwords": passwords, "passkeys": passkeys}).to_string())
    })
}

/// 这次请求能用的通行密钥，JSON 形状和 keex_vault_web_logins 一样。
///
/// # Safety
/// 指针要求同上。返回的字符串用 keex_string_free 释放。
#[cfg(feature = "passkey")]
#[no_mangle]
pub unsafe extern "C" fn keex_vault_passkeys(vault: *const Vault, origin: *const c_char, request: *const c_char) -> *mut c_char {
    guarded_text(|| Ok(logins_json((*vault).passkeys(text(origin)?, text(request)?)?)))
}

/// 用选中的条目签名，返回 WebAuthn 认证响应 JSON。`verified` 非 0 表示调用方这次真的验证过用户。
///
/// # Safety
/// 指针要求同上，`hash` 指向 `hash_length` 字节。返回的字符串用 keex_string_free 释放。
#[cfg(feature = "passkey")]
#[no_mangle]
pub unsafe extern "C" fn keex_vault_assert_passkey(vault: *const Vault, entry: *const c_char, origin: *const c_char, request: *const c_char, hash: *const u8, hash_length: usize, verified: i32) -> *mut c_char {
    guarded_text(|| (*vault).assert_passkey(text(entry)?, text(origin)?, text(request)?, slice::from_raw_parts(hash, hash_length), verified != 0))
}

/// 只改内存里的库；调用方要先 keex_vault_save 并写盘成功，再把返回的注册响应交给系统。
///
/// # Safety
/// 指针要求同上。返回的字符串用 keex_string_free 释放。
#[cfg(feature = "passkey")]
#[no_mangle]
pub unsafe extern "C" fn keex_vault_create_passkey(vault: *mut Vault, origin: *const c_char, request: *const c_char, hash: *const u8, hash_length: usize, verified: i32) -> *mut c_char {
    guarded_text(|| (*vault).create_passkey(text(origin)?, text(request)?, slice::from_raw_parts(hash, hash_length), verified != 0))
}

/// 故意 panic，验证 guarded 真的接得住。
#[no_mangle]
pub extern "C" fn keex_test_panic() -> i32 {
    guarded(|| panic!("synthetic panic"))
}

/// # Safety
/// 只释放 keex_vault_save 写出的那块内存。
#[no_mangle]
pub unsafe extern "C" fn keex_bytes_free(data: *mut u8, length: usize) {
    drop(Box::from_raw(ptr::slice_from_raw_parts_mut(data, length)));
}

/// # Safety
/// 只释放本文件里返回字符串的接口给出的指针。
#[no_mangle]
pub unsafe extern "C" fn keex_string_free(value: *mut c_char) {
    drop(CString::from_raw(value));
}

/// # Safety
/// `vault` 来自 keex_vault_open，释放后不能再用。
#[no_mangle]
pub unsafe extern "C" fn keex_vault_free(vault: *mut Vault) {
    drop(Box::from_raw(vault));
}

#[cfg(test)]
mod tests {
    use super::*;
    use keepass::{db::fields, Database};
    use serde_json::{json, Value};

    fn vault() -> Vault {
        let mut db = Database::new();
        for (title, url, password) in [
            ("web", "https://Login.Example.com/path", "p"),
            ("http", "http://plain.example.com", "p"),
            ("port", "https://port.example.com:8443/", "p"),
            ("empty", "https://empty.example.com", ""),
        ] {
            db.root_mut().add_entry().edit(|entry| {
                entry.set_unprotected(fields::TITLE, title);
                entry.set_unprotected(fields::URL, url);
                entry.set_unprotected(fields::USERNAME, "user");
                entry.set_unprotected(fields::PASSWORD, password);
            });
        }
        let bin = db.root_mut().add_group().id();
        db.meta.recyclebin_uuid = Some(bin.uuid());
        db.group_mut(bin).unwrap().add_entry().edit(|entry| {
            entry.set_unprotected(fields::URL, "https://login.example.com/");
            entry.set_unprotected(fields::PASSWORD, "p");
        });
        Vault { db }
    }

    unsafe fn json(value: *mut c_char) -> Value {
        assert!(!value.is_null(), "{:?}", CStr::from_ptr(keex_last_error()));
        let parsed = serde_json::from_str(CStr::from_ptr(value).to_str().unwrap()).unwrap();
        keex_string_free(value);
        parsed
    }

    #[test]
    fn page_url_abi_preserves_length_and_returns_only_candidates() {
        assert!(include_str!("../../mobile/ios/include/keex_core.h").contains(
            "char *keex_vault_page_logins(const KeexVault *vault, const uint8_t *page_url, size_t length);"
        ));
        let vault = vault();
        let api: unsafe extern "C" fn(*const Vault, *const u8, usize) -> *mut c_char = keex_vault_page_logins;
        unsafe {
            let page = "https://login.example.com/path?query#fragment";
            let found = json(api(&vault, page.as_ptr(), page.len()));
            assert_eq!(found.as_array().unwrap().len(), 1);
            assert_eq!(found[0]["title"], "web");
            assert!(found[0].get("password").is_none());
            for page in ["https://login.example.com\0", "https://login.example.com\0/path"] {
                assert_eq!(json(api(&vault, page.as_ptr(), page.len())), json!([]));
            }
            assert_eq!(json(api(&vault, ptr::null(), 0)), json!([]));
            assert!(api(&vault, [0xff].as_ptr(), 1).is_null());
            assert_eq!(json(keex_vault_web_logins(&vault, c"https://login.example.com/path".as_ptr())), json!([]));
        }
    }

    #[test]
    fn identities_only_list_what_logins_would_offer_and_errors_are_null() {
        let vault = vault();
        unsafe {
            let identities = json(keex_vault_identities(&vault));
            let passwords = identities["passwords"].as_array().unwrap();
            assert_eq!(passwords.len(), 1);
            assert_eq!((&passwords[0]["host"], &passwords[0]["username"]), (&json!("login.example.com"), &json!("user")));
            assert!(passwords[0].get("password").is_none());

            let logins = json(keex_vault_web_logins(&vault, c"https://login.example.com".as_ptr()));
            assert_eq!(logins[0]["id"], passwords[0]["id"]);
            let id = CString::new(logins[0]["id"].as_str().unwrap()).unwrap();
            let password = keex_vault_field(&vault, id.as_ptr(), c"Password".as_ptr());
            assert_eq!(CStr::from_ptr(password).to_str().unwrap(), "p");
            keex_string_free(password);

            assert!(keex_vault_field(&vault, c"not-a-uuid".as_ptr(), c"Password".as_ptr()).is_null());
            assert_eq!(CStr::from_ptr(keex_last_error()).to_str().unwrap(), "invalid UUID");
        }
    }

    #[cfg(feature = "passkey")]
    #[test]
    fn a_created_passkey_is_listed_and_signs_through_the_c_abi() {
        let mut vault = vault();
        let hash = [7u8; 32];
        let creation = CString::new(
            json!({
                "rp": {"id": "login.example.com", "name": "合成网站"},
                "user": {"id": "YWxpY2U", "name": "alice", "displayName": "alice"},
                "challenge": "AA",
                "pubKeyCredParams": [{"type": "public-key", "alg": -7}],
                "authenticatorSelection": {"userVerification": "discouraged"},
            })
            .to_string(),
        )
        .unwrap();
        // 没验证过用户（verified 传 0）时只有明说不要验证的请求能过：passkey-rs 0.5.0 把缺省的 preferred 当成必须。
        let request = CString::new(json!({"challenge": "AA", "rpId": "login.example.com", "userVerification": "discouraged"}).to_string()).unwrap();
        let origin = c"https://login.example.com".as_ptr();
        unsafe {
            let registration = json(keex_vault_create_passkey(&mut vault, origin, creation.as_ptr(), hash.as_ptr(), hash.len(), 0));
            let identities = json(keex_vault_identities(&vault));
            let passkey = &identities["passkeys"][0];
            assert_eq!(identities["passkeys"].as_array().unwrap().len(), 1);
            assert_eq!((&passkey["rpId"], &passkey["username"], &passkey["userHandle"]), (&json!("login.example.com"), &json!("alice"), &json!("YWxpY2U")));
            assert_eq!(passkey["credentialId"], registration["id"]);

            let found = json(keex_vault_passkeys(&vault, origin, request.as_ptr()));
            assert_eq!(found[0]["id"], passkey["id"]);
            let id = CString::new(passkey["id"].as_str().unwrap()).unwrap();
            let assertion = json(keex_vault_assert_passkey(&vault, id.as_ptr(), origin, request.as_ptr(), hash.as_ptr(), hash.len(), 0));
            assert_eq!(assertion["id"], registration["id"]);

            assert!(keex_vault_passkeys(&vault, c"http://login.example.com".as_ptr(), request.as_ptr()).is_null());
            assert_eq!(CStr::from_ptr(keex_last_error()).to_str().unwrap(), "PASSKEY_ORIGIN");
        }
    }
}
