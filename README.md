# VerifiVault WASM — Client-Side Privacy Vault & Policy Guard for AI Agents

> Let AI agents verify your age, KYC tier, and account eligibility in milliseconds — without ever seeing your passport number or bank balance.

## The Everyday Problem We Solve
When people use AI agents to book travel, apply for services, or sign on-chain actions, agents usually ask for raw personal credentials (passport IDs, email addresses, bank balances) and send them straight to cloud LLM APIs. That creates three real risks:
1. **Unnecessary PII Exposure**: Cloud models and third-party logs receive full identity records when the service only needed a simple yes/no check.
2. **Runaway Agent Loops**: A stuck agent keeps retrying sensitive actions beyond its approved budget.
3. **Residual Secrets in Memory**: Transient identity buffers stay in RAM long after a check finishes.

## How VerifiVault WASM Fixes It
Built in **zero-dependency Rust** compiled to **`wasm32-unknown-unknown`**, VerifiVault runs directly inside the user's browser or Node.js edge runtime:
- **Local Selective Disclosure**: Evaluates credential predicates (`age >= min_age`, `kyc_tier >= min_kyc`, `balance >= threshold`) locally and returns only a signed boolean verdict + deterministic receipt digest.
- **Deterministic Anti-Exfiltration & Loop Guard**: Immediately blocks any tool call that attempts to read raw PII (`DECISION_DENY_PII_EXFIL`) or exceeds its step budget (`DECISION_DENY_LOOP_LIMIT`).
- **3-Pass Zero-Data-Retention Wipe**: Overwrites every transient secret buffer (`0xAA -> 0x55 -> 0x00`) with volatile writes before returning (`0.00 MB` residual).

## 3-Line Reproducible Quickstart
```bash
git clone https://github.com/jackhu24-ship-it/phantom-terminal3-verifivault-wasm.git
cd phantom-terminal3-verifivault-wasm
node tests/verify_wasm.mjs
```

### Rebuild from Rust Source (Optional)
```bash
cargo test
cargo build --release --target wasm32-unknown-unknown
```

## Architecture & Repository Layout
- `src/lib.rs` — Zero-dependency Rust core + C-ABI `wasm_evaluate_claim` / `wasm_receipt_digest` exports + 4 unit & 1,000x chaos tests
- `dist/verifivault_wasm.wasm` — Prebuilt size-optimized `wasm32-unknown-unknown` binary
- `web/index.html` — Zero-framework interactive browser demo
- `tests/verify_wasm.mjs` — Node.js WebAssembly verification & 1,000-iteration benchmark

## Builder & License
- **Builder**: Jack Hu (`HU JIUN REN`, Solo Architect)
- **Built For**: Terminal 3 Build+Scale Agent Micro Grant (DoraHacks)
- **License**: MIT License
