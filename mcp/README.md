# MCP / AI agent integration

Creator: HHHuang. License: MIT.

This service exposes a plain local HTTP JSON API (see `../docs/API.md`),
which MCP servers and AI agents can wrap as tools. Suggested tool mapping:

| Tool | HTTP call |
|---|---|
| `procurement_info` | `GET /api/info` |
| `procurement_search` | `GET /api/search?q={q}&kind={title\|company}` |
| `procurement_by_date` | `GET /api/date?date={YYYYMMDD}&type={type}` |
| `procurement_tender` | `GET /api/tender?unit_id={}&job_number={}` |
| `procurement_analyze` | `GET /api/analyze?date={YYYYMMDD}` |
| `procurement_rules_match` | `GET /api/rules/match?date={YYYYMMDD}` |

Rules for agents: red flags are statistical hints, not wrongdoing
findings; upstream failure means cannot judge; personal-data fields are
dropped by design; write actions (rule CRUD) need user confirmation.
A ready-made agent skill description is in `../SKILL.md`.
