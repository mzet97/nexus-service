import { Form } from '@inertiajs/react';
import { Check, ClipboardList, FileDown, FileSpreadsheet, X } from 'lucide-react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { formatMoney } from '../../components/nexus/MoneyInput';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import PortalLayout from '../../layouts/PortalLayout';

interface Quote {
    id: number;
    quote_number?: string | null;
    revision?: number;
    title: string;
    status: string;
    currency?: string;
    total_cents: number;
}

interface Order {
    id: number;
    title: string;
    status: string;
    scheduled_for: string | null;
    timezone?: string;
}

interface Props {
    customer: { name: string };
    quotes: Quote[];
    orders: Order[];
}

/**
 * Surface D — Customer Portal (SPEC-016 / SPEC-032):
 * Authenticated exclusively via the isolated `HttpOnly` PortalSession cookie
 * (no secrets in URLs or form actions).
 */
export default function PortalShow({ customer, quotes, orders }: Props) {
    return (
        <PortalLayout customerName={customer.name}>
            <section>
                <h2 className="flex items-center gap-2 text-base font-semibold text-slate-900">
                    <FileSpreadsheet className="h-4 w-4 text-blue-700" />
                    Propostas comerciais
                </h2>
                <div className="mt-3">
                    {quotes.length === 0 ? (
                        <EmptyState
                            surface="light"
                            title="Nenhuma proposta enviada"
                            description="Quando seu prestador enviar um orçamento, ele aparecerá aqui para análise e aprovação."
                        />
                    ) : (
                        <ul className="space-y-3">
                            {quotes.map((quote) => (
                                <li
                                    key={quote.id}
                                    className="rounded-2xl border border-slate-200 bg-white p-5 shadow-sm"
                                >
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <div>
                                            <span className="font-semibold text-slate-900">{quote.title}</span>
                                            {quote.quote_number && (
                                                <span className="ml-2 font-mono text-xs text-slate-500">
                                                    {quote.quote_number} · Rev. {quote.revision ?? 1}
                                                </span>
                                            )}
                                        </div>
                                        <StatusBadge status={quote.status} surface="light" />
                                    </div>
                                    <div className="mt-2 flex flex-wrap items-center justify-between gap-2">
                                        <p className="font-mono text-sm text-slate-600 tabular-nums">
                                            Total: {formatMoney(quote.total_cents, quote.currency ?? 'BRL')}
                                        </p>
                                        <a
                                            href={`/portal/quotes/${quote.id}/pdf`}
                                            target="_blank"
                                            rel="noopener noreferrer"
                                            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50"
                                        >
                                            <FileDown className="h-3.5 w-3.5" />
                                            Baixar PDF
                                        </a>
                                    </div>
                                    {(quote.status === 'sent' || quote.status === 'viewed') && (
                                        <div className="mt-4 flex flex-wrap gap-2">
                                            <Form method="post" action={`/portal/quotes/${quote.id}/decide`}>
                                                <input type="hidden" name="decision" value="approved" />
                                                <button className="inline-flex min-h-11 items-center gap-1.5 rounded-xl bg-emerald-600 px-4 py-2 text-sm font-semibold text-white hover:bg-emerald-700">
                                                    <Check className="h-4 w-4" />
                                                    Aprovar proposta
                                                </button>
                                            </Form>
                                            <Form method="post" action={`/portal/quotes/${quote.id}/decide`}>
                                                <input type="hidden" name="decision" value="rejected" />
                                                <button className="inline-flex min-h-11 items-center gap-1.5 rounded-xl border border-slate-300 bg-white px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50">
                                                    <X className="h-4 w-4" />
                                                    Recusar
                                                </button>
                                            </Form>
                                        </div>
                                    )}
                                </li>
                            ))}
                        </ul>
                    )}
                </div>
            </section>

            <section>
                <h2 className="flex items-center gap-2 text-base font-semibold text-slate-900">
                    <ClipboardList className="h-4 w-4 text-blue-700" />
                    Ordens de serviço
                </h2>
                <div className="mt-3">
                    {orders.length === 0 ? (
                        <EmptyState
                            surface="light"
                            title="Nenhuma ordem de serviço registrada"
                            description="O histórico e andamento dos atendimentos técnicos aparecerão aqui."
                        />
                    ) : (
                        <ul className="divide-y divide-slate-100 rounded-2xl border border-slate-200 bg-white shadow-sm">
                            {orders.map((order) => (
                                <li
                                    key={order.id}
                                    className="flex flex-wrap items-center justify-between gap-2 px-5 py-4"
                                >
                                    <div>
                                        <p className="text-sm font-medium text-slate-900">{order.title}</p>
                                        {order.scheduled_for && (
                                            <p className="text-xs text-slate-500">
                                                Previsão: {order.scheduled_for}
                                                {order.timezone ? ` (${order.timezone})` : ''}
                                            </p>
                                        )}
                                    </div>
                                    <StatusBadge status={order.status} surface="light" />
                                </li>
                            ))}
                        </ul>
                    )}
                </div>
            </section>
        </PortalLayout>
    );
}
