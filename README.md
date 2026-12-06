# VerifiVault WASM — Client-Side Privacy Vault & Policy Guard for AI Agents

![VerifiVault WASM Cover](./03_CoverImage_16x9/cover_image_16x9.png)

> Let AI agents verify your age, KYC tier, and account eligibility in milliseconds — without ever seeing your passport number or bank balance.

## One-Click Navigation (All 10 Engineering Drawers)

| Drawer | Direct Link | What's Inside |
| :--- | :--- | :--- |
| **01 · Specs & Diagrams** | [01_Specs/](./01_Specs/) | [System Topology (Mermaid)](./01_Specs/01_system_topology.mmd) · [Defense Matrix](./01_Specs/TABLE_01_DEFENSE_MATRIX.md) |
| **02 · Source Code** | [02_SourceCode/](./02_SourceCode/) | [Rust Core (`src/lib.rs`)](./src/lib.rs) · [Cargo.toml](./Cargo.toml) · [Prebuilt 26 KB `.wasm`](./dist/verifivault_wasm.wasm) |
| **03 · Cover Image (16:9)** | [03_CoverImage_16x9/](./03_CoverImage_16x9/) | [cover_image_16x9.png](./03_CoverImage_16x9/cover_image_16x9.png) |
| **04 · Pitch Slides** | [04_Slides_PDF/](./04_Slides_PDF/) | [PITCH_DECK_OUTLINE.md](./04_Slides_PDF/PITCH_DECK_OUTLINE.md) |
| **05 · Demo Script** | [05_DemoVideo_1440P/](./05_DemoVideo_1440P/) | [DEMO_SCRIPT.md](./05_DemoVideo_1440P/DEMO_SCRIPT.md) |
| **06 · Interactive Browser App** | [06_LiveApp/](./06_LiveApp/) | [index.html](./06_LiveApp/index.html) (Browser WASM Sandbox UI) |
| **07 · Submission Package** | [07_SubmissionPackage/](./07_SubmissionPackage/) | [DORAHACKS_BUIDL_SUBMISSION.md](./07_SubmissionPackage/DORAHACKS_BUIDL_SUBMISSION.md) |
| **08 · Audit Receipts** | [08_AuditReceipts/](./08_AuditReceipts/) | [audit_receipt.json](./08_AuditReceipts/audit_receipt.json) |
| **09 · Chaos Reports** | [09_ChaosReports/](./09_ChaosReports/) | [chaos_benchmark_report.md](./09_ChaosReports/chaos_benchmark_report.md) |
| **10 · Releases** | [10_Releases/](./10_Releases/) | [release_manifest.json](./10_Releases/release_manifest.json) |

## The Everyday Problem We Solve
When people use AI agents to book travel, apply for services, or sign on-chain actions, agents usually ask for raw personal credentials (passport IDs, email addresses, bank balances) and send them straight to cloud LLM APIs.

## How VerifiVault WASM Fixes It
Built in **zero-dependency Rust** compiled to **`wasm32-unknown-unknown`** (`26,228 B`), VerifiVault runs directly inside the user's browser or Node.js edge runtime:
- **Local Selective Disclosure**: Evaluates credential predicates (`age >= min_age`, `kyc_tier >= min_kyc`, `balance >= threshold`) locally and returns only a boolean verdict + deterministic receipt digest (`0x6539ed2c719ef646`).
- **Deterministic Anti-Exfiltration & Loop Guard**: Immediately blocks raw PII read attempts (`DECISION_DENY_PII_EXFIL`) or runaway agent loops (`DECISION_DENY_LOOP_LIMIT`).
- **3-Pass Zero-Data-Retention Wipe**: Volatile-overwrites every transient secret buffer (`0xAA -> 0x55 -> 0x00`) immediately (`0.00 MB` residual).

## 3-Line Reproducible Quickstart
```bash
git clone https://github.com/jackhu24-ship-it/phantom-terminal3-verifivault-wasm.git
cd phantom-terminal3-verifivault-wasm
node tests/verify_wasm.mjs
```

### Verification Results ([tests/verify_wasm.mjs](./tests/verify_wasm.mjs))
- `cargo test`: **`4/4 PASS`** (`0.00s`, includes 1,000x chaos)
- `wasm32-unknown-unknown`: **`26,228 B`** release binary
- `node tests/verify_wasm.mjs`: **`ALL_PASS`** (`1,000` WASM calls in **`3.30 ms`**, `0.00 MB` ZDR residual)

## Builder & License
- **Builder**: Jack Hu (`HU JIUN REN`, Solo Architect)
- **Built For**: Terminal 3 Build+Scale Agent Micro Grant (DoraHacks)
- **License**: MIT License
