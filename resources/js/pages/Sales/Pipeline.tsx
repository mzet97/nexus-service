import { Form, Link } from '@inertiajs/react';
import { ArrowRight, FileSpreadsheet, Plus, TrendingUp, UserCheck } from 'lucide-react';

import { formatMoney, MoneyInput } from '../../components/nexus/MoneyInput';
import { PageHeader } from '../../components/nexus/PageHeader';
import { StatCard } from '../../components/nexus/StatCard';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface Opportunity {
    id: number;
    customer_id: number | null;
    title: string;
    lead_name: string | null;
    source: string;
    stage: string;
    estimated_cents: number;
    currency: string;
    expected_close_date: string | null;
    lost_reason: string | null;
    converted_quote_id: number | null;
}

interface Customer {
    id: number;
    name: string;
}

interface Props {
    opportunities: Opportunity[];
    customers: Customer[];
    metrics: {
        open_count: number;
        open_value_cents: number;
        won_count: number;
        lost_count: number;
        conversion_rate_pct: number | null;
    };
    can_edit: boolean;
    organization: { name: string };
}

const STAGES: { key: string; label: string; next?: string }[] = [
    { key: 'lead', label: 'Leads', next: 'qualified' },
    { key: 'qualified', label: 'Qualificados', next: 'proposal' },
    { key: 'proposal', label: 'Proposta', next: 'negotiation' },
    { key: 'negotiation', label: 'Negociação', next: 'won' },
    { key: 'won', label: 'Ganhos' },
    { key: 'lost', label: 'Perdidos' },
];

export default function Pipeline({ opportunities, customers, metrics, can_edit, organization }: Props) {
    const customerMap = new Map(customers.map((c) => [c.id, c.name]));

    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-6xl px-6 py-8">
                <PageHeader
                    title="Pipeline comercial"
                    subtitle={`${organization.name} · Acompanhe leads e oportunidades do primeiro contato à geração do orçamento (valores estimados não representam receita recebida).`}
                />

                <section className="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                    <StatCard label="Oportunidades abertas" value={String(metrics.open_count)} />
                    <StatCard
                        label="Valor estimado em aberto"
                        value={formatMoney(metrics.open_value_cents)}
                        hint="Pipeline comercial ativo"
                        icon={<TrendingUp className="h-4 w-4" />}
                    />
                    <StatCard label="Negócios ganhos" value={String(metrics.won_count)} />
                    <StatCard
                        label="Taxa de conversão"
                        value={metrics.conversion_rate_pct !== null ? `${metrics.conversion_rate_pct}%` : '—'}
                        hint={`${metrics.won_count} ganhos / ${metrics.lost_count} perdidos`}
                    />
                </section>

                {can_edit && (
                    <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="text-sm font-semibold text-white">Novo lead / oportunidade</h2>
                        <Form
                            method="post"
                            action="/pipeline"
                            className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4"
                        >
                            <div className="sm:col-span-2">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="opp_title">
                                    Título da oportunidade
                                </label>
                                <input
                                    id="opp_title"
                                    name="title"
                                    required
                                    placeholder="Ex.: Projeto CFTV 24 câmeras — Galpão Logístico"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="opp_lead_name">
                                    Nome do lead (se novo)
                                </label>
                                <input
                                    id="opp_lead_name"
                                    name="lead_name"
                                    placeholder="Ex.: Transportadora Sul"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="opp_customer">
                                    Ou cliente já cadastrado
                                </label>
                                <select
                                    id="opp_customer"
                                    name="customer_id"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="">— Novo lead —</option>
                                    {customers.map((c) => (
                                        <option key={c.id} value={c.id}>
                                            {c.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="opp_source">
                                    Origem
                                </label>
                                <select
                                    id="opp_source"
                                    name="source"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="whatsapp">WhatsApp</option>
                                    <option value="indicacao">Indicação</option>
                                    <option value="site">Site</option>
                                    <option value="outbound">Prospecção ativa</option>
                                    <option value="outro">Outro</option>
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="opp_est">
                                    Valor estimado (R$)
                                </label>
                                <MoneyInput id="opp_est" name="estimated_cents" placeholder="3.500,00" />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="opp_close">
                                    Previsão de fechamento
                                </label>
                                <input
                                    id="opp_close"
                                    name="expected_close_date"
                                    type="date"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div className="flex items-end">
                                <button className="inline-flex w-full items-center justify-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                    <Plus className="h-4 w-4" />
                                    Adicionar ao pipeline
                                </button>
                            </div>
                        </Form>
                    </section>
                )}

                <section className="mt-8 grid gap-4 md:grid-cols-2 xl:grid-cols-3">
                    {STAGES.map((stage) => {
                        const cards = opportunities.filter((o) => o.stage === stage.key);
                        const stageSum = cards.reduce((acc, c) => acc + c.estimated_cents, 0);
                        return (
                            <div key={stage.key} className="rounded-xl border border-[#26264A] bg-[#121226] p-4">
                                <div className="flex items-center justify-between border-b border-[#26264A] pb-2.5">
                                    <h3 className="text-sm font-semibold text-white">
                                        {stage.label} ({cards.length})
                                    </h3>
                                    <span className="font-mono text-xs text-slate-400">{formatMoney(stageSum)}</span>
                                </div>
                                <div className="mt-3 space-y-3">
                                    {cards.length === 0 ? (
                                        <p className="py-4 text-center text-xs text-slate-500">Vazio</p>
                                    ) : (
                                        cards.map((opp) => (
                                            <article
                                                key={opp.id}
                                                className="rounded-lg border border-[#26264A] bg-[#0B0B1A] p-3"
                                            >
                                                <p className="text-sm font-semibold text-white">{opp.title}</p>
                                                <p className="mt-0.5 text-xs text-slate-400">
                                                    {opp.customer_id
                                                        ? (customerMap.get(opp.customer_id) ??
                                                          `Cliente #${opp.customer_id}`)
                                                        : `Lead: ${opp.lead_name ?? '—'}`}{' '}
                                                    · {opp.source}
                                                </p>
                                                <p className="mt-1 font-mono text-xs font-medium text-violet-300">
                                                    {formatMoney(opp.estimated_cents, opp.currency)}
                                                </p>
                                                {opp.lost_reason && (
                                                    <p className="mt-1 text-[11px] text-rose-400">
                                                        Motivo da perda: {opp.lost_reason}
                                                    </p>
                                                )}
                                                <div className="mt-3 flex flex-wrap gap-1.5">
                                                    {!opp.customer_id && can_edit && (
                                                        <Form
                                                            method="post"
                                                            action={`/pipeline/${opp.id}/convert-customer`}
                                                        >
                                                            <button className="inline-flex items-center gap-1 rounded-md border border-[#26264A] px-2 py-1 text-[11px] text-slate-200 hover:border-violet-500/50">
                                                                <UserCheck className="h-3 w-3" />
                                                                Virar cliente
                                                            </button>
                                                        </Form>
                                                    )}
                                                    {opp.converted_quote_id ? (
                                                        <Link
                                                            href={`/quotes/${opp.converted_quote_id}`}
                                                            className="inline-flex items-center gap-1 rounded-md bg-emerald-600/20 px-2 py-1 text-[11px] font-medium text-emerald-300"
                                                        >
                                                            <FileSpreadsheet className="h-3 w-3" />
                                                            Abrir orçamento
                                                        </Link>
                                                    ) : (
                                                        can_edit &&
                                                        opp.stage !== 'lost' && (
                                                            <Form
                                                                method="post"
                                                                action={`/pipeline/${opp.id}/convert-quote`}
                                                            >
                                                                <button className="inline-flex items-center gap-1 rounded-md bg-violet-600 px-2 py-1 text-[11px] font-medium text-white hover:bg-violet-500">
                                                                    <FileSpreadsheet className="h-3 w-3" />
                                                                    Gerar orçamento
                                                                </button>
                                                            </Form>
                                                        )
                                                    )}
                                                    {stage.next && can_edit && (
                                                        <Form method="post" action={`/pipeline/${opp.id}/stage`}>
                                                            <input type="hidden" name="stage" value={stage.next} />
                                                            <button className="inline-flex items-center gap-1 rounded-md border border-[#26264A] px-2 py-1 text-[11px] text-slate-300 hover:text-white">
                                                                Avançar
                                                                <ArrowRight className="h-3 w-3" />
                                                            </button>
                                                        </Form>
                                                    )}
                                                </div>
                                            </article>
                                        ))
                                    )}
                                </div>
                            </div>
                        );
                    })}
                </section>
            </div>
        </BackofficeLayout>
    );
}
