import { Form } from '@inertiajs/react';
import { FileCheck2, Plus, ShieldCheck } from 'lucide-react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { MoneyInput } from '../../components/nexus/MoneyInput';
import { PageHeader } from '../../components/nexus/PageHeader';
import { StatCard } from '../../components/nexus/StatCard';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface ContractRow {
    id: number;
    contract_number: string;
    title: string;
    status: string;
    billing_cycle: string;
    monthly_value_cents: number;
    currency: string;
    sla_response_hours: number;
    sla_resolution_hours: number;
    included_visits_per_month: number;
    starts_on: string;
    ends_on: string | null;
    customer_name: string;
}

interface Props {
    contracts: ContractRow[];
    customers: { id: number; name: string }[];
    active_mrr_cents: number;
    active_count: number;
    can_manage: boolean;
    organization: { name: string };
}

function formatBRL(cents: number): string {
    return (cents / 100).toLocaleString('pt-BR', { style: 'currency', currency: 'BRL' });
}

export default function ContractsIndex({
    contracts,
    customers,
    active_mrr_cents,
    active_count,
    can_manage,
    organization,
}: Props) {
    const today = new Date().toISOString().slice(0, 10);

    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-6xl px-6 py-8">
                <PageHeader
                    title="Contratos recorrentes e SLA"
                    subtitle={`${organization.name} · Receita recorrente mensal calculada em centavos inteiros no servidor e SLAs herdados nos chamados.`}
                />

                <div className="mt-6 grid gap-4 sm:grid-cols-3">
                    <StatCard
                        label="MRR contratado ativo"
                        value={formatBRL(active_mrr_cents)}
                        hint="Soma exata dos contratos ativos"
                    />
                    <StatCard label="Contratos ativos" value={String(active_count)} hint="Em vigência operacional" />
                    <StatCard
                        label="Total de contratos"
                        value={String(contracts.length)}
                        hint="Incluindo rascunhos e pausados"
                    />
                </div>

                {can_manage && customers.length > 0 && (
                    <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
                            <FileCheck2 className="h-4 w-4 text-violet-400" />
                            Novo contrato de manutenção / SLA
                        </h2>
                        <Form
                            method="post"
                            action="/contracts"
                            className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4"
                        >
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="ctr_customer">
                                    Cliente
                                </label>
                                <select
                                    id="ctr_customer"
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
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="ctr_title">
                                    Título do contrato
                                </label>
                                <input
                                    id="ctr_title"
                                    name="title"
                                    required
                                    placeholder="Ex.: Manutenção Mensal CFTV + Controle de Acesso"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="ctr_value">
                                    Valor mensal (R$)
                                </label>
                                <MoneyInput id="ctr_value" name="monthly_value_cents" defaultCents={120000} required />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="ctr_sla_resp">
                                    SLA 1ª resposta (h)
                                </label>
                                <input
                                    id="ctr_sla_resp"
                                    name="sla_response_hours"
                                    type="number"
                                    min={1}
                                    defaultValue={4}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="ctr_sla_res">
                                    SLA resolução (h)
                                </label>
                                <input
                                    id="ctr_sla_res"
                                    name="sla_resolution_hours"
                                    type="number"
                                    min={1}
                                    defaultValue={24}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="ctr_visits">
                                    Visitas inclusas / mês
                                </label>
                                <input
                                    id="ctr_visits"
                                    name="included_visits_per_month"
                                    type="number"
                                    min={0}
                                    defaultValue={1}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="ctr_start">
                                    Início da vigência
                                </label>
                                <input
                                    id="ctr_start"
                                    name="starts_on"
                                    type="date"
                                    required
                                    defaultValue={today}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white [color-scheme:dark]"
                                />
                            </div>
                            <div className="sm:col-span-2 lg:col-span-4">
                                <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                    <Plus className="h-4 w-4" />
                                    Cadastrar contrato ativo
                                </button>
                            </div>
                        </Form>
                    </section>
                )}

                <section className="mt-8">
                    {contracts.length === 0 ? (
                        <EmptyState
                            title="Nenhum contrato recorrente cadastrado"
                            description="Crie contratos mensais de manutenção para acompanhar MRR e aplicar SLAs automáticos aos chamados."
                        />
                    ) : (
                        <ul className="space-y-4">
                            {contracts.map((c) => (
                                <li key={c.id} className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                                    <div className="flex flex-wrap items-start justify-between gap-3">
                                        <div>
                                            <div className="flex flex-wrap items-center gap-2">
                                                <span className="font-mono text-xs font-semibold text-violet-300">
                                                    {c.contract_number}
                                                </span>
                                                <h3 className="text-sm font-semibold text-white">{c.title}</h3>
                                                <StatusBadge status={c.status} />
                                            </div>
                                            <p className="mt-1 text-xs text-slate-400">
                                                {c.customer_name} · Vigência desde {c.starts_on} ·{' '}
                                                {c.included_visits_per_month} visita(s)/mês
                                            </p>
                                            <p className="mt-1.5 flex items-center gap-1.5 text-xs text-emerald-300">
                                                <ShieldCheck className="h-3.5 w-3.5" />
                                                SLA: 1ª resposta em {c.sla_response_hours}h · Resolução em{' '}
                                                {c.sla_resolution_hours}h
                                            </p>
                                        </div>

                                        <div className="text-right">
                                            <p className="font-mono text-lg font-semibold text-white">
                                                {formatBRL(c.monthly_value_cents)}
                                                <span className="text-xs font-normal text-slate-400">/mês</span>
                                            </p>
                                            {can_manage && (
                                                <div className="mt-2 flex flex-wrap justify-end gap-1.5">
                                                    {c.status === 'active' && (
                                                        <Form method="post" action={`/contracts/${c.id}/status`}>
                                                            <input type="hidden" name="to" value="paused" />
                                                            <button className="rounded-md border border-amber-500/40 bg-amber-500/10 px-2.5 py-1 text-xs text-amber-200">
                                                                Pausar
                                                            </button>
                                                        </Form>
                                                    )}
                                                    {(c.status === 'draft' || c.status === 'paused') && (
                                                        <Form method="post" action={`/contracts/${c.id}/status`}>
                                                            <input type="hidden" name="to" value="active" />
                                                            <button className="rounded-md bg-emerald-600 px-2.5 py-1 text-xs font-medium text-white">
                                                                Ativar
                                                            </button>
                                                        </Form>
                                                    )}
                                                    {['draft', 'active', 'paused'].includes(c.status) && (
                                                        <Form method="post" action={`/contracts/${c.id}/status`}>
                                                            <input type="hidden" name="to" value="canceled" />
                                                            <button className="rounded-md border border-[#26264A] bg-[#0B0B1A] px-2.5 py-1 text-xs text-slate-300">
                                                                Cancelar
                                                            </button>
                                                        </Form>
                                                    )}
                                                </div>
                                            )}
                                        </div>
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
