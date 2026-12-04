//! Server-side message catalog for transactional e-mails (SPEC-024).
//! Locales: en-US (fallback), pt-BR, es-ES.

/// Invitation subject.
pub fn invitation_subject(locale: &str, organization: &str) -> String {
    match locale {
        "pt-BR" => format!("Você foi convidado para {organization}"),
        "es-ES" => format!("Te han invitado a {organization}"),
        _ => format!("You've been invited to {organization}"),
    }
}

/// Invitation body.
pub fn invitation_body(locale: &str, organization: &str, role: &str, accept_url: &str) -> String {
    match locale {
        "pt-BR" => format!(
            "Você foi convidado para entrar em {organization} como {role}.\n\nAceite o convite em até 7 dias:\n{accept_url}\n\nSe você não esperava este convite, ignore este e-mail."
        ),
        "es-ES" => format!(
            "Te han invitado a unirte a {organization} como {role}.\n\nAcepta la invitación en un plazo de 7 días:\n{accept_url}\n\nSi no esperabas esta invitación, ignora este correo."
        ),
        _ => format!(
            "You've been invited to join {organization} as {role}.\n\nAccept your invitation within 7 days:\n{accept_url}\n\nIf you weren't expecting this, you can ignore this email."
        ),
    }
}
