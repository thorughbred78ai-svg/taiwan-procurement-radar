---
name: taiwan-procurement-radar
description: Search Taiwan government tender and award notices, manage local opportunity subscription rules, and review statistical red-flag hints and agency/vendor summaries. Use for Taiwan procurement opportunity tracking or award-pattern questions.
---

# Taiwan Procurement Radar / 台灣政府採購雷達

Creator: HHHuang. License: MIT. Unofficial tool; official notices prevail
at https://web.pcc.gov.tw/ . Keyless (g0v community mirror upstream).

## Start
```bash
cargo run --release  # http://127.0.0.1:8930
```

## API (see docs/API.md)
- `GET /api/info`, `GET /api/search?q=&kind=title|company`
- `GET /api/date?date=YYYYMMDD&type=tender|award|failed|all`
- `GET /api/tender?unit_id=&job_number=` (PII dropped)
- `GET /api/analyze?date=YYYYMMDD` (red-flag hints + aggregates)
- `GET/POST /api/rules`, `PUT/DELETE /api/rules/{id}`,
  `GET /api/rules/match?date=YYYYMMDD`, `GET /api/export.csv?date=`

```bash
curl -s "http://127.0.0.1:8930/api/analyze?date=20261224"
```

## Limits / 安全
- Red flags are statistical hints only, never a finding of wrongdoing.
- Upstream failure = cannot judge; never present it as "no tenders"/safe.
- Personal-data fields are dropped; do not try to recover them.
- Binds 127.0.0.1, no login; rule writes need user confirmation.
