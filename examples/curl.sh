#!/usr/bin/env bash
# taiwan-procurement-radar examples. Creator: HHHuang. MIT.
set -euo pipefail
BASE="${PROCUREMENT_RADAR_BASE:-http://127.0.0.1:8930}"
curl -s "$BASE/healthz"; echo
curl -s "$BASE/api/info"; echo
curl -s "$BASE/api/search?q=%E6%B0%B4%E5%88%A9&kind=title" | head -c 600; echo
curl -s "$BASE/api/date?date=20261224&type=award&limit=5" | head -c 600; echo
curl -s "$BASE/api/analyze?date=20261224" | head -c 600; echo
curl -s "$BASE/api/rules"; echo
# Create a rule (local write):
# curl -s -X POST "$BASE/api/rules" -H 'Content-Type: application/json' \
#   -d '{"id":"","name":"water","keyword":"水利","agency":"","region":"","min_amount":null,"max_amount":null,"kind":"tender","enabled":true}'
curl -s "$BASE/api/export.csv?date=20261224&type=award" | head -5
