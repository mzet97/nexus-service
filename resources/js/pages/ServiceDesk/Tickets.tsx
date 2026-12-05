import { Form, Link } from '@inertiajs/react';
import { AlertTriangle, ArrowUpRight, Headset, Plus, Wrench } from 'lucide-react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { PageHeader } from '../../components/nexus/PageHeader';
import { StatCard } from '../../components/nexus/StatCard';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface TicketRow {
    id: number;
    ticket_number: string;
    title: string;
    description: string | null;
    priority: string;
    status: string;
    customer_name: string;
    asset_label: string | null;
    work_order_id: number | null;
    sla_state: 'ok' | 'warning' | 'breached' | 'met';
    sla_resolution_due: string | null;
}

interface Props {
    tickets: TicketRow[];
    customers: { id: number; name: string }[];
    assets: { id: number; asset_tag: string; name: string }[];
    contracts: { id: number; contract_number: string; title: string; sla_resolution_hours: number }[];
    open_count: number;
    breached_count: number;
    can_manage: boolean;
    organization: { name: string };
}

const SLA_BADGE: Record<string, { label: string; cls: string }> = {
    ok: { label: 'SLA no prazo', cls: 'bg-emerald-500/15 text-emerald-300 border-emerald-500/30' },
    warning: { label: 'SLA em alerta', cls: 'bg-amber-500/15 text-amber-200 border-amber-500/40' },
    breached: { label: 'SLA estourado', cls: 'bg-rose-500/20 text-rose-200 border-rose-500/40' },
    met: { label: 'Encerrado', cls: 'bg-zinc-800 text-zinc-300 border-zinc-700' },
};

export default function TicketsIndex({
    tickets,
    customers,
    assets,
    contracts,
    open_count,
    breached_count,
    can_manage,
    organization,
}: Props) {
    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-6xl px-6 py-8">
                <PageHeader
                    title="Chamados e Service Desk (SLA)"
                    subtitle={`${organization.name} · Prazos de SLA calculados automaticamente pelo contrato ativo ou prioridade, com escalonamento atômico para Ordem de Serviço.`}
                />

                <div className="mt-6 grid gap-4 sm:grid-cols-3">
                    <StatCard label="Chamados abertos" value={String(open_count)} hint="Em triagem ou atendimento" />
                    <StatCard
                        label="SLA estourado"
                        value={String(breached_count)}
                        hint="Exigem ação prioritária imediata"
                    />
                    <StatCard label="Total registrado" value={String(tickets.length)} hint="Histórico da organização" />
                </div>

                {can_manage && customers.length > 0 && (
                    <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
                            <Headset className="h-4 w-4 text-violet-400" />
                            Abrir novo chamado
                        </h2>
                        <Form method="post" action="/tickets" className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="tkt_customer">
                                    Cliente
                                </label>
                                <select
                                    id="tkt_customer"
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
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="tkt_title">
                                    Assunto do incidente
                                </label>
                                <input
                                    id="tkt_title"
                                    name="title"
                                    required
                                    placeholder="Ex.: Câmera portaria sem imagem no NVR"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="tkt_priority">
                                    Prioridade
                                </label>
                                <select
                                    id="tkt_priority"
                                    name="priority"
                                    defaultValue="high"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="low">Baixa</option>
                                    <option value="normal">Normal</option>
                                    <option value="high">Alta</option>
                                    <option value="urgent">Urgente</option>
                                </select>
                            </div>
                            <div className="lg:col-span-2">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="tkt_contract">
                                    Contrato (herda SLA)
                                </label>
                                <select
                                    id="tkt_contract"
                                    name="contract_id"
                                    defaultValue=""
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="">Usar SLA padrão da prioridade</option>
                                    {contracts.map((c) => (
                                        <option key={c.id} value={c.id}>
                                            {c.contract_number} — {c.title} (SLA {c.sla_resolution_hours}h)
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="lg:col-span-2">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="tkt_asset">
                                    Equipamento afetado (opcional)
                                </label>
                                <select
                                    id="tkt_asset"
                                    name="asset_id"
                                    defaultValue=""
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="">Nenhum equipamento selecionado</option>
                                    {assets.map((a) => (
                                        <option key={a.id} value={a.id}>
                                            {a.asset_tag} · {a.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="sm:col-span-2 lg:col-span-4">
                                <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                    <Plus className="h-4 w-4" />
                                    Registrar chamado
                                </button>
                            </div>
                        </Form>
                    </section>
                )}

                <section className="mt-8">
                    {tickets.length === 0 ? (
                        <EmptyState
                            title="Nenhum chamado aberto"
                            description="Registre solicitações de clientes acima para acompanhar SLAs e escalar atendimentos para campo."
                        />
                    ) : (
                        <ul className="space-y-4">
                            {tickets.map((t) => {
                                const sla = SLA_BADGE[t.sla_state] ?? SLA_BADGE.ok;
                                return (
                                    <li key={t.id} className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                                        <div className="flex flex-wrap items-start justify-between gap-3">
                                            <div>
                                                <div className="flex flex-wrap items-center gap-2">
                                                    <span className="font-mono text-xs font-semibold text-violet-300">
                                                        {t.ticket_number}
                                                    </span>
                                                    <h3 className="text-sm font-semibold text-white">{t.title}</h3>
                                                    <StatusBadge status={t.status} />
                                                    <span
                                                        className={`inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[11px] font-medium ${sla.cls}`}
                                                    >
                                                        {t.sla_state === 'breached' && (
                                                            <AlertTriangle className="h-3 w-3" />
                                                        )}
                                                        {sla.label}
                                                    </span>
                                                </div>
                                                <p className="mt-1 text-xs text-slate-400">
                                                    {t.customer_name}
                                                    {t.asset_label ? ` · Equipamento: ${t.asset_label}` : ''}
                                                    {t.sla_resolution_due
                                                        ? ` · Prazo SLA: ${t.sla_resolution_due}`
                                                        : ''}
                                                </p>
                                            </div>

                                            <div className="flex flex-wrap items-center gap-2">
                                                {t.work_order_id ? (
                                                    <Link
                                                        href="/work-orders"
                                                        className="inline-flex items-center gap-1 rounded-lg border border-emerald-500/40 bg-emerald-500/15 px-3 py-1.5 text-xs font-medium text-emerald-200"
                                                    >
                                                        <ArrowUpRight className="h-3.5 w-3.5" />
                                                        OS #{t.work_order_id} gerada
                                                    </Link>
                                                ) : (
                                                    can_manage &&
                                                    !['closed', 'canceled'].includes(t.status) && (
                                                        <Form method="post" action={`/tickets/${t.id}/escalate`}>
                                                            <button className="inline-flex items-center gap-1.5 rounded-lg bg-violet-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-violet-500">
                                                                <Wrench className="h-3.5 w-3.5" />
                                                                Escalar para OS
                                                            </button>
                                                        </Form>
                                                    )
                                                )}

                                                {can_manage &&
                                                    !['resolved', 'closed', 'canceled'].includes(t.status) && (
                                                        <Form method="post" action={`/tickets/${t.id}/transition`}>
                                                            <input type="hidden" name="to" value="resolved" />
                                                            <button className="rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-1.5 text-xs font-medium text-slate-200 hover:border-emerald-500/50">
                                                                Resolver
                                                            </button>
                                                        </Form>
                                                    )}
                                            </div>
                                        </div>
                                    </li>
                                );
                            })}
                        </ul>
                    )}
                </section>
            </div>
        </BackofficeLayout>
    );
}
