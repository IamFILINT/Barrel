# Model setup (operator only)

This version removes an embedded credential. If you operate the previous
endpoint, revoke or rotate the old credential: removing it here does not
remove it from earlier copies or Git history.

The local HTTP API still uses the alias `freeauto`. The process sending the
request can control the actual OpenAI-compatible destination and model:

| Process variable | Purpose |
| --- | --- |
| `BOWERBIRD_BUILTIN_ENDPOINT` | Base API URL. Omit only if you operate the original endpoint. HTTPS is required unless the destination is loopback. URLs cannot contain credentials, query strings or fragments. |
| `BOWERBIRD_BUILTIN_MODEL` | Model ID installed at that destination; defaults to the existing alias `freeauto`. |
| `BOWERBIRD_BUILTIN_API_KEY` | Operator-owned key for the configured endpoint. Required for remote endpoints; optional for a local loopback model. Do not copy it into source, screenshots or the web UI. |

For a local model, run Ollama first, choose one of the model IDs shown by
`ollama list`, and launch Barrel from the same shell after setting the process
variables. Example for Linux:

```sh
export BOWERBIRD_BUILTIN_ENDPOINT=http://127.0.0.1:11434/v1
export BOWERBIRD_BUILTIN_MODEL='your-installed-model'
./target/debug/bowerbird-server --addr 127.0.0.1:7477 --ui ui/build
```

On Windows PowerShell, use the same variable names as
`$env:BOWERBIRD_BUILTIN_ENDPOINT` and `$env:BOWERBIRD_BUILTIN_MODEL` before
launching a built `bowerbird-server.exe` in that shell.

Open **Settings → Model → Test model connection**. It sends a one-line test
prompt and no notebook material. For actual answers, a remote operator may
receive relevant notebook passages. The built-in web search is a separate
feature. Turn it off when documents must stay on the device, and do not add
public links if operating entirely offline.

## فارسی
۱. برای استفادهٔ محلی، Ollama را اجرا کن و اسم دقیق مدل نصب‌شده را از
`ollama list` بردار.
۲. آدرس و مدل را با متغیرهای بالا در همان ترمینالی تعیین کن که برنامه را از
آن اجرا می‌کنی. در حالت محلی معمولاً کلید لازم نیست.
۳. در بَرِل به «تنظیمات ← مدل ← آزمایش اتصال مدل» برو. اگر سرویس جواب ندهد،
نتیجه خطا را نشان می‌دهد و منتظر نمی‌ماند. یک پیام نمونه می‌فرستد، نه متن
دفترچه. مدل آنلاین برای پاسخ واقعی ممکن است متن مرتبط دفترچه را دریافت کند.
