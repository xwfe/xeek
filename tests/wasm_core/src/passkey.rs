//! K007：KDBX 条目里的通行密钥（`KPEX_PASSKEY_*`，ADR-0004）交给 passkey-rs 创建和签名。
//!
//! 只做 ES256、只收网页来源。调用方传进来的 origin 必须是系统认过的来源；请求 JSON 里的 rpId
//! 是网页自己写的，只有它确实是 origin 主机名的同域后缀时才用。存储模型和算法范围归 K051。
use std::{
    future::Future,
    pin::pin,
    task::{Context, Poll, Waker},
};

use coset::iana::Algorithm;
use keepass::db::{fields, EntryRef};
use p256::{
    pkcs8::{DecodePrivateKey, EncodePrivateKey, LineEnding},
    SecretKey,
};
use passkey_authenticator::{private_key_from_cose_key, Authenticator, CoseKeyPair, MemoryStore, UiHint, UserCheck, UserValidationMethod};
use passkey_client::{Client, DefaultClientDataWithCustomHash, Origin, RpIdVerifier};
use passkey_types::{
    ctap2::{Aaguid, Ctap2Error},
    encoding, webauthn, Passkey,
};
use url::Url;

use crate::core::{Login, Vault};

const USERNAME: &str = "KPEX_PASSKEY_USERNAME";
const RELYING_PARTY: &str = "KPEX_PASSKEY_RELYING_PARTY";
const CREDENTIAL_ID: &str = "KPEX_PASSKEY_CREDENTIAL_ID";
/// KeePassXC 为兼容 StrongBox 读的凭据 ID，存在时优先（ADR-0004）。
const GENERATED_USER_ID: &str = "KPEX_PASSKEY_GENERATED_USER_ID";
const USER_HANDLE: &str = "KPEX_PASSKEY_USER_HANDLE";
const PRIVATE_KEY: &str = "KPEX_PASSKEY_PRIVATE_KEY_PEM";
const FLAG_BE: &str = "KPEX_PASSKEY_FLAG_BE";
const FLAG_BS: &str = "KPEX_PASSKEY_FLAG_BS";

/// 用户是否在场由调用方保证：只有用户在系统界面里点了这一条才会走到这里。
/// 是否验证过身份（UV）由调用方如实传入，核心不替它声明。
struct Verified(bool);

#[async_trait::async_trait]
impl UserValidationMethod for Verified {
    type PasskeyItem = Passkey;

    async fn check_user<'a>(&self, hint: UiHint<'a, Passkey>, _: bool, _: bool) -> Result<UserCheck, Ctap2Error> {
        // passkey-rs 0.5.0 查到 excludeCredentials 里的凭据后只来这里通知一声，不自己报错。
        if matches!(hint, UiHint::InformExcludedCredentialFound(_)) {
            return Err(Ctap2Error::CredentialExcluded);
        }
        Ok(UserCheck { presence: true, verification: self.0 })
    }

    fn is_presence_enabled(&self) -> bool {
        true
    }

    fn is_verification_enabled(&self) -> Option<bool> {
        Some(self.0)
    }
}

/// passkey-rs 的接口是 async 的，但内存里的存储和上面的用户确认都不会真的等待。
fn block_on<T>(future: impl Future<Output = T>) -> Result<T, String> {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => Ok(value),
        Poll::Pending => Err("PASSKEY_PENDING".to_owned()),
    }
}

/// 只收纯来源：https、域名，不带用户信息、路径、查询和片段。
fn web_origin(origin: &str) -> Result<Url, String> {
    Url::parse(origin)
        .ok()
        .filter(|url| {
            url.scheme() == "https"
                && url.domain().is_some()
                && url.username().is_empty()
                && url.password().is_none()
                && url.path() == "/"
                && url.query().is_none()
                && url.fragment().is_none()
                && !origin.ends_with('/')
        })
        .ok_or_else(|| "PASSKEY_ORIGIN".to_owned())
}

fn relying_party(origin: &Url, requested: Option<&str>) -> Result<String, String> {
    let host = origin.domain().unwrap_or_default();
    // passkey-client 0.5.0 用的是字符串后缀比较，`evilexample.com` 会被当成 `example.com` 的子域。
    if requested.is_some_and(|rp_id| host != rp_id && !host.ends_with(&format!(".{rp_id}"))) {
        return Err("PASSKEY_RP_ID".to_owned());
    }
    let verifier = RpIdVerifier::new(public_suffix::DEFAULT_PROVIDER, None::<()>);
    let origin = Origin::from(origin);
    block_on(verifier.assert_domain(&origin, requested))?.map(str::to_owned).map_err(|error| format!("PASSKEY_RP_ID: {error:?}"))
}

/// 能签名的才算：私钥解析得出来（只有 ES256）、凭据 ID 和用户句柄解得开。
fn stored(entry: &EntryRef) -> Option<Passkey> {
    let secret = SecretKey::from_pkcs8_pem(entry.get(PRIVATE_KEY)?).ok()?;
    let user_handle = match entry.get(USER_HANDLE) {
        Some(handle) => Some(encoding::try_from_base64url(handle)?.into()),
        None => None,
    };
    Some(Passkey {
        key: CoseKeyPair::from_secret_key(&secret, Algorithm::ES256).private,
        credential_id: encoding::try_from_base64url(entry.get(GENERATED_USER_ID).or_else(|| entry.get(CREDENTIAL_ID))?)?.into(),
        rp_id: entry.get(RELYING_PARTY)?.to_owned(),
        user_handle,
        username: entry.get(USERNAME).map(str::to_owned),
        user_display_name: None,
        counter: None,
        extensions: Default::default(),
    })
}

impl Vault {
    fn stored_passkeys<'a>(&'a self, rp_id: &'a str) -> impl Iterator<Item = (Login, Passkey)> + 'a {
        self.live_entries().filter_map(move |entry| {
            let passkey = stored(&entry).filter(|passkey| passkey.rp_id == rp_id)?;
            let login = Login {
                id: entry.id().to_string(),
                title: entry.get_title().unwrap_or("").to_owned(),
                username: passkey.username.clone().unwrap_or_default(),
            };
            Some((login, passkey))
        })
    }

    /// 这个来源、这次请求能用的通行密钥。只给 ID、标题和用户名。
    pub fn passkeys(&self, origin: &str, request_json: &str) -> Result<Vec<Login>, String> {
        let origin = web_origin(origin)?;
        let request: webauthn::PublicKeyCredentialRequestOptions = serde_json::from_str(request_json).map_err(|e| format!("PASSKEY_REQUEST: {e}"))?;
        let rp_id = relying_party(&origin, request.rp_id.as_deref())?;
        let allowed = request.allow_credentials.filter(|list| !list.is_empty());
        Ok(self
            .stored_passkeys(&rp_id)
            .filter(|(_, passkey)| allowed.as_ref().is_none_or(|list| list.iter().any(|allowed| allowed.id == passkey.credential_id)))
            .map(|(login, _)| login)
            .collect())
    }

    /// 用选中的条目签名，返回 WebAuthn 的认证响应 JSON。`client_data_hash` 由浏览器给。
    pub fn assert_passkey(&self, entry: &str, origin: &str, request_json: &str, client_data_hash: &[u8], verified: bool) -> Result<String, String> {
        let origin = web_origin(origin)?;
        let request: webauthn::PublicKeyCredentialRequestOptions = serde_json::from_str(request_json).map_err(|e| format!("PASSKEY_REQUEST: {e}"))?;
        let rp_id = relying_party(&origin, request.rp_id.as_deref())?;
        let (_, passkey) = self.stored_passkeys(&rp_id).find(|(login, _)| login.id == entry).ok_or_else(|| "PASSKEY_NOT_FOUND".to_owned())?;
        let mut client = Client::new(Authenticator::new(Aaguid::new_empty(), Some(passkey), Verified(verified)));
        let request = webauthn::CredentialRequestOptions { public_key: request };
        let response = block_on(client.authenticate(&origin, request, DefaultClientDataWithCustomHash(client_data_hash.to_vec())))?.map_err(|error| format!("PASSKEY_ASSERT: {error:?}"))?;
        serde_json::to_string(&response).map_err(|e| e.to_string())
    }

    /// 新建通行密钥并写进一个新条目，返回 WebAuthn 的注册响应 JSON。
    ///
    /// 只改内存里的库。调用方要先保存成功，再把响应交还给系统。
    pub fn create_passkey(&mut self, origin: &str, request_json: &str, client_data_hash: &[u8], verified: bool) -> Result<String, String> {
        let origin = web_origin(origin)?;
        let request: webauthn::PublicKeyCredentialCreationOptions = serde_json::from_str(request_json).map_err(|e| format!("PASSKEY_REQUEST: {e}"))?;
        let rp_id = relying_party(&origin, request.rp.id.as_deref())?;
        let title = request.rp.name.clone();
        // 同一网站已有的凭据交给认证器去比对 excludeCredentials；新凭据总是新条目，不覆盖旧的。
        let existing: MemoryStore = self.stored_passkeys(&rp_id).map(|(_, passkey)| (passkey.credential_id.to_vec(), passkey)).collect();
        let mut client = Client::new(Authenticator::new(Aaguid::new_empty(), existing, Verified(verified)));
        let request = webauthn::CredentialCreationOptions { public_key: request };
        let response = block_on(client.register(&origin, request, DefaultClientDataWithCustomHash(client_data_hash.to_vec())))?.map_err(|error| format!("PASSKEY_CREATE: {error:?}"))?;

        let passkey = client.authenticator().store().get(response.raw_id.as_slice()).ok_or_else(|| "PASSKEY_CREATE: not stored".to_owned())?;
        let secret = private_key_from_cose_key(&passkey.key).map_err(|error| format!("PASSKEY_CREATE: {error:?}"))?;
        let pem = secret.to_pkcs8_pem(LineEnding::LF).map_err(|e| e.to_string())?;
        let flags = response.response.authenticator_data.get(32).copied().ok_or_else(|| "PASSKEY_CREATE: short authenticator data".to_owned())?;
        self.db.root_mut().add_entry().edit(|entry| {
            entry.set_unprotected(fields::TITLE, title);
            entry.set_unprotected(fields::URL, format!("https://{rp_id}"));
            entry.set_unprotected(fields::USERNAME, passkey.username.clone().unwrap_or_default());
            entry.set_unprotected(USERNAME, passkey.username.clone().unwrap_or_default());
            entry.set_unprotected(RELYING_PARTY, rp_id);
            entry.set_protected(CREDENTIAL_ID, encoding::base64url(&passkey.credential_id));
            if let Some(handle) = &passkey.user_handle {
                entry.set_protected(USER_HANDLE, encoding::base64url(handle));
            }
            entry.set_protected(PRIVATE_KEY, pem.as_str());
            // 照这次认证器数据里的实际取值写，不套别家的缺省值。passkey-rs 0.5.0 把两位都固定成 1。
            entry.set_unprotected(FLAG_BE, u8::from(flags & 0x08 != 0).to_string());
            entry.set_unprotected(FLAG_BS, u8::from(flags & 0x10 != 0).to_string());
        });
        serde_json::to_string(&response).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use keepass::Database;
    use p256::{
        ecdsa::{signature::Verifier, Signature, VerifyingKey},
        pkcs8::DecodePublicKey,
    };
    use passkey_types::crypto::sha256;
    use serde_json::{json, Value};

    use super::*;

    const ORIGIN: &str = "https://login.example.com";
    const HASH: [u8; 32] = [7; 32];

    fn vault() -> Vault {
        Vault { db: Database::new() }
    }

    fn creation(rp_id: &str, user: &str) -> Value {
        json!({
            "rp": {"id": rp_id, "name": "合成网站"},
            "user": {"id": encoding::base64url(user.as_bytes()), "name": user, "displayName": user},
            "challenge": "Y2hhbGxlbmdl",
            "pubKeyCredParams": [{"type": "public-key", "alg": -7}],
            "authenticatorSelection": {"residentKey": "required", "userVerification": "required"},
        })
    }

    fn request(rp_id: &str) -> Value {
        json!({"challenge": "Y2hhbGxlbmdl", "rpId": rp_id, "userVerification": "required"})
    }

    fn create(vault: &mut Vault, origin: &str, rp_id: &str, user: &str) -> Result<Value, String> {
        vault.create_passkey(origin, &creation(rp_id, user).to_string(), &HASH, true).map(|text| serde_json::from_str(&text).unwrap())
    }

    fn bytes(value: &Value) -> Vec<u8> {
        encoding::try_from_base64url(value.as_str().unwrap()).unwrap()
    }

    /// 依赖方那一侧：用注册时拿到的公钥验认证响应，返回认证器数据里的标志位。
    fn verify(registration: &Value, assertion: &Value, rp_id: &str) -> u8 {
        let key = VerifyingKey::from_public_key_der(&bytes(&registration["response"]["publicKey"])).unwrap();
        let data = bytes(&assertion["response"]["authenticatorData"]);
        let signature = Signature::from_der(&bytes(&assertion["response"]["signature"])).unwrap();
        key.verify(&[data.as_slice(), &HASH].concat(), &signature).unwrap();
        assert_eq!(data[..32], sha256(rp_id.as_bytes()));
        assert_eq!(assertion["id"], registration["id"]);
        data[32]
    }

    /// 候选的用户名，排过序：库里条目的遍历顺序不固定。
    fn names(vault: &Vault, origin: &str, request: &Value) -> Result<Vec<String>, String> {
        let mut names: Vec<_> = vault.passkeys(origin, &request.to_string())?.into_iter().map(|login| login.username).collect();
        names.sort();
        Ok(names)
    }

    #[test]
    fn a_created_passkey_signs_after_the_vault_is_saved_and_reopened() {
        let mut vault = vault();
        let registration = create(&mut vault, ORIGIN, "login.example.com", "alice").unwrap();
        assert_eq!(registration["response"]["publicKeyAlgorithm"], -7);

        let saved = vault.save("synthetic", None).unwrap();
        let vault = Vault::open(&saved, "synthetic", None, 0).unwrap();
        let logins = vault.passkeys(ORIGIN, &request("login.example.com").to_string()).unwrap();
        assert_eq!(logins.iter().map(|login| (login.title.as_str(), login.username.as_str())).collect::<Vec<_>>(), [("合成网站", "alice")]);

        let assertion: Value = serde_json::from_str(&vault.assert_passkey(&logins[0].id, ORIGIN, &request("login.example.com").to_string(), &HASH, true).unwrap()).unwrap();
        // UP | UV | BE | BS：后两位是 passkey-rs 0.5.0 固定给的，条目里的标志字段要和它一致。
        assert_eq!(verify(&registration, &assertion, "login.example.com"), 0b0001_1101);
        assert_eq!(bytes(&assertion["response"]["userHandle"]), b"alice");
        assert_eq!((vault.field(&logins[0].id, FLAG_BE).unwrap(), vault.field(&logins[0].id, FLAG_BS).unwrap()), ("1".to_owned(), "1".to_owned()));
        assert!(SecretKey::from_pkcs8_pem(&vault.field(&logins[0].id, PRIVATE_KEY).unwrap()).is_ok());
    }

    #[test]
    fn the_relying_party_must_be_the_origin_or_its_parent_domain() {
        let mut vault = vault();
        create(&mut vault, ORIGIN, "example.com", "parent").unwrap();
        assert_eq!(names(&vault, ORIGIN, &request("example.com")).unwrap(), ["parent"]);
        assert_eq!(names(&vault, "https://example.com", &request("example.com")).unwrap(), ["parent"]);
        // 请求里不写 rpId 时就是来源的主机名，拿不到父域的凭据。
        assert_eq!(names(&vault, ORIGIN, &json!({"challenge": "Y2hhbGxlbmdl"})).unwrap(), [""; 0]);

        for (origin, rp_id) in [
            ("https://evilexample.com", "example.com"),
            ("https://example.com.evil.example", "example.com"),
            ("https://example.com", "login.example.com"),
            ("https://login.example.com", "com"),
            ("https://login.example.co.uk", "co.uk"),
        ] {
            assert!(names(&vault, origin, &request(rp_id)).is_err(), "{origin} {rp_id}");
            assert!(create(&mut vault, origin, rp_id, "mallory").is_err(), "{origin} {rp_id}");
        }
        let id = vault.passkeys(ORIGIN, &request("example.com").to_string()).unwrap().remove(0).id;
        assert!(vault.assert_passkey(&id, "https://evilexample.com", &request("example.com").to_string(), &HASH, true).is_err());
        // 条目是 example.com 的；别的网站用自己的 rpId 也选不中它。
        assert_eq!(vault.assert_passkey(&id, "https://other.example", &request("other.example").to_string(), &HASH, true).unwrap_err(), "PASSKEY_NOT_FOUND");
    }

    /// 上面多做一次同域判断的原因：只用 passkey-client 0.5.0 自己的检查，这个来源会通过。
    #[test]
    fn the_library_alone_accepts_a_string_suffix_as_a_parent_domain() {
        let verifier = RpIdVerifier::new(public_suffix::DEFAULT_PROVIDER, None::<()>);
        let origin = Origin::from(Url::parse("https://evilexample.com").unwrap());
        assert_eq!(block_on(verifier.assert_domain(&origin, Some("example.com"))).unwrap().unwrap(), "example.com");
    }

    #[test]
    fn only_a_bare_https_origin_is_accepted() {
        let mut vault = vault();
        create(&mut vault, ORIGIN, "login.example.com", "alice").unwrap();
        assert_eq!(names(&vault, "https://login.example.com:8443", &request("login.example.com")).unwrap(), ["alice"]);
        for origin in [
            "http://login.example.com",
            "https://login.example.com/",
            "https://login.example.com/path",
            "https://login.example.com?q=1",
            "https://login.example.com#f",
            "https://user@login.example.com",
            "https://127.0.0.1",
            "login.example.com",
            "android:apk-key-hash:AAAA",
        ] {
            assert_eq!(names(&vault, origin, &request("login.example.com")).unwrap_err(), "PASSKEY_ORIGIN", "{origin}");
        }
    }

    #[test]
    fn the_allow_list_selects_and_the_exclude_list_blocks() {
        let mut vault = vault();
        let first = create(&mut vault, ORIGIN, "login.example.com", "alice").unwrap();
        // 同一网站同一用户再建一次：新条目，不覆盖。
        let second = create(&mut vault, ORIGIN, "login.example.com", "alice").unwrap();
        assert_ne!(first["id"], second["id"]);
        assert_eq!(names(&vault, ORIGIN, &request("login.example.com")).unwrap(), ["alice", "alice"]);

        let descriptor = |id: &Value| json!([{"type": "public-key", "id": id}]);
        let mut only_second = request("login.example.com");
        only_second["allowCredentials"] = descriptor(&second["id"]);
        let logins = vault.passkeys(ORIGIN, &only_second.to_string()).unwrap();
        assert_eq!(logins.len(), 1);
        let assertion: Value = serde_json::from_str(&vault.assert_passkey(&logins[0].id, ORIGIN, &only_second.to_string(), &HASH, true).unwrap()).unwrap();
        verify(&second, &assertion, "login.example.com");

        // 第一阶段之后请求换成了只许第一把钥匙：选中的第二个条目不能签。
        let mut only_first = request("login.example.com");
        only_first["allowCredentials"] = descriptor(&first["id"]);
        assert!(vault.assert_passkey(&logins[0].id, ORIGIN, &only_first.to_string(), &HASH, true).is_err());
        let mut unknown = request("login.example.com");
        unknown["allowCredentials"] = descriptor(&json!("dW5rbm93bg"));
        assert_eq!(names(&vault, ORIGIN, &unknown).unwrap(), [""; 0]);

        let mut excluded = creation("login.example.com", "alice");
        excluded["excludeCredentials"] = descriptor(&first["id"]);
        // 25 = 0x19，CTAP2_ERR_CREDENTIAL_EXCLUDED。
        assert_eq!(vault.create_passkey(ORIGIN, &excluded.to_string(), &HASH, true).unwrap_err(), "PASSKEY_CREATE: AuthenticatorError(25)");
        assert_eq!(names(&vault, ORIGIN, &request("login.example.com")).unwrap().len(), 2);
    }

    #[test]
    fn user_verification_is_never_claimed_for_the_caller() {
        let mut vault = vault();
        assert!(vault.create_passkey(ORIGIN, &creation("login.example.com", "alice").to_string(), &HASH, false).is_err());
        assert_eq!(names(&vault, ORIGIN, &request("login.example.com")).unwrap(), [""; 0]);

        let registration = create(&mut vault, ORIGIN, "login.example.com", "alice").unwrap();
        let id = vault.passkeys(ORIGIN, &request("login.example.com").to_string()).unwrap().remove(0).id;
        assert!(vault.assert_passkey(&id, ORIGIN, &request("login.example.com").to_string(), &HASH, false).is_err());

        let mut discouraged = request("login.example.com");
        discouraged["userVerification"] = json!("discouraged");
        let assertion: Value = serde_json::from_str(&vault.assert_passkey(&id, ORIGIN, &discouraged.to_string(), &HASH, false).unwrap()).unwrap();
        assert_eq!(verify(&registration, &assertion, "login.example.com") & 0b0000_0101, 0b0000_0001);
    }

    #[test]
    fn records_that_cannot_sign_and_deleted_entries_are_not_candidates() {
        let mut vault = vault();
        let registration = create(&mut vault, ORIGIN, "login.example.com", "alice").unwrap();
        let id = vault.passkeys(ORIGIN, &request("login.example.com").to_string()).unwrap().remove(0).id;
        let pem = vault.field(&id, PRIVATE_KEY).unwrap();
        let bin = vault.db.root_mut().add_group().id();
        vault.db.meta.recyclebin_uuid = Some(bin.uuid());
        // Ed25519 的 PKCS#8 外壳套一段合成字节：KeePassXC 会生成这种算法的钥匙，这里识别不了就不当候选。
        let ed25519 = [&[0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20][..], &[7; 32]].concat();
        let ed25519 = p256::pkcs8::der::pem::encode_string("PRIVATE KEY", LineEnding::LF, &ed25519).unwrap();
        let root = vault.db.root().id();
        let records: [(_, &str, &[(&str, &str)]); 5] = [
            (root, "ed25519", &[(CREDENTIAL_ID, "ZWQ"), (PRIVATE_KEY, &ed25519)]),
            (root, "no key", &[(CREDENTIAL_ID, "bm8")]),
            (root, "bad id", &[(CREDENTIAL_ID, "*"), (PRIVATE_KEY, &pem)]),
            (root, "strongbox", &[(CREDENTIAL_ID, "aWdub3JlZA"), (GENERATED_USER_ID, "c3Ryb25nYm94"), (PRIVATE_KEY, &pem)]),
            (bin, "deleted", &[(CREDENTIAL_ID, "ZGVsZXRlZA"), (PRIVATE_KEY, &pem)]),
        ];
        for (group, username, values) in records {
            vault.db.group_mut(group).unwrap().add_entry().edit(|entry| {
                entry.set_unprotected(USERNAME, username);
                entry.set_unprotected(RELYING_PARTY, "login.example.com");
                for (key, value) in values {
                    entry.set_unprotected(*key, *value);
                }
            });
        }

        assert_eq!(names(&vault, ORIGIN, &request("login.example.com")).unwrap(), ["alice", "strongbox"]);
        let strongbox = vault.passkeys(ORIGIN, &request("login.example.com").to_string()).unwrap().into_iter().find(|login| login.username == "strongbox").unwrap().id;
        let assertion: Value = serde_json::from_str(&vault.assert_passkey(&strongbox, ORIGIN, &request("login.example.com").to_string(), &HASH, true).unwrap()).unwrap();
        assert_eq!(bytes(&assertion["id"]), b"strongbox");
        assert_eq!(bytes(&registration["id"]).len(), 16);
    }
}
