# Telegram example / Telegram 範例

Creator: HHHuang. License: MIT. **Not connected by default** — run it with
your own BotFather token to verify. 預設未連接，請以自己的 token 驗證。

```bash
# Token 只放環境變數（建議 ~/.config/... mode 600 的 env 檔），勿入 repo、勿經聊天
export TELEGRAM_BOT_TOKEN=你的token
export TELEGRAM_ALLOWED_CHAT_IDS=你的chat_id   # 先傳 /id 給 bot 取得
export PROCUREMENT_RADAR_BASE=http://127.0.0.1:8930
python3 telegram/bot.py
```

Commands: `/info`, `/search <keyword>`, `/rules`, `/match <YYYYMMDD>`, `/id`.
Only whitelisted chats are answered (except `/id`). Opportunity push:
poll `/api/rules/match` for the latest date on a schedule (e.g. systemd
timer / cron) and forward new matches; dedupe by `unit_id + job_number`
and baseline on first run so old notices are not backfilled.
紅旗僅為統計提示，非違法認定；上游失敗回覆「無法判讀」。
