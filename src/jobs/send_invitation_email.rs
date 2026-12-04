use laravel::queue::{Queueable, job};

use crate::mail::member_invited::MemberInvited;

/// Delivers an organization invitation by e-mail (SPEC-011/012).
/// Carries the plain token transiently in the queue payload; at rest in
/// the database the invitation stores only the token's SHA-256 hash.
/// Retries with backoff; permanently failed jobs land in failed_jobs
/// for admin inspection.
#[derive(Queueable)]
pub struct SendInvitationEmail {
    /// E-mail address.
    pub email: String,
    /// Organization name.
    pub organization_name: String,
    /// Role within the organization (owner/admin/billing/member/viewer).
    pub role: String,
    /// Accept url.
    pub accept_url: String,
    /// Locale.
    pub locale: String,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()], timeout = 30.seconds())]
impl SendInvitationEmail {
    /// Handle.
    pub async fn handle(self) -> laravel::Result<()> {
        laravel::mail::to(&self.email)
            .send(MemberInvited {
                organization_name: self.organization_name,
                accept_url: self.accept_url,
                role: self.role,
                locale: self.locale,
            })
            .await?;

        Ok(())
    }
}
