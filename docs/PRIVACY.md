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
