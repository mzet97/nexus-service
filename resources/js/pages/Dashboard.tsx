import { Link } from '@inertiajs/react';
import {
    ArrowRight,
    CheckCircle2,
    Circle,
    ClipboardList,
    Clock,
    FileCheck2,
    FileSpreadsheet,
    Users,
    Wrench,
} from 'lucide-react';

import { EmptyState } from '../components/nexus/EmptyState';
import { formatMoney } from '../components/nexus/MoneyInput';
import { PageHeader } from '../components/nexus/PageHeader';
import { StatCard } from '../components/nexus/StatCard';
import { StatusBadge } from '../components/nexus/StatusBadge';
import BackofficeLayout from '../layouts/BackofficeLayout';

interface RecentOrder {
    id: number;
    title: string;
    status: string;
    scheduled_for?: string | null;
}

interface RecentQuote {
    id: number;
    title: string;
    status: string;
    currency?: string;
    total_cents: number;
}

interface Metrics {
    customers: number;
    pending_quotes: number;
    open_work_orders: number;
    in_progress_work_orders: number;
    completed_work_orders: number;
    approved_quotes_cents: number;
}

interface Onboarding {
    has_team: boolean;
    has_customer: boolean;
    has_quote: boolean;
    has_work_order: boolean;
    has_completed_order: boolean;
}

interface Props {
    name: string;
    organization?: { id: number; name: string };
    metrics?: Metrics;
    onboarding?: Onboarding;
    recent_orders?: RecentOrder[];
    recent_quotes?: RecentQuote[];
}

const ONBOARDING_STEPS: { key: keyof Onboarding; label: string; href: string }[] = [
    { key: 'has_customer', label: 'Cadastrar seu primeiro cliente', href: '/customers' },
    { key: 'has_quote', label: 'Criar e enviar primeiro orçamento', href: '/quotes' },
    { key: 'has_work_order', label: 'Abrir ou converter primeira ordem de serviço', href: '/work-orders' },
    { key: 'has_team', label: 'Convidar equipe ou técnico de campo', href: '/organizations' },
    { key: 'has_completed_order', label: 'Concluir atendimento com checklist verificado', href: '/field' },
];

export default function Dashboard({
    name,
    organization,
    metrics,
    onboarding,
    recent_orders = [],
    recent_quotes = [],
}: Props) {
    const completedSteps = onboarding ? ONBOARDING_STEPS.filter((step) => onboarding[step.key]).length : 0;
    const showOnboarding = onboarding && completedSteps < ONBOARDING_STEPS.length;

    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-6xl px-6 py-8">
                <PageHeader
                    title="Painel operacional"
                    subtitle={`${organization ? `${organization.name} · ` : ''}Bem-vindo de volta, ${name}. Indicadores calculados em tempo real a partir dos registros da sua empresa.`}
                    actions={
                        <>
                            <Link
                                href="/quotes"
                                className="rounded-lg border border-[#26264A] bg-[#121226] px-3.5 py-2 text-sm font-medium text-slate-200 hover:bg-[#1A1A35]"
                            >
                                Novo orçamento
                            </Link>
                            <Link
                                href="/work-orders"
                                className="rounded-lg bg-violet-600 px-3.5 py-2 text-sm font-medium text-white shadow-sm hover:bg-violet-500"
                            >
                                Nova ordem de serviço
                            </Link>
                        </>
                    }
                />

                {metrics && (
                    <section
                        aria-label="Indicadores operacionais"
                        className="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-6"
                    >
                        <StatCard
                            label="Clientes ativos"
                            value={String(metrics.customers)}
                            icon={<Users className="h-4 w-4" />}
                        />
                        <StatCard
                            label="Propostas em análise"
                            value={String(metrics.pending_quotes)}
                            hint="Enviadas ou visualizadas"
                            icon={<Clock className="h-4 w-4" />}
                        />
                        <StatCard
                            label="Valor aprovado"
                            value={formatMoney(metrics.approved_quotes_cents)}
                            hint="Aprovadas + convertidas"
                            icon={<FileCheck2 className="h-4 w-4" />}
                        />
                        <StatCard
                            label="OS em aberto"
                            value={String(metrics.open_work_orders)}
                            icon={<ClipboardList className="h-4 w-4" />}
                        />
                        <StatCard
                            label="OS em execução"
                            value={String(metrics.in_progress_work_orders)}
                            icon={<Wrench className="h-4 w-4" />}
                        />
                        <StatCard
                            label="OS concluídas"
                            value={String(metrics.completed_work_orders)}
                            icon={<CheckCircle2 className="h-4 w-4" />}
                        />
                    </section>
                )}

                {showOnboarding && (
                    <section
                        aria-label="Primeiros passos da empresa"
                        className="mt-6 rounded-xl border border-violet-500/30 bg-[#121226] p-5"
                    >
                        <div className="flex flex-wrap items-center justify-between gap-2">
                            <div>
                                <h2 className="text-sm font-semibold text-white">Configuração inicial da operação</h2>
                                <p className="text-xs text-slate-400">
                                    {completedSteps} de {ONBOARDING_STEPS.length} etapas concluídas na sua organização.
                                </p>
                            </div>
                        </div>
                        <div className="mt-4 grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
                            {ONBOARDING_STEPS.map((step) => {
                                const done = onboarding[step.key];
                                return (
                                    <Link
                                        key={step.key}
                                        href={step.href}
                                        className={`flex items-center gap-2.5 rounded-lg border px-3 py-2.5 text-xs transition-colors ${
                                            done
                                                ? 'border-emerald-500/30 bg-emerald-500/5 text-emerald-300'
                                                : 'border-[#26264A] bg-[#0B0B1A] text-slate-200 hover:border-violet-500/50'
                                        }`}
                                    >
                                        {done ? (
                                            <CheckCircle2 className="h-4 w-4 shrink-0 text-emerald-400" />
                                        ) : (
                                            <Circle className="h-4 w-4 shrink-0 text-slate-500" />
                                        )}
                                        <span>{step.label}</span>
                                    </Link>
                                );
                            })}
                        </div>
                    </section>
                )}

                <section className="mt-8 grid gap-6 lg:grid-cols-2">
                    <div className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <div className="flex items-center justify-between">
                            <h2 className="flex items-center gap-2 text-base font-semibold text-white">
                                <ClipboardList className="h-4 w-4 text-violet-400" />
                                Ordens de serviço recentes
                            </h2>
                            <Link
                                href="/work-orders"
                                className="inline-flex items-center gap-1 text-xs font-medium text-violet-400 hover:text-violet-300"
                            >
                                Ver todas
                                <ArrowRight className="h-3.5 w-3.5" />
                            </Link>
                        </div>
                        <div className="mt-4">
                            {recent_orders.length === 0 ? (
                                <EmptyState
                                    title="Nenhuma ordem de serviço aberta"
                                    description="Converta uma proposta aprovada ou abra uma OS diretamente."
                                    action={
                                        <Link
                                            href="/work-orders"
                                            className="rounded-lg bg-violet-600 px-3 py-1.5 text-xs font-medium text-white"
                                        >
                                            Abrir ordem de serviço
                                        </Link>
                                    }
                                />
                            ) : (
                                <ul className="divide-y divide-[#26264A]">
                                    {recent_orders.map((order) => (
                                        <li key={order.id} className="flex items-center justify-between gap-3 py-3">
                                            <div className="min-w-0">
                                                <p className="truncate text-sm font-medium text-slate-100">
                                                    {order.title}
                                                </p>
                                                {order.scheduled_for && (
                                                    <p className="text-xs text-slate-400">
                                                        Prevista: {order.scheduled_for}
                                                    </p>
                                                )}
                                            </div>
                                            <StatusBadge status={order.status} />
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </div>
                    </div>

                    <div className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <div className="flex items-center justify-between">
                            <h2 className="flex items-center gap-2 text-base font-semibold text-white">
                                <FileSpreadsheet className="h-4 w-4 text-violet-400" />
                                Orçamentos recentes
                            </h2>
                            <Link
                                href="/quotes"
                                className="inline-flex items-center gap-1 text-xs font-medium text-violet-400 hover:text-violet-300"
                            >
                                Ver todos
                                <ArrowRight className="h-3.5 w-3.5" />
                            </Link>
                        </div>
                        <div className="mt-4">
                            {recent_quotes.length === 0 ? (
                                <EmptyState
                                    title="Nenhum orçamento cadastrado"
                                    description="Cadastre um cliente e envie sua primeira proposta comercial."
                                    action={
                                        <Link
                                            href="/quotes"
                                            className="rounded-lg bg-violet-600 px-3 py-1.5 text-xs font-medium text-white"
                                        >
                                            Criar orçamento
                                        </Link>
                                    }
                                />
                            ) : (
                                <ul className="divide-y divide-[#26264A]">
                                    {recent_quotes.map((quote) => (
                                        <li key={quote.id} className="flex items-center justify-between gap-3 py-3">
                                            <div className="min-w-0">
                                                <p className="truncate text-sm font-medium text-slate-100">
                                                    {quote.title}
                                                </p>
                                                <p className="font-mono text-xs text-slate-400 tabular-nums">
                                                    {formatMoney(quote.total_cents, quote.currency ?? 'BRL')}
                                                </p>
                                            </div>
                                            <StatusBadge status={quote.status} />
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </div>
                    </div>
                </section>
            </div>
        </BackofficeLayout>
    );
}
