use laravel::db;
use laravel::model::{create, update};
use laravel::time::Dates;

use crate::actions::billing;
use crate::models::{UsageCounter, UsageRecord};

/// Current billing period as `YYYY-MM` (UTC).
pub fn current_period() -> String {
    laravel::now().format("%Y-%m")
}

/// Used in period.
pub async fn used_in_period(organization_id: i64, metric: &str, period: &str) -> laravel::Result<i64> {
    let counter = UsageCounter::first_where(
        UsageCounter::organization_id.eq(organization_id)
            & UsageCounter::metric.eq(metric)
            & UsageCounter::period.eq(period),
    )
    .await?;

    Ok(counter.map(|c| c.used).unwrap_or(0))
}

/// Records consumption idempotently and enforces the plan limit for the
/// metric when the plan defines one. Returns `true` when a new record was
/// written, `false` when the idempotency key was already recorded.
///
/// Atomicity (SPEC-009 hardening): the idempotency check, limit check,
/// record insert and counter update run in one transaction that locks the
/// counter row `FOR UPDATE`, with automatic retries on deadlock — so
/// concurrent requests cannot jointly exceed a defined limit, and a
/// rejected consumption writes nothing.
pub async fn consume(organization_id: i64, metric: &str, amount: i64, idempotency_key: &str) -> laravel::Result<bool> {
    let period = current_period();
    let plan = billing::plan_for_organization(organization_id).await?;
    let limit = plan.limits.get(metric).copied().flatten();

    let metric = metric.to_string();
    let idempotency_key = idempotency_key.to_string();

    db::transaction_with_attempts(3, async |_| {
        if UsageRecord::first_where(UsageRecord::idempotency_key.eq(idempotency_key.clone()))
            .await?
            .is_some()
        {
            return Ok(false);
        }

        let counter = match UsageCounter::first_where(
            UsageCounter::organization_id.eq(organization_id)
                & UsageCounter::metric.eq(metric.clone())
                & UsageCounter::period.eq(period.clone()),
        )
        .await?
        {
            Some(counter) => counter,
            None => {
                create!(UsageCounter {
                    organization_id,
                    metric: metric.clone(),
                    period: period.clone(),
                    used: 0,
                })
                .await?
            }
        };

        // Lock the counter row for the rest of the transaction: every
        // concurrent consumer of this tenant+metric serializes here.
        let locked = UsageCounter::query()
            .filter(UsageCounter::id.eq(counter.id))
            .lock_for_update()
            .first()
            .await?;
        let mut counter = locked.unwrap_or(counter);

        if let Some(limit) = limit
            && counter.used + amount > limit
        {
            laravel::abort!(422, "Usage limit reached for {metric}.");
        }

        create!(UsageRecord {
            organization_id,
            metric: metric.clone(),
            amount,
            period: period.clone(),
            idempotency_key: idempotency_key.clone(),
        })
        .await?;

        let new_used = counter.used + amount;
        update!(counter { used: new_used }).await?;

        Ok(true)
    })
    .await
}
