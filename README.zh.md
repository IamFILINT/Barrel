# Barrel

**语言：** [English](README.md) · [Русский](README.ru.md) · [中文](README.zh.md) · [فارسی](README.fa.md) · [العربية](README.ar.md)

[![License: PolyForm Strict 1.0.0](https://img.shields.io/badge/license-PolyForm%20Strict%201.0.0-a3161f)](LICENSE)

**网站：** <https://iamfilint.github.io/Barrel/>

Barrel 是 Android-first、local-first 的研究与知识工作空间。笔记本、来源、索引、
对话和生成的文档都留在设备上。模型推理使用由受信任的 operator 提供的内置
OpenAI 兼容端点。没有嵌入或可通过 web UI 配置的凭据。参见
[operator 模型设置](docs/OPERATOR_MODEL.md) 以使用本地或托管模型。

构建、测试、Android 打包和发布在 GitHub Actions 中运行。

## 亮点

- **已验证的引用。** 每条引用都带有它所引用的字词。Barrel 在引用所指的
  来源中查找它们，跨 passage 边界，并标记不存在或归属错误的引用。
- **你的来源。** PDF、Word、EPUB、Markdown、纯文本、网页、YouTube 字幕，以及
  用 Whisper 在设备上转录的音视频。扫描 PDF 用 PP-OCRv5 读取。
- **按关键词和按含义搜索。** SQLite FTS5 (BM25) 与 EmbeddingGemma 向量通过
  加权 reciprocal rank 融合，因此措辞与来源不同的问题仍能找到它。
- **自主 web 搜索。** 自 0.3 起，Barrel 决定问题是否需要新鲜信息并写出自己
  的搜索查询，然后引用它找到的内容。没有复选框，没有 API key。
- **笔记与报告。** 将答案保存为笔记；编写学习指南、简报、时间线、FAQ 或你
  描述的报告，每项都带引用。
- **学习材料。** 带 Anki 导出的闪卡、测验、思维导图、数据表、幻灯片
  (PPTX)、信息图，以及用 Kokoro 在设备上配音的音频概览。
- **并发聊天。** 多个问题可以同时在途；每个都有自己的流、答案和引用。
- **在你工作的地方运行。** Android APK、Linux、macOS 和 Windows 桌面应用，
  以及从你自己的机器服务的 web 应用。浅色和深色主题，十一种语言。

## 下载

签名的 64 位 ARM Android APK 及其 `SHA256SUMS` 附在每个
[release](https://github.com/IamFILINT/Barrel/releases)。安装前请验证
checksum。

## 什么会离开你的设备

笔记本、搜索索引、OCR、转录和音频概览的语音留在设备上。Barrel 不发送
analytics 也不检查更新。以下是出去的全部：

| 什么 | 去哪里 | 何时 |
| --- | --- | --- |
| 你的问题、该对话的较早轮次以及为其找到的 passages | 内置模型端点 | 每个问题 |
| 笔记本概览背后的来源部分 | 同一端点 | 当笔记本的来源变化时 |
| 报告或 study set 所依据的部分 | 同一端点 | 每次你创建一个时 |
| 你添加的链接 | 该网站，以及其图片所在网站 | 当你添加它时 |
| 你添加的 YouTube 视频 | YouTube，获取视频字幕 | 当你添加它时 |
| 来源的 web 搜索 | DuckDuckGo，或设置中的你自己的 SearXNG | 每次搜索 |
| 本地模型的请求 | Hugging Face 和 GitHub，每个文件对照记录的 SHA-256 校验 | 每个模型首次使用时 |

## 构建与运行

Barrel 需要 Rust 1.95 或更新和 Node.js 22.17 或更新，加上用于读取 PDF 的
PDFium。在 Debian 或 Ubuntu：

```sh
sudo apt-get install cmake clang libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
scripts/fetch-pdfium.sh
npm --prefix ui ci && npm --prefix ui run build
cargo build --workspace --release
```

`target/release/` 中的 server 二进制在启动时打印 sign-in 链接；在浏览器中
打开它，或打开地址并用 token 作为密码 sign in。桌面和 Android 构建以及
确切的测试命令在 [CONTRIBUTING.md](CONTRIBUTING.md) 和
[ARCHITECTURE.md](ARCHITECTURE.md)。

## 测试

```sh
cargo test --workspace
npm --prefix ui run check
ui/node_modules/.bin/playwright install chromium
npm --prefix ui run test:flows
```

`test:flows` 运行不需要 model key 的 browser tests，针对
`ui/tests/model-server.mjs` 中的 stand-in model server。end-to-end 和 live 套件
见 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 持续集成

- `.github/workflows/ci.yml` — formatting、clippy（警告作为错误）、workspace
  tests、browser flows、UI type check，以及 licenses 和 advisories 的 `cargo deny`。
- `.github/workflows/release.yml` — 在 `v*` tags 和手动运行时：签名的 64 位
  ARM Android APK、`SHA256SUMS` 和 GitHub release。
- `.github/workflows/android-ci.yml` — Android 构建和打包路径。
- `.github/workflows/security.yml` — 计划的依赖和 advisory 检查。
- `.github/workflows/pages.yml` — 本网站。

## 许可

[PolyForm Strict 1.0.0](LICENSE)：源码发布供你阅读和学习，但它不是 open
source。你只能将其用于非商业目的；你不得分发它、修改它或基于它构建新作品。
releases 中包含的他人软件以及 app 下载的 models 与其 licenses 一起列在
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

[ARCHITECTURE.md](ARCHITECTURE.md) 描述代码如何组合，
[CONTRIBUTING.md](CONTRIBUTING.md) 如何发送更改，
[SECURITY.md](SECURITY.md) 如何报告漏洞。

### 快速库搜索

在顶部栏选择 **Search all notebooks**。Ctrl/Command+K 在 notebook 外打开它；
Ctrl/Command+Shift+K 从 notebook 打开而不替换其现有搜索快捷键。用 Enter
打开任何结果，或 Esc 关闭。搜索针对现有的 library API 运行；从结果跳转
留在本地 reader，不会启动自动 model overview。