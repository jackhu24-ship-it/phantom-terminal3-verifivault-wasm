| Control | Mechanism | Measured Result |
| :--- | :--- | :--- |
| Selective Disclosure | Local Rust WASM predicate evaluator | Raw PII never leaves client |
| Anti-Exfiltration | `requests_raw_pii` hard block (`-1`) | 100% blocked |
| Loop Breaker | Deterministic step cap (`-3`) | 100% blocked |
| Zero Data Retention | 3-Pass volatile wipe (`0xAA->0x55->0x00`) | 0.00 MB residual |
| Performance | `wasm32-unknown-unknown` release build (`26,228 B`) | 1,000 checks in 3.30 ms |
