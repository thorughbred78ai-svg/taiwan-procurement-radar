# OCDS mapping / OCDS 對照（taiwan-procurement-radar）

OCDS (Open Contracting Data Standard) is maintained by the Open Contracting
Partnership under Apache-2.0 (standard.open-contracting.org). This export is
an unofficial mapping of PCC public notices (via the g0v community mirror);
official notices at web.pcc.gov.tw prevail. Missing fields are declared in
`x_missing_fields`, never fabricated. cannot_judge != compliant/safe.

## Endpoint
`GET /api/export.ocds.json?date=YYYYMMDD` or `?q=keyword` — OCDS 1.1
release package. `POST /api/check` — Procurement Act + GPA screening.
`GET /api/check/thresholds` — verified thresholds and method mapping.
`GET /check` — bilingual check page.

## Field mapping
| PCC notice (mirror) | OCDS 1.1 |
|---|---|
| unit_id + job_number | `ocid` = `ocds-tw-pcc-{unit_id}-{job_number}` |
| 公告類型 招標/決標 | `tag`: tender / award |
| unit_name / unit_id | `buyer.name` / `buyer.id` |
| title / job_number | `tender.title` / `tender.id` |
| budget_amount | `tender.value` {amount, currency: TWD} (omitted if unknown) |
| category 工程/財物/勞務 | `tender.mainProcurementCategory` works/goods/services |
| 公開/選擇性/限制性招標 | `tender.procurementMethod` open/selective/limited |
| winners / award_amount | `awards[].suppliers[].name` / `awards[].value` |
| date | release `date` (Asia/Taipei) |

Not available from notices (declared missing): planning, tenderPeriod,
tender documents, contracts, implementation milestones.

## Taiwan method × OCDS × UNCITRAL
| 台灣 | English | OCDS | UNCITRAL Model Law (approx.) |
|---|---|---|---|
| 公開招標 | Open tendering | open | open tendering |
| 選擇性招標 | Selective tendering | selective | restricted tendering |
| 限制性招標 | Limited tendering | limited | single-source / restricted (conditions differ) |
| 小額採購逕洽 | Small-value direct | direct | request for quotations / direct (conditions differ) |

## Threshold sources (verified 2027-01-02)
- Announcement NT$1,500,000; small central NT$150,000; supervision
  works/goods NT$50,000,000, services NT$10,000,000 — PCC order
  工程企字第1110100798號, effective 2023-01-01.
- Large: works NT$200M / goods NT$100M / services NT$20M — 施行細則第8條.
- Tender period minima 14/21/28 days — 招標期限標準第2條.
- Bid bond cap 5% of budget, max NT$50,000,000 — 押標金保證金暨其他
  擔保作業辦法第9條 (law.moj.gov.tw).
- Objection/complaint — 政府採購法第75、76條.
- GPA 2025-2026 TWD thresholds — PCC official publication 2024-11-11
  (pcc.gov.tw eid=7579): Annex1 NT$5,450,000; Annex2 NT$8,380,000;
  Annex3 NT$16,770,000; construction NT$209,740,000. Period ended
  2026-12-31; flagged expired, update from PCC latest publication.
