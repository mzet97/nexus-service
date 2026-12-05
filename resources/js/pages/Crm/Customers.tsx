import { Form, Link, router } from '@inertiajs/react';
import {
    Archive,
    Building2,
    Check,
    Copy,
    Download,
    ExternalLink,
    KeyRound,
    MapPin,
    RotateCcw,
    Search,
    Trash2,
    UserPlus,
} from 'lucide-react';
import { useState } from 'react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { PageHeader } from '../../components/nexus/PageHeader';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface Customer {
    id: number;
    name: string;
    legal_name?: string | null;
    kind: string;
    status: string;
    email: string | null;
    phone: string | null;
    document: string | null;
    tags?: string | null;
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

interface Filters {
    q: string;
    status: string;
}

interface Pagination {
    page: number;
    per_page: number;
    total: number;
    last_page: number;
}

interface Props {
    customers: Customer[];
    contacts?: Contact[];
    locations?: Location[];
    portal_magic_link?: string | null;
    filters?: Filters;
    pagination?: Pagination;
    can_manage_portal?: boolean;
    can_archive?: boolean;
    organization: Organization;
}

export default function Customers({
    customers,
    contacts = [],
    locations = [],
    portal_magic_link = null,
    filters = { q: '', status: 'active' },
    pagination = { page: 1, per_page: 20, total: customers.length, last_page: 1 },
    can_manage_portal = false,
    can_archive = false,
    organization,
}: Props) {
    const [copied, setCopied] = useState(false);
    const [searchText, setSearchText] = useState(filters.q);

    const copyLink = async () => {
        if (!portal_magic_link) return;
        const fullUrl =
            typeof window !== 'undefined' ? `${window.location.origin}${portal_magic_link}` : portal_magic_link;
        await navigator.clipboard.writeText(fullUrl);
        setCopied(true);
        setTimeout(() => setCopied(false), 2500);
    };

    const applyFilters = (next: Partial<Filters> & { page?: number }) => {
        router.get(
            '/customers',
            {
                q: next.q ?? searchText,
                status: next.status ?? filters.status,
                page: next.page ?? 1,
            },
            { preserveState: true },
        );
    };

    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-5xl px-6 py-8">
                <PageHeader
                    title="Clientes (CRM)"
                    subtitle={`${organization.name} · Cadastro PF/PJ com validação CPF/CNPJ, paginação server-side, arquivamento seguro e acesso ao portal.`}
                    actions={
                        <a
                            href="/customers/export"
                            className="inline-flex items-center gap-1.5 rounded-lg border border-[#26264A] bg-[#121226] px-3.5 py-2 text-xs font-medium text-slate-200 hover:bg-[#1A1A35]"
                        >
                            <Download className="h-3.5 w-3.5" />
                            Exportar CSV
                        </a>
                    }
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
                                <div>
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
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="legal_name">
                                        Razão social (opcional)
                                    </label>
                                    <input
                                        id="legal_name"
                                        name="legal_name"
                                        placeholder="Ex.: Condomínio Edifício Vista Alegre Ltda"
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500 focus:ring-2 focus:ring-violet-500 focus:outline-none"
                                    />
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
                                        CPF / CNPJ (opcional, validado)
                                    </label>
                                    <input
                                        id="document"
                                        name="document"
                                        placeholder="11.222.333/0001-81"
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
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="tags">
                                        Tags (separadas por vírgula)
                                    </label>
                                    <input
                                        id="tags"
                                        name="tags"
                                        placeholder="condomínio, cftv, recorrente"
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

                <section className="mt-6 flex flex-wrap items-center justify-between gap-3">
                    <form
                        onSubmit={(e) => {
                            e.preventDefault();
                            applyFilters({ q: searchText, page: 1 });
                        }}
                        className="flex flex-1 items-center gap-2"
                    >
                        <div className="relative max-w-sm flex-1">
                            <Search className="pointer-events-none absolute top-2.5 left-3 h-4 w-4 text-slate-500" />
                            <input
                                type="search"
                                value={searchText}
                                onChange={(e) => setSearchText(e.target.value)}
                                placeholder="Buscar por nome, CPF/CNPJ ou e-mail..."
                                className="w-full rounded-lg border border-[#26264A] bg-[#121226] py-2 pr-3 pl-9 text-sm text-white placeholder:text-slate-500"
                            />
                        </div>
                        <button className="rounded-lg border border-[#26264A] bg-[#121226] px-3 py-2 text-xs font-medium text-slate-200 hover:bg-[#1A1A35]">
                            Buscar
                        </button>
                    </form>
                    <div className="flex items-center gap-1 rounded-lg border border-[#26264A] bg-[#121226] p-1 text-xs">
                        {[
                            ['active', 'Ativos'],
                            ['archived', 'Arquivados'],
                            ['all', 'Todos'],
                        ].map(([key, label]) => (
                            <button
                                key={key}
                                type="button"
                                onClick={() => applyFilters({ status: key, page: 1 })}
                                className={`rounded-md px-2.5 py-1 font-medium ${
                                    filters.status === key
                                        ? 'bg-violet-600 text-white'
                                        : 'text-slate-400 hover:text-white'
                                }`}
                            >
                                {label}
                            </button>
                        ))}
                    </div>
                </section>

                <section className="mt-4">
                    {customers.length === 0 ? (
                        <EmptyState
                            title="Nenhum cliente encontrado"
                            description="Ajuste os filtros ou cadastre seu primeiro cliente acima."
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
                                                <div className="flex flex-wrap items-center gap-2">
                                                    <Building2 className="h-4 w-4 text-violet-400" />
                                                    <Link
                                                        href={`/customers/${customer.id}`}
                                                        className="font-semibold text-white hover:text-violet-300 hover:underline"
                                                    >
                                                        {customer.name}
                                                    </Link>
                                                    <span className="rounded-full border border-[#26264A] bg-[#0B0B1A] px-2 py-0.5 text-[11px] text-slate-300">
                                                        {customer.kind === 'individual' ? 'PF' : 'PJ'}
                                                    </span>
                                                    {customer.status === 'archived' && (
                                                        <span className="rounded-full border border-amber-500/30 bg-amber-500/10 px-2 py-0.5 text-[11px] text-amber-300">
                                                            Arquivado
                                                        </span>
                                                    )}
                                                </div>
                                                <p className="mt-1 text-xs text-slate-400">
                                                    {[customer.document, customer.email, customer.phone]
                                                        .filter(Boolean)
                                                        .join(' · ') || 'Sem dados de contato adicionais'}
                                                </p>
                                            </div>
                                            <div className="flex flex-wrap items-center gap-2">
                                                <Link
                                                    href={`/customers/${customer.id}`}
                                                    className="inline-flex items-center gap-1 rounded-lg border border-[#26264A] bg-[#0B0B1A] px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:border-violet-500/50"
                                                >
                                                    <ExternalLink className="h-3.5 w-3.5" />
                                                    Detalhes
                                                </Link>
                                                {can_manage_portal && customer.status === 'active' && (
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
                                                {can_archive &&
                                                    (customer.status === 'archived' ? (
                                                        <Form
                                                            method="post"
                                                            action={`/customers/${customer.id}/restore`}
                                                        >
                                                            <button className="inline-flex items-center gap-1 rounded-lg border border-emerald-500/40 px-2.5 py-1.5 text-xs text-emerald-300 hover:bg-emerald-500/10">
                                                                <RotateCcw className="h-3.5 w-3.5" />
                                                                Restaurar
                                                            </button>
                                                        </Form>
                                                    ) : (
                                                        <Form
                                                            method="post"
                                                            action={`/customers/${customer.id}/archive`}
                                                        >
                                                            <button className="inline-flex items-center gap-1 rounded-lg border border-[#26264A] px-2.5 py-1.5 text-xs text-slate-300 hover:border-amber-500/40 hover:text-amber-300">
                                                                <Archive className="h-3.5 w-3.5" />
                                                                Arquivar
                                                            </button>
                                                        </Form>
                                                    ))}
                                                {can_archive && (
                                                    <Form method="delete" action={`/customers/${customer.id}`}>
                                                        <button
                                                            aria-label={`Excluir ${customer.name}`}
                                                            className="inline-flex items-center gap-1 rounded-lg border border-[#26264A] px-2.5 py-1.5 text-xs text-slate-400 hover:border-rose-500/40 hover:text-rose-400"
                                                        >
                                                            <Trash2 className="h-3.5 w-3.5" />
                                                            Excluir
                                                        </button>
                                                    </Form>
                                                )}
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

                    {pagination.last_page > 1 && (
                        <div className="mt-6 flex items-center justify-between text-xs text-slate-400">
                            <span>
                                Página {pagination.page} de {pagination.last_page} ({pagination.total} registros)
                            </span>
                            <div className="flex gap-2">
                                <button
                                    type="button"
                                    disabled={pagination.page <= 1}
                                    onClick={() => applyFilters({ page: pagination.page - 1 })}
                                    className="rounded-lg border border-[#26264A] px-3 py-1.5 text-slate-200 disabled:opacity-40"
                                >
                                    Anterior
                                </button>
                                <button
                                    type="button"
                                    disabled={pagination.page >= pagination.last_page}
                                    onClick={() => applyFilters({ page: pagination.page + 1 })}
                                    className="rounded-lg border border-[#26264A] px-3 py-1.5 text-slate-200 disabled:opacity-40"
                                >
                                    Próxima
                                </button>
                            </div>
                        </div>
                    )}
                </section>
            </div>
        </BackofficeLayout>
    );
}
