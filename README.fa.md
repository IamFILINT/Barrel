# Barrel

**زبان‌ها:** [English](README.md) · [Русский](README.ru.md) · [中文](README.zh.md) · [فارسی](README.fa.md) · [العربية](README.ar.md)

[![License: PolyForm Strict 1.0.0](https://img.shields.io/badge/license-PolyForm%20Strict%201.0.0-a3161f)](LICENSE)

**وب‌سایت:** <https://iamfilint.github.io/Barrel/>

Barrel یک فضای کاری پژوهشی و دانشی Android-first و local-first است. نوت‌بوک‌ها،
منابع، ایندکس‌ها، گفتگوها و اسناد تولیدشده روی دستگاه می‌مانند. استنتاج مدل از یک
endpoint داخلی سازگار با OpenAI استفاده می‌کند که توسط یک operator مورد اعتماد
ارائه می‌شود. هیچ credentialی جاسازی نشده و از طریق web UI قابل تنظیم نیست.
برای استفاده از مدل محلی یا میزبانی‌شده [راه‌اندازی مدل operator](docs/OPERATOR_MODEL.md)
را ببینید.

بیلدها، تست‌ها، بسته‌بندی Android و انتشارها در GitHub Actions اجرا می‌شوند.

## برجستگی‌ها

- **نقل‌قول‌های بررسی‌شده.** هر citation کلماتی را که نقل می‌کند همراه دارد.
  Barrel آن‌ها را در منبعی که citation نام می‌برد، در مرزهای passage جستجو
  می‌کند، و citationی را که آنجا نیست یا به منبع اشتباه نسبت داده شده علامت
  می‌زند.
- **منابع شما.** PDF، Word، EPUB، Markdown، متن ساده، صفحات وب، زیرنویس‌های
  YouTube، و ضبط‌های صوتی/ویدیویی که روی دستگاه با Whisper رونویسی می‌شوند.
  PDFهای اسکن‌شده با PP-OCRv5 خوانده می‌شوند.
- **جستجو با کلیدواژه و با معنا.** SQLite FTS5 (BM25) با بردارهای EmbeddingGemma
  از طریق reciprocal rank وزن‌دار ادغام می‌شود، بنابراین سؤالی که با واژه‌های
  متفاوت از منبع نوشته شده هنوز آن را پیدا می‌کند.
- **جستجوی وب خودمختار.** از 0.3، Barrel تصمیم می‌گیرد آیا سؤال به اطلاعات
  تازه نیاز دارد و queryهای جستجوی خودش را می‌نویسد، سپس آنچه پیدا می‌کند را
  citation می‌دهد. نه checkbox، نه API key.
- **یادداشت‌ها و گزارش‌ها.** پاسخ‌ها را به یادداشت ذخیره کنید؛ یک راهنمای
  مطالعه، briefing، خط زمانی، FAQ یا گزارشی که توصیف می‌کنید بنویسید، هر کدام
  با citation.
- **مواد مطالعه.** فلش‌کارت‌ها با خروجی Anki، quizها، نقشه‌های ذهنی، جداول داده،
  اسلایدها (PPTX)، اینفوگرافیک‌ها و مرورهای صوتی که روی دستگاه با Kokoro صداگذاری
  می‌شوند.
- **چت هم‌زمان.** چند سؤال می‌توانند هم‌زمان در جریان باشند؛ هر کدام stream، پاسخ
  و citationهای خودش را دارد.
- **جایی که کار می‌کنید اجرا می‌شود.** یک APK برای Android، برنامه‌های دسکتاپ
  برای Linux، macOS و Windows، و یک web app که از ماشین خودتان سرو می‌شود.
  تم‌های روشن و تیره، یازده زبان.

## دانلود

APKهای امضاشده 64-bit ARM برای Android و `SHA256SUMS` آن‌ها به هر
[release](https://github.com/IamFILINT/Barrel/releases) پیوست شده‌اند. قبل از
نصب checksum را بررسی کنید.

## چه چیزی از دستگاه شما خارج می‌شود

نوت‌بوک‌ها، ایندکس جستجو، OCR، رونویسی و صداهای مرورهای صوتی روی دستگاه می‌مانند.
Barrel هیچ analyticsی نمی‌فرستد و به‌روزرسانی را بررسی نمی‌کند. این همه چیزی است
که بیرون می‌رود:

| چه | کجا | چه زمانی |
| --- | --- | --- |
| سؤال شما، نوبت‌های قبلی آن گفتگو، و passageهای یافت‌شده برای آن | endpoint داخلی مدل | هر سؤال |
| بخش‌های منابع شما پشت مرور نوت‌بوک | همان endpoint | وقتی منابع نوت‌بوک تغییر می‌کنند |
| بخش‌هایی که یک گزارش یا study set از آن‌ها استفاده می‌کند | همان endpoint | هر بار که یکی می‌سازید |
| لینکی که اضافه می‌کنید | آن وب‌سایت، و سایت‌هایی که تصاویرش روی آن‌هاست | وقتی اضافه می‌کنید |
| ویدیوی YouTube که اضافه می‌کنید | YouTube، برای زیرنویس‌های ویدیو | وقتی اضافه می‌کنید |
| جستجوی وب برای منابع | DuckDuckGo، یا SearXNG خودتان در Settings | هر جستجو |
| درخواست‌های مدل‌های محلی | Hugging Face و GitHub، هر فایل در برابر SHA-256 ثبت‌شده بررسی می‌شود | اولین استفاده هر مدل |

## ساخت و اجرا

Barrel به Rust 1.95 یا جدیدتر و Node.js 22.17 یا جدیدتر نیاز دارد، به‌علاوه
PDFium برای خواندن PDFها. روی Debian یا Ubuntu:

```sh
sudo apt-get install cmake clang libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
scripts/fetch-pdfium.sh
npm --prefix ui ci && npm --prefix ui run build
cargo build --workspace --release
```

باینری server در `target/release/` هنگام شروع یک لینک ورود چاپ می‌کند؛ آن را در
مرورگر باز کنید، یا آدرس را باز کنید و با token به عنوان رمز عبور وارد شوید.
بیلدهای دسکتاپ و Android، و دستورات دقیق تست، در
[CONTRIBUTING.md](CONTRIBUTING.md) و [ARCHITECTURE.md](ARCHITECTURE.md) هستند.

## تست‌ها

```sh
cargo test --workspace
npm --prefix ui run check
ui/node_modules/.bin/playwright install chromium
npm --prefix ui run test:flows
```

`test:flows` تست‌های مرورگر را که به model key نیاز ندارند در برابر یک server
مدل stand-in در `ui/tests/model-server.mjs` اجرا می‌کند. برای مجموعه‌های
end-to-end و live [CONTRIBUTING.md](CONTRIBUTING.md) را ببینید.

## یکپارچه‌سازی پیوسته

- `.github/workflows/ci.yml` — formatting، clippy با هشدارها به عنوان خطا،
  تست‌های workspace، جریان‌های مرورگر، بررسی نوع UI و `cargo deny` برای
  مجوزها و advisories.
- `.github/workflows/release.yml` — روی tagهای `v*` و اجراهای دستی: یک APK
  امضاشده 64-bit ARM برای Android، `SHA256SUMS` و GitHub release.
- `.github/workflows/android-ci.yml` — مسیر ساخت و بسته‌بندی Android.
- `.github/workflows/security.yml` — بررسی‌های زمان‌بندی‌شده وابستگی و advisory.
- `.github/workflows/pages.yml` — این وب‌سایت.

## مجوز

[PolyForm Strict 1.0.0](LICENSE): منبع منتشر شده تا آن را بخوانید و مطالعه کنید،
اما open source نیست. می‌توانید فقط برای اهداف غیرتجاری از آن استفاده کنید؛
نمی‌توانید آن را توزیع کنید، تغییر دهید یا آثار جدید از آن بسازید. نرم‌افزار
دیگران که در releaseها گنجانده شده، و مدل‌هایی که app دانلود می‌کند، با مجوزهایشان
در [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) فهرست شده‌اند.

[ARCHITECTURE.md](ARCHITECTURE.md) توضیح می‌دهد کد چگونه کنار هم می‌آید،
[CONTRIBUTING.md](CONTRIBUTING.md) چگونه تغییر بفرستید، و
[SECURITY.md](SECURITY.md) چگونه آسیب‌پذیری گزارش دهید.

### جستجوی سریع کتابخانه

در نوار بالا **Search all notebooks** را انتخاب کنید. Ctrl/Command+K آن را
خارج از نوت‌بوک باز می‌کند؛ Ctrl/Command+Shift+K آن را از داخل نوت‌بوک بدون
جایگزینی میانبر جستجوی موجودش باز می‌کند. هر نتیجه‌ای را با Enter باز کنید، یا
با Esc ببندید. جستجو روی library API موجود اجرا می‌شود؛ پرش از یک نتیجه در
reader محلی می‌ماند و مرور خودکار مدل را شروع نمی‌کند.