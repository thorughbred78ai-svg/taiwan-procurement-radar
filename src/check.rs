//! Taiwan Government Procurement Act procedure check + WTO GPA applicability
//! + OCDS 1.1 mapping. Creator: HHHuang. License: MIT OR Apache-2.0.
//!
//! Threshold sources (verified 2027-01-02):
//! - 公告金額 NT$1,500,000 / 中央機關小額 NT$150,000 / 查核金額
//!   工程・財物 NT$50,000,000、勞務 NT$10,000,000:
//!   PCC order 工程企字第1110100798號 (effective 2023-01-01).
//! - 巨額採購 工程 NT$200M / 財物 NT$100M / 勞務 NT$20M:
//!   政府採購法施行細則第8條.
//! - 等標期下限 14/21/28 日: 招標期限標準第2條 (公開招標第一次).
//! - 押標金上限 預算5% 且不逾 NT$50,000,000:
//!   押標金保證金暨其他擔保作業辦法第9條 (PCC / law.moj.gov.tw).
//! - 異議/申訴期限: 政府採購法第75、76條 (law.moj.gov.tw).
//! - GPA 2025-2026 TWD thresholds: PCC official PDF
//!   (https://www.pcc.gov.tw/content/index?eid=7579, published 2024-11-11):
//!   Annex1 goods/services NT$5,450,000, Annex2 NT$8,380,000,
//!   Annex3 NT$16,770,000, construction NT$209,740,000 (all annexes).
//!   Period ended 2026-12-31; after that values are flagged
//!   expired_needs_update, never silently reused as current.
//! This is a screening aid, not legal advice. cannot_judge != compliant.

use serde::Deserialize;
use serde_json::{json, Value};

pub const ANNOUNCE: i64 = 1_500_000;
pub const SMALL_CENTRAL: i64 = 150_000;
pub const GPA_PERIOD: &str = "2025-2026";
pub const GPA_PERIOD_END_EPOCH: i64 = 1_798_761_600; // 2026-12-31T16:00Z = 2027-01-01T00:00+08

pub fn supervision(category: &str) -> Option<i64> {
    match category {
        "works" | "goods" => Some(50_000_000),
        "services" => Some(10_000_000),
        _ => None,
    }
}
pub fn large(category: &str) -> Option<i64> {
    match category {
        "works" => Some(200_000_000),
        "goods" => Some(100_000_000),
        "services" => Some(20_000_000),
        _ => None,
    }
}
/// GPA TWD threshold (2025-2026) by annex (1/2/3) and category.
pub fn gpa_threshold_twd(annex: i64, category: &str) -> Option<i64> {
    if category == "works" {
        return match annex { 1 | 2 | 3 => Some(209_740_000), _ => None };
    }
    match annex {
        1 => Some(5_450_000),
        2 => Some(8_380_000),
        3 => Some(16_770_000),
        _ => None,
    }
}
pub fn gpa_threshold_sdr(annex: i64, category: &str) -> Option<i64> {
    if category == "works" {
        return match annex { 1 | 2 | 3 => Some(5_000_000), _ => None };
    }
    match annex { 1 => Some(130_000), 2 => Some(200_000), 3 => Some(400_000), _ => None }
}

/// OCDS / UNCITRAL procurementMethod mapping for Taiwan tender methods.
pub fn ocds_method(tw: &str) -> &'static str {
    match tw {
        "open" | "公開招標" => "open",
        "selective" | "選擇性招標" => "selective",
        "limited" | "限制性招標" => "limited",
        "direct" | "小額採購" | "逕洽" => "direct",
        _ => "cannot_judge",
    }
}

#[derive(Deserialize, Default)]
pub struct CheckInput {
    /// works | goods | services
    pub category: Option<String>,
    pub amount_twd: Option<i64>,
    /// central | local | other | unknown
    pub agency_level: Option<String>,
    /// open | selective | limited | direct
    pub method: Option<String>,
    /// GPA annex 1 | 2 | 3 | 0 (not listed) | null (unknown)
    pub gpa_annex: Option<i64>,
    /// whether the subject matter is in Taiwan's GPA coverage schedule
    pub gpa_subject_covered: Option<bool>,
}

pub fn run_check(input: &CheckInput, now_epoch: i64) -> Value {
    let category = input.category.clone().unwrap_or_default();
    let amount = input.amount_twd;
    let mut items: Vec<Value> = Vec::new();
    let mut item = |code: &str, status: &str, zh: String, en: String, basis: &str| {
        items.push(json!({"code": code, "status": status, "zh": zh, "en": en, "basis": basis}));
    };

    let (sup, big) = (supervision(&category), large(&category));
    let tier = match (amount, sup, big) {
        (Some(a), Some(s), Some(b)) if a >= b => "large",
        (Some(a), Some(s), _) if a >= s => "supervision",
        (Some(a), _, _) if a >= ANNOUNCE => "announcement",
        (Some(a), _, _) if a > SMALL_CENTRAL => "below_announcement",
        (Some(_), _, _) => "small",
        _ => "cannot_judge",
    };
    match amount {
        Some(a) if sup.is_some() => item("amount_tier", "info",
            format!("採購金額級距：{tier}（金額 NT${a}；公告金額 NT${ANNOUNCE}、查核金額 NT${}、巨額 NT${}）", sup.unwrap(), big.unwrap()),
            format!("Amount tier: {tier} (NT${a}; announcement NT${ANNOUNCE}, supervision NT${}, large NT${})", sup.unwrap(), big.unwrap()),
            "工程企字第1110100798號；施行細則第8條"),
        _ => item("amount_tier", "cannot_judge",
            "類別或金額缺失，級距無法判讀".into(),
            "Category or amount missing; tier cannot be judged".into(), "cannot_judge"),
    }

    // Tender period minimum (open tender, first announcement).
    let min_days: Option<i64> = match tier {
        "announcement" => Some(14),
        "supervision" => Some(21),
        "large" => Some(28),
        _ => None,
    };
    match (input.method.as_deref(), min_days) {
        (Some("open") | None, Some(d)) => item("tender_period", "info",
            format!("公開招標第一次等標期不得少於 {d} 日（電子領標/公開閱覽等折減另依招標期限標準，本工具不計算折減）"),
            format!("Open tender minimum tender period: {d} days (e-bidding/preview reductions not computed here)"),
            "招標期限標準第2條；政府採購法第28條"),
        _ => item("tender_period", "cannot_judge",
            "未達公告金額或非公開招標之等標期依招標方式與個案認定，本工具無法判讀".into(),
            "Tender period below announcement threshold or for non-open methods depends on the case; cannot judge here".into(),
            "招標期限標準"),
    }

    // Bid bond cap.
    match amount {
        Some(a) if a > 0 => {
            let cap = (a / 20).min(50_000_000);
            item("bid_bond_cap", "info",
                format!("押標金原則上限 NT${cap}（預算金額 5% 與 NT$50,000,000 取低者）；勞務採購以免收為原則、未達公告金額工程/財物得免收、議價得免收"),
                format!("Bid bond cap in principle NT${cap} (lower of 5% of budget and NT$50,000,000); services in principle exempt, below-announcement works/goods and negotiated procurement may be exempt"),
                "押標金保證金暨其他擔保作業辦法第9條；政府採購法第30條");
        }
        _ => item("bid_bond_cap", "cannot_judge", "金額缺失，押標金上限無法判讀".into(),
            "Amount missing; bid bond cap cannot be judged".into(), "cannot_judge"),
    }

    item("objection_complaint", "info",
        "異議：對招標文件自公告/邀標次日起等標期四分之一（不得少於10日）；對過程/結果自通知或公告次日起10日（至遲決標次日起15日）。申訴：公告金額以上，對異議處理結果不服者自收受次日起15日內向採購申訴審議委員會提出".into(),
        "Objection: tender documents within 1/4 of tender period from day after announcement (min 10 days); process/result within 10 days of notice (at latest 15 days after award). Complaint: for procurement at/above announcement threshold, within 15 days of objection result to the procurement complaint review board".into(),
        "政府採購法第75、76條");

    // GPA applicability: annex x subject x amount.
    let gpa_expired = now_epoch > GPA_PERIOD_END_EPOCH;
    let gpa = match (input.gpa_annex, input.gpa_subject_covered, amount) {
        (Some(0), _, _) => json!({"status":"not_applicable","zh":"機關不在 GPA 承諾開放清單附件內","en":"Agency not in GPA coverage annexes"}),
        (Some(annex), Some(false), _) => json!({"status":"not_applicable","annex":annex,"zh":"標的不在承諾開放範圍","en":"Subject matter not covered"}),
        (Some(annex), Some(true), Some(a)) => match gpa_threshold_twd(annex, &category) {
            Some(th) if a >= th => json!({"status":"applicable","annex":annex,
                "threshold_twd":th,"threshold_sdr":gpa_threshold_sdr(annex,&category),
                "period":GPA_PERIOD,"period_expired":gpa_expired,
                "zh":"達 GPA 門檻：須開放 GPA 會員國廠商、刊登英文摘要公告、等標期原則 40 日（折減情形另依規定）",
                "en":"GPA threshold met: open to GPA party suppliers, English summary notice, tender period in principle 40 days (reductions per rules)"}),
            Some(th) => json!({"status":"below_threshold","annex":annex,"threshold_twd":th,
                "threshold_sdr":gpa_threshold_sdr(annex,&category),"period":GPA_PERIOD,
                "period_expired":gpa_expired,
                "zh":"未達 GPA 門檻金額","en":"Below GPA threshold"}),
            None => json!({"status":"cannot_judge","zh":"附件或類別無法判讀","en":"Annex/category cannot be judged"}),
        },
        _ => json!({"status":"cannot_judge","period":GPA_PERIOD,"period_expired":gpa_expired,
            "zh":"GPA 適用需同時確認機關附件、標的開放範圍與金額；資料不全無法判讀",
            "en":"GPA applicability needs annex, subject coverage and amount; incomplete input cannot be judged"}),
    };
    if gpa_expired {
        item("gpa_period", "cannot_judge",
            format!("GPA 新臺幣門檻為 {GPA_PERIOD} 適用期公告值，期間已屆滿；2027-2028 門檻以工程會最新公告為準，本結果僅供對照"),
            format!("GPA TWD thresholds are the {GPA_PERIOD} published values and that period has ended; use PCC's latest publication for 2027-2028"),
            "工程會 2025-2026 門檻金額公告（2024-11-11）");
    }

    json!({
        "schema": "tw-procurement-check/1",
        "input": {"category": category, "amount_twd": amount,
                  "agency_level": input.agency_level, "method": input.method,
                  "ocds_procurement_method": input.method.as_deref().map(ocds_method)},
        "tier": tier,
        "thresholds_twd": {"announcement": ANNOUNCE, "small_central": SMALL_CENTRAL,
                           "supervision": sup, "large": big},
        "min_tender_period_days": min_days,
        "items": items,
        "gpa": gpa,
        "sources": [
            "https://www.pcc.gov.tw/content/index?eid=7579&lang=1&ltype=A",
            "https://law.moj.gov.tw/LawClass/LawSingle.aspx?pcode=A0030079&flno=9",
            "https://web.pcc.gov.tw/"
        ],
        "disclaimer_zh": "檢核輔助，非法律意見；最終依主管機關公告、招標文件與專業判斷。cannot_judge 不代表合規或安全。",
        "disclaimer_en": "Screening aid, not legal advice; final judgement rests with the competent authority, tender documents and professional review. cannot_judge never means compliant or safe.",
    })
}

pub fn thresholds_json(now_epoch: i64) -> Value {
    json!({
        "schema": "tw-procurement-thresholds/1",
        "announcement_twd": ANNOUNCE, "small_central_twd": SMALL_CENTRAL,
        "supervision_twd": {"works": 50_000_000, "goods": 50_000_000, "services": 10_000_000},
        "large_twd": {"works": 200_000_000, "goods": 100_000_000, "services": 20_000_000},
        "min_tender_period_days_open": {"announcement": 14, "supervision": 21, "large": 28},
        "bid_bond": {"percent_of_budget_cap": 5, "absolute_cap_twd": 50_000_000},
        "gpa": {"period": GPA_PERIOD, "period_expired": now_epoch > GPA_PERIOD_END_EPOCH,
                "annex1_goods_services_twd": 5_450_000, "annex2_goods_services_twd": 8_380_000,
                "annex3_goods_services_twd": 16_770_000, "construction_twd": 209_740_000,
                "sdr": {"annex1": 130_000, "annex2": 200_000, "annex3": 400_000, "construction": 5_000_000}},
        "method_mapping": [
            {"tw_zh":"公開招標","tw_en":"Open tendering","ocds":"open","uncitral":"open tendering"},
            {"tw_zh":"選擇性招標","tw_en":"Selective tendering","ocds":"selective","uncitral":"restricted tendering"},
            {"tw_zh":"限制性招標","tw_en":"Limited tendering","ocds":"limited","uncitral":"single-source / restricted (conditions differ)"},
            {"tw_zh":"小額採購逕洽","tw_en":"Small-value direct purchase","ocds":"direct","uncitral":"request for quotations / direct (conditions differ)"}
        ],
        "sources": ["https://www.pcc.gov.tw/content/index?eid=7579&lang=1&ltype=A",
                    "https://law.moj.gov.tw/LawClass/LawSingle.aspx?pcode=A0030079&flno=9"],
        "note_zh": "GPA 門檻為 2025-2026 適用期公告值，逾期須以工程會最新公告更新；cannot_judge 不代表合規。",
        "note_en": "GPA thresholds are 2025-2026 published values; after expiry use PCC latest publication. cannot_judge never means compliant.",
    })
}

/// Convert one normalized record (record_json shape) to an OCDS 1.1 release.
/// Missing fields are omitted, never fabricated; gaps listed in x_missing.
pub fn ocds_release(r: &Value) -> Value {
    let unit_id = r["unit_id"].as_str().unwrap_or("");
    let job = r["job_number"].as_str().unwrap_or("");
    let notice = r["notice_type"].as_str().unwrap_or("");
    let is_award = notice.contains("決標") && !notice.contains("無法決標");
    let date = r["date"].as_i64().unwrap_or(0);
    let date_iso = if date > 10_000_000 {
        format!("{}-{:02}-{:02}T00:00:00+08:00", date / 10000, (date / 100) % 100, date % 100)
    } else { String::new() };
    let method = if notice.contains("公開招標") { "open" }
        else if notice.contains("選擇性") { "selective" }
        else if notice.contains("限制性") { "limited" }
        else if notice.contains("公開取得") { "limited" }
        else { "cannot_judge" };
    let mut missing: Vec<&str> = vec!["planning", "tender.tenderPeriod", "tender.documents",
        "contracts", "implementation"];
    if r["budget_amount"].is_null() { missing.push("tender.value"); }
    if !is_award { missing.push("awards"); }
    let mut release = json!({
        "ocid": format!("ocds-tw-pcc-{unit_id}-{job}"),
        "id": format!("{unit_id}-{job}-{date}"),
        "date": date_iso,
        "tag": [if is_award { "award" } else { "tender" }],
        "initiationType": "tender",
        "language": "zh",
        "buyer": {"name": r["unit_name"], "id": unit_id},
        "tender": {
            "id": job, "title": r["title"],
            "status": if notice.contains("無法決標") { "unsuccessful" } else if is_award { "complete" } else { "active" },
            "procurementMethod": method,
            "mainProcurementCategory": match r["category"].as_str().unwrap_or("") {
                c if c.contains("工程") => "works",
                c if c.contains("財物") => "goods",
                c if c.contains("勞務") => "services",
                _ => "cannot_judge",
            },
        },
        "x_source_notice_type_zh": notice,
        "x_source_url": r["source_url"],
        "x_missing_fields": missing,
    });
    if let Some(b) = r["budget_amount"].as_i64() {
        release["tender"]["value"] = json!({"amount": b, "currency": "TWD"});
    }
    if is_award {
        let winners: Vec<Value> = r["winners"].as_array().map(|a| a.iter()
            .map(|w| json!({"name": w})).collect()).unwrap_or_default();
        let mut award = json!({"id": format!("{job}-award"), "title": r["title"],
            "status": "active", "suppliers": winners});
        if let Some(a) = r["award_amount"].as_i64() {
            award["value"] = json!({"amount": a, "currency": "TWD"});
        }
        release["awards"] = json!([award]);
    }
    release
}

pub fn ocds_package(records: &[Value], published_epoch: i64) -> Value {
    json!({
        "uri": "https://github.com/thorughbred78ai-svg/taiwan-procurement-radar",
        "version": "1.1",
        "publishedDate_epoch": published_epoch,
        "publisher": {"name": "taiwan-procurement-radar (HHHuang), unofficial mapping of PCC public notices via g0v mirror"},
        "license": "https://opendatacommons.org/licenses/by/1-0/",
        "releases": records.iter().map(ocds_release).collect::<Vec<_>>(),
        "x_note_zh": "OCDS 標準由 Open Contracting Partnership 維護（Apache-2.0）；本匯出為非官方對照，缺欄位明示於 x_missing_fields，不假造。正式資料以政府電子採購網為準。",
        "x_note_en": "OCDS is maintained by the Open Contracting Partnership (Apache-2.0); this is an unofficial mapping, missing fields declared in x_missing_fields, never fabricated. Official notices prevail.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input(cat: &str, amt: i64) -> CheckInput {
        CheckInput { category: Some(cat.into()), amount_twd: Some(amt),
            method: Some("open".into()), ..Default::default() }
    }
    #[test]
    fn tier_boundaries() {
        let now = 1_700_000_000;
        assert_eq!(run_check(&input("works", 150_000), now)["tier"], "small");
        assert_eq!(run_check(&input("works", 150_001), now)["tier"], "below_announcement");
        assert_eq!(run_check(&input("works", 1_499_999), now)["tier"], "below_announcement");
        assert_eq!(run_check(&input("works", 1_500_000), now)["tier"], "announcement");
        assert_eq!(run_check(&input("works", 50_000_000), now)["tier"], "supervision");
        assert_eq!(run_check(&input("services", 10_000_000), now)["tier"], "supervision");
        assert_eq!(run_check(&input("services", 20_000_000), now)["tier"], "large");
        assert_eq!(run_check(&input("goods", 100_000_000), now)["tier"], "large");
        assert_eq!(run_check(&input("works", 200_000_000), now)["tier"], "large");
        assert_eq!(run_check(&CheckInput::default(), now)["tier"], "cannot_judge");
    }
    #[test]
    fn tender_period_and_bond_cap() {
        let now = 1_700_000_000;
        assert_eq!(run_check(&input("works", 1_500_000), now)["min_tender_period_days"], 14);
        assert_eq!(run_check(&input("works", 50_000_000), now)["min_tender_period_days"], 21);
        assert_eq!(run_check(&input("works", 200_000_000), now)["min_tender_period_days"], 28);
        // 5% of 2B = 100M -> capped at 50M, present in item text
        let out = run_check(&input("works", 2_000_000_000), now);
        let bond = out["items"].as_array().unwrap().iter()
            .find(|i| i["code"] == "bid_bond_cap").unwrap();
        assert!(bond["zh"].as_str().unwrap().contains("50000000"));
    }
    #[test]
    fn gpa_three_conditions() {
        let now = 1_700_000_000; // within 2025-2026? no: 2023, not expired flag logic only checks end
        let mut i = input("goods", 5_450_000);
        i.gpa_annex = Some(1); i.gpa_subject_covered = Some(true);
        assert_eq!(run_check(&i, now)["gpa"]["status"], "applicable");
        i.amount_twd = Some(5_449_999);
        assert_eq!(run_check(&i, now)["gpa"]["status"], "below_threshold");
        i.amount_twd = Some(99_000_000); i.gpa_subject_covered = Some(false);
        assert_eq!(run_check(&i, now)["gpa"]["status"], "not_applicable");
        i.gpa_annex = Some(0); i.gpa_subject_covered = Some(true);
        assert_eq!(run_check(&i, now)["gpa"]["status"], "not_applicable");
        let mut j = input("works", 209_740_000);
        j.gpa_annex = Some(3); j.gpa_subject_covered = Some(true);
        assert_eq!(run_check(&j, now)["gpa"]["status"], "applicable");
        // unknown annex -> cannot_judge, never applicable
        assert_eq!(run_check(&input("goods", 99_000_000), now)["gpa"]["status"], "cannot_judge");
        // expired period flagged after 2026
        let out = run_check(&j, GPA_PERIOD_END_EPOCH + 1);
        assert_eq!(out["gpa"]["period_expired"], true);
    }
    #[test]
    fn ocds_mapping_no_fabrication() {
        let r = json!({"date":20261224,"notice_type":"決標公告","title":"測試工程",
            "category":"工程類","job_number":"1151","unit_id":"A.1","unit_name":"某機關",
            "budget_amount":10000000,"award_amount":9000000,"winners":["甲公司"],
            "source_url":"https://web.pcc.gov.tw/"});
        let rel = ocds_release(&r);
        assert_eq!(rel["ocid"], "ocds-tw-pcc-A.1-1151");
        assert_eq!(rel["tag"][0], "award");
        assert_eq!(rel["tender"]["mainProcurementCategory"], "works");
        assert_eq!(rel["awards"][0]["value"]["amount"], 9000000);
        assert!(rel["x_missing_fields"].as_array().unwrap()
            .iter().any(|m| m == "contracts"));
        let t = json!({"date":20261224,"notice_type":"公開招標公告","title":"x",
            "category":"財物類","job_number":"2","unit_id":"B","unit_name":"機關",
            "budget_amount":null,"award_amount":null,"winners":[],"source_url":""});
        let rel2 = ocds_release(&t);
        assert_eq!(rel2["tender"]["procurementMethod"], "open");
        assert!(rel2["tender"].get("value").is_none());
        assert_eq!(ocds_method("限制性招標"), "limited");
        assert_eq!(ocds_method("???"), "cannot_judge");
    }
}
