import { Form, Link } from '@inertiajs/react';
import { ArrowLeft, KeyRound, Save } from 'lucide-react';
import { useState } from 'react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { formatMoney } from '../../components/nexus/MoneyInput';
import { PageHeader } from '../../components/nexus/PageHeader';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface Customer {
    id: number;
    name: string;
    legal_name: string | null;
    kind: string;
    status: string;
    email: string | null;
    phone: string | null;
    document: string | null;
    tags: string | null;
    notes: string | null;
}

interface Props {
    customer: Customer;
    contacts: { id: number; name: string; email: string | null; phone: string | null; role: string | null }[];
    locations: { id: number; label: string; address: string; city: string | null }[];
    quotes: {
        id: number;
        quote_number: string | null;
        title: string;
        status: string;
        total_cents: number;
        currency: string;
    }[];
    orders: { id: number; title: string; status: string; scheduled_for: string | null }[];
    opportunities: { id: number; title: string; stage: string; estimated_cents: number }[];
    can_manage_portal: boolean;
    can_edit: boolean;
    organization: { name: string };
}

type TabKey = 'summary' | 'contacts' | 'locations' | 'quotes' | 'orders' | 'opportunities';

export default function CustomerShow({
    customer,
    contacts,
    locations,
    quotes,
    orders,
    opportunities,
    can_manage_portal,
    can_edit,
    organization,
}: Props) {
    const [tab, setTab] = useState<TabKey>('summary');

    const tabs: { key: TabKey; label: string }[] = [
        { key: 'summary', label: 'Resumo e edição' },
        { key: 'contacts', label: `Contatos (${contacts.length})` },
        { key: 'locations', label: `Locais (${locations.length})` },
        { key: 'quotes', label: `Orçamentos (${quotes.length})` },
        { key: 'orders', label: `Ordens (${orders.length})` },
        { key: 'opportunities', label: `Pipeline (${opportunities.length})` },
    ];

    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-5xl px-6 py-8">
                <Link
                    href="/customers"
                    className="mb-4 inline-flex items-center gap-1.5 text-xs text-slate-400 hover:text-white"
                >
                    <ArrowLeft className="h-3.5 w-3.5" />
                    Voltar para Clientes
                </Link>

                <PageHeader
                    title={customer.name}
                    subtitle={`${organization.name} · ${customer.kind === 'individual' ? 'Pessoa Física (PF)' : 'Pessoa Jurídica (PJ)'}${customer.document ? ` · ${customer.document}` : ''}`}
                    actions={
                        can_manage_portal && (
                            <Form method="post" action={`/customers/${customer.id}/portal-token`}>
                                <button className="inline-flex items-center gap-1.5 rounded-lg bg-violet-600 px-3.5 py-2 text-xs font-semibold text-white hover:bg-violet-500">
                                    <KeyRound className="h-3.5 w-3.5" />
                                    Gerar acesso ao portal
                                </button>
                            </Form>
                        )
                    }
                />

                <div className="mt-6 flex flex-wrap gap-1 border-b border-[#26264A] pb-2" role="tablist">
                    {tabs.map((item) => (
                        <button
                            key={item.key}
                            type="button"
                            role="tab"
                            aria-selected={tab === item.key}
                            onClick={() => setTab(item.key)}
                            className={`rounded-lg px-3 py-1.5 text-xs font-medium ${
                                tab === item.key
                                    ? 'bg-violet-600 text-white'
                                    : 'text-slate-400 hover:bg-[#1A1A35] hover:text-white'
                            }`}
                        >
                            {item.label}
                        </button>
                    ))}
                </div>

                {tab === 'summary' && (
                    <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="text-sm font-semibold text-white">Dados cadastrais</h2>
                        <Form
                            method="post"
                            action={`/customers/${customer.id}`}
                            className="mt-4 grid gap-3 sm:grid-cols-2"
                        >
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="edit_name">
                                    Nome comercial
                                </label>
                                <input
                                    id="edit_name"
                                    name="name"
                                    required
                                    defaultValue={customer.name}
                                    disabled={!can_edit}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="edit_legal">
                                    Razão social
                                </label>
                                <input
                                    id="edit_legal"
                                    name="legal_name"
                                    defaultValue={customer.legal_name ?? ''}
                                    disabled={!can_edit}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="edit_kind">
                                    Tipo
                                </label>
                                <select
                                    id="edit_kind"
                                    name="kind"
                                    defaultValue={customer.kind}
                                    disabled={!can_edit}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="company">Pessoa Jurídica (PJ)</option>
                                    <option value="individual">Pessoa Física (PF)</option>
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="edit_doc">
                                    CPF / CNPJ
                                </label>
                                <input
                                    id="edit_doc"
                                    name="document"
                                    defaultValue={customer.document ?? ''}
                                    disabled={!can_edit}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="edit_email">
                                    E-mail
                                </label>
                                <input
                                    id="edit_email"
                                    name="email"
                                    type="email"
                                    defaultValue={customer.email ?? ''}
                                    disabled={!can_edit}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="edit_phone">
                                    Telefone
                                </label>
                                <input
                                    id="edit_phone"
                                    name="phone"
                                    defaultValue={customer.phone ?? ''}
                                    disabled={!can_edit}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div className="sm:col-span-2">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="edit_tags">
                                    Tags
                                </label>
                                <input
                                    id="edit_tags"
                                    name="tags"
                                    defaultValue={customer.tags ?? ''}
                                    disabled={!can_edit}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div className="sm:col-span-2">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="edit_notes">
                                    Observações internas
                                </label>
                                <textarea
                                    id="edit_notes"
                                    name="notes"
                                    rows={3}
                                    defaultValue={customer.notes ?? ''}
                                    disabled={!can_edit}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            {can_edit && (
                                <div className="sm:col-span-2">
                                    <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                        <Save className="h-4 w-4" />
                                        Salvar alterações
                                    </button>
                                </div>
                            )}
                        </Form>
                    </section>
                )}

                {tab === 'contacts' && (
                    <section className="mt-6 space-y-4">
                        <Form
                            method="post"
                            action={`/customers/${customer.id}/contacts`}
                            className="grid gap-2 rounded-xl border border-[#26264A] bg-[#121226] p-4 sm:grid-cols-4"
                        >
                            <input
                                name="name"
                                required
                                placeholder="Nome do contato"
                                className="rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-xs text-white"
                            />
                            <input
                                name="role"
                                placeholder="Cargo"
                                className="rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-xs text-white"
                            />
                            <input
                                name="phone"
                                placeholder="Telefone"
                                className="rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-xs text-white"
                            />
                            <button className="rounded-lg bg-violet-600 px-3 py-2 text-xs font-semibold text-white">
                                Adicionar contato
                            </button>
                        </Form>
                        {contacts.length === 0 ? (
                            <EmptyState
                                title="Nenhum contato"
                                description="Cadastre os responsáveis pelo atendimento."
                            />
                        ) : (
                            <ul className="divide-y divide-[#26264A] rounded-xl border border-[#26264A] bg-[#121226]">
                                {contacts.map((c) => (
                                    <li key={c.id} className="flex justify-between px-4 py-3 text-sm">
                                        <span className="font-medium text-white">
                                            {c.name} {c.role ? `· ${c.role}` : ''}
                                        </span>
                                        <span className="text-xs text-slate-400">
                                            {[c.email, c.phone].filter(Boolean).join(' · ')}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>
                )}

                {tab === 'locations' && (
                    <section className="mt-6 space-y-4">
                        <Form
                            method="post"
                            action={`/customers/${customer.id}/locations`}
                            className="grid gap-2 rounded-xl border border-[#26264A] bg-[#121226] p-4 sm:grid-cols-4"
                        >
                            <input
                                name="label"
                                required
                                placeholder="Identificação (ex.: Filial Centro)"
                                className="rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-xs text-white"
                            />
                            <input
                                name="address"
                                required
                                placeholder="Endereço completo"
                                className="rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-xs text-white sm:col-span-2"
                            />
                            <button className="rounded-lg bg-violet-600 px-3 py-2 text-xs font-semibold text-white">
                                Adicionar local
                            </button>
                        </Form>
                        {locations.length === 0 ? (
                            <EmptyState
                                title="Nenhum local cadastrado"
                                description="Adicione endereços de atendimento."
                            />
                        ) : (
                            <ul className="divide-y divide-[#26264A] rounded-xl border border-[#26264A] bg-[#121226]">
                                {locations.map((l) => (
                                    <li key={l.id} className="px-4 py-3 text-sm text-slate-200">
                                        <strong className="text-white">{l.label}</strong> — {l.address}
                                        {l.city ? `, ${l.city}` : ''}
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>
                )}

                {tab === 'quotes' && (
                    <section className="mt-6">
                        {quotes.length === 0 ? (
                            <EmptyState
                                title="Nenhum orçamento"
                                description="Emita um orçamento comercial para este cliente."
                            />
                        ) : (
                            <ul className="divide-y divide-[#26264A] rounded-xl border border-[#26264A] bg-[#121226]">
                                {quotes.map((q) => (
                                    <li key={q.id} className="flex items-center justify-between gap-3 px-4 py-3">
                                        <div>
                                            <Link
                                                href={`/quotes/${q.id}`}
                                                className="text-sm font-medium text-white hover:text-violet-300"
                                            >
                                                {q.quote_number ?? `ORC-${q.id}`} · {q.title}
                                            </Link>
                                            <p className="font-mono text-xs text-slate-400">
                                                {formatMoney(q.total_cents, q.currency)}
                                            </p>
                                        </div>
                                        <StatusBadge status={q.status} />
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>
                )}

                {tab === 'orders' && (
                    <section className="mt-6">
                        {orders.length === 0 ? (
                            <EmptyState
                                title="Nenhuma ordem de serviço"
                                description="As OS deste cliente aparecerão aqui."
                            />
                        ) : (
                            <ul className="divide-y divide-[#26264A] rounded-xl border border-[#26264A] bg-[#121226]">
                                {orders.map((o) => (
                                    <li key={o.id} className="flex items-center justify-between gap-3 px-4 py-3">
                                        <span className="text-sm font-medium text-white">{o.title}</span>
                                        <StatusBadge status={o.status} />
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>
                )}

                {tab === 'opportunities' && (
                    <section className="mt-6">
                        {opportunities.length === 0 ? (
                            <EmptyState
                                title="Nenhuma oportunidade"
                                description="Oportunidades vinculadas no pipeline aparecerão aqui."
                            />
                        ) : (
                            <ul className="divide-y divide-[#26264A] rounded-xl border border-[#26264A] bg-[#121226]">
                                {opportunities.map((opp) => (
                                    <li key={opp.id} className="flex items-center justify-between gap-3 px-4 py-3">
                                        <span className="text-sm font-medium text-white">{opp.title}</span>
                                        <span className="font-mono text-xs text-slate-300">
                                            {opp.stage} · {formatMoney(opp.estimated_cents)}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>
                )}
            </div>
        </BackofficeLayout>
    );
}
