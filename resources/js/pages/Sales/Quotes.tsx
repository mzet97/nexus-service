import { Form, Link } from '@inertiajs/react';
import { ArrowRightCircle, ExternalLink, FileDown, Plus } from 'lucide-react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { formatMoney, MoneyInput } from '../../components/nexus/MoneyInput';
import { PageHeader } from '../../components/nexus/PageHeader';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface Quote {
    id: number;
    customer_id: number;
    quote_number?: string | null;
    revision?: number;
    title: string;
    status: string;
    currency?: string;
    total_cents: number;
}

interface Customer {
    id: number;
    name: string;
}

interface Props {
    quotes: Quote[];
    customers: Customer[];
    organization: { name: string };
}

const NEXT_ACTIONS: Record<string, { to: string; label: string }[]> = {
    draft: [
        { to: 'sent', label: 'Enviar ao cliente' },
        { to: 'canceled', label: 'Cancelar' },
    ],
    sent: [
        { to: 'approved', label: 'Aprovar' },
        { to: 'rejected', label: 'Recusar' },
        { to: 'expired', label: 'Expirar' },
    ],
    viewed: [
        { to: 'approved', label: 'Aprovar' },
        { to: 'rejected', label: 'Recusar' },
        { to: 'expired', label: 'Expirar' },
    ],
};

export default function Quotes({ quotes, customers, organization }: Props) {
    const customerMap = new Map(customers.map((c) => [c.id, c.name]));

    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-5xl px-6 py-8">
                <PageHeader
                    title="Orçamentos e propostas"
                    subtitle={`${organization.name} · Editor multi-item com revisões imutáveis, PDF real e conversão atômica em OS.`}
                />

                <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                    <h2 className="text-sm font-semibold text-white">Novo rascunho de orçamento</h2>
                    {customers.length === 0 ? (
                        <p className="mt-3 text-xs text-slate-400">
                            Cadastre pelo menos um cliente antes de emitir propostas.{' '}
                            <Link href="/customers" className="text-violet-400 underline">
                                Ir para Clientes
                            </Link>
                        </p>
                    ) : (
                        <Form method="post" action="/quotes" className="mt-4 grid gap-3 sm:grid-cols-2">
                            {({ errors }) => (
                                <>
                                    <div>
                                        <label className="mb-1 block text-xs text-slate-400" htmlFor="customer_id">
                                            Cliente
                                        </label>
                                        <select
                                            id="customer_id"
                                            name="customer_id"
                                            required
                                            className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white focus:ring-2 focus:ring-violet-500 focus:outline-none"
                                        >
                                            {customers.map((c) => (
                                                <option key={c.id} value={c.id}>
                                                    {c.name}
                                                </option>
                                            ))}
                                        </select>
                                    </div>
                                    <div>
                                        <label className="mb-1 block text-xs text-slate-400" htmlFor="title">
                                            Título da proposta
                                        </label>
                                        <input
                                            id="title"
                                            name="title"
                                            required
                                            placeholder="Ex.: Instalação de 16 câmeras IP 4K"
                                            className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500 focus:ring-2 focus:ring-violet-500 focus:outline-none"
                                        />
                                        {errors.title && <p className="mt-1 text-xs text-rose-400">{errors.title}</p>}
                                    </div>
                                    <div className="sm:col-span-2">
                                        <label className="mb-1 block text-xs text-slate-400" htmlFor="item_description">
                                            Descrição do serviço / equipamento inicial
                                        </label>
                                        <input
                                            id="item_description"
                                            name="item_description"
                                            required
                                            placeholder="Ex.: Câmera IP Bullet 4K com instalação e configuração"
                                            className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500 focus:ring-2 focus:ring-violet-500 focus:outline-none"
                                        />
                                    </div>
                                    <div>
                                        <label className="mb-1 block text-xs text-slate-400" htmlFor="quantity">
                                            Quantidade
                                        </label>
                                        <input
                                            id="quantity"
                                            name="quantity"
                                            type="number"
                                            min="1"
                                            defaultValue="1"
                                            className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 font-mono text-sm text-white focus:ring-2 focus:ring-violet-500 focus:outline-none"
                                        />
                                    </div>
                                    <div>
                                        <label
                                            className="mb-1 block text-xs text-slate-400"
                                            htmlFor="unit_price_display"
                                        >
                                            Valor unitário (R$)
                                        </label>
                                        <MoneyInput
                                            id="unit_price_display"
                                            name="unit_price_cents"
                                            placeholder="150,00"
                                            required
                                        />
                                    </div>
                                    <div className="sm:col-span-2">
                                        <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                            <Plus className="h-4 w-4" />
                                            Criar rascunho
                                        </button>
                                    </div>
                                </>
                            )}
                        </Form>
                    )}
                </section>

                <section className="mt-8">
                    {quotes.length === 0 ? (
                        <EmptyState
                            title="Nenhum orçamento criado ainda"
                            description="Crie uma proposta acima, adicione múltiplos itens no editor e baixe o PDF comercial."
                        />
                    ) : (
                        <ul className="space-y-3">
                            {quotes.map((quote) => (
                                <li
                                    key={quote.id}
                                    className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#26264A] bg-[#121226] p-4"
                                >
                                    <div>
                                        <div className="flex flex-wrap items-center gap-2">
                                            <span className="font-mono text-xs text-violet-300">
                                                {quote.quote_number ?? `ORC-${quote.id}`} · Rev. {quote.revision ?? 1}
                                            </span>
                                            <Link
                                                href={`/quotes/${quote.id}`}
                                                className="font-semibold text-white hover:text-violet-300 hover:underline"
                                            >
                                                {quote.title}
                                            </Link>
                                            <StatusBadge status={quote.status} />
                                        </div>
                                        <p className="mt-1 text-xs text-slate-400">
                                            {customerMap.get(quote.customer_id) ?? `Cliente #${quote.customer_id}`} ·{' '}
                                            <span className="font-mono text-slate-200 tabular-nums">
                                                {formatMoney(quote.total_cents, quote.currency ?? 'BRL')}
                                            </span>
                                        </p>
                                    </div>
                                    <div className="flex flex-wrap items-center gap-2">
                                        <Link
                                            href={`/quotes/${quote.id}`}
                                            className="inline-flex items-center gap-1 rounded-lg border border-[#26264A] bg-[#0B0B1A] px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:border-violet-500/50"
                                        >
                                            <ExternalLink className="h-3.5 w-3.5" />
                                            Abrir editor
                                        </Link>
                                        <a
                                            href={`/quotes/${quote.id}/pdf`}
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            className="inline-flex items-center gap-1 rounded-lg border border-[#26264A] bg-[#0B0B1A] px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:border-violet-500/50"
                                        >
                                            <FileDown className="h-3.5 w-3.5" />
                                            PDF
                                        </a>
                                        {(NEXT_ACTIONS[quote.status] ?? []).map((action) => (
                                            <Form
                                                key={action.to}
                                                method="post"
                                                action={`/quotes/${quote.id}/transition`}
                                            >
                                                <input type="hidden" name="to" value={action.to} />
                                                <button className="rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-1.5 text-xs font-medium text-slate-200 hover:border-violet-500/50">
                                                    {action.label}
                                                </button>
                                            </Form>
                                        ))}
                                        {quote.status === 'approved' && (
                                            <Form method="post" action={`/quotes/${quote.id}/convert`}>
                                                <button className="inline-flex items-center gap-1.5 rounded-lg bg-violet-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-violet-500">
                                                    <ArrowRightCircle className="h-3.5 w-3.5" />
                                                    Converter em OS
                                                </button>
                                            </Form>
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
