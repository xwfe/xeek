// K004：Rust 核心的 C ABI，Swift 和未来的凭据扩展都走这里。约定见 tests/wasm_core/src/native.rs。
#ifndef KEEX_CORE_H
#define KEEX_CORE_H
#include <stddef.h>
#include <stdint.h>

typedef struct KeexVault KeexVault;

const char *keex_last_error(void);
int32_t keex_vault_open(const uint8_t *data, size_t length, const char *password, uint64_t budget, KeexVault **out);
char *keex_vault_summary(const KeexVault *vault);
int32_t keex_vault_set_username(KeexVault *vault, const char *entry, const char *username);
int32_t keex_vault_set_kdf(KeexVault *vault, const char *name, uint32_t memory_mib, uint32_t iterations, uint32_t parallelism);
int32_t keex_vault_save(const KeexVault *vault, const char *password, uint8_t **out, size_t *out_length);
// K008：返回字符串的接口出错时返回 NULL，原因在 keex_last_error；字符串用 keex_string_free 释放。
uint64_t keex_kdf_memory_bytes(const uint8_t *data, size_t length);
char *keex_vault_web_logins(const KeexVault *vault, const char *origin);
// 页面 URL 保留完整 UTF-8 长度，以便核心拒绝内嵌 NUL；length 为 0 时 page_url 可为 NULL。
char *keex_vault_page_logins(const KeexVault *vault, const uint8_t *page_url, size_t length);
char *keex_vault_field(const KeexVault *vault, const char *entry, const char *field);
char *keex_vault_identities(const KeexVault *vault);
// 下面三个只在带 passkey 特性编出的库里有。
char *keex_vault_passkeys(const KeexVault *vault, const char *origin, const char *request);
char *keex_vault_assert_passkey(const KeexVault *vault, const char *entry, const char *origin, const char *request, const uint8_t *hash, size_t hash_length, int32_t verified);
char *keex_vault_create_passkey(KeexVault *vault, const char *origin, const char *request, const uint8_t *hash, size_t hash_length, int32_t verified);
int32_t keex_test_panic(void);
void keex_bytes_free(uint8_t *data, size_t length);
void keex_string_free(char *value);
void keex_vault_free(KeexVault *vault);
#endif
