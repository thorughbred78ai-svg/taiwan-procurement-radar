# Privacy / 隱私說明

Creator: HHHuang. License: MIT.

- This tool runs locally (`127.0.0.1:8930`, no login, no accounts, no
  telemetry, no analytics). 本工具於本機執行，無帳號、無遙測。
- Outbound requests go only to the g0v community mirror
  `https://pcc-api.openfun.app` (search terms and dates you query are sent
  there, as with any search). 對外請求僅至 g0v 鏡像，查詢關鍵字會送至該站。
- Personal-data fields in upstream notices (contact person, phone number,
  e-mail, vendor address) are dropped in code before responses, CSV export
  or disk cache. 個資欄位在程式中丟棄，不回傳、不匯出、不快取。
- Subscription rules and trimmed day caches are stored only in local
  `data/` (gitignored). Delete that folder to erase them.
  訂閱規則與快取僅存本機 `data/`，刪除該資料夾即清除。
- The Telegram example is not connected by default; if you run it, your
  bot token stays in your environment and messages go to Telegram.
  Telegram 範例預設未連接；自行執行時 token 只在你的環境變數。

## Personal data protection (hh-pii-v1, hh-spec-v5)
- Collect nothing by default; keep the data inventory in this file current (fields/purpose/source/retention/deletion; unknown retention = `cannot_judge`, never assumed safe). Follow `docs/PERSONAL-DATA-PROTECTION.md`: zero-trust API (authn + object-level authz per request, deny by default, fail closed 503 `cannot_judge` when keys unconfigured, bind 127.0.0.1 default), rate limit + cumulative anomaly detection against low-and-slow scraping, bulk-export caps and kill switch, DLP scan/redact before logs/AI prompts/exports/errors/commits (`scripts/check_pii.py`, values never printed), mask personal data in UI/logs, keys in env files mode 600, confidential/personal/unknown never to cloud AI. One clean scan never proves safe.
- 預設不蒐集個資；資料清冊（欄位／目的／來源／保留／刪除）須保持最新，未知保留期 = `cannot_judge`。依 `docs/PERSONAL-DATA-PROTECTION.md` 執行 API 零信任、限流與累積量異常偵測、出口 DLP 掃描遮蔽；機密／個資／未知永不送雲端 AI；單一掃描乾淨不代表安全。
