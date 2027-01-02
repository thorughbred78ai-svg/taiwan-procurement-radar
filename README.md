# Taiwan Procurement Radar — Spot tender opportunities and red flags

> **Pain point:** Small firms miss tenders buried in notice lists. This radar tracks tender and award notices, opportunity rules and statistical red-flag hints, keyless.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-procurement-radar && cd taiwan-procurement-radar && cargo run --release → http://127.0.0.1:8930`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣政府採購雷達 / Taiwan Procurement Radar

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-axum-orange.svg)](https://www.rust-lang.org/)
[![Creator](https://img.shields.io/badge/Creator-HHHuang-blue.svg)](https://github.com/thorughbred78ai-svg)

[繁體中文](#繁體中文) | [English](#english)

![screenshot](docs/screenshot.png)

## 繁體中文

查詢政府採購標案與決標公開資料、設定機會訂閱規則、看紅旗統計提示與
機關／廠商關係彙總，免金鑰、本機執行。

### 功能
- 標案／決標查詢：依標案名稱或廠商名稱搜尋、依日期瀏覽全部公告類型
- 機會訂閱規則：關鍵字／機關／地區／金額區間，本機 CRUD（`data/rules.json`），
  以任一日期公告比對符合機會；Telegram 推播範例見 `telegram/`
- 紅旗統計提示：單一投標、公告僅一家廠商、決標接近或超過預算、整數決標金額、
  無法決標、短期重複得標與同機關＋同廠商重複組合（**僅為統計提示，非違法認定**）
- 機關／廠商彙總：決標次數與金額排行；CSV 匯出
- 標案明細：投標廠商家數等欄位，聯絡人／電話／廠商地址等個資欄位一律丟棄
- **採購法檢核 × GPA/OCDS 國際對照**（`/check`、POST `/api/check`）：金額級距（公告150萬/查核/巨額）、等標期、押標金上限、異議申訴期限、WTO GPA 三條件適用判定（2025-2026 門檻公告值，逾期標示需更新）；標案 OCDS 1.1 匯出 `/api/export.ocds.json`，對照見 `docs/OCDS-MAPPING.md`。檢核輔助非法律意見，cannot_judge 不代表合規

### 資料來源（2026-12-26 實測）
- 官方：[政府電子採購網](https://web.pcc.gov.tw/)（行政院公共工程委員會）。
  官方網站無公開 JSON API；data.gov.tw API 實測需 Authorization Key。
- 實際抓取：g0v 社群鏡像 `https://pcc-api.openfun.app`，免金鑰。
  實測最新資料 2026-12-24、公告數約 1,480 萬；單日公告約 4,099 筆。
  鏡像為第三方整理，可能落後官方網站，正式公告以官方為準。

### 快速開始
```bash
cargo run --release        # http://127.0.0.1:8930（免金鑰）
```
或下載 Release binary 執行。systemd socket activation 範例見 `systemd/`
（idle 600 秒自動退出）。`IDLE_TIMEOUT_SECS=0` 可停用 idle 退出。

### 誠實邊界
- 非官方工具；紅旗僅為統計提示，不是違法認定，請查閱官方公告原文與採購程序
- 上游無法連線或無資料一律「無法判讀」，不代表沒有標案、也不代表安全
- 地區由機關名稱前綴推得，中央機關等無法判讀時留空
- 個資欄位（聯絡人、電話、電子郵件、廠商地址）丟棄不回傳、不儲存
- 本機 127.0.0.1 無登入，勿直接公開至網際網路

Creator: HHHuang。相關專案見 [台灣水資源開放系列](https://github.com/thorughbred78ai-svg/taiwan-water-open-series)。

## English

Search Taiwan government tender and award notices, keep local opportunity
subscription rules, and review statistical red-flag hints plus agency/vendor
summaries. Keyless and local-first.

### Features
- Tender/award search by title or company; browse all notice types by date
- Opportunity rules: keyword / agency / region / amount range, local CRUD
  (`data/rules.json`), matched against any day's notices; Telegram example
  in `telegram/`
- Red-flag hints: single bidder, single company in notice, award near or
  over budget, round award amount, failed tender, repeat wins and repeat
  agency-vendor pairs (**statistical hints only, not a finding of wrongdoing**)
- Agency/vendor aggregates and CSV export
- Tender detail with bidder counts; contact persons, phone numbers and
  vendor addresses are dropped
- **Procurement Act check × GPA/OCDS** (`/check`, POST `/api/check`): amount tiers, tender-period minima, bid-bond cap, objection/complaint deadlines, WTO GPA applicability (annex × subject × amount; 2025-2026 published thresholds, expiry flagged); OCDS 1.1 export `/api/export.ocds.json` (see `docs/OCDS-MAPPING.md`). Screening aid, not legal advice; cannot_judge never means compliant

### Data source (verified 2026-12-26)
- Official: [Government e-Procurement System](https://web.pcc.gov.tw/)
  (Public Construction Commission). It has no public JSON API; the
  data.gov.tw API required an Authorization key when tested.
- Fetched from the g0v community mirror `https://pcc-api.openfun.app`,
  keyless. Latest data 2026-12-24, about 14.8M notices, about 4,099
  notices on that day. The mirror may lag the official site, which prevails.

### Quick start
```bash
cargo run --release        # http://127.0.0.1:8930 (no key needed)
```
Or run the Release binary. See `systemd/` for socket activation
(idle-exit after 600s; `IDLE_TIMEOUT_SECS=0` disables it).

### Honest limits
- Unofficial tool; red flags are statistical hints, not wrongdoing findings
- Upstream failure means "cannot judge", never "no tenders" or "safe"
- Region is inferred from the agency-name prefix; blank when unknown
- Personal-data fields are dropped, never returned or stored
- Binds 127.0.0.1 with no login; do not expose directly to the internet

Creator: HHHuang. See also the [Taiwan Water Open Series](https://github.com/thorughbred78ai-svg/taiwan-water-open-series).

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

---

## Offline behaviour / 離線行為

- 繁體中文：本機服務與內嵌 UI 可離線開啟，但上游資料查詢需連線至官方來源（部分來源另需 API 金鑰）；斷網或來源失敗時資料無法更新、可能缺漏或過期，不得視為即時狀態或安全結論（無法判讀不等於安全）。本套未提供 service worker 離線快取。
- English: The local service and embedded UI open offline, but upstream data queries require reaching the official sources (some also need an API key); when the network or a source fails the data cannot update and may be missing or stale — never treat it as live state or a safety conclusion (cannot-judge is not safe). No service-worker offline cache is provided.

## Batch C flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套非 GIS 圖磚服務，PMTiles 不適用，明示 cannot_judge，不假造。
- 離線行為：本機服務（127.0.0.1:8930）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png（本批以本機 headless Chromium 重拍，見 FLAGSHIP-PARITY）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。
