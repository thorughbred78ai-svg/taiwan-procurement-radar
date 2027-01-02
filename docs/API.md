# API

Creator: HHHuang. License: MIT. Base: `http://127.0.0.1:8930` (no login,
local only). Upstream failure returns HTTP 502 with
`{"status":"cannot_judge", ...}` and the official URL — never fake data.

| Method | Path | Description |
|---|---|---|
| GET | `/` | Bilingual web UI |
| GET | `/healthz` | Health check |
| GET | `/api/info` | Mirror status: latest data time, notice count |
| GET | `/api/search?q=水利&kind=title\|company&page=1` | Search by title or company |
| GET | `/api/date?date=20261224&type=all\|tender\|award\|failed&keyword=&limit=200` | One day's notices + type counts |
| GET | `/api/tender?unit_id=A.7.9.3&job_number=1151300624` | Notice detail, PII dropped, bidder count + single-bidder hint |
| GET | `/api/analyze?date=20261224` or `?q=水利&kind=title` | Red-flag counts, flagged records, agency/vendor aggregates, repeat pairs |
| GET | `/api/export.csv?date=20261224&type=award` or `?q=...` | CSV export |
| GET | `/api/rules` | List local subscription rules |
| POST | `/api/rules` | Create rule (JSON body, see below) |
| PUT | `/api/rules/{id}` | Replace rule |
| DELETE | `/api/rules/{id}` | Delete rule |
| GET | `/api/rules/match?date=20261224` | Match enabled rules against that day |

Record fields: `date, notice_type, title, category, job_number, unit_id,
unit_name, dept_name, region, budget_amount, award_amount, award_ratio,
companies, winners, flags, source_url`.

Flag ids: `award_near_budget` (>=95% of budget), `award_over_budget`,
`single_company_in_notice`, `single_bidder` (detail only),
`round_award_amount`, `failed_tender`. Repeat-winner hints appear in
`/api/analyze` (`repeat_winner_hint`, `repeat_pairs`). All flags are
statistical hints, not a finding of wrongdoing.

Rule body example:

```json
{"id":"","name":"Taoyuan water","keyword":"水利","agency":"","region":"桃園市",
 "min_amount":1000000,"max_amount":null,"kind":"tender","enabled":true}
```

## Procurement Act check / 採購法檢核 (v1.1.0)
- `GET /check` bilingual check page
- `POST /api/check` body `{category: works|goods|services, amount_twd, agency_level, method: open|selective|limited|direct, gpa_annex: 1|2|3|0|null, gpa_subject_covered: bool|null}` → tier, items (bilingual, legal basis), GPA verdict. Screening aid, not legal advice.
- `GET /api/check/thresholds` verified thresholds + TW/OCDS/UNCITRAL method mapping
- `GET /api/export.ocds.json?date=YYYYMMDD|q=keyword` OCDS 1.1 release package (missing fields declared, never fabricated)
