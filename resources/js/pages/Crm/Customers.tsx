import { Form } from '@inertiajs/react';
import { Building2, Check, Copy, KeyRound, MapPin, Trash2, UserPlus } from 'lucide-react';
import { useState } from 'react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { PageHeader } from '../../components/nexus/PageHeader';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface Customer {
    id: number;
    name: string;
    kind: string;
    email: string | null;
    phone: string | null;
    document: string | null;
}

interface Organization {
    id: number;
    name: string;
    slug: string;
}

interface Contact {
    id: number;
    customer_id: number;
    name: string;
    role: string | null;
}

interface Location {
    id: number;
    customer_id: number;
    label: string;
    address: string;
    city: string | null;
}

interface Props {
    customers: Customer[];
    contacts?: Contact[];
    locations?: Location[];
    portal_magic_link?: string | null;
    can_manage_portal?: boolean;
    organization: Organization;
}

export default function Customers({
    customers,
    contacts = [],
    locations = [],
    portal_magic_link = null,
    can_manage_portal = false,
    organization,
}: Props) {
    const [copied, setCopied] = useState(false);

    const copyLink = async () => {
        if (!portal_magic_link) return;
        const fullUrl =
            typeof window !== 'undefined' ? `${window.location.origin}${portal_magic_link}` : portal_magic_link;
        await navigator.clipboard.writeText(fullUrl);
        setCopied(true);
        setTimeout(() => setCopied(false), 2500);
    };

    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-5xl px-6 py-8">
                <PageHeader
                    title="Clientes (CRM)"
                    subtitle={`${organization.name} · Cadastro isolado por organização, contatos, locais de atendimento e acesso seguro ao portal.`}
                />

                {portal_magic_link && (
                    <div
                        role="status"
                        className="mt-6 rounded-xl border border-emerald-500/40 bg-emerald-500/10 p-4 text-sm text-emerald-100"
                    >
                        <div className="flex flex-wrap items-center justify-between gap-3">
                            <div>
                                <p className="font-semibold text-emerald-300">
                                    Link único de acesso ao Portal do Cliente gerado
                                </p>
                                <p className="mt-0.5 text-xs text-emerald-200/80">
                                    Válido por 15 minutos para um único uso (inicia sessão segura). Exibido uma única
                                    vez — copie e envie ao cliente agora.
                                </p>
                            </div>
                            <button
                                type="button"
                                onClick={copyLink}
                                className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500"
                            >
                                {copied ? <Check className="h-3.5 w-3.5" /> : <Copy className="h-3.5 w-3.5" />}
                                {copied ? 'Copiado' : 'Copiar link'}
                            </button>
                        </div>
                        <code className="mt-2 block overflow-x-auto rounded-lg bg-[#0B0B1A] px-3 py-2 font-mono text-xs text-emerald-300">
                            {portal_magic_link}
                        </code>
                    </div>
                )}

                <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                    <h2 className="text-sm font-semibold text-white">Novo cliente</h2>
                    <Form method="post" action="/customers" className="mt-4 grid gap-3 sm:grid-cols-2">
                        {({ errors }) => (
                            <>
                                <div className="sm:col-span-2">
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="name">
                                        Nome ou razão social
                                    </label>
                                    <input
                                        id="name"
                                        name="name"
                                        required
                                        placeholder="Ex.: Condomínio Vista Alegre"
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500 focus:ring-2 focus:ring-violet-500 focus:outline-none"
                                    />
                                    {errors.name && <p className="mt-1 text-xs text-rose-400">{errors.name}</p>}
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="kind">
                                        Tipo
                                    </label>
                                    <select
                                        id="kind"
                                        name="kind"
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white focus:ring-2 focus:ring-violet-500 focus:outline-none"
                                    >
                                        <option value="company">Pessoa Jurídica (PJ)</option>
                                        <option value="individual">Pessoa Física (PF)</option>
                                    </select>
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="document">
                                        CPF / CNPJ
                                    </label>
                                    <input
                                        id="document"
                                        name="document"
                                        placeholder="00.000.000/0001-00"
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500 focus:ring-2 focus:ring-violet-500 focus:outline-none"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="email">
                                        E-mail
                                    </label>
                                    <input
                                        id="email"
                                        name="email"
                                        type="email"
                                        placeholder="contato@empresa.com.br"
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500 focus:ring-2 focus:ring-violet-500 focus:outline-none"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="phone">
                                        Telefone / WhatsApp
                                    </label>
                                    <input
                                        id="phone"
                                        name="phone"
                                        placeholder="(11) 99999-0000"
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500 focus:ring-2 focus:ring-violet-500 focus:outline-none"
                                    />
                                </div>
                                <div className="sm:col-span-2">
                                    <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                        <UserPlus className="h-4 w-4" />
                                        Cadastrar cliente
                                    </button>
                                </div>
                            </>
                        )}
                    </Form>
                </section>

                <section className="mt-8">
                    {customers.length === 0 ? (
                        <EmptyState
                            title="Nenhum cliente cadastrado"
                            description="Cadastre seu primeiro cliente acima para emitir orçamentos, ordens de serviço e link do portal."
                        />
                    ) : (
                        <ul className="space-y-3">
                            {customers.map((customer) => {
                                const custContacts = contacts.filter((c) => c.customer_id === customer.id);
                                const custLocations = locations.filter((l) => l.customer_id === customer.id);
                                return (
                                    <li
                                        key={customer.id}
                                        className="rounded-xl border border-[#26264A] bg-[#121226] p-4"
                                    >
                                        <div className="flex flex-wrap items-start justify-between gap-3">
                                            <div>
                                                <div className="flex items-center gap-2">
                                                    <Building2 className="h-4 w-4 text-violet-400" />
                                                    <span className="font-semibold text-white">{customer.name}</span>
                                                    <span className="rounded-full border border-[#26264A] bg-[#0B0B1A] px-2 py-0.5 text-[11px] text-slate-300">
                                                        {customer.kind === 'individual' ? 'PF' : 'PJ'}
                                                    </span>
                                                </div>
                                                <p className="mt-1 text-xs text-slate-400">
                                                    {[customer.document, customer.email, customer.phone]
                                                        .filter(Boolean)
                                                        .join(' · ') || 'Sem dados de contato adicionais'}
                                                </p>
                                            </div>
                                            <div className="flex flex-wrap items-center gap-2">
                                                {can_manage_portal && (
                                                    <Form
                                                        method="post"
                                                        action={`/customers/${customer.id}/portal-token`}
                                                    >
                                                        <button className="inline-flex items-center gap-1.5 rounded-lg border border-violet-500/40 bg-violet-600/15 px-3 py-1.5 text-xs font-medium text-violet-200 hover:bg-violet-600/30">
                                                            <KeyRound className="h-3.5 w-3.5" />
                                                            Gerar acesso ao portal
                                                        </button>
                                                    </Form>
                                                )}
                                                <Form method="delete" action={`/customers/${customer.id}`}>
                                                    <button
                                                        aria-label={`Excluir ${customer.name}`}
                                                        className="inline-flex items-center gap-1 rounded-lg border border-[#26264A] px-2.5 py-1.5 text-xs text-slate-400 hover:border-rose-500/40 hover:text-rose-400"
                                                    >
                                                        <Trash2 className="h-3.5 w-3.5" />
                                                        Excluir
                                                    </button>
                                                </Form>
                                            </div>
                                        </div>

                                        <details className="mt-3 border-t border-[#26264A] pt-3">
                                            <summary className="cursor-pointer text-xs font-medium text-slate-300 hover:text-white">
                                                Contatos ({custContacts.length}) · Locais de atendimento (
                                                {custLocations.length})
                                            </summary>
                                            <div className="mt-3 grid gap-4 md:grid-cols-2">
                                                <div>
                                                    <p className="text-[11px] font-semibold tracking-wider text-slate-400 uppercase">
                                                        Contatos
                                                    </p>
                                                    <ul className="mt-1.5 space-y-1 text-xs text-slate-300">
                                                        {custContacts.map((c) => (
                                                            <li key={c.id}>
                                                                {c.name}
                                                                {c.role ? ` (${c.role})` : ''}
                                                            </li>
                                                        ))}
                                                    </ul>
                                                    <Form
                                                        method="post"
                                                        action={`/customers/${customer.id}/contacts`}
                                                        className="mt-2 flex gap-1.5"
                                                    >
                                                        <input
                                                            name="name"
                                                            required
                                                            placeholder="Nome do contato"
                                                            className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-2.5 py-1.5 text-xs text-white"
                                                        />
                                                        <input
                                                            name="role"
                                                            placeholder="Cargo"
                                                            className="w-28 rounded-lg border border-[#26264A] bg-[#0B0B1A] px-2.5 py-1.5 text-xs text-white"
                                                        />
                                                        <button className="rounded-lg bg-violet-600 px-3 py-1.5 text-xs font-medium text-white">
                                                            Adicionar
                                                        </button>
                                                    </Form>
                                                </div>

                                                <div>
                                                    <p className="flex items-center gap-1 text-[11px] font-semibold tracking-wider text-slate-400 uppercase">
                                                        <MapPin className="h-3 w-3" />
                                                        Locais de atendimento
                                                    </p>
                                                    <ul className="mt-1.5 space-y-1 text-xs text-slate-300">
                                                        {custLocations.map((l) => (
                                                            <li key={l.id}>
                                                                {l.label} — {l.address}
                                                                {l.city ? `, ${l.city}` : ''}
                                                            </li>
                                                        ))}
                                                    </ul>
                                                    <Form
                                                        method="post"
                                                        action={`/customers/${customer.id}/locations`}
                                                        className="mt-2 flex gap-1.5"
                                                    >
                                                        <input
                                                            name="label"
                                                            required
                                                            placeholder="Local (ex.: Matriz)"
                                                            className="w-32 rounded-lg border border-[#26264A] bg-[#0B0B1A] px-2.5 py-1.5 text-xs text-white"
                                                        />
                                                        <input
                                                            name="address"
                                                            required
                                                            placeholder="Endereço completo"
                                                            className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-2.5 py-1.5 text-xs text-white"
                                                        />
                                                        <button className="rounded-lg bg-violet-600 px-3 py-1.5 text-xs font-medium text-white">
                                                            Adicionar
                                                        </button>
                                                    </Form>
                                                </div>
                                            </div>
                                        </details>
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
