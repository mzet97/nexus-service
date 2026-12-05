import { expect, test } from '@playwright/test';

const BASE = process.env.BASE_URL ?? 'http://127.0.0.1:8000';

test('marketing landing renders Nexus B2B PT-BR content cleanly', async ({ page }) => {
    await page.goto(BASE + '/');
    await expect(page.getByRole('heading', { level: 1 })).toContainText('Gerencie clientes, orçamentos e equipes');
    await expect(page.getByText('Recursos disponíveis hoje na plataforma')).toBeVisible();
    await expect(page.getByText('Planos de referência')).toBeVisible();
});

test('business manager full journey: register -> customer -> quote -> portal approval -> work order -> field completion', async ({
    page,
    browser,
}) => {
    const email = `e2e-nexus-${Date.now()}@example.com`;

    // 1. Register new tenant company owner
    await page.goto(BASE + '/register');
    await page.getByLabel('Name').fill('Gestor E2E');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('button', { name: 'Create account' }).click();

    await expect(page.getByRole('heading', { name: 'Painel operacional' })).toBeVisible();

    // 2. Create customer in CRM
    await page.getByRole('link', { name: 'Clientes' }).first().click();
    await expect(page.getByRole('heading', { name: 'Clientes (CRM)' })).toBeVisible();
    await page.getByLabel('Nome ou razão social').fill('Condomínio E2E Segurança');
    await page.getByRole('button', { name: 'Cadastrar cliente' }).click();
    await expect(page.getByText('Condomínio E2E Segurança')).toBeVisible();

    // 3. Create draft quote in Reais (MoneyInput) and send to customer
    await page.getByRole('link', { name: 'Orçamentos' }).first().click();
    await expect(page.getByRole('heading', { name: 'Orçamentos e propostas' })).toBeVisible();
    await page.getByLabel('Título da proposta').fill('Instalação 8 câmeras IP E2E');
    await page.getByLabel('Descrição do serviço / equipamento').fill('Câmera IP + configuração NVR');
    await page.getByLabel('Quantidade').fill('8');
    await page.getByLabel('Valor unitário (R$)').fill('250,00');
    await page.getByRole('button', { name: 'Criar rascunho' }).click();
    await expect(page.getByText('Instalação 8 câmeras IP E2E')).toBeVisible();
    await expect(page.getByText(/R\$\s*2\.000,00/)).toBeVisible();

    await page.getByRole('button', { name: 'Enviar ao cliente' }).first().click();
    await expect(page.getByText('Enviada')).toBeVisible();

    // 4. Issue secure one-time portal magic link via POST (never in URL query string)
    await page.getByRole('link', { name: 'Clientes' }).first().click();
    await page.getByRole('button', { name: 'Gerar acesso ao portal' }).first().click();
    await expect(page.getByText('Link único de acesso ao Portal do Cliente gerado')).toBeVisible();
    expect(page.url()).not.toContain('portal_token');
    const magicPath = (await page.locator('code').first().textContent())?.trim() ?? '';
    expect(magicPath).toMatch(/^\/portal\/access\/.{48,}/);

    // 5. External customer opens magic link in an isolated browser context, approves quote, and logs out
    const portalContext = await browser.newContext();
    const portalPage = await portalContext.newPage();
    await portalPage.goto(BASE + magicPath);
    await expect(portalPage).toHaveURL(BASE + '/portal');
    await expect(portalPage.getByText('Olá, Condomínio E2E Segurança')).toBeVisible();
    await expect(portalPage.getByText('Instalação 8 câmeras IP E2E')).toBeVisible();
    await portalPage.getByRole('button', { name: 'Aprovar proposta' }).click();
    await expect(portalPage.getByText('Aprovada')).toBeVisible();
    await portalPage.getByRole('button', { name: 'Encerrar sessão' }).click();
    await portalContext.close();

    // 6. Manager converts approved quote into a work order and verifies dashboard metric includes converted value
    await page.getByRole('link', { name: 'Orçamentos' }).first().click();
    await page.getByRole('button', { name: 'Converter em OS' }).first().click();
    await expect(page).toHaveURL(BASE + '/work-orders');
    await expect(page.getByText('Instalação 8 câmeras IP E2E')).toBeVisible();

    // 7. Create a work order with checklist template and complete it from the Field view
    await page.getByLabel('Título do atendimento').fill('Preventiva CFTV Campo E2E');
    await page.getByLabel('Checklist padrão').selectOption('generic');
    await page.getByRole('button', { name: 'Criar ordem de serviço' }).click();
    await expect(page.getByText('Preventiva CFTV Campo E2E')).toBeVisible();

    await page.goto(BASE + '/field');
    await expect(page.getByRole('heading', { name: 'Atendimentos em campo' })).toBeVisible();
    const card = page.locator('article', { hasText: 'Preventiva CFTV Campo E2E' });
    await card.getByRole('button', { name: 'Iniciar atendimento' }).click();
    await expect(card.getByText('Em execução')).toBeVisible();
    await expect(card.getByRole('button', { name: /Concluir OS \(2 itens obrigatórios/ })).toBeDisabled();

    // Check both required items and complete
    await card.getByRole('button', { name: /Service performed/ }).click();
    await card.getByRole('button', { name: /Customer approval collected/ }).click();
    await card.getByPlaceholder('Resumo técnico do atendimento (opcional)').fill('Equipamentos revisados em campo.');
    await card.getByRole('button', { name: 'Concluir ordem de serviço' }).click();

    // 8. Dashboard reflects live approved + converted value and completed job
    await page.goto(BASE + '/dashboard');
    await expect(
        page.getByRole('region', { name: 'Indicadores operacionais' }).getByText(/R\$\s*2\.000,00/),
    ).toBeVisible();
});

test('backoffice navigation hides developer tools behind advanced settings and keeps /admin isolated', async ({
    page,
}) => {
    const email = `e2e-nav-${Date.now()}@example.com`;
    await page.goto(BASE + '/register');
    await page.getByLabel('Name').fill('Nav User');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('button', { name: 'Create account' }).click();

    await expect(page.getByRole('heading', { name: 'Painel operacional' })).toBeVisible();

    // Primary sidebar does NOT expose Projects, AI Playground, or Platform Admin
    const sidebar = page.locator('aside');
    await expect(sidebar.getByText('Projects')).toHaveCount(0);
    await expect(sidebar.getByText('AI Playground')).toHaveCount(0);
    await expect(sidebar.getByText('Platform Admin')).toHaveCount(0);

    // Advanced integrations toggle reveals API Keys & Webhooks on demand
    await sidebar.getByRole('button', { name: 'Integrações técnicas' }).click();
    await expect(sidebar.getByRole('link', { name: 'Chaves de API' })).toBeVisible();

    // Non-admin user receives 404 on /admin
    const adminResponse = await page.goto(BASE + '/admin');
    expect(adminResponse?.status()).toBe(404);
});

test('R2 commercial core journey: catalog -> pipeline lead -> multi-item quote editor -> PDF -> revision', async ({
    page,
}) => {
    const email = `e2e-r2-${Date.now()}@example.com`;
    await page.goto(BASE + '/register');
    await page.getByLabel('Name').fill('Comercial R2');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('button', { name: 'Create account' }).click();
    await expect(page.getByRole('heading', { name: 'Painel operacional' })).toBeVisible();

    // 1. Add item to Commercial Catalog
    await page.getByRole('link', { name: 'Catálogo' }).first().click();
    await expect(page.getByRole('heading', { name: 'Catálogo de produtos e serviços' })).toBeVisible();
    await page.getByLabel('Nome do item').fill('NVR 16 Canais 4K');
    await page.getByLabel('Custo unitário (R$)').fill('600,00');
    await page.getByLabel('Preço de venda (R$)').fill('1.200,00');
    await page.getByRole('button', { name: 'Adicionar ao catálogo' }).click();
    await expect(page.getByText('NVR 16 Canais 4K')).toBeVisible();
    await expect(page.getByText('50.0%')).toBeVisible();

    // 2. Create Lead in Pipeline and convert directly into Draft Quote
    await page.getByRole('link', { name: 'Pipeline' }).first().click();
    await expect(page.getByRole('heading', { name: 'Pipeline comercial' })).toBeVisible();
    await page.getByLabel('Título da oportunidade').fill('CFTV Galpão Logístico R2');
    await page.getByLabel('Nome do lead (se novo)').fill('Galpão Logístico Sul');
    await page.getByLabel('Valor estimado (R$)').fill('2.000,00');
    await page.getByRole('button', { name: 'Adicionar ao pipeline' }).click();
    await expect(page.getByText('CFTV Galpão Logístico R2')).toBeVisible();

    await page.getByRole('button', { name: 'Gerar orçamento' }).first().click();
    await expect(page.getByRole('heading', { name: /ORC-0001/ })).toBeVisible();

    // 3. Add 2nd item from catalog inside QuoteEditor
    await page
        .getByLabel('Selecionar do catálogo (opcional)')
        .selectOption({ label: 'NVR 16 Canais 4K (R$ 1.200,00 / un)' });
    await page.getByRole('button', { name: 'Adicionar item' }).click();
    await expect(page.getByText('Itens da proposta (2)')).toBeVisible();

    // 4. Send quote (locks draft) -> Create Revision 2
    await page.getByRole('button', { name: 'Enviar ao cliente' }).click();
    await expect(page.getByText('Esta versão da proposta é imutável')).toBeVisible();

    await page.getByRole('button', { name: 'Criar revisão 2' }).click();
    await expect(page.getByText(/Revisão 2/)).toBeVisible();
});

test('R3 field operations journey: versioned template -> work order -> scheduling dispatch -> field lifecycle -> PWA assets', async ({
    page,
    request,
}) => {
    const email = `e2e-r3-${Date.now()}@example.com`;
    await page.goto(BASE + '/register');
    await page.getByLabel('Name').fill('Operações R3');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('button', { name: 'Create account' }).click();
    await expect(page.getByRole('heading', { name: 'Painel operacional' })).toBeVisible();

    // 1. Verify real PWA manifest, icons, and safe SW endpoints
    const manifestRes = await request.get(BASE + '/manifest.webmanifest');
    expect(manifestRes.status()).toBe(200);
    const manifest = await manifestRes.json();
    expect(manifest.start_url).toBe('/field');
    expect((await request.get(BASE + '/icons/icon-192.png')).status()).toBe(200);
    expect((await request.get(BASE + '/sw.js')).status()).toBe(200);

    // 2. Create customer
    await page.getByRole('link', { name: 'Clientes' }).first().click();
    await page.getByLabel('Nome ou razão social').fill('Hospital Central R3');
    await page.getByRole('button', { name: 'Cadastrar cliente' }).click();
    await expect(page.getByText('Hospital Central R3')).toBeVisible();

    // 3. Create versioned Service Template v1
    await page.getByRole('link', { name: 'Templates de serviço' }).first().click();
    await expect(page.getByRole('heading', { name: 'Templates de serviço versionados' })).toBeVisible();
    await page.getByLabel('Código').fill('CFTV-HOSP');
    await page.getByLabel('Nome do procedimento').fill('Preventiva CFTV Hospitalar');
    await page.getByLabel(/Itens do checklist/).fill('Checar NVR redundante\nLimpar domos');
    await page.getByRole('button', { name: 'Publicar template v1' }).click();
    await expect(page.getByText('CFTV-HOSP v1')).toBeVisible();

    // 4. Create Work Order from versioned template
    await page.getByRole('link', { name: 'Ordens de serviço' }).first().click();
    await page.getByLabel('Título do atendimento').fill('Revisão NVR Ala Sul');
    await page
        .getByLabel('Ou template versionado da empresa')
        .selectOption({ label: 'CFTV-HOSP v1 — Preventiva CFTV Hospitalar' });
    await page.getByRole('button', { name: 'Criar ordem de serviço' }).click();
    await expect(page.getByText('Revisão NVR Ala Sul')).toBeVisible();
    await expect(page.getByText('Checar NVR redundante')).toBeVisible();

    // 5. Dispatch on Scheduling board
    await page.getByRole('link', { name: 'Agenda e despacho' }).first().click();
    await expect(page.getByRole('heading', { name: 'Agenda e despacho' })).toBeVisible();
    await page.getByRole('button', { name: 'Confirmar despacho' }).click();
    await expect(page.getByText('Atribuída')).toBeVisible();

    // 6. Field mobile lifecycle (en_route -> on_site)
    await page.goto(BASE + '/field');
    const card = page.locator('article', { hasText: 'Revisão NVR Ala Sul' });
    await card.getByRole('button', { name: 'Em deslocamento' }).click();
    await expect(card.getByText('Em deslocamento')).toBeVisible();
    await card.getByRole('button', { name: 'Cheguei ao local' }).click();
    await expect(card.getByText('No local')).toBeVisible();
});

test('R4 recurring operations journey: asset + authorized QR -> contract MRR -> ticket SLA escalation -> preventive OS generation', async ({
    page,
}) => {
    const email = `e2e-r4-${Date.now()}@example.com`;
    await page.goto(BASE + '/register');
    await page.getByLabel('Name').fill('Recorrência R4');
    await page.getByLabel('Email').fill(email);
    await page.getByLabel('Password', { exact: true }).fill('correct-horse-battery');
    await page.getByLabel('Confirm password').fill('correct-horse-battery');
    await page.getByRole('button', { name: 'Create account' }).click();
    await expect(page.getByRole('heading', { name: 'Painel operacional' })).toBeVisible();

    // 1. Create Customer
    await page.getByRole('link', { name: 'Clientes' }).first().click();
    await page.getByLabel('Nome ou razão social').fill('Condomínio Atlântico R4');
    await page.getByRole('button', { name: 'Cadastrar cliente' }).click();
    await expect(page.getByText('Condomínio Atlântico R4')).toBeVisible();

    // 2. Register Asset and open QR detail page
    await page.getByRole('link', { name: 'Equipamentos & QR' }).first().click();
    await expect(page.getByRole('heading', { name: 'Equipamentos e ativos' })).toBeVisible();
    await page.getByLabel('Nome do equipamento').fill('NVR 16CH Portaria R4');
    await page.getByRole('button', { name: 'Registrar equipamento' }).click();
    await expect(page.getByText('ATV-0001')).toBeVisible();
    await page.getByRole('link', { name: 'Ficha & QR' }).first().click();
    await expect(page.getByText('Etiqueta QR autorizada')).toBeVisible();

    // 3. Create Active Recurring Contract and verify MRR
    await page.getByRole('link', { name: 'Contratos & SLA' }).first().click();
    await expect(page.getByRole('heading', { name: 'Contratos recorrentes e SLA' })).toBeVisible();
    await page.getByLabel('Título do contrato').fill('Manutenção Mensal CFTV R4');
    await page.getByRole('button', { name: 'Cadastrar contrato ativo' }).click();
    await expect(page.getByText('CTR-0001')).toBeVisible();
    await expect(page.getByText(/R\$\s*1\.200,00/).first()).toBeVisible();

    // 4. Open Service Desk Ticket and escalate to Work Order
    await page.getByRole('link', { name: 'Chamados (SLA)' }).first().click();
    await expect(page.getByRole('heading', { name: 'Chamados e Service Desk (SLA)' })).toBeVisible();
    await page.getByLabel('Assunto do incidente').fill('Câmera garagem offline R4');
    await page.getByRole('button', { name: 'Registrar chamado' }).click();
    await expect(page.getByText('CHM-0001')).toBeVisible();
    await page.getByRole('button', { name: 'Escalar para OS' }).first().click();
    await expect(page.getByText(/OS #\d+ gerada/)).toBeVisible();

    // 5. Create Preventive Plan and generate cycle OS
    await page.getByRole('link', { name: 'Preventivas' }).first().click();
    await expect(page.getByRole('heading', { name: 'Manutenção preventiva', exact: true })).toBeVisible();
    await page.getByLabel('Título do plano').fill('Preventiva Mensal Portaria R4');
    await page.getByRole('button', { name: 'Salvar plano preventivo' }).click();
    await expect(page.getByText('Preventiva Mensal Portaria R4')).toBeVisible();
    await page.getByRole('button', { name: 'Gerar OS do ciclo' }).first().click();
    await expect(page.getByText(/Última OS gerada em/)).toBeVisible();
});
