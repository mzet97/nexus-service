//! Nexus domain value objects, typed state machines, and safe money math
//! (SPEC-035, FIND-004, FIND-006, FIND-007).

/// Typed quote lifecycle state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuoteStatus {
    /// Editable draft proposal.
    Draft,
    /// Sent to customer for review.
    Sent,
    /// Viewed by customer in the portal.
    Viewed,
    /// Approved and ready for conversion.
    Approved,
    /// Rejected by customer or staff.
    Rejected,
    /// Validity window elapsed.
    Expired,
    /// Canceled before conversion.
    Canceled,
    /// Atomically converted into a work order.
    Converted,
}

impl QuoteStatus {
    /// Parses a persisted quote status string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(Self::Draft),
            "sent" => Some(Self::Sent),
            "viewed" => Some(Self::Viewed),
            "approved" => Some(Self::Approved),
            "rejected" => Some(Self::Rejected),
            "expired" => Some(Self::Expired),
            "canceled" => Some(Self::Canceled),
            "converted" => Some(Self::Converted),
            _ => None,
        }
    }

    /// Canonical persisted status string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Sent => "sent",
            Self::Viewed => "viewed",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Expired => "expired",
            Self::Canceled => "canceled",
            Self::Converted => "converted",
        }
    }

    /// Explicit allowed transitions for internal staff actions.
    pub fn can_transition_to(self, next: Self) -> bool {
        use QuoteStatus::*;
        matches!(
            (self, next),
            (Draft, Sent)
                | (Draft, Canceled)
                | (Sent, Viewed)
                | (Sent, Approved)
                | (Sent, Rejected)
                | (Sent, Expired)
                | (Sent, Canceled)
                | (Viewed, Approved)
                | (Viewed, Rejected)
                | (Viewed, Expired)
                | (Viewed, Canceled)
        )
    }

    /// Allowed customer decisions in the external portal.
    pub fn can_customer_decide(self, next: Self) -> bool {
        matches!(self, Self::Sent | Self::Viewed) && matches!(next, Self::Approved | Self::Rejected)
    }
}

/// Typed work order lifecycle state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkOrderStatus {
    /// Initial draft.
    Draft,
    /// Scheduled for service delivery.
    Scheduled,
    /// Assigned to a technician.
    Assigned,
    /// Technician traveling to site.
    EnRoute,
    /// Technician checked in on site.
    OnSite,
    /// Actively being executed.
    InProgress,
    /// Temporarily paused.
    Paused,
    /// Blocked waiting for materials/parts.
    AwaitingParts,
    /// Waiting for customer approval.
    AwaitingApproval,
    /// Completed terminal state (mutable only via privileged reopen).
    Completed,
    /// Canceled terminal state.
    Canceled,
}

impl WorkOrderStatus {
    /// Parses a persisted work order status string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(Self::Draft),
            "scheduled" => Some(Self::Scheduled),
            "assigned" => Some(Self::Assigned),
            "en_route" => Some(Self::EnRoute),
            "on_site" => Some(Self::OnSite),
            "in_progress" => Some(Self::InProgress),
            "paused" => Some(Self::Paused),
            "awaiting_parts" => Some(Self::AwaitingParts),
            "awaiting_approval" => Some(Self::AwaitingApproval),
            "completed" => Some(Self::Completed),
            "canceled" => Some(Self::Canceled),
            _ => None,
        }
    }

    /// Canonical persisted status string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Scheduled => "scheduled",
            Self::Assigned => "assigned",
            Self::EnRoute => "en_route",
            Self::OnSite => "on_site",
            Self::InProgress => "in_progress",
            Self::Paused => "paused",
            Self::AwaitingParts => "awaiting_parts",
            Self::AwaitingApproval => "awaiting_approval",
            Self::Completed => "completed",
            Self::Canceled => "canceled",
        }
    }

    /// Whether the order is in a terminal state that locks checklist edits.
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Canceled)
    }

    /// Explicit allowed standard transitions (excluding privileged reopen).
    pub fn can_transition_to(self, next: Self) -> bool {
        use WorkOrderStatus::*;
        matches!(
            (self, next),
            (Draft, Scheduled)
                | (Draft, Canceled)
                | (Scheduled, Assigned)
                | (Scheduled, InProgress)
                | (Scheduled, Canceled)
                | (Assigned, EnRoute)
                | (Assigned, InProgress)
                | (Assigned, Canceled)
                | (EnRoute, OnSite)
                | (EnRoute, Canceled)
                | (OnSite, InProgress)
                | (OnSite, Paused)
                | (OnSite, AwaitingParts)
                | (OnSite, AwaitingApproval)
                | (OnSite, Completed)
                | (OnSite, Canceled)
                | (InProgress, Paused)
                | (InProgress, AwaitingParts)
                | (InProgress, AwaitingApproval)
                | (InProgress, Completed)
                | (InProgress, Canceled)
                | (Paused, InProgress)
                | (Paused, AwaitingParts)
                | (Paused, AwaitingApproval)
                | (Paused, Completed)
                | (Paused, Canceled)
                | (AwaitingParts, InProgress)
                | (AwaitingParts, Canceled)
                | (AwaitingApproval, InProgress)
                | (AwaitingApproval, Canceled)
        )
    }

    /// Privileged reopen transition from terminal states back to execution.
    pub fn can_reopen_to(self, next: Self) -> bool {
        self.is_terminal() && matches!(next, Self::InProgress | Self::Scheduled)
    }
}

/// Computes `quantity * unit_price_cents` with explicit domain bounds and
/// overflow checking. Never clamps negative values silently to zero.
pub fn checked_line_total(quantity: i32, unit_price_cents: i64) -> Result<i64, &'static str> {
    if quantity < 1 {
        return Err("Quantity must be at least 1.");
    }
    if unit_price_cents < 0 {
        return Err("Unit price cannot be negative.");
    }
    i64::from(quantity)
        .checked_mul(unit_price_cents)
        .ok_or("Quote line total exceeds supported monetary range.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_line_total_rejects_negative_and_overflow() {
        assert_eq!(checked_line_total(16, 15_000), Ok(240_000));
        assert!(checked_line_total(0, 15_000).is_err());
        assert!(checked_line_total(-1, 15_000).is_err());
        assert!(checked_line_total(1, -100).is_err());
        assert!(checked_line_total(1_000_000, i64::MAX / 10).is_err());
    }

    #[test]
    fn scheduled_work_order_cannot_jump_directly_to_completed() {
        assert!(!WorkOrderStatus::Scheduled.can_transition_to(WorkOrderStatus::Completed));
        assert!(WorkOrderStatus::InProgress.can_transition_to(WorkOrderStatus::Completed));
        assert!(WorkOrderStatus::Completed.can_reopen_to(WorkOrderStatus::InProgress));
    }
}
