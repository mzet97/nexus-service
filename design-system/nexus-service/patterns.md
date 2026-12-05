# Padrões de Interação (`patterns.md`)

- **Fluxo de Portal Seguro (`FIND-001`):** emissão via `POST /customers/{id}/portal-token`; link único exibido em banner destacado com botão "Copiar link" e aviso de expiração de 15 min / uso único; nunca presente na URL do navegador.
- **Checklist Idempotente (`FIND-006`):** cada clique envia `completed` explícito (`true`/`false`), `expected_version` e `operation_id` único para impedir reversão em retries.
- **Onboarding Empresarial:** no Dashboard, guia de 5 passos reais de negócio (equipe, cliente, orçamento, OS, primeira conclusão) que desaparece quando concluído — substituindo o checklist técnico do SaaS Kit.
- **Separação Configurações Avançadas:** `API Keys` e `Webhooks` saem do menu primário e ficam agrupados em `Configurações` apenas para papéis autorizados.
