# Changelog

All notable changes to taiwan-procurement-radar are documented here.
Format: Keep a Changelog; versioning: SemVer.

## [1.1.0] - 2027-01-02
- Procurement Act procedure check (`/check`, POST `/api/check`, `/api/check/thresholds`): amount tiers, tender-period minima, bid-bond cap, objection/complaint deadlines, WTO GPA applicability (2025-2026 thresholds, expiry flagged). OCDS 1.1 export `/api/export.ocds.json` + `docs/OCDS-MAPPING.md` (TW/OCDS/UNCITRAL method mapping). Screening aid, not legal advice.

## [Unreleased]
- hh-spec-v2 unified-spec migration (docs/CI/checker; no behaviour change).

## Unreleased
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.
- hh-spec-v5 (hh-pii-v1): personal-data protection checklist, `scripts/check_pii.py` DLP scanner, checker `pii:*` + verify pii-scan gate; zero-trust API / rate-limit / cumulative-anomaly guidance. 2026-12-31 fleet revamp.

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de switcher translating visible UI text; untranslated proper nouns/upstream data may remain original or English, cannot_judge never means safe.
- hh-spec-v3: verification gate script, AI default qwen3.5:0.8b think:false, low-cost analysis/visual rules.
