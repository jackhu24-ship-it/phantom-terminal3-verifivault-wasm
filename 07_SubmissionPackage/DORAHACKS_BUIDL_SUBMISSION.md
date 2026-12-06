# VerifiVault WASM — Client-Side Privacy Vault & Policy Guard for AI Agents

## 1. Short Pitch (<= 280 Characters)
Let AI agents verify age, KYC tier, and account eligibility locally in a 26 KB Rust WebAssembly sandbox — raw passport or bank data never leaves the browser, runaway loops are blocked, and memory is wiped to 0.00 MB residual.

## 2. Tags (Hyphenated)
`rust, webassembly, wasm, ai-agents, privacy, selective-disclosure, terminal-3`

## 3. Official Hackathon Entry URL & Deadline
- **Program**: Terminal 3 Build+Scale Agent Micro Grant (DoraHacks)
- **Submission Deadline**: 2026-12-24 23:59 UTC

## 4. Everyday Problem & Practical Solution
AI agents acting on behalf of users routinely demand full raw identity documents or financial records and transmit them to cloud LLM APIs. **VerifiVault WASM** solves this in a zero-dependency Rust `wasm32-unknown-unknown` binary (`26,228 B`):
1. **Local Selective Disclosure**: Evaluates `age`, `kyc_tier`, and `balance` predicates inside the client's WASM sandbox and returns only boolean proofs plus a deterministic receipt digest (`0x6539ed2c719ef646`).
2. **Deterministic Exfiltration & Loop Guard**: Blocks raw PII exfiltration (`DECISION_DENY_PII_EXFIL`) and runaway agent retry loops (`DECISION_DENY_LOOP_LIMIT`).
3. **3-Pass Zero-Data-Retention Wipe**: Volatile-overwrites transient buffers (`0xAA -> 0x55 -> 0x00`) immediately after every call (`0.00 MB` residual).

## 5. 3-Line Reproducible Quickstart (`-b main`)
```bash
git clone -b main https://github.com/jackhu24-ship-it/phantom-terminal3-verifivault-wasm.git
cd phantom-terminal3-verifivault-wasm
node tests/verify_wasm.mjs
```

## 6. Public Repository & Verified Benchmarks
- **GitHub Repository**: https://github.com/jackhu24-ship-it/phantom-terminal3-verifivault-wasm
- **Rust Unit + 1,000x Chaos Tests**: `cargo test` -> `4/4 PASS` (`0.00s`)
- **Node.js Real WASM Verification**: `node tests/verify_wasm.mjs` -> `ALL_PASS` (`26,228 B` binary, `1,000` calls in `3.30 ms`, `0.00 MB` ZDR residual)

## 7. Builder Contact
- **Lead Builder**: Jack Hu (`HU JIUN REN`, Solo Architect)
