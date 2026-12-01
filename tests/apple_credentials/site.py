#!/usr/bin/env python3
"""K008 合成网站：给模拟器里的 Safari 一个能被自动填充的登录页，和一个验通行密钥的依赖方。

本机 443（https，现场生成的自签根证书）和 80（http 反例）。*.localhost 都解析到本机，不用改 hosts。
根证书要先装进模拟器：xcrun simctl keychain <设备> add-root-cert build/site/ca.pem。只收合成账号。
"""
import base64, hashlib, http.server, json, pathlib, secrets, socket, ssl, subprocess, sys, threading

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import build

SITE = build.BUILD / "site"
HOSTS = [build.HOST, "k008.localhost", f"sub.{build.HOST}", "other.localhost"]
EXPECTED = {user: secret for _, _, user, secret, _ in build.ENTRIES}
PAGE = """<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>合成登录</title><h3>合成登录 <span id="host"></span></h3>
<form onsubmit="return false"><input id="u" name="username" autocomplete="username" placeholder="用户名">
<input id="p" name="password" type="password" autocomplete="current-password" placeholder="密码"></form>
<p><button id="create">新建通行密钥</button> <button id="get">用通行密钥登录</button></p><p id="out">未填</p>
<script>
const out = document.getElementById('out'), b64 = b => btoa(String.fromCharCode(...new Uint8Array(b))).replace(/\\+/g,'-').replace(/\\//g,'_').replace(/=/g,'');
const raw = s => Uint8Array.from(atob(s.replace(/-/g,'+').replace(/_/g,'/')), c => c.charCodeAt(0));
const post = (path, body) => fetch(path, {method: 'POST', body: JSON.stringify(body)}).then(r => r.text());
const params = new URLSearchParams(location.search), rp = params.get('rp') || location.hostname, uv = params.get('uv') || 'preferred';
document.getElementById('host').textContent = location.origin;
let last = '';
setInterval(async () => {
  const user = document.getElementById('u').value, pass = document.getElementById('p').value;
  if (user + '\\n' + pass === last) return;
  last = user + '\\n' + pass;
  out.textContent = await post('/filled', {user, pass});
}, 300);
document.getElementById('create').onclick = async () => {
  try {
    const challenge = raw(await post('/challenge', {}));
    const made = await navigator.credentials.create({publicKey: {rp: {id: rp, name: '合成网站'}, challenge,
      user: {id: new TextEncoder().encode('k008-user'), name: 'passkey-user', displayName: 'passkey-user'},
      pubKeyCredParams: [{type: 'public-key', alg: -7}], authenticatorSelection: {residentKey: 'required', userVerification: uv}}});
    out.textContent = await post('/register', {id: made.id, client: b64(made.response.clientDataJSON), attestation: b64(made.response.attestationObject)});
  } catch (error) { out.textContent = '新建失败 ' + error.name; post('/client-error', {step: 'create', error: String(error)}); }
};
document.getElementById('get').onclick = async () => {
  try {
    const challenge = raw(await post('/challenge', {}));
    const got = await navigator.credentials.get({publicKey: {rpId: rp, challenge, userVerification: uv}});
    out.textContent = await post('/assert', {id: got.id, client: b64(got.response.clientDataJSON), data: b64(got.response.authenticatorData),
      signature: b64(got.response.signature), user: got.response.userHandle ? b64(got.response.userHandle) : ''});
  } catch (error) { out.textContent = '登录失败 ' + error.name; post('/client-error', {step: 'get', error: String(error)}); }
};
</script>"""


def unb64(text):
    return base64.urlsafe_b64decode(text + "=" * (-len(text) % 4))


def cbor(data, at=0):
    """只解注册响应用得到的那部分 CBOR：整数、字节串、文本、数组、映射。"""
    major, extra = data[at] >> 5, data[at] & 31
    at += 1
    if extra >= 24:
        size = 1 << (extra - 24)
        extra, at = int.from_bytes(data[at:at + size], "big"), at + size
    if major == 0:
        return extra, at
    if major == 1:
        return -1 - extra, at
    if major in (2, 3):
        chunk = data[at:at + extra]
        return (bytes(chunk) if major == 2 else chunk.decode()), at + extra
    items = []
    for _ in range(extra * (2 if major == 5 else 1)):
        item, at = cbor(data, at)
        items.append(item)
    return (dict(zip(items[::2], items[1::2])) if major == 5 else items), at


class State:
    challenges, keys, lock = set(), {}, threading.Lock()


def log(line):
    with State.lock, open(SITE / "site.log", "a", encoding="utf-8") as file:
        file.write(line + "\n")


def check_client(body, kind, origin):
    client = json.loads(unb64(body["client"]))
    assert client["type"] == kind and client["origin"] == origin, f"client data {client['type']} {client['origin']}"
    assert client["challenge"] in State.challenges, "unknown challenge"
    State.challenges.discard(client["challenge"])
    return hashlib.sha256(unb64(body["client"])).digest()


def register(body, origin, rp):
    check_client(body, "webauthn.create", origin)
    attestation, _ = cbor(unb64(body["attestation"]))
    data = attestation["authData"]
    assert data[:32] == hashlib.sha256(rp.encode()).digest(), "rpIdHash"
    size = int.from_bytes(data[53:55], "big")
    credential, key = data[55:55 + size], cbor(data, 55 + size)[0]
    assert key[3] == -7 and base64.urlsafe_b64encode(credential).rstrip(b"=").decode() == body["id"], "credential"
    State.keys[body["id"]] = key[-2] + key[-3]
    return f"注册通过 fmt={attestation['fmt']} flags=0x{data[32]:02x} UV={bool(data[32] & 4)}"


def verify(body, origin, rp):
    digest = check_client(body, "webauthn.get", origin)
    data, point = unb64(body["data"]), State.keys.get(body["id"])
    assert point, "这个凭据没在本站注册过"
    assert data[:32] == hashlib.sha256(rp.encode()).digest(), "rpIdHash"
    # P-256 公钥的固定 DER 头（公开常量）：SEQUENCE { SEQUENCE { OID ecPublicKey, OID prime256v1 }, BIT STRING 04‖X‖Y }
    ec_public_key, prime256v1 = [0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01], [0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07]
    spki = bytes([0x30, 0x59, 0x30, 0x13, 0x06, 0x07, *ec_public_key, 0x06, 0x08, *prime256v1, 0x03, 0x42, 0x00, 0x04]) + point
    (SITE / "key.der").write_bytes(spki)
    (SITE / "signature.der").write_bytes(unb64(body["signature"]))
    (SITE / "signed.bin").write_bytes(data + digest)
    checked = subprocess.run(["openssl", "dgst", "-sha256", "-verify", SITE / "key.der", "-keyform", "DER", "-signature", SITE / "signature.der", SITE / "signed.bin"], capture_output=True, text=True)
    assert checked.returncode == 0, "签名不对 " + checked.stdout.strip()
    return f"验签通过 flags=0x{data[32]:02x} UV={bool(data[32] & 4)} user={unb64(body['user']).decode()}"


class Handler(http.server.BaseHTTPRequestHandler):
    def reply(self, text, kind="text/plain"):
        body = text.encode()
        self.send_response(200)
        self.send_header("Content-Type", kind + "; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        self.reply(PAGE, "text/html")

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])) or b"{}")
        scheme = "https" if isinstance(self.connection, ssl.SSLSocket) else "http"
        host = self.headers["Host"]
        origin, rp = f"{scheme}://{host}", self.headers.get("Referer", "").partition("rp=")[2].partition("&")[0] or host
        try:
            if self.path == "/challenge":
                challenge = base64.urlsafe_b64encode(secrets.token_bytes(32)).rstrip(b"=").decode()
                State.challenges.add(challenge)
                return self.reply(challenge)
            if self.path == "/filled":
                # 日志只记用户名和条目密码对不对，不记密码本身。
                state = "空" if not body["pass"] else "对" if EXPECTED.get(body["user"]) == body["pass"] else "不对"
                result = f"已填 user={body['user']} 密码{state}" if body["user"] or body["pass"] else "未填"
            elif self.path == "/register":
                result = register(body, origin, rp)
            elif self.path == "/assert":
                result = verify(body, origin, rp)
            else:
                result = f"{body}"
        except Exception as error:
            result = f"拒绝：{error!r}"
        log(f"{origin}{self.path} rp={rp} {result}")
        self.reply(result)

    def log_message(self, *arguments):
        pass


class Server(http.server.ThreadingHTTPServer):
    address_family = socket.AF_INET

    def server_bind(self):
        # 标准库在这里反查主机名，本机上会卡几十秒；实验不需要。
        socket.socket.bind(self.socket, self.server_address)
        self.server_address = self.socket.getsockname()
        self.server_name, self.server_port = "localhost", self.server_address[1]


def certificate():
    """现场生成根证书和站点证书；私钥只在 build/ 里，不提交。"""
    SITE.mkdir(parents=True, exist_ok=True)
    if (SITE / "leaf.pem").exists():
        return
    run = lambda *command: subprocess.run(["openssl", *command], check=True, cwd=SITE, capture_output=True)
    run("req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes", "-keyout", "ca.key", "-out", "ca.pem", "-days", "30",
        "-subj", "/CN=keex K008 synthetic root", "-addext", "basicConstraints=critical,CA:TRUE", "-addext", "keyUsage=critical,keyCertSign")
    run("req", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes", "-keyout", "leaf.key", "-out", "leaf.csr", "-subj", f"/CN={build.HOST}")
    (SITE / "leaf.ext").write_text("subjectAltName=" + ",".join(f"DNS:{host}" for host in HOSTS) + "\nextendedKeyUsage=serverAuth\nbasicConstraints=CA:FALSE\n")
    run("x509", "-req", "-in", "leaf.csr", "-CA", "ca.pem", "-CAkey", "ca.key", "-CAcreateserial", "-out", "leaf.pem", "-days", "30", "-extfile", "leaf.ext")


def main():
    certificate()
    secure = Server(("127.0.0.1", 443), Handler)
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(SITE / "leaf.pem", SITE / "leaf.key")
    secure.socket = context.wrap_socket(secure.socket, server_side=True)
    threading.Thread(target=Server(("127.0.0.1", 80), Handler).serve_forever, daemon=True).start()
    print("serving", ", ".join(f"https://{host}/" for host in HOSTS), f"and http://{build.HOST}/", flush=True)
    secure.serve_forever()


if __name__ == "__main__":
    main()
