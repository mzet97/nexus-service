use laravel::auth::Authenticated;
use laravel::http::Streamed;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::{audit, metering};
use crate::models::{AiConversation, AiMessage, AiProviderConfig, User};
use crate::support::ai;
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// Chat request.
pub struct ChatRequest {
    #[validate(required, max_length(8000))]
    /// Message.
    pub message: String,
    /// Conversation id.
    pub conversation_id: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
/// Ai config request.
pub struct AiConfigRequest {
    #[validate(required)]
    /// Provider.
    pub provider: String,
    /// Model.
    pub model: Option<String>,
    /// Api key.
    pub api_key: Option<String>,
}

/// Show config.
pub async fn show_config(user: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    let config = AiProviderConfig::first_where(AiProviderConfig::organization_id.eq(tenant.organization.id)).await?;

    Ok(Json(match config {
        Some(config) => json!({
            "provider": config.provider,
            "model": config.model,
            "key_configured": config.api_key_encrypted.is_some(),
        }),
        None => json!({ "provider": "fake", "model": null, "key_configured": false }),
    }))
}

/// Update config.
pub async fn update_config(
    user: Authenticated<User>,
    Valid(input): Valid<AiConfigRequest>,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::initial_for_user(&user).await?;
    if !tenant.can("api.manage") {
        laravel::abort!(403, "Your role cannot configure AI providers.");
    }
    if !matches!(input.provider.as_str(), "fake" | "openai-compatible") {
        laravel::abort!(422, "Unknown AI provider.");
    }

    // BYOK keys are encrypted with APP_KEY before they touch the disk.
    let encrypted = match &input.api_key {
        Some(key) if !key.is_empty() => Some(laravel::crypt::encrypt_string(key)?),
        _ => None,
    };

    let existing = AiProviderConfig::first_where(AiProviderConfig::organization_id.eq(tenant.organization.id)).await?;

    let config = match existing {
        Some(mut config) => {
            laravel::model::update!(config {
                provider: &input.provider,
                model: input.model.clone(),
                api_key_encrypted: encrypted.clone(),
            })
            .await?;
            config
        }
        None => {
            create!(AiProviderConfig {
                organization: &tenant.organization,
                provider: &input.provider,
                model: input.model.clone(),
                api_key_encrypted: encrypted.clone(),
            })
            .await?
        }
    };

    audit::record(
        Some(user.id),
        Some(tenant.organization.id),
        "ai.config_updated",
        "ai_provider_config",
        Some(config.id),
    )
    .await?;

    Ok(Json(json!({
        "provider": config.provider,
        "model": config.model,
        "key_configured": config.api_key_encrypted.is_some(),
    })))
}

struct ChatOutcome {
    text: String,
    tokens: i64,
    provider: String,
    conversation_id: i64,
}

async fn run_chat(
    user: &User,
    message: &str,
    conversation_id: Option<i64>,
    idempotency_key: &str,
) -> laravel::Result<ChatOutcome> {
    let tenant = TenantContext::initial_for_user(user).await?;

    let app_env = laravel::config().app.env.to_string();
    let provider = match ai::provider_for_organization(tenant.organization.id, &app_env).await {
        Ok(provider) => provider,
        Err(reason) => laravel::abort!(503, "{}", reason),
    };

    // Meter before calling the provider: quota rejection costs nothing.
    let estimate = ((message.len() as i64) / 4).max(1) + 16;
    metering::consume(tenant.organization.id, "ai.tokens.monthly", estimate, idempotency_key).await?;

    // Conversation: reuse the caller's own conversation or start one.
    let conversation = match conversation_id {
        Some(id) => {
            let found = AiConversation::find(id).await?;
            match found {
                Some(conversation)
                    if conversation.organization_id == tenant.organization.id && conversation.user_id == user.id =>
                {
                    conversation
                }
                _ => laravel::abort!(404),
            }
        }
        None => {
            create!(AiConversation {
                organization: &tenant.organization,
                user: user,
                title: message.chars().take(60).collect::<String>(),
            })
            .await?
        }
    };

    let history_rows = AiMessage::query()
        .filter(AiMessage::ai_conversation_id.eq(conversation.id))
        .order_by(AiMessage::id.desc())
        .limit(10)
        .get()
        .await?;
    let mut history: Vec<(String, String)> = history_rows
        .into_iter()
        .rev()
        .map(|row| (row.role, row.content))
        .collect();
    history.push(("user".to_string(), message.to_string()));

    create!(AiMessage {
        ai_conversation: &conversation,
        role: "user",
        content: message,
        tokens: estimate,
    })
    .await?;

    let completion = provider.complete_messages(&history).await?;

    create!(AiMessage {
        ai_conversation: &conversation,
        role: "assistant",
        content: &completion.text,
        tokens: completion.tokens,
    })
    .await?;

    Ok(ChatOutcome {
        text: completion.text,
        tokens: completion.tokens,
        provider: provider.name().to_string(),
        conversation_id: conversation.id,
    })
}

/// Api chat.
pub async fn api_chat(
    user: Authenticated<User>,
    form: laravel::validation::ValidRequest<ChatRequest>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (input, request) = form.into_parts();
    let idempotency_key = request
        .header("idempotency-key")
        .map(str::to_string)
        .unwrap_or_else(|| laravel::str::random(32));

    let outcome = run_chat(&user, &input.message, input.conversation_id, &idempotency_key).await?;

    Ok(Json(json!({
        "reply": outcome.text,
        "tokens_used": outcome.tokens,
        "provider": outcome.provider,
        "conversation_id": outcome.conversation_id,
    })))
}

/// Streams the reply word-by-word (SSE-style plain stream). The provider
/// call itself completes first; upstream token streaming depends on the
/// provider and is tracked in SPEC-023.
pub async fn api_chat_stream(user: Authenticated<User>, Valid(input): Valid<ChatRequest>) -> laravel::Result<Streamed> {
    let outcome = run_chat(&user, &input.message, input.conversation_id, &laravel::str::random(32)).await?;

    let words: Vec<String> = outcome.text.split_whitespace().map(|word| format!("{word} ")).collect();

    Ok(Streamed::channel(async move |sender| {
        for word in words {
            sender.send(word).await?;
        }

        Ok(())
    }))
}

/// Playground.
pub async fn playground(user: Authenticated<User>) -> laravel::Result<Page> {
    let _ = &user;
    Ok(inertia::render(
        "Ai/Playground",
        props! { "reply" => Option::<String>::None, "provider" => Option::<String>::None },
    ))
}

/// Playground chat.
pub async fn playground_chat(user: Authenticated<User>, Valid(input): Valid<ChatRequest>) -> laravel::Result<Page> {
    let outcome = run_chat(&user, &input.message, input.conversation_id, &laravel::str::random(32)).await?;

    Ok(inertia::render(
        "Ai/Playground",
        props! {
            "reply" => outcome.text,
            "provider" => outcome.provider,
        },
    ))
}
