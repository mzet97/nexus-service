use laravel::mail::{Mailable, Message};

/// Invitation e-mail (SPEC-011 first consumer). The plain token appears
/// only here and in the one-time API response — at rest it is hashed.
pub struct MemberInvited {
    /// Organization name.
    pub organization_name: String,
    /// Accept url.
    pub accept_url: String,
    /// Role within the organization (owner/admin/billing/member/viewer).
    pub role: String,
    /// Locale.
    pub locale: String,
}

impl Mailable for MemberInvited {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new()
            .subject(crate::support::i18n::invitation_subject(
                &self.locale,
                &self.organization_name,
            ))
            .text(crate::support::i18n::invitation_body(
                &self.locale,
                &self.organization_name,
                &self.role,
                &self.accept_url,
            )))
    }
}
