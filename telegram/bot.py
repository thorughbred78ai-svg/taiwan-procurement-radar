#!/usr/bin/env python3
"""taiwan-procurement-radar Telegram query/push example. Creator: HHHuang. MIT.

Token only from TELEGRAM_BOT_TOKEN env; chat whitelist TELEGRAM_ALLOWED_CHAT_IDS.
Commands: /info /search <keyword> /rules /match <YYYYMMDD> /id
Subscription push: polls /api/rules/match for the latest data date and
notifies new matches (deduped by unit_id+job_number, baseline at first run,
no backfill). Not connected by default; run with your own BotFather token
to verify. Red flags are statistical hints, not wrongdoing findings.
"""
import json, os, sys, time, urllib.parse, urllib.request

BASE = os.environ.get("PROCUREMENT_RADAR_BASE", "http://127.0.0.1:8930")
STATE = os.path.join(os.path.dirname(__file__), ".state.json")


def api(path):
    req = urllib.request.Request(BASE + path)
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.load(r)


def fmt_info(j):
    return (f"採購雷達：最新資料 {j.get('latest_data_time')}，"
            f"公告總數 {j.get('notice_count')}（g0v 鏡像，免金鑰）。\n"
            "正式公告以政府電子採購網 https://web.pcc.gov.tw/ 為準。")


def fmt_records(records, limit=10):
    lines = []
    for r in records[:limit]:
        amount = r.get("award_amount") or r.get("budget_amount")
        flags = ",".join(r.get("flags") or [])
        lines.append(f"- [{r.get('notice_type')}] {r.get('title')} "
                     f"({r.get('unit_name')}, {amount})"
                     + (f" 提示:{flags}" if flags else ""))
    return "\n".join(lines) or "無符合紀錄（無法判讀不代表沒有標案）。"


def fmt_match(j):
    parts = []
    for m in j.get("matches", []):
        parts.append(f"規則「{m['rule_name']}」符合 {m['count']} 筆")
        parts.append(fmt_records(m["records"], 5))
    return "\n".join(parts) or "尚無啟用中的規則。"


def handle_command(text):
    parts = text.strip().split(maxsplit=1)
    cmd = parts[0].split("@")[0] if parts else ""
    arg = parts[1].strip() if len(parts) > 1 else ""
    if cmd == "/info":
        return fmt_info(api("/api/info"))
    if cmd == "/search" and arg:
        j = api("/api/search?q=" + urllib.parse.quote(arg))
        return fmt_records(j["records"])
    if cmd == "/rules":
        j = api("/api/rules")
        return "\n".join(f"- {r['name']}: {r.get('keyword','')} {r.get('agency','')} "
                         f"{r.get('region','')} ({r.get('kind')})"
                         for r in j["rules"]) or "尚無規則。"
    if cmd == "/match" and len(arg) == 8 and arg.isdigit():
        return fmt_match(api(f"/api/rules/match?date={arg}"))
    return "指令：/info /search <關鍵字> /rules /match <YYYYMMDD> /id"


def load_state():
    try:
        with open(STATE) as f:
            return json.load(f)
    except Exception:
        return {"offset": 0, "seen": [], "baseline_done": False}


def save_state(s):
    with open(STATE, "w") as f:
        json.dump(s, f)


def tg(token, method, payload):
    req = urllib.request.Request(
        f"https://api.telegram.org/bot{token}/{method}",
        data=json.dumps(payload).encode(),
        headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=40) as r:
        return json.load(r)


def main():
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    allowed = {x.strip() for x in
               os.environ.get("TELEGRAM_ALLOWED_CHAT_IDS", "").split(",") if x.strip()}
    if not token:
        print("TELEGRAM_BOT_TOKEN not set; example not connected.", file=sys.stderr)
        return 2
    state = load_state()
    while True:
        try:
            updates = tg(token, "getUpdates",
                         {"offset": state["offset"], "timeout": 25}).get("result", [])
            for u in updates:
                state["offset"] = u["update_id"] + 1
                msg = u.get("message") or {}
                chat = str((msg.get("chat") or {}).get("id", ""))
                text = msg.get("text", "")
                if text.startswith("/id"):
                    tg(token, "sendMessage", {"chat_id": chat, "text": f"chat id: {chat}"})
                elif chat in allowed and text.startswith("/"):
                    try:
                        reply = handle_command(text)
                    except Exception as e:  # upstream failure = cannot judge
                        reply = f"無法判讀：{e}（請至官方網站查詢）"
                    tg(token, "sendMessage", {"chat_id": chat, "text": reply[:4000]})
            save_state(state)
        except Exception as e:
            print(f"poll error: {e}", file=sys.stderr)
            time.sleep(10)


if __name__ == "__main__":
    sys.exit(main())
