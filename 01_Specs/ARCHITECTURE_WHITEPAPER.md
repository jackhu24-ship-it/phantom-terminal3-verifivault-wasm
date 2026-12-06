# VerifiVault WASM — Four-Diagram One-Table Architecture Whitepaper

- **Project**: VerifiVault WASM (`phantom-terminal3-verifivault-wasm`)
- **Program**: Terminal 3 Build+Scale Agent Micro Grant (DoraHacks)
- **Public Repository**: https://github.com/jackhu24-ship-it/phantom-terminal3-verifivault-wasm
- **Lead Architect**: Jack Hu (`HU JIUN REN`, Solo Architect)

## 1. Everyday Problem
When everyday users ask AI agents to book flights, rent cars, or verify account eligibility, agents routinely upload full passport photos, IDs, and bank balances straight into cloud LLM APIs — exposing sensitive personal data and risking runaway agent retry loops.

## 2. Four Architecture Diagrams
1. **System Topology**: [01_system_topology.png](./01_system_topology.png) ([Mermaid](./01_system_topology.mmd))
2. **Execution & Atomic Reclaim Sequence**: [02_sequence_flow.png](./02_sequence_flow.png) ([Mermaid](./02_sequence_flow.mmd))
3. **Deterministic Zero-Brain-Split State Machine**: [03_state_machine.png](./03_state_machine.png) ([Mermaid](./03_state_machine.mmd))
4. **Security & Privacy Isolation Boundary**: [04_security_boundary.png](./04_security_boundary.png) ([Mermaid](./04_security_boundary.mmd))

## 3. Defense & Performance Matrix (Table 01)
| Layer | Mechanism | Verified Metric |
| :--- | :--- | :--- |
| Local Selective Disclosure | Zero-dependency Rust `wasm32-unknown-unknown` | Raw PII never leaves browser |
| Anti-Exfiltration Guard | `requests_raw_pii` hard reject (`-1`) | 100% blocked |
| Runaway Loop Breaker | Deterministic step cap (`-3`) | 100% blocked |
| Atomic Reclaim & ZDR | 3-Pass volatile overwrite (`0xAA->0x55->0x00`) | `0.00 MB` residual memory |
| Binary & Throughput | `26,228 B` release `.wasm` | 1,000 checks in `3.30 ms` (`0.0033 ms/op`) |
