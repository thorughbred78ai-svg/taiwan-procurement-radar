# Security Policy / 資安政策

Creator: HHHuang. License: MIT.

## Supported versions / 支援版本
Only the latest release (v1.0.0) is supported. / 僅支援最新版本。

## Reporting / 通報
Please report vulnerabilities via GitHub Issues (or a private security
advisory if enabled). Do not include secrets, tokens, or personal data in
reports. / 請透過 GitHub Issues 通報，勿附金鑰或個資。

## Design boundaries / 設計邊界
- Binds `127.0.0.1:8930` only, no login: do not expose to the internet.
  本機綁定、無登入，勿公開至網際網路。
- No API key is required or stored. Subscription rules and day caches stay
  in local `data/` (gitignored). 免金鑰；規則與快取僅存本機 `data/`。
- Personal-data fields from upstream notices (contact person, phone,
  e-mail, vendor address) are dropped before any response or storage.
  個資欄位在回傳與儲存前一律丟棄。
- Upstream fetching uses the system `curl` subprocess with a fixed
  User-Agent; user input is URL-encoded and never passed to a shell.
  使用者輸入經 URL-encode，不經 shell。
- Telegram example reads its token only from the environment and enforces
  a chat whitelist. Telegram 範例 token 只讀環境變數並有白名單。
- Release binaries ship with SHA256 checksums and a cosign signature
  bundle; see `docs/SIGNING.md`. Release 附 SHA256 與 cosign 簽章。
