use std::collections::HashSet;

/// On‑chain and off‑chain signals used during policy evaluation.
#[derive(Debug, Clone)]
pub struct EvaluationContext {
    pub amount: u64,
    pub daily_outflow: u64,
    pub roles: HashSet<String>,
    pub timestamp: i64,
    // Extend with Solana‑specific fields: program_id, accounts, etc.
}
