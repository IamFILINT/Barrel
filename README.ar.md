# Barrel

**اللغات:** [English](README.md) · [Русский](README.ru.md) · [中文](README.zh.md) · [فارسی](README.fa.md) · [العربية](README.ar.md)

[![License: PolyForm Strict 1.0.0](https://img.shields.io/badge/license-PolyForm%20Strict%201.0.0-a3161f)](LICENSE)

**الموقع:** <https://iamfilint.github.io/Barrel/>

Barrel هو مساحة عمل بحثية ومعرفية Android-first و local-first. تبقى Notebooks
والمصادر والفهارس والمحادثات والمستندات المُولَّدة على الجهاز. يستخدم استدلال
النموذج endpoint مدمج متوافق مع OpenAI يوفره operator موثوق. لا توجد بيانات
اعتماد مدمجة أو قابلة للضبط عبر web UI. انظر
[إعداد نموذج operator](docs/OPERATOR_MODEL.md) لاستخدام نموذج محلي أو مستضاف.

تعمل البناءات والاختبارات وتعبئة Android والإصدارات في GitHub Actions.

## أبرز الميزات

- **اقتباسات مُحقَّقة.** كل citation يحمل الكلمات التي يقتبسها. Barrel يبحث
  عنها في المصدر الذي يسمّيه الاقتباس، عبر حدود passages، ويُعلّم الاقتباس غير
  الموجود أو المنسوب إلى مصدر خاطئ.
- **مصادرك.** PDF، Word، EPUB، Markdown، نص عادي، صفحات web، ترجمات YouTube،
  وتسجيلات صوت/فيديو مُفرَّغة على الجهاز بـ Whisper. تُقرأ PDFs الممسوحة ضوئياً
  بـ PP-OCRv5.
- **بحث بالكلمات المفتاحية وبالمعنى.** SQLite FTS5 (BM25) مدمج مع vectors
  EmbeddingGemma عبر weighted reciprocal rank، لذا سؤال مصاغ differently عن
  المصدر لا يزال يجدّه.
- **بحث web مستقل.** منذ 0.3، يقرر Barrel ما إذا كان السؤال يحتاج معلومات حديثة
  ويكتب استعلامات البحث الخاصة به، ثم يقتبس ما يجد. لا checkbox، لا API key.
- **ملاحظات وتقارير.** احفظ الإجابات كملاحظات؛ اكتب دليل دراسة أو briefing أو
  timeline أو FAQ أو تقريراً تصفه، كل منها مع citations.
- **مواد دراسية.** Flashcards مع تصدير Anki، quizzes، mind maps، data tables،
  slides (PPTX)، infographics، وaudio overviews مُؤدية على الجهاز بـ Kokoro.
- **دردشة متزامنة.** يمكن لأسئلة متعددة أن تكون في الرحلة одновременно؛ لكل
  منها stream و answer و citations الخاصة.
- **يعمل حيث تعمل.** APK لـ Android، desktop apps لـ Linux و macOS و Windows،
  و web app يُخدَم من جهازك. Light و dark themes، إحدى عشرة لغة.

## التحميل

APKs موقعة 64-bit ARM لـ Android و `SHA256SUMS` الخاصة بها مُرفقة بكل
[release](https://github.com/IamFILINT/Barrel/releases). تحقق من checksum قبل
التثبيت.

## ما يغادر جهازك

تبقى Notebooks و search index و OCR و transcription وأصوات audio overviews على
الجهاز. Barrel لا يرسل analytics ولا يتحقق من التحديثات. هذا كل ما يخرج:

| ما | إلى أين | متى |
| --- | --- | --- |
| سؤالك، الأدوار السابقة من تلك المحادثة، وال passages المُعثَر عليها له | endpoint النموذج المدمج | كل سؤال |
| أجزاء من مصادرك خلف overview 笔记本 | نفس endpoint | عندما تتغير مصادر 笔记本 |
| الأجزاء التي يعتمد عليها report أو study set | نفس endpoint | كل مرة تُنشئ واحداً |
| رابط تُضيفه | ذلك الموقع، والمواقع التي عليها صوره | عندما تُضيفه |
| فيديو YouTube تُضيفه | YouTube، لترجمات الفيديو | عندما تُضيفه |
| بحث web عن المصادر | DuckDuckGo، أو SearXNG الخاص بك في Settings | كل بحث |
| طلبات النماذج المحلية | Hugging Face و GitHub، كل ملف مُفحص against recorded SHA-256 | عند الاستخدام الأول لكل نموذج |

## البناء والتشغيل

Barrel يتطلب Rust 1.95 أو أحدث و Node.js 22.17 أو أحدث، إضافة إلى PDFium
لقراءة PDFs. على Debian أو Ubuntu:

```sh
sudo apt-get install cmake clang libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
scripts/fetch-pdfium.sh
npm --prefix ui ci && npm --prefix ui run build
cargo build --workspace --release
```

الـ server binary في `target/release/` يطبع رابط sign-in عند البدء؛ افتحه في
متصفح، أو افتح العنوان و sign in بـ token ككلمة مرور. بناءات Desktop و Android،
وأوامر الاختبار الدقيقة، في [CONTRIBUTING.md](CONTRIBUTING.md) و
[ARCHITECTURE.md](ARCHITECTURE.md).

## الاختبارات

```sh
cargo test --workspace
npm --prefix ui run check
ui/node_modules/.bin/playwright install chromium
npm --prefix ui run test:flows
```

`test:flows` يشغّل browser tests التي لا تحتاج model key مقابل stand-in model
server في `ui/tests/model-server.mjs`. انظر [CONTRIBUTING.md](CONTRIBUTING.md)
للـ end-to-end و live suites.

## التكامل المستمر

- `.github/workflows/ci.yml` — formatting، clippy مع warnings ك errors، workspace
  tests، browser flows، UI type check، و `cargo deny` لل licenses و advisories.
- `.github/workflows/release.yml` — على tags `v*` والتشغيلات اليدوية: signed
  64-bit ARM Android APK، `SHA256SUMS`، و GitHub release.
- `.github/workflows/android-ci.yml` — مسار بناء Android و packaging.
- `.github/workflows/security.yml` — فحوصات dependencies و advisories مجدولة.
- `.github/workflows/pages.yml` — هذا الموقع.

## الترخيص

[PolyForm Strict 1.0.0](LICENSE): المصدر منشور لقراءته ودراسته، لكنه ليس open
source. يمكنك استخدامه لأغراض noncommercial فقط؛ لا يمكنك توزيعه أو تعديله أو
بناء works جديدة منه. البرمجيات من آخرين المُضمَّنة في releases، وال models التي
يُنزّلها app، مُدرجة licenses في [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

[ARCHITECTURE.md](ARCHITECTURE.md) يصف كيف يتلاءم الكود،
[CONTRIBUTING.md](CONTRIBUTING.md) كيف ترسل تغييراً، و
[SECURITY.md](SECURITY.md) كيف تُبلّغ عن vulnerability.

### بحث سريع في المكتبة

اختر **Search all notebooks** في الشريط العلوي. Ctrl/Command+K يفتحه خارج notebook؛
Ctrl/Command+Shift+K يفتحه من notebook دون استبدال shortcut البحث موجود. افتح أي
نتيجة بـ Enter، أو Esc للإغلاق. يُشغَّل البحث против existing library API؛
الانتقال من نتيجة يبقى في local reader ولا يبدأ model overview تلقائياً.