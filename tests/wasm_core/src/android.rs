//! Kotlin 的壳：JNI。只在 Android 上编译，给不依赖 Flutter 的原生进程用。
use crate::core::{Caller, Vault};
use jni::{
    objects::{JByteArray, JClass, JString},
    sys::{jboolean, jint, jlong},
    JNIEnv,
};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// 错误一律抛成 Java 异常；panic 也接住，不能穿过 JNI。
fn guarded<'a, T>(env: &mut JNIEnv<'a>, fallback: T, body: impl FnOnce(&mut JNIEnv<'a>) -> Result<T, String>) -> T {
    let outcome = catch_unwind(AssertUnwindSafe(|| body(env)));
    let message = match outcome {
        Ok(Ok(value)) => return value,
        Ok(Err(message)) => message,
        Err(_) => "PANIC: core panicked".to_owned(),
    };
    let _ = env.throw_new("java/lang/IllegalStateException", message);
    fallback
}

/// 返回字符串的接口都走这里。出错时异常已经挂上，这时再调 JNI 建字符串会被 CheckJNI 直接终止进程，
/// 所以只返回 null：Java 那边看到的是异常，不会用到返回值。
fn text<'a>(env: &mut JNIEnv<'a>, body: impl FnOnce(&mut JNIEnv<'a>) -> Result<String, String>) -> JString<'a> {
    match guarded(env, None, |env| body(env).map(Some)) {
        Some(text) => env.new_string(text).unwrap_or_default(),
        None => JString::default(),
    }
}

fn string(env: &mut JNIEnv, value: &JString) -> Result<String, String> {
    env.get_string(value).map(Into::into).map_err(|e| e.to_string())
}

#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_open(mut env: JNIEnv, _: JClass, data: JByteArray, password: JString, budget: jlong) -> jlong {
    guarded(&mut env, 0, |env| {
        let bytes = env.convert_byte_array(&data).map_err(|e| e.to_string())?;
        let password = string(env, &password)?;
        let vault = Vault::open(&bytes, &password, None, budget as u64)?;
        Ok(Box::into_raw(Box::new(vault)) as jlong)
    })
}

#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_summary<'a>(mut env: JNIEnv<'a>, _: JClass, handle: jlong) -> JString<'a> {
    let text = unsafe { &*(handle as *const Vault) }.summary();
    env.new_string(text).unwrap_or_default()
}

/// 候选条目的 JSON：ID、标题、用户名。密码不在里面，选中后再用 field 取。
fn logins(handle: jlong, caller: &Caller) -> String {
    let logins = unsafe { &*(handle as *const Vault) }.logins(caller);
    serde_json::Value::from_iter(logins.into_iter().map(|login| serde_json::json!({"id": login.id, "title": login.title, "username": login.username}))).to_string()
}

#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_appLogins<'a>(mut env: JNIEnv<'a>, _: JClass, handle: jlong, package: JString, certificate: JString) -> JString<'a> {
    text(&mut env, |env| {
        let (package, certificate) = (string(env, &package)?, string(env, &certificate)?);
        Ok(logins(handle, &Caller::App { package: &package, certificate: &certificate }))
    })
}

#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_webLogins<'a>(mut env: JNIEnv<'a>, _: JClass, handle: jlong, origin: JString) -> JString<'a> {
    text(&mut env, |env| Ok(logins(handle, &Caller::Web { origin: &string(env, &origin)? })))
}

#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_field<'a>(mut env: JNIEnv<'a>, _: JClass, handle: jlong, entry: JString, field: JString) -> JString<'a> {
    text(&mut env, |env| {
        let (entry, field) = (string(env, &entry)?, string(env, &field)?);
        unsafe { &*(handle as *const Vault) }.field(&entry, &field)
    })
}

/// 这次请求能用的通行密钥，JSON 形状和 logins 一样。
#[cfg(feature = "passkey")]
#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_passkeys<'a>(mut env: JNIEnv<'a>, _: JClass, handle: jlong, origin: JString, request: JString) -> JString<'a> {
    text(&mut env, |env| {
        let (origin, request) = (string(env, &origin)?, string(env, &request)?);
        let logins = unsafe { &*(handle as *const Vault) }.passkeys(&origin, &request)?;
        Ok(serde_json::Value::from_iter(logins.into_iter().map(|login| serde_json::json!({"id": login.id, "title": login.title, "username": login.username}))).to_string())
    })
}

#[cfg(feature = "passkey")]
#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_assertPasskey<'a>(mut env: JNIEnv<'a>, _: JClass, handle: jlong, entry: JString, origin: JString, request: JString, hash: JByteArray, verified: jboolean) -> JString<'a> {
    text(&mut env, |env| {
        let (entry, origin, request) = (string(env, &entry)?, string(env, &origin)?, string(env, &request)?);
        let hash = env.convert_byte_array(&hash).map_err(|e| e.to_string())?;
        unsafe { &*(handle as *const Vault) }.assert_passkey(&entry, &origin, &request, &hash, verified != 0)
    })
}

/// 只改内存里的库；Kotlin 要先 save 并写盘成功，再把返回的响应交给系统。
#[cfg(feature = "passkey")]
#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_createPasskey<'a>(mut env: JNIEnv<'a>, _: JClass, handle: jlong, origin: JString, request: JString, hash: JByteArray, verified: jboolean) -> JString<'a> {
    text(&mut env, |env| {
        let (origin, request) = (string(env, &origin)?, string(env, &request)?);
        let hash = env.convert_byte_array(&hash).map_err(|e| e.to_string())?;
        unsafe { &mut *(handle as *mut Vault) }.create_passkey(&origin, &request, &hash, verified != 0)
    })
}

#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_setUsername(mut env: JNIEnv, _: JClass, handle: jlong, entry: JString, username: JString) {
    guarded(&mut env, (), |env| {
        let (entry, username) = (string(env, &entry)?, string(env, &username)?);
        unsafe { &mut *(handle as *mut Vault) }.set_username(&entry, &username)
    });
}

#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_setKdf(mut env: JNIEnv, _: JClass, handle: jlong, name: JString, memory_mib: jint, iterations: jint, parallelism: jint) {
    guarded(&mut env, (), |env| {
        let name = string(env, &name)?;
        unsafe { &mut *(handle as *mut Vault) }.set_kdf(&name, memory_mib as u32, iterations as u32, parallelism as u32)
    });
}

#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_save<'a>(mut env: JNIEnv<'a>, _: JClass, handle: jlong, password: JString) -> JByteArray<'a> {
    // 先在 guarded 里算出字节，再转成 Java 数组：返回值的生命周期不能借 guarded 里的 env。
    let saved = guarded(&mut env, None, |env| {
        let password = string(env, &password)?;
        unsafe { &*(handle as *const Vault) }.save(&password, None).map(Some)
    });
    // 出错时异常已经挂上，不能再调 JNI 建数组，返回 null。
    match saved {
        Some(bytes) => env.byte_array_from_slice(&bytes).unwrap_or_default(),
        None => JByteArray::default(),
    }
}

#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_testPanic(mut env: JNIEnv, _: JClass) {
    guarded(&mut env, (), |_| -> Result<(), String> { panic!("synthetic panic") });
}

#[no_mangle]
pub extern "system" fn Java_dev_keex_experiment_NativeCore_close(_: JNIEnv, _: JClass, handle: jlong) {
    drop(unsafe { Box::from_raw(handle as *mut Vault) });
}
