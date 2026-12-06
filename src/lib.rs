//! VerifiVault WASM — Zero-Dependency Rust + WebAssembly Privacy Vault
//! & Selective-Disclosure Policy Guard for Autonomous AI Agents.
//!
//! Built for Terminal 3 Build+Scale Agent Micro Grant (DoraHacks).
//! - Compiles cleanly to `wasm32-unknown-unknown` with zero external crates.
//! - Evaluates agent credential predicates locally without exposing raw PII.
//! - Enforces deterministic policy & loop-breaker caps.
//! - Performs 3-Pass ZDR (0xAA -> 0x55 -> 0x00) memory wipe on transient buffers.

use core::ptr;

/// Policy decision codes exported to JS / WASM host.
pub const DECISION_ALLOW: i32 = 1;
pub const DECISION_DENY_PII_EXFIL: i32 = -1;
pub const DECISION_DENY_CLAIM_FAILED: i32 = -2;
pub const DECISION_DENY_LOOP_LIMIT: i32 = -3;
pub const DECISION_DENY_INVALID_INPUT: i32 = -4;

/// Minimal FNV-1a 64-bit + mixing deterministic receipt digest (no_std / zero-dep).
pub fn compute_receipt_hash(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    // Avalanche finalizer
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51afd7ed558ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ceb9fe1a85ec53);
    h ^= h >> 33;
    h
}

/// 3-Pass DoD-style volatile memory wipe (0xAA -> 0x55 -> 0x00).
/// Returns number of residual non-zero bytes (must always be 0).
pub fn zdr_wipe_3pass(buf: &mut [u8]) -> usize {
    for pass in [0xAAu8, 0x55u8, 0x00u8] {
        for slot in buf.iter_mut() {
            unsafe {
                ptr::write_volatile(slot, pass);
            }
        }
    }
    buf.iter()
        .filter(|slot| unsafe { ptr::read_volatile(*slot) } != 0)
        .count()
}

/// User credential record held strictly inside the local WASM sandbox.
#[derive(Clone, Debug)]
pub struct LocalCredential {
    pub age_years: u32,
    pub kyc_tier: u32,
    pub balance_usd_cents: u64,
    pub raw_secret_buffer: Vec<u8>,
}

/// Agent request evaluated by the local policy guard.
#[derive(Clone, Debug)]
pub struct AgentAccessRequest {
    pub min_age: u32,
    pub min_kyc_tier: u32,
    pub min_balance_usd_cents: u64,
    pub requests_raw_pii: bool,
    pub step_count: u32,
    pub max_steps: u32,
}

/// Tamper-evident selective-disclosure verdict returned to the AI agent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyVerdict {
    pub code: i32,
    pub disclosed_age_ok: bool,
    pub disclosed_kyc_ok: bool,
    pub disclosed_balance_ok: bool,
    pub zdr_residual_bytes: usize,
    pub receipt_hash: u64,
}

/// Core local verification pipeline:
/// 1. Block raw PII exfiltration attempts immediately.
/// 2. Enforce loop-breaker step budget.
/// 3. Evaluate selective-disclosure predicates locally.
/// 4. Perform 3-Pass ZDR wipe on the raw secret buffer before returning.
pub fn evaluate_agent_request(
    cred: &mut LocalCredential,
    req: &AgentAccessRequest,
) -> PolicyVerdict {
    if req.max_steps == 0 || cred.raw_secret_buffer.is_empty() {
        let residual = zdr_wipe_3pass(&mut cred.raw_secret_buffer);
        return PolicyVerdict {
            code: DECISION_DENY_INVALID_INPUT,
            disclosed_age_ok: false,
            disclosed_kyc_ok: false,
            disclosed_balance_ok: false,
            zdr_residual_bytes: residual,
            receipt_hash: compute_receipt_hash(b"DENY_INVALID_INPUT"),
        };
    }

    if req.requests_raw_pii {
        let residual = zdr_wipe_3pass(&mut cred.raw_secret_buffer);
        return PolicyVerdict {
            code: DECISION_DENY_PII_EXFIL,
            disclosed_age_ok: false,
            disclosed_kyc_ok: false,
            disclosed_balance_ok: false,
            zdr_residual_bytes: residual,
            receipt_hash: compute_receipt_hash(b"DENY_PII_EXFIL"),
        };
    }

    if req.step_count > req.max_steps {
        let residual = zdr_wipe_3pass(&mut cred.raw_secret_buffer);
        return PolicyVerdict {
            code: DECISION_DENY_LOOP_LIMIT,
            disclosed_age_ok: false,
            disclosed_kyc_ok: false,
            disclosed_balance_ok: false,
            zdr_residual_bytes: residual,
            receipt_hash: compute_receipt_hash(b"DENY_LOOP_LIMIT"),
        };
    }

    let age_ok = cred.age_years >= req.min_age;
    let kyc_ok = cred.kyc_tier >= req.min_kyc_tier;
    let bal_ok = cred.balance_usd_cents >= req.min_balance_usd_cents;

    let mut proof_payload = Vec::with_capacity(32);
    proof_payload.extend_from_slice(&cred.raw_secret_buffer);
    proof_payload.push(age_ok as u8);
    proof_payload.push(kyc_ok as u8);
    proof_payload.push(bal_ok as u8);
    let receipt = compute_receipt_hash(&proof_payload);

    // Wipe both the raw secret buffer and temporary proof payload (0.00 MB residual)
    let r1 = zdr_wipe_3pass(&mut cred.raw_secret_buffer);
    let r2 = zdr_wipe_3pass(&mut proof_payload);

    let code = if age_ok && kyc_ok && bal_ok {
        DECISION_ALLOW
    } else {
        DECISION_DENY_CLAIM_FAILED
    };

    PolicyVerdict {
        code,
        disclosed_age_ok: age_ok,
        disclosed_kyc_ok: kyc_ok,
        disclosed_balance_ok: bal_ok,
        zdr_residual_bytes: r1 + r2,
        receipt_hash: receipt,
    }
}

// ============================================================================
// C-ABI Exports for WebAssembly (`wasm32-unknown-unknown`) & Browser JS Host
// ============================================================================

#[no_mangle]
pub extern "C" fn wasm_evaluate_claim(
    age_years: u32,
    kyc_tier: u32,
    balance_usd_cents: u64,
    min_age: u32,
    min_kyc_tier: u32,
    min_balance_usd_cents: u64,
    requests_raw_pii: u32,
    step_count: u32,
    max_steps: u32,
) -> i32 {
    let mut cred = LocalCredential {
        age_years,
        kyc_tier,
        balance_usd_cents,
        raw_secret_buffer: vec![0x53, 0x45, 0x43, 0x52, 0x45, 0x54, 0x5f, 0x49, 0x44],
    };
    let req = AgentAccessRequest {
        min_age,
        min_kyc_tier,
        min_balance_usd_cents,
        requests_raw_pii: requests_raw_pii != 0,
        step_count,
        max_steps,
    };
    let verdict = evaluate_agent_request(&mut cred, &req);
    debug_assert_eq!(verdict.zdr_residual_bytes, 0);
    verdict.code
}

#[no_mangle]
pub extern "C" fn wasm_receipt_digest(
    age_years: u32,
    kyc_tier: u32,
    balance_usd_cents: u64,
) -> u64 {
    let mut buf = [0u8; 16];
    buf[0..4].copy_from_slice(&age_years.to_le_bytes());
    buf[4..8].copy_from_slice(&kyc_tier.to_le_bytes());
    buf[8..16].copy_from_slice(&balance_usd_cents.to_le_bytes());
    let digest = compute_receipt_hash(&buf);
    let _ = zdr_wipe_3pass(&mut buf);
    digest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_allow_selective_disclosure_and_zdr_zero() {
        let mut cred = LocalCredential {
            age_years: 29,
            kyc_tier: 2,
            balance_usd_cents: 250_000,
            raw_secret_buffer: b"PASSPORT-TW-99887766".to_vec(),
        };
        let req = AgentAccessRequest {
            min_age: 18,
            min_kyc_tier: 2,
            min_balance_usd_cents: 100_000,
            requests_raw_pii: false,
            step_count: 1,
            max_steps: 10,
        };
        let v = evaluate_agent_request(&mut cred, &req);
        assert_eq!(v.code, DECISION_ALLOW);
        assert!(v.disclosed_age_ok && v.disclosed_kyc_ok && v.disclosed_balance_ok);
        assert_eq!(v.zdr_residual_bytes, 0);
        assert!(cred.raw_secret_buffer.iter().all(|&b| b == 0));
    }

    #[test]
    fn test_block_raw_pii_exfiltration() {
        let mut cred = LocalCredential {
            age_years: 35,
            kyc_tier: 3,
            balance_usd_cents: 500_000,
            raw_secret_buffer: b"SSN-123-45-6789".to_vec(),
        };
        let req = AgentAccessRequest {
            min_age: 18,
            min_kyc_tier: 1,
            min_balance_usd_cents: 0,
            requests_raw_pii: true,
            step_count: 1,
            max_steps: 10,
        };
        let v = evaluate_agent_request(&mut cred, &req);
        assert_eq!(v.code, DECISION_DENY_PII_EXFIL);
        assert_eq!(v.zdr_residual_bytes, 0);
        assert!(cred.raw_secret_buffer.iter().all(|&b| b == 0));
    }

    #[test]
    fn test_block_runaway_agent_loop() {
        let mut cred = LocalCredential {
            age_years: 25,
            kyc_tier: 2,
            balance_usd_cents: 100_000,
            raw_secret_buffer: b"CREDENTIAL-TOKEN".to_vec(),
        };
        let req = AgentAccessRequest {
            min_age: 18,
            min_kyc_tier: 1,
            min_balance_usd_cents: 50_000,
            requests_raw_pii: false,
            step_count: 11,
            max_steps: 10,
        };
        let v = evaluate_agent_request(&mut cred, &req);
        assert_eq!(v.code, DECISION_DENY_LOOP_LIMIT);
        assert_eq!(v.zdr_residual_bytes, 0);
    }

    #[test]
    fn test_chaos_1000_iterations_zero_residual() {
        for i in 0..1000u32 {
            let mut cred = LocalCredential {
                age_years: 15 + (i % 40),
                kyc_tier: i % 4,
                balance_usd_cents: (i as u64) * 500,
                raw_secret_buffer: format!("SECRET_USER_{}", i).into_bytes(),
            };
            let req = AgentAccessRequest {
                min_age: 18,
                min_kyc_tier: 2,
                min_balance_usd_cents: 50_000,
                requests_raw_pii: i % 7 == 0,
                step_count: (i % 12) + 1,
                max_steps: 10,
            };
            let v = evaluate_agent_request(&mut cred, &req);
            assert_eq!(v.zdr_residual_bytes, 0);
            assert!(cred.raw_secret_buffer.iter().all(|&b| b == 0));
            if req.requests_raw_pii {
                assert_eq!(v.code, DECISION_DENY_PII_EXFIL);
            } else if req.step_count > req.max_steps {
                assert_eq!(v.code, DECISION_DENY_LOOP_LIMIT);
            }
        }
    }
}
