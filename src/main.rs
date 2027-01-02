// 台灣政府採購雷達 / Taiwan Procurement Radar
// Creator: HHHuang. License: MIT.
//
// 功能：政府採購標案/決標公開資料查詢、機會訂閱規則（關鍵字/機關/金額/地區
//       本機 CRUD）、紅旗統計提示、機關/廠商關係彙總、CSV 匯出。
//
// 資料來源（2026-12-26 實測，免金鑰）：
//   官方：政府電子採購網 https://web.pcc.gov.tw/（行政院公共工程委員會）。
//         官方網站無公開 JSON API；data.gov.tw API 實測需 Authorization Key。
//   實際抓取：g0v 社群鏡像 https://pcc-api.openfun.app （原 pcc.g0v.ronny.tw
//         301 轉址至此），免金鑰、需一般 User-Agent（無 UA 實測 403）。
//         實測：/api/getinfo 200（最新資料 2026-12-24、公告數 14,802,702）、
//         /api/listbydate?date=20261224 200（4,099 筆，約 5MB）、
//         /api/searchbytitle、/api/searchbycompanyname、/api/listbyunit、
//         /api/tender 皆 200。鏡像為第三方整理，正式資料以官方網站為準。
// 個資：明細中的聯絡人/電話/電子郵件/廠商地址等欄位一律丟棄，不回傳、不儲存。
// 紅旗：僅為統計提示（單一投標、決標接近預算、短期重複得標等），
//       不是違法認定；無資料時標示「無法判讀」，不標示安全。
// 上游抓取以系統 curl 子程序進行（與同系列專案一致）；查詢快取 600 秒，
// 每日清單修剪後快取於 data/（gitignore）。
// 本機 127.0.0.1 無登入，訂閱規則存於 data/rules.json，勿直接公開至網際網路。

#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::{get, put},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const INDEX: &str = include_str!("index.html");
const CHECK_PAGE: &str = include_str!("check.html");
mod check;
const MIRROR: &str = "https://pcc-api.openfun.app";
const OFFICIAL: &str = "https://web.pcc.gov.tw/";
const APP_UA: &str = "Mozilla/5.0 (compatible; taiwan-procurement-radar/1.0; open source)";
const CACHE_TTL_SECS: u64 = 600;
const COUNTIES: &[&str] = &[
    "臺北市", "台北市", "新北市", "桃園市", "臺中市", "台中市", "臺南市", "台南市",
    "高雄市", "基隆市", "新竹市", "嘉義市", "新竹縣", "苗栗縣", "彰化縣", "南投縣",
    "雲林縣", "嘉義縣", "屏東縣", "宜蘭縣", "花蓮縣", "臺東縣", "台東縣", "澎湖縣",
    "金門縣", "連江縣",
];
/// Detail keys containing any of these are personal data: dropped, never returned.
const PII_MARKERS: &[&str] = &[
    "聯絡人", "聯絡電話", "電子郵件", "廠商地址", "聯絡地址", "身分證", "負責人",
    "contact person", "phone", "e-mail", "email",
];

fn now_epoch() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn url_encode(s: &str) -> String {
    tw_data_utils::url_encode(s)
}

fn csv_escape(s: &str) -> String {
    tw_data_utils::csv_escape(s)
}

fn is_pii_key(k: &str) -> bool {
    let lower = k.to_lowercase();
    PII_MARKERS.iter().any(|m| lower.contains(&m.to_lowercase()))
}

/// Region hint from agency name prefix; empty when it cannot be judged.
fn region_of(unit_name: &str) -> &'static str {
    for c in COUNTIES {
        if unit_name.starts_with(c) {
            return c;
        }
    }
    ""
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct Record {
    date: i64,
    notice_type: String,
    title: String,
    category: String,
    job_number: String,
    unit_id: String,
    unit_name: String,
    dept_name: String,
    region: String,
    budget_amount: Option<i64>,
    award_amount: Option<i64>,
    companies: Vec<String>,
    winners: Vec<String>,
    source_url: String,
}

fn normalize(v: &Value) -> Option<Record> {
    let brief = v.get("brief")?;
    let companies_obj = brief.get("companies");
    let names: Vec<String> = companies_obj
        .and_then(|c| c.get("names"))
        .and_then(|n| n.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default();
    // Winners: names whose role keys mention 得標 (awarded).
    let mut winners = Vec::new();
    if let Some(nk) = companies_obj.and_then(|c| c.get("name_key")).and_then(|n| n.as_object()) {
        for (name, roles) in nk {
            let awarded = roles
                .as_array()
                .map(|a| a.iter().any(|r| r.as_str().map(|s| s.contains("得標")).unwrap_or(false)))
                .unwrap_or(false);
            if awarded {
                winners.push(name.clone());
            }
        }
    }
    let unit_name = v.get("unit_name").and_then(|x| x.as_str()).unwrap_or("").to_string();
    Some(Record {
        date: v.get("date").and_then(|x| x.as_i64()).unwrap_or(0),
        notice_type: brief.get("type").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        title: brief.get("title").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        category: brief.get("category").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        job_number: v.get("job_number").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        unit_id: v.get("unit_id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        region: region_of(&unit_name).to_string(),
        unit_name,
        dept_name: v.get("dept_name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        budget_amount: v.get("budget_amount").and_then(|x| x.as_i64()),
        award_amount: v.get("award_amount").and_then(|x| x.as_i64()),
        companies: names,
        winners,
        source_url: v.get("source_url").and_then(|x| x.as_str()).unwrap_or(OFFICIAL).to_string(),
    })
}

fn normalize_list(v: &Value) -> Vec<Record> {
    v.get("records")
        .and_then(|r| r.as_array())
        .map(|a| a.iter().filter_map(normalize).collect())
        .unwrap_or_default()
}

fn is_award(r: &Record) -> bool {
    r.notice_type.contains("決標") && !r.notice_type.contains("無法決標")
}
fn is_tender(r: &Record) -> bool {
    r.notice_type.contains("招標") || r.notice_type.contains("公開取得")
}

/// Statistical red-flag hints for one record. Hints only, never a finding
/// of wrongdoing; missing inputs produce no hint (cannot judge).
fn record_flags(r: &Record) -> Vec<&'static str> {
    let mut flags = Vec::new();
    if is_award(r) {
        if let (Some(b), Some(a)) = (r.budget_amount, r.award_amount) {
            if b > 0 && a as f64 / b as f64 >= 0.95 {
                flags.push("award_near_budget");
            }
            if b > 0 && a > b {
                flags.push("award_over_budget");
            }
        }
        if r.companies.len() == 1 {
            flags.push("single_company_in_notice");
        }
        if let Some(a) = r.award_amount {
            if a >= 1_000_000 && a % 100_000 == 0 {
                flags.push("round_award_amount");
            }
        }
    }
    if r.notice_type.contains("無法決標") {
        flags.push("failed_tender");
    }
    flags
}

fn record_json(r: &Record) -> Value {
    let mut v = serde_json::to_value(r).unwrap_or(json!({}));
    v["flags"] = json!(record_flags(r));
    v["award_ratio"] = match (r.budget_amount, r.award_amount) {
        (Some(b), Some(a)) if b > 0 => json!((a as f64 / b as f64 * 10000.0).round() / 10000.0),
        _ => Value::Null,
    };
    v
}

#[derive(Clone, Serialize, Deserialize)]
struct Rule {
    id: String,
    name: String,
    #[serde(default)]
    keyword: String,
    #[serde(default)]
    agency: String,
    #[serde(default)]
    region: String,
    #[serde(default)]
    min_amount: Option<i64>,
    #[serde(default)]
    max_amount: Option<i64>,
    /// "tender" | "award" | "all"
    #[serde(default = "default_kind")]
    kind: String,
    #[serde(default = "default_true")]
    enabled: bool,
}
fn default_kind() -> String { "tender".to_string() }
fn default_true() -> bool { true }

fn rule_matches(rule: &Rule, r: &Record) -> bool {
    if !rule.enabled {
        return false;
    }
    match rule.kind.as_str() {
        "tender" if !is_tender(r) => return false,
        "award" if !is_award(r) => return false,
        _ => {}
    }
    if !rule.keyword.is_empty()
        && !r.title.contains(&rule.keyword)
        && !r.category.contains(&rule.keyword)
    {
        return false;
    }
    if !rule.agency.is_empty()
        && !r.unit_name.contains(&rule.agency)
        && !r.dept_name.contains(&rule.agency)
    {
        return false;
    }
    if !rule.region.is_empty() && r.region != rule.region {
        return false;
    }
    let amount = r.award_amount.or(r.budget_amount);
    if let Some(min) = rule.min_amount {
        if amount.map(|a| a < min).unwrap_or(true) {
            return false;
        }
    }
    if let Some(max) = rule.max_amount {
        if amount.map(|a| a > max).unwrap_or(true) {
            return false;
        }
    }
    true
}

/// Agency/vendor aggregates + repeat-winner hints over a record set.
fn analyze(records: &[Record]) -> Value {
    let mut agencies: HashMap<String, (i64, i64, i64)> = HashMap::new(); // notices, awards, award_sum
    let mut vendors: HashMap<String, (i64, i64, HashSet<String>)> = HashMap::new();
    let mut pair: HashMap<(String, String), i64> = HashMap::new();
    let mut flag_counts: HashMap<&str, i64> = HashMap::new();
    let mut flagged: Vec<Value> = Vec::new();
    for r in records {
        let e = agencies.entry(r.unit_name.clone()).or_default();
        e.0 += 1;
        if is_award(r) {
            e.1 += 1;
            e.2 += r.award_amount.unwrap_or(0);
            for w in &r.winners {
                let ve = vendors.entry(w.clone()).or_default();
                ve.0 += 1;
                ve.1 += r.award_amount.unwrap_or(0);
                ve.2.insert(r.unit_name.clone());
                *pair.entry((r.unit_name.clone(), w.clone())).or_default() += 1;
            }
        }
        let flags = record_flags(r);
        for f in &flags {
            *flag_counts.entry(f).or_default() += 1;
        }
        if !flags.is_empty() && flagged.len() < 200 {
            flagged.push(record_json(r));
        }
    }
    let mut agency_list: Vec<Value> = agencies
        .into_iter()
        .map(|(name, (n, a, sum))| {
            json!({"unit_name": name, "region": region_of(&name), "notices": n,
                   "awards": a, "award_sum": sum})
        })
        .collect();
    agency_list.sort_by_key(|v| -v["award_sum"].as_i64().unwrap_or(0));
    agency_list.truncate(30);
    let mut vendor_list: Vec<Value> = vendors
        .into_iter()
        .map(|(name, (wins, sum, ags))| {
            json!({"company": name, "wins": wins, "award_sum": sum,
                   "agencies": ags.len(),
                   "repeat_winner_hint": wins >= 3})
        })
        .collect();
    vendor_list.sort_by_key(|v| -v["award_sum"].as_i64().unwrap_or(0));
    vendor_list.truncate(30);
    let mut pair_list: Vec<Value> = pair
        .into_iter()
        .filter(|(_, c)| *c >= 2)
        .map(|((agency, company), c)| {
            json!({"unit_name": agency, "company": company, "wins_together": c,
                   "repeat_pair_hint": true})
        })
        .collect();
    pair_list.sort_by_key(|v| -v["wins_together"].as_i64().unwrap_or(0));
    pair_list.truncate(30);
    json!({
        "records": records.len(),
        "flag_counts": flag_counts,
        "flagged": flagged,
        "agencies": agency_list,
        "vendors": vendor_list,
        "repeat_pairs": pair_list,
        "disclaimer_zh": "紅旗僅為統計提示，不是違法認定；請查閱官方公告原文與採購程序。",
        "disclaimer_en": "Red flags are statistical hints only, not a finding of wrongdoing; check the official notice and procurement process.",
    })
}

struct AppState {
    cache: Mutex<HashMap<String, (Instant, Value)>>,
    rules: Mutex<Vec<Rule>>,
    last_activity: Mutex<Instant>,
}

fn data_dir() -> std::path::PathBuf {
    std::env::var("DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| "data".into())
}

fn load_rules() -> Vec<Rule> {
    let p = data_dir().join("rules.json");
    std::fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_rules(rules: &[Rule]) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(s) = serde_json::to_string_pretty(rules) {
        let _ = std::fs::write(dir.join("rules.json"), s);
    }
}

/// Fetch JSON via curl subprocess; returns (http_status, parsed_json).
async fn curl_json(url: &str) -> Result<(u16, Value), String> {
    let cfg = format!(
        "silent\nshow-error\nmax-time = 40\nuser-agent = \"{}\"\nurl = \"{}\"\nwrite-out = \"\\n__HTTP__%{{http_code}}\"\n",
        APP_UA.replace('\\', "\\\\").replace('"', "\\\""),
        url.replace('\\', "\\\\").replace('"', "\\\"")
    );
    let mut child = tokio::process::Command::new("curl")
        .args(["-K", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl spawn failed: {e}"))?;
    use tokio::io::AsyncWriteExt;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(cfg.as_bytes()).await;
    }
    let out = child.wait_with_output().await.map_err(|e| format!("curl wait failed: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, status) = match text.rsplit_once("\n__HTTP__") {
        Some((b, s)) => (b.to_string(), s.trim().parse::<u16>().unwrap_or(0)),
        None => (text.to_string(), 0),
    };
    if status != 200 {
        return Err(format!(
            "upstream HTTP {status}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let v: Value = serde_json::from_str(&body).map_err(|e| format!("upstream JSON parse: {e}"))?;
    Ok((status, v))
}

async fn cached_fetch(state: &AppState, key: &str, url: &str) -> Result<Value, String> {
    {
        let cache = state.cache.lock().unwrap();
        if let Some((at, v)) = cache.get(key) {
            if at.elapsed() < Duration::from_secs(CACHE_TTL_SECS) {
                return Ok(v.clone());
            }
        }
    }
    let (_, v) = curl_json(url).await?;
    state.cache.lock().unwrap().insert(key.to_string(), (Instant::now(), v.clone()));
    Ok(v)
}

/// One day's notices (trimmed records), disk-cached under data/.
async fn day_records(state: &AppState, date: &str) -> Result<Vec<Record>, String> {
    if date.len() != 8 || !date.bytes().all(|b| b.is_ascii_digit()) {
        return Err("date must be YYYYMMDD".to_string());
    }
    let path = data_dir().join(format!("cache-{date}.json"));
    if let Ok(s) = std::fs::read_to_string(&path) {
        if let Ok(recs) = serde_json::from_str::<Vec<Record>>(&s) {
            if !recs.is_empty() {
                return Ok(recs);
            }
        }
    }
    let url = format!("{MIRROR}/api/listbydate?date={date}");
    let v = cached_fetch(state, &format!("date:{date}"), &url).await?;
    let recs = normalize_list(&v);
    let _ = std::fs::create_dir_all(data_dir());
    if let Ok(s) = serde_json::to_string(&recs) {
        let _ = std::fs::write(&path, s);
    }
    Ok(recs)
}

fn err_json(status: StatusCode, msg: &str) -> Response {
    (
        status,
        Json(json!({
            "error": msg,
            "status": "cannot_judge",
            "official_url": OFFICIAL,
            "note_zh": "上游無法連線或無資料時標示無法判讀，不代表沒有標案；請至政府電子採購網查詢。",
            "note_en": "Upstream unavailable means cannot judge, not that no tenders exist; check the official PCC site.",
        })),
    )
        .into_response()
}

#[derive(Deserialize)]
struct SearchQ {
    q: Option<String>,
    page: Option<i64>,
    kind: Option<String>,
    date: Option<String>,
    #[serde(rename = "type")]
    notice_type: Option<String>,
    keyword: Option<String>,
    limit: Option<usize>,
    unit_id: Option<String>,
    job_number: Option<String>,
}

async fn api_info(State(state): State<Arc<AppState>>) -> Response {
    match cached_fetch(&state, "info", &format!("{MIRROR}/api/getinfo")).await {
        Ok(v) => Json(json!({
            "source": "g0v community mirror of 政府電子採購網 (PCC) public notices",
            "mirror_url": MIRROR,
            "official_url": OFFICIAL,
            "key_required": false,
            "latest_data_time": v.get("最新資料時間"),
            "oldest_data_time": v.get("最舊資料時間"),
            "notice_count": v.get("公告數"),
            "checked_at_epoch": now_epoch(),
        }))
        .into_response(),
        Err(e) => err_json(StatusCode::BAD_GATEWAY, &e),
    }
}

async fn api_search(State(state): State<Arc<AppState>>, Query(q): Query<SearchQ>) -> Response {
    let query = q.q.unwrap_or_default();
    if query.trim().is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "q is required");
    }
    let page = q.page.unwrap_or(1).max(1);
    let endpoint = if q.kind.as_deref() == Some("company") {
        "searchbycompanyname"
    } else {
        "searchbytitle"
    };
    let url = format!("{MIRROR}/api/{endpoint}?query={}&page={page}", url_encode(&query));
    match cached_fetch(&state, &format!("search:{endpoint}:{query}:{page}"), &url).await {
        Ok(v) => {
            let recs = normalize_list(&v);
            Json(json!({
                "query": query, "page": page,
                "total_records": v.get("total_records"),
                "total_pages": v.get("total_pages"),
                "records": recs.iter().map(record_json).collect::<Vec<_>>(),
                "official_url": OFFICIAL,
            }))
            .into_response()
        }
        Err(e) => err_json(StatusCode::BAD_GATEWAY, &e),
    }
}

fn filter_records(recs: Vec<Record>, q: &SearchQ) -> Vec<Record> {
    recs.into_iter()
        .filter(|r| match q.notice_type.as_deref() {
            Some("tender") => is_tender(r),
            Some("award") => is_award(r),
            Some("failed") => r.notice_type.contains("無法決標"),
            Some(t) if !t.is_empty() && t != "all" => r.notice_type.contains(t),
            _ => true,
        })
        .filter(|r| match &q.keyword {
            Some(k) if !k.is_empty() => {
                r.title.contains(k) || r.unit_name.contains(k) || r.category.contains(k)
            }
            _ => true,
        })
        .collect()
}

async fn api_date(State(state): State<Arc<AppState>>, Query(q): Query<SearchQ>) -> Response {
    let date = match &q.date {
        Some(d) => d.clone(),
        None => return err_json(StatusCode::BAD_REQUEST, "date=YYYYMMDD is required"),
    };
    match day_records(&state, &date).await {
        Ok(recs) => {
            let total = recs.len();
            let mut by_type: HashMap<String, i64> = HashMap::new();
            for r in &recs {
                *by_type.entry(r.notice_type.clone()).or_default() += 1;
            }
            let filtered = filter_records(recs, &q);
            let limit = q.limit.unwrap_or(200).min(2000);
            Json(json!({
                "date": date, "total": total, "by_type": by_type,
                "filtered": filtered.len(),
                "records": filtered.iter().take(limit).map(record_json).collect::<Vec<_>>(),
                "official_url": OFFICIAL,
            }))
            .into_response()
        }
        Err(e) => err_json(StatusCode::BAD_GATEWAY, &e),
    }
}

/// Tender detail with personal-data fields dropped.
async fn api_tender(State(state): State<Arc<AppState>>, Query(q): Query<SearchQ>) -> Response {
    let (unit_id, job) = match (&q.unit_id, &q.job_number) {
        (Some(u), Some(j)) if !u.is_empty() && !j.is_empty() => (u.clone(), j.clone()),
        _ => return err_json(StatusCode::BAD_REQUEST, "unit_id and job_number are required"),
    };
    let url = format!(
        "{MIRROR}/api/tender?unit_id={}&job_number={}",
        url_encode(&unit_id),
        url_encode(&job)
    );
    match cached_fetch(&state, &format!("tender:{unit_id}:{job}"), &url).await {
        Ok(v) => {
            let mut notices = Vec::new();
            if let Some(arr) = v.get("records").and_then(|r| r.as_array()) {
                for rec in arr {
                    let mut detail = serde_json::Map::new();
                    let mut bidder_count: Option<i64> = None;
                    if let Some(d) = rec.get("detail").and_then(|d| d.as_object()) {
                        for (k, val) in d {
                            if is_pii_key(k) {
                                continue; // personal data: dropped
                            }
                            if k.ends_with("投標廠商家數") {
                                bidder_count =
                                    val.as_str().and_then(|s| s.trim().parse().ok());
                            }
                            detail.insert(k.clone(), val.clone());
                        }
                    }
                    let mut flags: Vec<&str> = Vec::new();
                    if bidder_count == Some(1) {
                        flags.push("single_bidder");
                    }
                    notices.push(json!({
                        "notice_type": rec.pointer("/brief/type"),
                        "title": rec.pointer("/brief/title"),
                        "date": rec.get("date"),
                        "bidder_count": bidder_count,
                        "flags": flags,
                        "detail": detail,
                    }));
                }
            }
            Json(json!({
                "unit_id": unit_id, "job_number": job,
                "unit_name": v.get("unit_name"),
                "notices": notices,
                "pii_dropped": true,
                "official_url": OFFICIAL,
                "disclaimer_zh": "紅旗僅為統計提示，不是違法認定。",
                "disclaimer_en": "Red flags are statistical hints only, not a finding of wrongdoing.",
            }))
            .into_response()
        }
        Err(e) => err_json(StatusCode::BAD_GATEWAY, &e),
    }
}

async fn dataset_for(state: &AppState, q: &SearchQ) -> Result<(String, Vec<Record>), String> {
    if let Some(query) = &q.q {
        if !query.trim().is_empty() {
            let endpoint = if q.kind.as_deref() == Some("company") {
                "searchbycompanyname"
            } else {
                "searchbytitle"
            };
            let url = format!("{MIRROR}/api/{endpoint}?query={}&page=1", url_encode(query));
            let v = cached_fetch(state, &format!("search:{endpoint}:{query}:1"), &url).await?;
            return Ok((format!("search:{query}"), normalize_list(&v)));
        }
    }
    let date = q.date.clone().ok_or("date=YYYYMMDD or q=keyword is required")?;
    let recs = day_records(state, &date).await?;
    Ok((format!("date:{date}"), recs))
}

async fn api_analyze(State(state): State<Arc<AppState>>, Query(q): Query<SearchQ>) -> Response {
    match dataset_for(&state, &q).await {
        Ok((scope, recs)) => {
            let mut out = analyze(&recs);
            out["scope"] = json!(scope);
            out["official_url"] = json!(OFFICIAL);
            Json(out).into_response()
        }
        Err(e) => err_json(StatusCode::BAD_GATEWAY, &e),
    }
}

async fn api_export_csv(State(state): State<Arc<AppState>>, Query(q): Query<SearchQ>) -> Response {
    match dataset_for(&state, &q).await {
        Ok((_scope, recs)) => {
            let recs = filter_records(recs, &q);
            let mut csv = String::from(
                "date,notice_type,title,category,job_number,unit_id,unit_name,dept_name,region,budget_amount,award_amount,award_ratio,winners,flags,source_url\n",
            );
            for r in &recs {
                let ratio = match (r.budget_amount, r.award_amount) {
                    (Some(b), Some(a)) if b > 0 => format!("{:.4}", a as f64 / b as f64),
                    _ => String::new(),
                };
                let row = [
                    r.date.to_string(),
                    r.notice_type.clone(),
                    r.title.clone(),
                    r.category.clone(),
                    r.job_number.clone(),
                    r.unit_id.clone(),
                    r.unit_name.clone(),
                    r.dept_name.clone(),
                    r.region.clone(),
                    r.budget_amount.map(|x| x.to_string()).unwrap_or_default(),
                    r.award_amount.map(|x| x.to_string()).unwrap_or_default(),
                    ratio,
                    r.winners.join(";"),
                    record_flags(r).join(";"),
                    r.source_url.clone(),
                ];
                csv.push_str(
                    &row.iter().map(|c| csv_escape(c)).collect::<Vec<_>>().join(","),
                );
                csv.push('\n');
            }
            (
                [
                    (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                    (
                        header::CONTENT_DISPOSITION,
                        "attachment; filename=\"taiwan-procurement-radar.csv\"",
                    ),
                ],
                csv,
            )
                .into_response()
        }
        Err(e) => err_json(StatusCode::BAD_GATEWAY, &e),
    }
}

async fn api_rules_list(State(state): State<Arc<AppState>>) -> Response {
    Json(json!({ "rules": *state.rules.lock().unwrap() })).into_response()
}

async fn api_rules_create(
    State(state): State<Arc<AppState>>,
    Json(mut rule): Json<Rule>,
) -> Response {
    if rule.name.trim().is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "name is required");
    }
    rule.id = format!("r{}", now_epoch());
    let mut rules = state.rules.lock().unwrap();
    // Avoid id collision within the same second.
    let mut n = 0;
    while rules.iter().any(|r| r.id == rule.id) {
        n += 1;
        rule.id = format!("r{}-{n}", now_epoch());
    }
    rules.push(rule.clone());
    save_rules(&rules);
    (StatusCode::CREATED, Json(json!({ "rule": rule }))).into_response()
}

async fn api_rules_update(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(mut rule): Json<Rule>,
) -> Response {
    let mut rules = state.rules.lock().unwrap();
    match rules.iter_mut().find(|r| r.id == id) {
        Some(slot) => {
            rule.id = id;
            *slot = rule.clone();
            save_rules(&rules);
            Json(json!({ "rule": rule })).into_response()
        }
        None => err_json(StatusCode::NOT_FOUND, "rule not found"),
    }
}

async fn api_rules_delete(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Response {
    let mut rules = state.rules.lock().unwrap();
    let before = rules.len();
    rules.retain(|r| r.id != id);
    if rules.len() == before {
        return err_json(StatusCode::NOT_FOUND, "rule not found");
    }
    save_rules(&rules);
    Json(json!({ "deleted": id })).into_response()
}

/// Apply enabled rules to one day's notices (opportunity matching).
async fn api_rules_match(State(state): State<Arc<AppState>>, Query(q): Query<SearchQ>) -> Response {
    let date = match &q.date {
        Some(d) => d.clone(),
        None => return err_json(StatusCode::BAD_REQUEST, "date=YYYYMMDD is required"),
    };
    match day_records(&state, &date).await {
        Ok(recs) => {
            let rules = state.rules.lock().unwrap().clone();
            let mut matches = Vec::new();
            for rule in rules.iter().filter(|r| r.enabled) {
                let hits: Vec<Value> = recs
                    .iter()
                    .filter(|r| rule_matches(rule, r))
                    .take(200)
                    .map(record_json)
                    .collect();
                matches.push(json!({
                    "rule_id": rule.id, "rule_name": rule.name,
                    "count": hits.len(), "records": hits,
                }));
            }
            Json(json!({
                "date": date, "matches": matches, "official_url": OFFICIAL,
                "note_zh": "比對範圍為該日公告；鏡像資料可能落後官方網站。",
                "note_en": "Matching covers that day's notices; the mirror may lag the official site.",
            }))
            .into_response()
        }
        Err(e) => err_json(StatusCode::BAD_GATEWAY, &e),
    }
}

async fn check_page() -> Html<&'static str> { Html(CHECK_PAGE) }
async fn api_check(Json(input): Json<check::CheckInput>) -> Response {
    Json(check::run_check(&input, now_epoch())).into_response()
}
async fn api_check_thresholds() -> Response {
    Json(check::thresholds_json(now_epoch())).into_response()
}
async fn api_export_ocds(State(state): State<Arc<AppState>>, Query(q): Query<SearchQ>) -> Response {
    match dataset_for(&state, &q).await {
        Ok((_scope, recs)) => {
            let recs = filter_records(recs, &q);
            let vals: Vec<Value> = recs.iter().take(2000).map(record_json).collect();
            Json(check::ocds_package(&vals, now_epoch())).into_response()
        }
        Err(e) => err_json(StatusCode::BAD_GATEWAY, &e),
    }
}

async fn healthz() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "taiwan-procurement-radar",
                 "version": env!("CARGO_PKG_VERSION") }))
}

async fn index() -> Html<&'static str> {
    Html(INDEX)
}


// ---- Batch C flagship parity: local AI gate + evidence labelling ----
// Start/stop toggles only this service's AI gate (shared Ollama untouched).
// Load/temperature: >=90C defers, >=85C downshifts (see ai_status.rs);
// unreadable load/temperature is cannot_judge, never "idle/safe".
mod ai_status;
static AI_GATE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_status::status_json(
        AI_GATE.load(std::sync::atomic::Ordering::Relaxed)))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(true, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(false, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "schema": "tw-evidence-label/1",
        "evidence_classes": ["observed","satellite","model","registry",
                             "statistics","cannot_judge"],
        "pmtiles": "cannot_judge",
        "pmtiles_note_zh": "本套非 GIS 圖磚服務，PMTiles 不適用，明示 cannot_judge，不假造",
        "pmtiles_note_en": "Not a GIS tile service; PMTiles not applicable, declared cannot_judge, never fabricated",
        "cannot_judge_note": "cannot_judge 不代表安全/良好；缺資料不臆測",
        "creator": "HHHuang", "license": "MIT"
    }))
}

#[tokio::main]
async fn main() {
    let state = Arc::new(AppState {
        cache: Mutex::new(HashMap::new()),
        rules: Mutex::new(load_rules()),
        last_activity: Mutex::new(Instant::now()),
    });
    let activity_state = state.clone();
    let app = Router::new().route("/api/ai/status", axum::routing::get(ai_status_h)).route("/api/ai/start", axum::routing::post(ai_start_h)).route("/api/ai/stop", axum::routing::post(ai_stop_h)).route("/api/evidence", axum::routing::get(evidence_h))
        .route("/", get(index))
        .route("/healthz", get(healthz))
        .route("/api/info", get(api_info))
        .route("/api/search", get(api_search))
        .route("/api/date", get(api_date))
        .route("/api/tender", get(api_tender))
        .route("/api/analyze", get(api_analyze))
        .route("/api/export.csv", get(api_export_csv))
        .route("/check", get(check_page))
        .route("/api/check", axum::routing::post(api_check))
        .route("/api/check/thresholds", get(api_check_thresholds))
        .route("/api/export.ocds.json", get(api_export_ocds))
        .route("/api/rules", get(api_rules_list).post(api_rules_create))
        .route("/api/rules/match", get(api_rules_match))
        .route("/api/rules/{id}", put(api_rules_update).delete(api_rules_delete))
        .layer(axum::middleware::from_fn(
            move |req: axum::extract::Request, next: axum::middleware::Next| {
                let st = activity_state.clone();
                async move {
                    *st.last_activity.lock().unwrap() = Instant::now();
                    next.run(req).await
                }
            },
        ))
        .with_state(state.clone());

    // systemd socket activation (fd 3) or direct bind 127.0.0.1:8930
    let addr = service_core::bind_from_env(8930);
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    eprintln!("taiwan-procurement-radar listening on {:?}", listener.local_addr());

    let idle_secs: u64 =
        std::env::var("IDLE_TIMEOUT_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(600);
    if idle_secs > 0 {
        let st = state.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(10)).await;
                if st.last_activity.lock().unwrap().elapsed() > Duration::from_secs(idle_secs) {
                    eprintln!("idle {idle_secs}s, exiting for socket activation");
                    std::process::exit(0);
                }
            }
        });
    }
    if let Err(e) = axum::serve(listener, app).await { eprintln!("error: server failed: {e}"); std::process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(notice_type: &str, budget: Option<i64>, award: Option<i64>) -> Record {
        Record {
            date: 20261224,
            notice_type: notice_type.to_string(),
            title: "測試工程".to_string(),
            unit_name: "桃園市政府水務局".to_string(),
            region: region_of("桃園市政府水務局").to_string(),
            budget_amount: budget,
            award_amount: award,
            ..Default::default()
        }
    }

    #[test]
    fn region_from_agency_prefix() {
        assert_eq!(region_of("桃園市政府水務局"), "桃園市");
        assert_eq!(region_of("財政部國有財產署"), "");
    }

    #[test]
    fn flags_near_budget_and_single_company() {
        let mut r = rec("決標公告", Some(10_000_000), Some(9_800_000));
        r.companies = vec!["甲公司".to_string()];
        let f = record_flags(&r);
        assert!(f.contains(&"award_near_budget"));
        assert!(f.contains(&"single_company_in_notice"));
    }

    #[test]
    fn flags_unknown_never_flagged() {
        // Missing amounts: cannot judge, no hint.
        let r = rec("決標公告", None, None);
        assert!(record_flags(&r).is_empty());
        let t = rec("公開招標公告", Some(100), None);
        assert!(record_flags(&t).is_empty());
    }

    #[test]
    fn flags_failed_and_over_budget() {
        assert!(record_flags(&rec("無法決標公告", None, None)).contains(&"failed_tender"));
        assert!(record_flags(&rec("決標公告", Some(100), Some(120)))
            .contains(&"award_over_budget"));
    }

    #[test]
    fn pii_keys_dropped() {
        assert!(is_pii_key("機關資料:聯絡人"));
        assert!(is_pii_key("機關資料:聯絡電話"));
        assert!(is_pii_key("英文公告:得標廠商1:廠商地址"));
        assert!(!is_pii_key("投標廠商:投標廠商家數"));
        assert!(!is_pii_key("決標資料:總決標金額"));
    }

    #[test]
    fn rule_matching_dimensions() {
        let rule = Rule {
            id: "r1".into(),
            name: "桃園水務".into(),
            keyword: "工程".into(),
            agency: "水務局".into(),
            region: "桃園市".into(),
            min_amount: Some(1_000_000),
            max_amount: None,
            kind: "tender".into(),
            enabled: true,
        };
        assert!(rule_matches(&rule, &rec("公開招標公告", Some(5_000_000), None)));
        assert!(!rule_matches(&rule, &rec("公開招標公告", Some(500_000), None)));
        assert!(!rule_matches(&rule, &rec("決標公告", Some(5_000_000), Some(4_000_000))));
        let mut off = rule.clone();
        off.enabled = false;
        assert!(!rule_matches(&off, &rec("公開招標公告", Some(5_000_000), None)));
    }

    #[test]
    fn normalize_extracts_winners() {
        let v = json!({
            "date": 20261224, "job_number": "1151", "unit_id": "A.1",
            "unit_name": "桃園市政府", "dept_name": "水務局",
            "budget_amount": 100, "award_amount": 90,
            "brief": {"type": "決標公告", "title": "工程", "category": "工程類",
                "companies": {"names": ["甲公司", "乙公司"],
                    "name_key": {"甲公司": ["決標品項:第1品項:得標廠商1:得標廠商"],
                                 "乙公司": ["投標廠商:投標廠商2:廠商名稱"]}}}
        });
        let r = normalize(&v).unwrap();
        assert_eq!(r.winners, vec!["甲公司".to_string()]);
        assert_eq!(r.region, "桃園市");
    }

    #[test]
    fn analyze_repeat_hints() {
        let mut recs = Vec::new();
        for _ in 0..3 {
            let mut r = rec("決標公告", Some(100), Some(90));
            r.winners = vec!["甲公司".to_string()];
            recs.push(r);
        }
        let out = analyze(&recs);
        assert_eq!(out["vendors"][0]["repeat_winner_hint"], json!(true));
        assert_eq!(out["repeat_pairs"][0]["wins_together"], json!(3));
    }

    #[test]
    fn url_encode_and_csv() {
        assert_eq!(url_encode("水利 a"), "%E6%B0%B4%E5%88%A9%20a");
        assert_eq!(csv_escape("a,b"), "\"a,b\"");
        assert_eq!(csv_escape("plain"), "plain");
    }
}
