import { Form, Link } from '@inertiajs/react';
import { CalendarSync, Play, Plus, Power, RefreshCw } from 'lucide-react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { PageHeader } from '../../components/nexus/PageHeader';
import { StatCard } from '../../components/nexus/StatCard';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface PlanRow {
    id: number;
    title: string;
    customer_name: string;
    asset_label: string | null;
    template_label: string | null;
    frequency_days: number;
    next_run_on: string;
    last_generated_on: string | null;
    last_work_order_id: number | null;
    active: boolean;
    is_due: boolean;
}

interface Props {
    plans: PlanRow[];
    customers: { id: number; name: string }[];
    assets: { id: number; asset_tag: string; name: string }[];
    contracts: { id: number; contract_number: string; title: string }[];
    templates: { id: number; code: string; version: number; name: string }[];
    today: string;
    due_count: number;
    can_manage: boolean;
    organization: { name: string };
}

export default function PreventiveIndex({
    plans,
    customers,
    assets,
    contracts,
    templates,
    today,
    due_count,
    can_manage,
    organization,
}: Props) {
    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-6xl px-6 py-8">
                <PageHeader
                    title="Manutenção preventiva"
                    subtitle={`${organization.name} · Geração idempotente de Ordens de Serviço por ciclo (trava UNIQUE no PostgreSQL evita duplicidade).`}
                    actions={
                        can_manage ? (
                            <Form method="post" action="/preventive/run-due">
                                <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-3.5 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                    <RefreshCw className="h-4 w-4" />
                                    Executar vencidos ({due_count})
                                </button>
                            </Form>
                        ) : undefined
                    }
                />

                <div className="mt-6 grid gap-4 sm:grid-cols-3">
                    <StatCard label="Planos vencidos hoje" value={String(due_count)} hint={`Data base: ${today}`} />
                    <StatCard
                        label="Planos ativos"
                        value={String(plans.filter((p) => p.active).length)}
                        hint="Agendamento recorrente ligado"
                    />
                    <StatCard label="Total de planos" value={String(plans.length)} hint="Ativos e pausados" />
                </div>

                {can_manage && customers.length > 0 && (
                    <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
                            <CalendarSync className="h-4 w-4 text-violet-400" />
                            Criar plano de manutenção preventiva
                        </h2>
                        <Form
                            method="post"
                            action="/preventive"
                            className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4"
                        >
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="prev_customer">
                                    Cliente
                                </label>
                                <select
                                    id="prev_customer"
                                    name="customer_id"
                                    required
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    {customers.map((c) => (
                                        <option key={c.id} value={c.id}>
                                            {c.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="lg:col-span-2">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="prev_title">
                                    Título do plano
                                </label>
                                <input
                                    id="prev_title"
                                    name="title"
                                    required
                                    placeholder="Ex.: Revisão Mensal CFTV + Limpeza de Lentes"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="prev_freq">
                                    Periodicidade (dias)
                                </label>
                                <input
                                    id="prev_freq"
                                    name="frequency_days"
                                    type="number"
                                    min={7}
                                    max={730}
                                    defaultValue={30}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="prev_next">
                                    Próxima execução
                                </label>
                                <input
                                    id="prev_next"
                                    name="next_run_on"
                                    type="date"
                                    required
                                    defaultValue={today}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white [color-scheme:dark]"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="prev_template">
                                    Template de checklist
                                </label>
                                <select
                                    id="prev_template"
                                    name="service_template_id"
                                    defaultValue=""
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="">Sem template específico</option>
                                    {templates.map((t) => (
                                        <option key={t.id} value={t.id}>
                                            {t.code} v{t.version} — {t.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="prev_asset">
                                    Equipamento (opcional)
                                </label>
                                <select
                                    id="prev_asset"
                                    name="asset_id"
                                    defaultValue=""
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="">Nenhum</option>
                                    {assets.map((a) => (
                                        <option key={a.id} value={a.id}>
                                            {a.asset_tag} · {a.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="prev_contract">
                                    Contrato (opcional)
                                </label>
                                <select
                                    id="prev_contract"
                                    name="contract_id"
                                    defaultValue=""
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="">Nenhum</option>
                                    {contracts.map((c) => (
                                        <option key={c.id} value={c.id}>
                                            {c.contract_number} — {c.title}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="sm:col-span-2 lg:col-span-4">
                                <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                    <Plus className="h-4 w-4" />
                                    Salvar plano preventivo
                                </button>
                            </div>
                        </Form>
                    </section>
                )}

                <section className="mt-8">
                    {plans.length === 0 ? (
                        <EmptyState
                            title="Nenhum plano preventivo cadastrado"
                            description="Configure ciclos recorrentes para nunca esquecer uma manutenção preventiva contratual."
                        />
                    ) : (
                        <ul className="space-y-4">
                            {plans.map((p) => (
                                <li key={p.id} className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                                    <div className="flex flex-wrap items-start justify-between gap-3">
                                        <div>
                                            <div className="flex flex-wrap items-center gap-2">
                                                <h3 className="text-sm font-semibold text-white">{p.title}</h3>
                                                <StatusBadge status={p.active ? 'active' : 'paused'} />
                                                {p.is_due && (
                                                    <span className="rounded-full border border-amber-500/40 bg-amber-500/15 px-2 py-0.5 text-[11px] font-medium text-amber-200">
                                                        Vencido / Pronto
                                                    </span>
                                                )}
                                            </div>
                                            <p className="mt-1 text-xs text-slate-400">
                                                {p.customer_name} · A cada {p.frequency_days} dias · Próxima:{' '}
                                                <strong className="text-slate-200">{p.next_run_on}</strong>
                                                {p.asset_label ? ` · ${p.asset_label}` : ''}
                                                {p.template_label ? ` · Checklist ${p.template_label}` : ''}
                                            </p>
                                            {p.last_generated_on && (
                                                <p className="mt-1 text-xs text-emerald-300">
                                                    Última OS gerada em {p.last_generated_on}
                                                    {p.last_work_order_id ? (
                                                        <>
                                                            {' '}
                                                            (
                                                            <Link href="/work-orders" className="underline">
                                                                OS #{p.last_work_order_id}
                                                            </Link>
                                                            )
                                                        </>
                                                    ) : null}
                                                </p>
                                            )}
                                        </div>

                                        {can_manage && (
                                            <div className="flex flex-wrap items-center gap-2">
                                                {p.active && (
                                                    <Form method="post" action={`/preventive/${p.id}/generate`}>
                                                        <button className="inline-flex items-center gap-1.5 rounded-lg border border-violet-500/40 bg-violet-600/20 px-3 py-1.5 text-xs font-medium text-violet-200 hover:bg-violet-600/30">
                                                            <Play className="h-3.5 w-3.5" />
                                                            Gerar OS do ciclo
                                                        </button>
                                                    </Form>
                                                )}
                                                <Form method="post" action={`/preventive/${p.id}/toggle`}>
                                                    <button className="inline-flex items-center gap-1.5 rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-1.5 text-xs font-medium text-slate-300">
                                                        <Power className="h-3.5 w-3.5" />
                                                        {p.active ? 'Pausar' : 'Ativar'}
                                                    </button>
                                                </Form>
                                            </div>
                                        )}
                                    </div>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>
        </BackofficeLayout>
    );
}
