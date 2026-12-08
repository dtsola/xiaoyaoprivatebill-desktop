# Xiaoyao Private Bill Analyzer – Desktop

> A privacy-first desktop app for personal bill analysis: fully offline, locally persistent, and callable by AI agents through MCP.

[![Tauri](https://img.shields.io/badge/Tauri-2.x-24C8DB.svg)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-1.95+-orange.svg)](https://www.rust-lang.org/)
[![Vue](https://img.shields.io/badge/Vue-3.5+-brightgreen.svg)](https://vuejs.org/)
[![Windows](https://img.shields.io/badge/Windows-10%2F11%20x64-blue.svg)](https://www.microsoft.com/windows)
[![macOS](https://img.shields.io/badge/macOS-11%2B-lightgrey.svg)](https://www.apple.com/macos/)
[![MCP](https://img.shields.io/badge/MCP-14%20tools-purple.svg)](https://modelcontextprotocol.io/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

English | [简体中文](README.md)

<p align="center">
  <img src="docs/产品文档/产品截图/宣传海报图-英文.png" alt="Xiaoyao Private Bill Analyzer Desktop poster">
</p>

**Product website**: <https://www.xiaoyaosai.com/xiaoyaoprivatebill-desktop/>

---

## 1. Introduction

Xiaoyao Private Bill Analyzer – Desktop is a **privacy-first** personal bill analysis tool. It imports Alipay and WeChat bills, parses, aggregates, and visualizes them locally without any server, and ships with a built-in MCP server that **XiaoyaoClaw** can call directly — the two sides connect automatically through a contract file, with no manual configuration, for natural-language bill analysis.

**Key features**:

- 🔒 **Fully offline** – the app itself makes no outbound requests; no telemetry, CDN, or auto-update
- 💾 **Local persistence** – bills stay in the local app data directory and can be cleared manually at any time
- 📊 **Multi-dimensional analysis** – yearly overview, monthly, category, time, and consumption insights
- 📁 **Multiple formats** – Alipay CSV, WeChat CSV / XLSX, with automatic source detection
- 🤖 **Agent-callable** – 14 built-in MCP tools for natural-language bill queries and analysis in XiaoyaoClaw
- 🖥️ **Desktop-native** – custom title bar, collapsible sidebar, system tray, single instance, window-state memory, drag-and-drop import
- 🗑️ **Recoverable deletes** – trash, snapshots, and an audit log reduce accidental-loss risk
- 🖼️ **One-click share poster** – yearly or monthly, 3 templates, per-amount toggles, and the official-site QR code
- 🧬 **Same origin as the Web edition** – identical visuals and statistics as the [Web edition](https://github.com/dtsola/xiaoyaoprivatebill)

---

## 2. Author

<p align="center">
  <img src="docs/产品文档/产品截图/作者头像.jpg" alt="dtsola" width="120" height="120" style="border-radius: 50%;">
</p>

<p align="center">
  <b>dtsola</b> — IT Solution Architect | Indie Solo Practitioner
</p>

<p align="center">
  🌐 <a href="https://www.dtsola.com">Personal Site</a> &nbsp;|&nbsp;
  📺 <a href="https://space.bilibili.com/736015">Bilibili</a> &nbsp;|&nbsp;
  💬 WeChat: dtsola (Tech Exchange | Business Cooperation)
</p>

<p align="center">
  <img src="docs/产品文档/产品截图/个人二维码.png" alt="WeChat QR Code" width="120">
  &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/运营文档/开发者交流群图.png" alt="Developer Community" width="120">
  &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;
  <img src="docs/运营文档/用户交流群图.png" alt="User Community" width="120">
</p>

<p align="center">
  <small>WeChat Contact &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; Developer Community &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; User Community</small>
</p>

---

## 3. Feature Preview

> All screenshots below are from the desktop app, using the built-in demo data set of 7,396 records.

### Home - Entry Point

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/01-首页.png" alt="Home"></td>
<td width="50%">
<ul>
<li>🎯 One place to analyze Alipay and WeChat bills</li>
<li>📊 Four capability cards: analysis, privacy, trends, and search</li>
<li>🚀 Import real bills or load demo data in one click</li>
</ul>
</td>
</tr>
</table>

### Upload Bills - Native Import

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/08-上传账单.png" alt="Upload Bills"></td>
<td width="50%">
<ul>
<li>📤 Native file dialog with multi-select and full-window drag &amp; drop</li>
<li>📋 Auto-detects Alipay / WeChat formats and encodings</li>
<li>⚡ Parsed locally, never uploaded to a server</li>
</ul>
</td>
</tr>
</table>

### Yearly Overview - At a Glance

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/02-年度总览.png" alt="Yearly Overview"></td>
<td width="50%">
<ul>
<li>📊 Yearly income, expense, balance, transaction count, and year-over-year change</li>
<li>📈 12-month expense trend with income toggle</li>
<li>🥧 Category share and source breakdown</li>
</ul>
</td>
</tr>
</table>

### Share Poster - Ready to Post

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/10-分享海报.png" alt="Share poster"></td>
<td width="50%">
<ul>
<li>🖼️ Open the share poster page right from the sidebar</li>
<li>📐 Yearly or monthly scope, 1080×1440 portrait poster</li>
<li>🎨 3 templates, with per-item toggles for expense, income, balance, categories, and peak amount</li>
<li>🔒 Hide amounts before sharing so sensitive numbers never appear in the image</li>
<li>📱 The poster carries the official-site QR code, ready for WeChat Moments, Xiaohongshu, Weibo, or Douyin</li>
</ul>
</td>
</tr>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/11-分享海报-月度墨夜.png" alt="Monthly poster with the Ink theme"></td>
<td width="50%">
<ul>
<li>🌙 Monthly scope: daily spending trend plus the month's top 5 categories</li>
<li>🎨 8 themes: Sky, Ink, Sunset, Mint, Sakura, Ocean, Latte, and Mono</li>
<li>🔁 Per-item amount toggles; monthly posters hide income and balance by default</li>
<li>📅 Partial current months are labelled with the data cutoff date</li>
</ul>
</td>
</tr>
</table>

### Monthly Analysis - Detailed Comparison

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/03-月度分析.png" alt="Monthly Analysis"></td>
<td width="50%">
<ul>
<li>📅 Monthly income, expense, month-over-month change, and daily average</li>
<li>🗓️ Daily spending calendar</li>
<li>📉 Month comparison and category details</li>
</ul>
</td>
</tr>
</table>

### Category Analysis - Where the Money Goes

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/04-分类分析.png" alt="Category Analysis"></td>
<td width="50%">
<ul>
<li>🏷️ Category share and ranking</li>
<li>📊 Category trends and hourly distribution</li>
<li>📝 Drill-down into a single category</li>
</ul>
</td>
</tr>
</table>

### Time Analysis - Spending Rhythms

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/05-时间分析.png" alt="Time Analysis"></td>
<td width="50%">
<ul>
<li>⏰ 24-hour spending distribution</li>
<li>🌡️ Calendar heatmap</li>
<li>📈 Weekday / weekend comparison</li>
</ul>
</td>
</tr>
</table>

### Consumption Insights - Smart Analysis

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/06-消费洞察-01.png" alt="Consumption Insights 01"></td>
<td width="50%"><img src="docs/产品文档/产品截图/06-消费洞察-02.png" alt="Consumption Insights 02"></td>
</tr>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/06-消费洞察-03.png" alt="Consumption Insights 03"></td>
<td width="50%"><img src="docs/产品文档/产品截图/06-消费洞察-04.png" alt="Consumption Insights 04"></td>
</tr>
</table>

- 💡 Spending habits and user profile
- 🔍 Abnormal spending, latte factor, and late-night spending
- 📊 Subscription charges, Engel coefficient, and spending structure

### Transactions - Detailed Records

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/07-交易记录.png" alt="Transactions"></td>
<td width="50%">
<ul>
<li>📋 Complete transaction details</li>
<li>🔍 Keyword search and multi-dimensional filters</li>
<li>📄 Pagination with quick navigation</li>
</ul>
</td>
</tr>
</table>

---

## 4. AI Agent Integration (with XiaoyaoClaw as an Example)

<p align="center">
  <a href="https://www.xiaoyaosai.com/xiaoyaoclaw/"><img src="docs/产品文档/logos/xiaoyaoclaw-logo-full.png" alt="XiaoyaoClaw" width="220"></a>
</p>

**XiaoyaoClaw** is a desktop Personal Agent that puts an AI assistant on your own computer. It runs locally, connects to local tools and data, and completes tasks for you in natural language.

Xiaoyao Private Bill Analyzer – Desktop ships a standard Streamable HTTP MCP server for XiaoyaoClaw. Once enabled, just say "Analyze my Xiaoyao bills for me" and XiaoyaoClaw automatically calls the bill tools, reads yearly, monthly, category, time, and insight data, and generates a structured analysis report. Your bills stay on your computer; whether they are sent to a model is controlled by your XiaoyaoClaw configuration.

**XiaoyaoClaw website**: <https://www.xiaoyaosai.com/xiaoyaoclaw/>

### 4.1 Enable "Allow XiaoyaoClaw to Use"

1. Open **XiaoyaoClaw Integration** in the sidebar (the same section is also in Settings).
2. Turn on **Allow XiaoyaoClaw to Use**; the status shows **Connected**.
3. The server listens on `http://127.0.0.1:18101/mcp` only, bound to loopback and never exposed to the LAN or the internet. You can change the port on the same page (1024–65535); it syncs to the contract file on save.
4. To rotate the key, click **Regenerate Key**; XiaoyaoClaw picks up the new key on its next call, no restart required.

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/09-小遥Claw集成-01-允许使用.png" alt="Allow XiaoyaoClaw in Xiaoyao Bill"></td>
<td width="50%">
<ul>
<li>✅ Status shows <strong>Connected</strong>, meaning the server is listening on loopback</li>
<li>🔌 Default port 18101, customizable</li>
<li>🔑 The key is generated by the app and written to the contract file; no manual copying</li>
</ul>
</td>
</tr>
</table>

> MCP is disabled by default. Once enabled, local programs can read all your bills; whether data leaves your machine depends on the calling agent and its configured model.

### 4.2 The Contract File: the Only Credential

After enabling, the app writes the connection details to a contract file in the platform's shared config directory, which XiaoyaoClaw reads automatically; **no more copying JSON or a token**:

| Platform | Contract file path |
|---|---|
| Windows | `%APPDATA%\xiaoyao-ecosystem\xiaoyaoprivatebill.json` |
| macOS | `~/Library/Application Support/xiaoyao-ecosystem/xiaoyaoprivatebill.json` |

```json
{
  "appId": "xiaoyaoprivatebill",
  "name": "小遥账单",
  "version": "1.2.2",
  "mcpUrl": "http://127.0.0.1:18101/mcp",
  "token": "<generated by the app>",
  "allowed": true
}
```

- The path and fields are a hard contract with XiaoyaoClaw; do not edit them manually.
- Turning off **Allow XiaoyaoClaw to Use** deletes this file, and XiaoyaoClaw immediately becomes not-allowed.
- The contract file lives in the platform's shared data directory, **not** inside the app data directory `xiaoyaobill-desktop`.

### 4.3 Bind Xiaoyao Bill in XiaoyaoClaw

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/09-小遥Claw集成-02-小遥应用.png" alt="XiaoyaoClaw Xiaoyao Apps"></td>
<td width="50%">
<ol>
<li>Open <strong>Skills &amp; MCP → Xiaoyao Apps</strong> in XiaoyaoClaw</li>
<li><strong>Xiaoyao Bill</strong> appears in the list automatically</li>
<li>Bind agents as needed: all agents are allowed by default, or restrict to specific ones</li>
</ol>
</td>
</tr>
</table>

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/09-小遥Claw集成-03-绑定智能体.png" alt="Bind agents"></td>
<td width="50%">
<ul>
<li>✅ No <strong>Add Server</strong> step and no JSON to paste</li>
<li>🔄 Takes effect on the next message after enabling; no restart required</li>
<li>🎯 You can authorize only selected agents to use bill data</li>
</ul>
</td>
</tr>
</table>

### 4.4 Analyze Bills in Natural Language

Once bound, ask XiaoyaoClaw directly, for example: "Analyze my Xiaoyao bills for me."

<table>
<tr>
<td width="50%"><img src="docs/产品文档/产品截图/09-小遥Claw集成-04-直接对话.png" alt="Chat with XiaoyaoClaw to query bills"></td>
<td width="50%">
<ul>
<li>🗣️ No tool names to memorize; the agent picks MCP tools automatically</li>
<li>📊 Combines overview, yearly, monthly, category, and insight calls</li>
<li>📝 Produces structured conclusions such as yearly summary and where the money goes</li>
</ul>
</td>
</tr>
</table>

<p align="center">
  <img src="docs/产品文档/产品截图/09-AIAgent使用-04-使用小遥Claw-进行账单分析.png" alt="XiaoyaoClaw bill analysis result" width="100%">
</p>

> The screenshot uses demo data. After importing real bills, the agent reads your latest local data; in demo mode it reports `is_demo = true`.

### 4.5 The 14 MCP Tools

| Type | Tools |
|---|---|
| Read (10) | `list_bills`, `get_overview`, `get_summary`, `get_yearly_analysis`, `get_monthly_analysis`, `get_category_analysis`, `search_transactions`, `get_time_analysis`, `get_insights`, `get_audit_log` |
| Write (4) | `import_bill`, `delete_bill`, `restore_bill`, `clear_data` |

Write operations are guarded: `import_bill` only accepts absolute paths up to 16MB; `delete_bill` moves to trash; `clear_data` takes a snapshot first; every write is recorded in the audit log. All writes are rejected in demo mode.

### 4.6 Security Notes

- The key is a 32-byte random value (64 hex characters), generated by the app and written to the contract file; after clicking **Regenerate Key**, the old key stops working on the next call.
- The server binds to `127.0.0.1` only, never to the LAN or the internet.
- Requests must carry `Authorization: Bearer <token>`; XiaoyaoClaw also sends an `x-xiaoyao-account-id` header (the free edition only receives it, without comparison).
- The contract file is a credential; do not share it. Any local program that can read it can call the MCP server.
- Trash, snapshots, and the audit log are **never cleaned automatically**; clear them manually in the app.
- Turn off **Allow XiaoyaoClaw to Use** if you do not need agent access.
- An agent may send tool results to its configured model; evaluate that model's privacy boundary yourself.

---

## 5. Installation

> **Unsigned build notice**: the Windows and macOS installers are not code-signed or notarized yet, so the OS may show a security prompt. On Windows choose **More info → Run anyway**; on macOS right-click the app and choose **Open**, or use **System Settings → Privacy & Security → Open Anyway**. This is expected for an open-source project without a paid signing certificate and does not affect app functionality.

### 5.1 Download

| Source | Link | Notes |
|---|---|---|
| GitHub Releases (recommended) | [dtsola/xiaoyaoprivatebill-desktop/releases](https://github.com/dtsola/xiaoyaoprivatebill-desktop/releases) | Always the latest version |
| Baidu Netdisk (mirror) | [pan.baidu.com/s/1SvLc23guuKuIscDArX79QQ](https://pan.baidu.com/s/1SvLc23guuKuIscDArX79QQ?pwd=d262) | Code `d262`; faster inside mainland China |

You only need one file per version:

| Platform | File |
|---|---|
| Windows x64 | `XiaoyaoBillDesktop_<version>_x64-setup.exe` |
| macOS (Intel + Apple Silicon universal) | `XiaoyaoBillDesktop_<version>_universal.dmg` |

> The `*.app.tar.gz` file on the Releases page is an archive for in-app auto-update, not an installer — regular users can ignore it.
>
> If you are unsure about third-party mirrors, you can always [build from source](#7-development--build).

### 5.2 Windows 10 / 11 (x64)

1. Download `*-setup.exe` from either source above.
2. Run the installer and follow the wizard. It installs per-user and does not require administrator rights.
3. Launch **XiaoyaoBillDesktop** from the Start menu.

> **SmartScreen notice**: if you see “Windows protected your PC”, click **More info → Run anyway**. An “Unknown publisher” label is expected for an unsigned installer; SmartScreen remembers the choice and will not prompt again.

> On Windows 10, if WebView2 is missing, the installer downloads and installs it automatically (Windows 11 includes it). If that fails, install the [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) manually.

### 5.3 macOS 11+ (Intel / Apple Silicon)

1. Download the universal `.dmg` from either source above: `*_universal.dmg` (Intel + Apple Silicon in one package).
2. Open the dmg and drag the app into **Applications**.
3. **First launch**: right-click the app → **Open**; or go to **System Settings → Privacy & Security** and click **Open Anyway**.
4. On macOS 15, if it is still blocked, run:

```bash
xattr -dr com.apple.quarantine "/Applications/XiaoyaoBillDesktop.app"
```

> The current build is **unsigned and not notarized**, hence the prompt above; this is common for open-source projects without a paid signing certificate.

### 5.4 System Requirements

| Item | Requirement |
|---|---|
| Windows | Windows 10 / 11 x64; the installer downloads WebView2 if missing |
| macOS | macOS 11+; Intel or Apple Silicon |
| Disk | Installer about 20MB; the data directory grows with your bills |
| Network | **Not required**; fully usable offline |

### 5.5 Data Directory and Uninstall

| Platform | Data directory |
|---|---|
| Windows | `%APPDATA%\xiaoyaobill-desktop` |
| macOS | `~/Library/Application Support/xiaoyaobill-desktop` |

- Uninstalling the app **does not** delete the data directory; remove it manually if you want a clean wipe, together with the XiaoyaoClaw contract file `xiaoyao-ecosystem/xiaoyaoprivatebill.json` (under `%APPDATA%` / `~/Library/Application Support`).
- To back up, copy the entire data directory; `bills/` is the single source of truth.

---

## 6. Quick Start

### 6.1 Get Your Bill Files

**Alipay bills**:

1. Open the Alipay app → Bills.
2. Tap **Common Questions** in the top-right corner → Export bills.
3. Choose **Personal bills** → time range → CSV format.
4. Enter your email and wait for the file.

**WeChat bills**:

1. Open WeChat → Me → Services → Wallet → **Bills** in the top-right corner.
2. Tap **Common Questions** → Download bills.
3. Choose the time range → enter your email → choose CSV or XLSX.

### 6.2 Import and Analyze

1. Open the app and click **Upload Bills**, or go to **Settings**.
2. Choose a file in the Alipay / WeChat upload area, or drag a bill into the window.
3. Wait for parsing to finish, then explore yearly, monthly, category, time, insights, and transaction pages.
4. To try it first, click **View Demo Data** to load the built-in 7,396 records.

### 6.3 Demo Mode

- All analysis pages are available in demo mode.
- Import, delete, clear, and all MCP write operations are **blocked** in demo mode.
- Exit demo mode to return to your real data.

---

## 7. Development & Build

### 7.1 Prerequisites

| Tool | Version |
|---|---|
| Rust | 1.95+ (MSVC toolchain on Windows) |
| Node.js | 20 LTS or 24 |
| npm | 10+ |
| Visual Studio Build Tools | 2022 (Windows, with VC Tools) |
| WebView2 | Windows 10 / 11 |
| Python | 3.10 (golden reconciliation only; not shipped) |

### 7.2 Local Development

```bash
# 1. Clone the repository
git clone https://github.com/dtsola/xiaoyaoprivatebill-desktop.git
cd xiaoyaoprivatebill-desktop

# 2. Install dependencies
npm install
npm --prefix frontend install

# 3. Start development mode (Vite + Tauri)
npm run tauri dev

# 4. Frontend-only development
npm --prefix frontend run dev
```

### 7.3 Build Installers

```bash
# Build the frontend
npm --prefix frontend run build

# Local debug build (Windows NSIS)
npm run tauri build -- --bundles nsis
# Output: target/release/bundle/nsis/*-setup.exe
```

Official releases are built in GitHub Actions: `.github/workflows/release.yml` builds both the Windows NSIS installer and the macOS universal dmg (Intel + Apple Silicon) on a `v*` tag or manual dispatch. Outputs are `*_x64-setup.exe` and `*_universal.dmg`.

### 7.4 Quality and Reconciliation

```bash
cargo fmt --check
cargo clippy --workspace -- -D warnings
cargo test --workspace

# Frontend unit tests + Playwright desktop acceptance
npm run test:unit
npm run test:e2e

# Golden reconciliation (Python 3.10 + Web edition backend)
python tools/golden/generate.py --out fixtures/expected --check --web-root <Web repo>/backend

# Frontend frozen-baseline check
node scripts/check-frontend-baseline.mjs
```

Only 8 adaptation files and 9 icon-migration files may change in the frontend; all other pages, components, stores, and global styles stay frozen and are enforced by the baseline script in CI.

---

## 8. Documentation

| Document | Description |
|---|---|
| [Market Requirements (MRD)](docs/00-mrd.md) | Market problem, target users, competitors, success metrics |
| [Product Requirements (PRD)](docs/01-prd.md) | Features, desktop behavior, MCP, pages, acceptance |
| [Prototype & Visual Standard](docs/02-原型+视觉.md) | Page baseline, components, desktop group, import interaction, copy and visual acceptance |
| [Technical Design](docs/03-技术方案文档.md) | Tauri + Rust architecture, 27 APIs, storage, security, packaging |
| [Development Task List](docs/04-开发任务清单.md) | 61 tasks, effort, milestones, quality gates |
| [Development Schedule](docs/05-开发排期.md) | D1–D22, critical path, risks |
| [Development Progress](docs/开发进度.md) | Current progress, Web baseline, technical debt |
| [Architecture Decisions](docs/架构决策/) | Tauri spikes, MCP schema compatibility, and other decision records |

---

## 9. Acknowledgments

- The frontend and product design originate from [dtsola/xiaoyaoprivatebill](https://github.com/dtsola/xiaoyaoprivatebill) (Web edition, frozen).
- The Web edition was originally refactored from [alipay_record_analysis](https://github.com/Hessel2333/alipay_record_analysis); thanks to **Hessel2333**.
- The desktop edition is built with [Tauri](https://tauri.app/), [Rust](https://www.rust-lang.org/), [Vue 3](https://vuejs.org/), [ECharts](https://echarts.apache.org/), [rmcp](https://github.com/modelcontextprotocol/rust-sdk), and [Lucide](https://lucide.dev/).
- The AI Agent examples use [XiaoyaoClaw](https://www.xiaoyaosai.com/xiaoyaoclaw/).

---

## 10. Contributing

Contributions, issue reports, and suggestions are welcome.

### Workflow

1. Fork this repository.
2. Create a feature branch: `git checkout -b feature/AmazingFeature`.
3. Commit your changes: `git commit -m 'feat: add a feature'`.
4. Push the branch: `git push origin feature/AmazingFeature`.
5. Open a Pull Request.

### Coding Standards

- Rust follows `cargo fmt` and `cargo clippy -- -D warnings`.
- Only 8 adaptation files and 9 icon-migration files may change in the frontend; everything else stays frozen.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/).
- See [.claude/CLAUDE.md](.claude/CLAUDE.md) for details.

### Pre-commit Checks

```bash
cargo fmt --check
cargo clippy --workspace -- -D warnings
cargo test --workspace
npm run test:e2e
node scripts/check-frontend-baseline.mjs
```

---

## 11. License & Contact

This project is licensed under the [MIT License](LICENSE).

- Product website: [xiaoyaosai.com/xiaoyaoprivatebill-desktop](https://www.xiaoyaosai.com/xiaoyaoprivatebill-desktop/)
- XiaoyaoClaw: [xiaoyaosai.com/xiaoyaoclaw](https://www.xiaoyaosai.com/xiaoyaoclaw/)
- Repository: [GitHub](https://github.com/dtsola/xiaoyaoprivatebill-desktop)
- Issues: [GitHub Issues](https://github.com/dtsola/xiaoyaoprivatebill-desktop/issues)

---

**Made with ❤️ by Xiaoyao Team**
