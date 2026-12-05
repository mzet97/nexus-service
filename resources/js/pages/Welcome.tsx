import { Link } from '@inertiajs/react';
import {
    ArrowRight,
    CheckCircle2,
    ClipboardCheck,
    FileSpreadsheet,
    Lock,
    ShieldCheck,
    Smartphone,
    Users,
} from 'lucide-react';

/**
 * Surface A — Commercial B2B Marketing Website (SPEC-000, SPEC-034, Principle XV).
 * Portuguese-BR primary commercial language; zero developer starter-kit jargon,
 * zero fabricated metrics/testimonials, and strict honesty separating verified
 * active capabilities from planned roadmap modules.
 */

const VERIFIED_CAPABILITIES = [
    {
        icon: Users,
        title: 'CRM de clientes, contatos e locais',
        description:
            'Cadastre clientes PF e PJ, contatos responsáveis e múltiplos locais de atendimento com isolamento total por empresa.',
    },
    {
        icon: FileSpreadsheet,
        title: 'Pipeline Kanban, catálogo e orçamentos em PDF',
        description:
            'Gerencie oportunidades, catálogo de produtos e serviços, propostas multi-item com revisões imutáveis e geração real de PDF.',
    },
    {
        icon: ClipboardCheck,
        title: 'Agenda de despacho e OS com checklists versionados',
        description:
            'Agende técnicos com detecção transacional de conflitos, templates versionados e evidências privadas protegidas por empresa.',
    },
    {
        icon: Smartphone,
        title: 'PWA instalável para técnicos em campo',
        description:
            'Interface clara e legível sob o sol com deslocamento, chegada, checklist obrigatório e anexo de fotos direto do celular.',
    },
    {
        icon: ShieldCheck,
        title: 'Portal autenticado do cliente',
        description:
            'Envie um link único de curta duração para seu cliente aprovar propostas e acompanhar o andamento das ordens de serviço com segurança.',
    },
    {
        icon: Lock,
        title: 'Permissões por função e auditoria',
        description:
            'Separe acessos entre gestores, comercial, despacho, financeiro e técnicos de campo com registro completo de auditoria.',
    },
];

const PLANS = [
    {
        name: 'Starter',
        price: 'R$ 79/mês',
        badge: 'Disponível para piloto',
        highlight: true,
        features: [
            'Até 3 usuários',
            'CRM (clientes, contatos e locais)',
            'Orçamentos e conversão em OS',
            'Ordens de serviço com checklist e relatório imprimível',
            'Visão de campo para técnicos e portal autenticado do cliente',
        ],
    },
    {
        name: 'Professional',
        price: 'R$ 199/mês',
        badge: 'Disponível (R2–R4)',
        highlight: false,
        features: [
            'Até 15 usuários · Tudo do Starter',
            'Pipeline Kanban, catálogo e orçamentos multi-item em PDF',
            'Agenda de despacho com conflitos, templates versionados e PWA',
            'Contratos com SLA, chamados, preventivas e equipamentos com QR',
            'Estoque operacional e cobranças Pix/Boleto (R5)',
        ],
    },
    {
        name: 'Business',
        price: 'R$ 399/mês',
        badge: 'Roadmap (R6)',
        highlight: false,
        features: [
            'Até 30 usuários · Tudo do Professional',
            'Automações empresariais avançadas',
            'Modo offline com sincronização para campo',
            'Assistente operacional com controle de permissões',
            'Integrações avançadas e API dedicada',
        ],
    },
];

const FAQS = [
    {
        q: 'Para quais empresas o Nexus Service foi desenhado?',
        a: 'Para empresas de segurança eletrônica, CFTV, controle de acesso, redes, suporte de TI e manutenção técnica que querem sair de planilhas e grupos de WhatsApp.',
    },
    {
        q: 'Os técnicos conseguem ver orçamentos ou ordens de outros colegas?',
        a: 'Não. O papel de técnico restringe a visão de campo exclusivamente às ordens atribuídas ao próprio profissional, sem acesso ao financeiro ou cadastro geral.',
    },
    {
        q: 'Como funciona o portal do cliente?',
        a: 'Sua equipe gera um link de acesso único com validade curta (15 minutos). Ao abrir, o cliente inicia uma sessão protegida para aprovar propostas e acompanhar serviços.',
    },
    {
        q: 'Os planos exibidos já fazem cobrança automática?',
        a: 'Não durante a fase piloto. Os valores de referência são configuráveis e nenhuma cobrança real é ativada sem contratação expressa.',
    },
];

export default function Welcome() {
    return (
        <div className="min-h-screen bg-[#0B0B1A] font-sans text-slate-100 antialiased">
            <header className="border-b border-[#26264A] bg-[#0B0B1A]/90 backdrop-blur">
                <div className="mx-auto flex max-w-6xl items-center justify-between px-6 py-4">
                    <Link href="/" className="flex items-center gap-2.5 font-semibold tracking-tight text-white">
                        <span className="flex h-8 w-8 items-center justify-center rounded-lg bg-gradient-to-br from-violet-500 to-fuchsia-600 text-sm font-bold text-white">
                            N
                        </span>
                        <span>Nexus Service</span>
                    </Link>

                    <nav
                        aria-label="Navegação principal"
                        className="hidden items-center gap-6 text-sm text-slate-300 md:flex"
                    >
                        <a href="#recursos" className="hover:text-white">
                            Recursos
                        </a>
                        <a href="#fluxo" className="hover:text-white">
                            Como funciona
                        </a>
                        <a href="#planos" className="hover:text-white">
                            Planos
                        </a>
                        <a href="#faq" className="hover:text-white">
                            Dúvidas
                        </a>
                    </nav>

                    <div className="flex items-center gap-3">
                        <Link href="/login" className="text-sm font-medium text-slate-300 hover:text-white">
                            Entrar
                        </Link>
                        <Link
                            href="/register"
                            className="inline-flex items-center gap-1.5 rounded-lg bg-violet-600 px-4 py-2 text-sm font-semibold text-white hover:bg-violet-500"
                        >
                            Criar conta
                            <ArrowRight className="h-4 w-4" />
                        </Link>
                    </div>
                </div>
            </header>

            <main>
                <section className="mx-auto max-w-6xl px-6 py-16 lg:py-24">
                    <div className="max-w-3xl">
                        <span className="inline-flex items-center gap-2 rounded-full border border-violet-500/40 bg-violet-500/10 px-3 py-1 text-xs font-medium text-violet-300">
                            Gestão de serviços de campo para empresas de CFTV, segurança eletrônica e TI
                        </span>
                        <h1 className="mt-6 text-4xl font-bold tracking-tight text-white sm:text-5xl">
                            Gerencie clientes, orçamentos e equipes em campo sem perder informações no WhatsApp.
                        </h1>
                        <p className="mt-5 text-lg text-slate-300">
                            O Nexus Service conecta o comercial, o despacho e o técnico em campo em um fluxo único: do
                            cadastro do cliente à aprovação no portal e execução da ordem de serviço com checklist
                            obrigatório.
                        </p>
                        <div className="mt-8 flex flex-wrap gap-3">
                            <Link
                                href="/register"
                                className="inline-flex items-center gap-2 rounded-xl bg-violet-600 px-6 py-3 text-sm font-semibold text-white shadow-sm hover:bg-violet-500"
                            >
                                Começar agora
                                <ArrowRight className="h-4 w-4" />
                            </Link>
                            <Link
                                href="/login"
                                className="inline-flex items-center gap-2 rounded-xl border border-[#26264A] bg-[#121226] px-6 py-3 text-sm font-semibold text-slate-200 hover:bg-[#1A1A35]"
                            >
                                Acessar minha empresa
                            </Link>
                        </div>
                    </div>
                </section>

                <section id="fluxo" className="border-y border-[#26264A] bg-[#0F0F22] py-14">
                    <div className="mx-auto max-w-6xl px-6">
                        <h2 className="text-xl font-semibold text-white">
                            Um fluxo operacional completo, passo a passo
                        </h2>
                        <div className="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                            {[
                                [
                                    '1. Cadastre o cliente',
                                    'Dados PF/PJ, contatos e locais de atendimento organizados por empresa.',
                                ],
                                [
                                    '2. Envie o orçamento',
                                    'Valores calculados em reais no servidor e aprovação registrada pelo portal do cliente.',
                                ],
                                [
                                    '3. Converta em OS',
                                    'Proposta aprovada vira ordem de serviço uma única vez, com checklist pronto por serviço.',
                                ],
                                [
                                    '4. Execute em campo',
                                    'Técnico visualiza apenas suas OS no celular, marca o checklist e conclui com relatório.',
                                ],
                            ].map(([title, desc]) => (
                                <div key={title} className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                                    <p className="text-sm font-semibold text-violet-300">{title}</p>
                                    <p className="mt-2 text-sm text-slate-300">{desc}</p>
                                </div>
                            ))}
                        </div>
                    </div>
                </section>

                <section id="recursos" className="mx-auto max-w-6xl px-6 py-16">
                    <div className="max-w-2xl">
                        <h2 className="text-2xl font-bold tracking-tight text-white">
                            Recursos disponíveis hoje na plataforma
                        </h2>
                        <p className="mt-2 text-sm text-slate-400">
                            Cada recurso listado abaixo está implementado, testado e operacional na versão atual.
                        </p>
                    </div>
                    <div className="mt-10 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
                        {VERIFIED_CAPABILITIES.map((cap) => {
                            const Icon = cap.icon;
                            return (
                                <div key={cap.title} className="rounded-xl border border-[#26264A] bg-[#121226] p-6">
                                    <span className="inline-flex h-10 w-10 items-center justify-center rounded-lg bg-violet-600/15 text-violet-400">
                                        <Icon className="h-5 w-5" />
                                    </span>
                                    <h3 className="mt-4 text-base font-semibold text-white">{cap.title}</h3>
                                    <p className="mt-2 text-sm text-slate-400">{cap.description}</p>
                                </div>
                            );
                        })}
                    </div>
                </section>

                <section id="planos" className="border-t border-[#26264A] bg-[#0F0F22] py-16">
                    <div className="mx-auto max-w-6xl px-6">
                        <div className="max-w-2xl">
                            <h2 className="text-2xl font-bold tracking-tight text-white">Planos de referência</h2>
                            <p className="mt-2 text-sm text-slate-400">
                                Transparência total: indicamos explicitamente o que está pronto hoje e o que entra nas
                                próximas entregas do roadmap.
                            </p>
                        </div>
                        <div className="mt-10 grid gap-6 lg:grid-cols-3">
                            {PLANS.map((plan) => (
                                <div
                                    key={plan.name}
                                    className={`flex flex-col rounded-2xl border p-6 ${
                                        plan.highlight
                                            ? 'border-violet-500 bg-[#14142E] shadow-lg shadow-violet-950/40'
                                            : 'border-[#26264A] bg-[#121226]'
                                    }`}
                                >
                                    <div className="flex items-center justify-between gap-2">
                                        <h3 className="text-lg font-semibold text-white">{plan.name}</h3>
                                        <span
                                            className={`rounded-full px-2.5 py-0.5 text-[11px] font-medium ${
                                                plan.highlight
                                                    ? 'bg-emerald-500/15 text-emerald-300'
                                                    : 'bg-slate-800 text-slate-300'
                                            }`}
                                        >
                                            {plan.badge}
                                        </span>
                                    </div>
                                    <p className="mt-3 font-mono text-2xl font-bold text-white">{plan.price}</p>
                                    <ul className="mt-5 flex-1 space-y-2.5 text-sm text-slate-300">
                                        {plan.features.map((feat) => (
                                            <li key={feat} className="flex items-start gap-2">
                                                <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-violet-400" />
                                                <span>{feat}</span>
                                            </li>
                                        ))}
                                    </ul>
                                    <Link
                                        href="/register"
                                        className={`mt-6 block rounded-xl px-4 py-2.5 text-center text-sm font-semibold ${
                                            plan.highlight
                                                ? 'bg-violet-600 text-white hover:bg-violet-500'
                                                : 'border border-[#26264A] text-slate-200 hover:bg-[#1A1A35]'
                                        }`}
                                    >
                                        {plan.highlight ? 'Criar conta piloto' : 'Acompanhar disponibilidade'}
                                    </Link>
                                </div>
                            ))}
                        </div>
                    </div>
                </section>

                <section id="faq" className="mx-auto max-w-4xl px-6 py-16">
                    <h2 className="text-2xl font-bold tracking-tight text-white">Perguntas frequentes</h2>
                    <dl className="mt-8 space-y-4">
                        {FAQS.map((item) => (
                            <div key={item.q} className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                                <dt className="text-sm font-semibold text-white">{item.q}</dt>
                                <dd className="mt-2 text-sm text-slate-400">{item.a}</dd>
                            </div>
                        ))}
                    </dl>
                </section>
            </main>

            <footer className="border-t border-[#26264A] py-8 text-center text-xs text-slate-500">
                Nexus Service · Gestão de serviços de campo, CRM e operações empresariais.
            </footer>
        </div>
    );
}
