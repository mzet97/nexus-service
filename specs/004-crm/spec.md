# SPEC-004 — CRM Profissional (R2)

Status: `VERIFIED` (R2).

## Requisitos
- **FR-004-01:** Cadastro completo PF/PJ (`name`, `legal_name`, `kind`, `document`, `email`, `phone`, `tags`, `notes`, `status` `active`/`archived`, `archived_at`).
- **FR-004-02:** Validação de dígitos verificadores para CPF (11 dígitos) e CNPJ (14 dígitos) quando informados; rejeitar com `422` documentos malformados.
- **FR-004-03:** Edição, arquivamento (`POST /customers/{customer}/archive`) e restauração preservando histórico comercial/operacional (nunca deletar fisicamente clientes com propostas/OS).
- **FR-004-04:** Busca textual (`q`), filtro por status (`active` / `archived` / `all`), ordenação determinística e paginação no servidor (`page`, `per_page`).
- **FR-004-05:** Página de detalhes do cliente (`/customers/{customer}`) com abas: Resumo, Contatos, Locais, Orçamentos, Ordens de Serviço e Notas/Histórico.
- **FR-004-06:** Exportação CSV autorizada (`GET /customers/export`) com proteção contra CSV Formula Injection (`=`, `+`, `-`, `@`, `\t`, `\r`).
- **SEC-004-01:** Todo recurso é filtrado por `organization_id`; acesso cross-tenant retorna `404`.

## Critérios de Aceitação
- **AC-CRM-001:** Given um CPF/CNPJ com dígito verificador inválido, When criar ou atualizar cliente, Then retorna `422`.
- **AC-CRM-002:** Given um cliente com orçamento existente, When arquivar o cliente, Then status muda para `archived` preservando orçamento e OS; exclusão física continua bloqueada (`422`).
- **AC-CRM-003:** Given um cliente com nome `=CMD|'/C calc'!A0`, When exportar CSV, Then o campo é sanitizado com prefixo `'` impedindo execução em planilhas.
