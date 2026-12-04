use laravel::feature::flag;

use crate::models::User;

/// Operational rollout flags (SPEC-010). Flags control availability;
/// entitlements (SPEC-009) control commercial rights — never conflate them.
#[flag]
pub fn early_access(_user: &User) -> bool {
    false
}

/// Beta workflows.
#[flag]
pub fn beta_workflows(_user: &User) -> bool {
    false
}
