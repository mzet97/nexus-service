import { Form, Link } from '@inertiajs/react';
import { ArrowLeft, ArrowRightCircle, CopyPlus, FileDown, Lock, Plus, Save, Send, Trash2 } from 'lucide-react';
import { useState } from 'react';

import { formatMoney, MoneyInput } from '../../components/nexus/MoneyInput';
import { PageHeader } from '../../components/nexus/PageHeader';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface Quote {
    id: number;
    customer_id: number;
    quote_number: string | null;
    service_location_id: number | null;
    revision: number;
    parent_quote_id: number | null;
    title: string;
    status: string;
    currency: string;
    subtotal_cents: number;
    discount_cents: number;
    cost_total_cents: number;
    total_cents: number;
    valid_until: string | null;
    payment_terms: string | null;
    execution_deadline: string | null;
    notes: string | null;
    terms: string | null;
    approval_channel: string | null;
}

interface QuoteItem {
    id: number;
    kind: string;
    description: string;
    unit: string;
    quantity: number;
    unit_cost_cents: number;
    unit_price_cents: number;
    discount_cents: number;
}

interface CatalogItem {
    id: number;
    kind: string;
    sku: string | null;
    name: string;
    unit: string;
    cost_cents: number;
    price_cents: number;
}

interface Props {
    quote: Quote;
    customer: { id: number; name: string; document: string | null } | null;
    items: QuoteItem[];
    locations: { id: number; label: string; address: string }[];
    catalog_items: CatalogItem[];
    revisions: { id: number; revision: number; status: string; total_cents: number }[];
    margin_bps: number | null;
    can_edit: boolean;
    can_send: boolean;
    can_approve: boolean;
    can_convert: boolean;
    organization: { name: string };
}

export default function QuoteEditor({
    quote,
    customer,
    items,
    locations,
    catalog_items,
    revisions,
    margin_bps,
    can_edit,
    can_send,
    can_approve,
    can_convert,
    organization,
}: Props) {
    const isDraft = quote.status === 'draft';
    const [selectedCatalogId, setSelectedCatalogId] = useState<string>('');
    const selectedCatalog = catalog_items.find((c) => String(c.id) === selectedCatalogId);

    const qnum = quote.quote_number ?? `ORC-${quote.id}`;

    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-6xl px-6 py-8">
                <Link
                    href="/quotes"
                    className="mb-4 inline-flex items-center gap-1.5 text-xs text-slate-400 hover:text-white"
                >
                    <ArrowLeft className="h-3.5 w-3.5" />
                    Voltar para Orçamentos
                </Link>

                <PageHeader
                    title={`${qnum} · ${quote.title}`}
                    subtitle={`${organization.name} · Revisão ${quote.revision}${customer ? ` · Cliente: ${customer.name}` : ''}`}
                    actions={
                        <>
                            <StatusBadge status={quote.status} />
                            <a
                                href={`/quotes/${quote.id}/pdf`}
                                target="_blank"
                                rel="noopener noreferrer"
                                className="inline-flex items-center gap-1.5 rounded-lg border border-[#26264A] bg-[#121226] px-3 py-2 text-xs font-medium text-slate-200 hover:bg-[#1A1A35]"
                            >
                                <FileDown className="h-3.5 w-3.5" />
                                Baixar PDF
                            </a>
                            {isDraft && can_send && items.length > 0 && (
                                <Form method="post" action={`/quotes/${quote.id}/transition`}>
                                    <input type="hidden" name="to" value="sent" />
                                    <button className="inline-flex items-center gap-1.5 rounded-lg bg-blue-600 px-3 py-2 text-xs font-semibold text-white hover:bg-blue-500">
                                        <Send className="h-3.5 w-3.5" />
                                        Enviar ao cliente
                                    </button>
                                </Form>
                            )}
                            {(quote.status === 'sent' || quote.status === 'viewed') && can_approve && (
                                <Form method="post" action={`/quotes/${quote.id}/transition`}>
                                    <input type="hidden" name="to" value="approved" />
                                    <button className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-600 px-3 py-2 text-xs font-semibold text-white hover:bg-emerald-500">
                                        Aprovar internamente
                                    </button>
                                </Form>
                            )}
                            {quote.status === 'approved' && can_convert && (
                                <Form method="post" action={`/quotes/${quote.id}/convert`}>
                                    <button className="inline-flex items-center gap-1.5 rounded-lg bg-violet-600 px-3 py-2 text-xs font-semibold text-white hover:bg-violet-500">
                                        <ArrowRightCircle className="h-3.5 w-3.5" />
                                        Converter em OS
                                    </button>
                                </Form>
                            )}
                            {!isDraft && can_edit && (
                                <Form method="post" action={`/quotes/${quote.id}/revise`}>
                                    <button className="inline-flex items-center gap-1.5 rounded-lg border border-violet-500/40 bg-violet-600/15 px-3 py-2 text-xs font-medium text-violet-200 hover:bg-violet-600/30">
                                        <CopyPlus className="h-3.5 w-3.5" />
                                        Criar revisão {quote.revision + 1}
                                    </button>
                                </Form>
                            )}
                        </>
                    }
                />

                {!isDraft && (
                    <div className="mt-5 flex items-center gap-2 rounded-xl border border-amber-500/30 bg-amber-500/10 px-4 py-3 text-xs text-amber-200">
                        <Lock className="h-4 w-4 shrink-0" />
                        <span>
                            Esta versão da proposta é imutável após sair do rascunho. Para alterar itens ou valores,
                            crie uma nova revisão preservando o histórico comercial.
                        </span>
                    </div>
                )}

                <div className="mt-6 grid gap-6 lg:grid-cols-3">
                    <div className="space-y-6 lg:col-span-2">
                        <section className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                            <h2 className="text-sm font-semibold text-white">Itens da proposta ({items.length})</h2>
                            <div className="mt-4 overflow-x-auto">
                                <table className="w-full text-left text-sm">
                                    <thead className="border-b border-[#26264A] text-xs text-slate-400 uppercase">
                                        <tr>
                                            <th className="py-2 pr-3">Descrição</th>
                                            <th className="px-2 py-2 text-right">Qtd</th>
                                            <th className="px-2 py-2 text-right">Unitário</th>
                                            <th className="px-2 py-2 text-right">Total</th>
                                            {isDraft && can_edit && <th className="py-2 pl-2 text-right">Ação</th>}
                                        </tr>
                                    </thead>
                                    <tbody className="divide-y divide-[#26264A]">
                                        {items.map((item) => {
                                            const net = Math.max(
                                                0,
                                                item.quantity * item.unit_price_cents - item.discount_cents,
                                            );
                                            return (
                                                <tr key={item.id}>
                                                    <td className="py-3 pr-3">
                                                        <p className="font-medium text-white">{item.description}</p>
                                                        <p className="text-[11px] text-slate-400">
                                                            {item.kind === 'product' ? 'Produto' : 'Serviço'} · Unid:{' '}
                                                            {item.unit}
                                                            {item.discount_cents > 0
                                                                ? ` · Desc: -${formatMoney(item.discount_cents, quote.currency)}`
                                                                : ''}
                                                        </p>
                                                    </td>
                                                    <td className="px-2 py-3 text-right font-mono text-xs text-slate-300">
                                                        {item.quantity}
                                                    </td>
                                                    <td className="px-2 py-3 text-right font-mono text-xs text-slate-300">
                                                        {formatMoney(item.unit_price_cents, quote.currency)}
                                                    </td>
                                                    <td className="px-2 py-3 text-right font-mono text-xs font-medium text-white">
                                                        {formatMoney(net, quote.currency)}
                                                    </td>
                                                    {isDraft && can_edit && (
                                                        <td className="py-3 pl-2 text-right">
                                                            <Form
                                                                method="delete"
                                                                action={`/quotes/${quote.id}/items/${item.id}`}
                                                            >
                                                                <button
                                                                    aria-label={`Remover ${item.description}`}
                                                                    className="rounded-lg border border-[#26264A] p-1.5 text-slate-400 hover:border-rose-500/50 hover:text-rose-400"
                                                                >
                                                                    <Trash2 className="h-3.5 w-3.5" />
                                                                </button>
                                                            </Form>
                                                        </td>
                                                    )}
                                                </tr>
                                            );
                                        })}
                                    </tbody>
                                </table>
                            </div>

                            {isDraft && can_edit && (
                                <Form
                                    method="post"
                                    action={`/quotes/${quote.id}/items`}
                                    className="mt-5 grid gap-3 border-t border-[#26264A] pt-4 sm:grid-cols-2"
                                >
                                    <div className="sm:col-span-2">
                                        <label className="mb-1 block text-xs text-slate-400" htmlFor="add_catalog">
                                            Selecionar do catálogo (opcional)
                                        </label>
                                        <select
                                            id="add_catalog"
                                            name="catalog_item_id"
                                            value={selectedCatalogId}
                                            onChange={(e) => setSelectedCatalogId(e.target.value)}
                                            className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                        >
                                            <option value="">— Item personalizado —</option>
                                            {catalog_items.map((c) => (
                                                <option key={c.id} value={c.id}>
                                                    {c.name} ({formatMoney(c.price_cents)} / {c.unit})
                                                </option>
                                            ))}
                                        </select>
                                    </div>
                                    <div className="sm:col-span-2">
                                        <label className="mb-1 block text-xs text-slate-400" htmlFor="add_desc">
                                            Descrição do item
                                        </label>
                                        <input
                                            id="add_desc"
                                            name="description"
                                            key={selectedCatalog?.id ?? 'custom-desc'}
                                            defaultValue={selectedCatalog?.name ?? ''}
                                            required={!selectedCatalog}
                                            placeholder="Ex.: Cabo coaxial blindado 100m"
                                            className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                        />
                                    </div>
                                    <div>
                                        <label className="mb-1 block text-xs text-slate-400" htmlFor="add_qty">
                                            Quantidade
                                        </label>
                                        <input
                                            id="add_qty"
                                            name="quantity"
                                            type="number"
                                            min="1"
                                            defaultValue="1"
                                            className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 font-mono text-sm text-white"
                                        />
                                    </div>
                                    <div>
                                        <label className="mb-1 block text-xs text-slate-400" htmlFor="add_price">
                                            Preço unitário (R$)
                                        </label>
                                        <MoneyInput
                                            key={selectedCatalog?.id ?? 'custom-price'}
                                            id="add_price"
                                            name="unit_price_cents"
                                            defaultCents={selectedCatalog?.price_cents ?? 0}
                                            required
                                        />
                                    </div>
                                    <div>
                                        <label className="mb-1 block text-xs text-slate-400" htmlFor="add_cost">
                                            Custo unitário interno (R$)
                                        </label>
                                        <MoneyInput
                                            key={selectedCatalog?.id ?? 'custom-cost'}
                                            id="add_cost"
                                            name="unit_cost_cents"
                                            defaultCents={selectedCatalog?.cost_cents ?? 0}
                                        />
                                    </div>
                                    <div>
                                        <label className="mb-1 block text-xs text-slate-400" htmlFor="add_disc">
                                            Desconto no item (R$)
                                        </label>
                                        <MoneyInput id="add_disc" name="discount_cents" placeholder="0,00" />
                                    </div>
                                    <div className="sm:col-span-2">
                                        <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-xs font-semibold text-white hover:bg-violet-500">
                                            <Plus className="h-4 w-4" />
                                            Adicionar item
                                        </button>
                                    </div>
                                </Form>
                            )}
                        </section>

                        <section className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                            <h2 className="text-sm font-semibold text-white">Condições comerciais e termos</h2>
                            <Form
                                method="post"
                                action={`/quotes/${quote.id}`}
                                className="mt-4 grid gap-3 sm:grid-cols-2"
                            >
                                <div className="sm:col-span-2">
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="hdr_title">
                                        Título da proposta
                                    </label>
                                    <input
                                        id="hdr_title"
                                        name="title"
                                        required
                                        disabled={!isDraft || !can_edit}
                                        defaultValue={quote.title}
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white disabled:opacity-60"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="hdr_loc">
                                        Local de atendimento
                                    </label>
                                    <select
                                        id="hdr_loc"
                                        name="service_location_id"
                                        disabled={!isDraft || !can_edit}
                                        defaultValue={quote.service_location_id ?? ''}
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white disabled:opacity-60"
                                    >
                                        <option value="">— Não especificado —</option>
                                        {locations.map((l) => (
                                            <option key={l.id} value={l.id}>
                                                {l.label} — {l.address}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="hdr_disc">
                                        Desconto comercial global (R$)
                                    </label>
                                    <MoneyInput
                                        id="hdr_disc"
                                        name="discount_cents"
                                        defaultCents={quote.discount_cents}
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="hdr_valid">
                                        Validade
                                    </label>
                                    <input
                                        id="hdr_valid"
                                        name="valid_until"
                                        type="date"
                                        disabled={!isDraft || !can_edit}
                                        defaultValue={quote.valid_until ?? ''}
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white disabled:opacity-60"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="hdr_exec">
                                        Prazo de execução
                                    </label>
                                    <input
                                        id="hdr_exec"
                                        name="execution_deadline"
                                        disabled={!isDraft || !can_edit}
                                        defaultValue={quote.execution_deadline ?? ''}
                                        placeholder="Ex.: 5 dias úteis após aprovação"
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white disabled:opacity-60"
                                    />
                                </div>
                                <div className="sm:col-span-2">
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="hdr_pay">
                                        Condições de pagamento
                                    </label>
                                    <input
                                        id="hdr_pay"
                                        name="payment_terms"
                                        disabled={!isDraft || !can_edit}
                                        defaultValue={quote.payment_terms ?? ''}
                                        placeholder="Ex.: 50% na aprovação via Pix e 50% na entrega"
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white disabled:opacity-60"
                                    />
                                </div>
                                <div className="sm:col-span-2">
                                    <label className="mb-1 block text-xs text-slate-400" htmlFor="hdr_terms">
                                        Termos e garantia
                                    </label>
                                    <textarea
                                        id="hdr_terms"
                                        name="terms"
                                        rows={2}
                                        disabled={!isDraft || !can_edit}
                                        defaultValue={quote.terms ?? ''}
                                        placeholder="Garantia de 12 meses nos equipamentos e 90 dias na instalação."
                                        className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white disabled:opacity-60"
                                    />
                                </div>
                                {isDraft && can_edit && (
                                    <div className="sm:col-span-2">
                                        <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-xs font-semibold text-white hover:bg-violet-500">
                                            <Save className="h-4 w-4" />
                                            Salvar condições
                                        </button>
                                    </div>
                                )}
                            </Form>
                        </section>
                    </div>

                    <aside className="space-y-4">
                        <div className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                            <h2 className="text-sm font-semibold text-white">Resumo financeiro</h2>
                            <dl className="mt-4 space-y-2.5 text-sm">
                                <div className="flex justify-between text-slate-400">
                                    <dt>Subtotal</dt>
                                    <dd className="font-mono text-slate-200">
                                        {formatMoney(
                                            quote.subtotal_cents > 0 ? quote.subtotal_cents : quote.total_cents,
                                            quote.currency,
                                        )}
                                    </dd>
                                </div>
                                <div className="flex justify-between text-slate-400">
                                    <dt>Desconto global</dt>
                                    <dd className="font-mono text-rose-300">
                                        -{formatMoney(quote.discount_cents, quote.currency)}
                                    </dd>
                                </div>
                                <div className="flex justify-between border-t border-[#26264A] pt-2.5 text-base font-semibold text-white">
                                    <dt>Total</dt>
                                    <dd className="font-mono">{formatMoney(quote.total_cents, quote.currency)}</dd>
                                </div>
                            </dl>

                            <div className="mt-5 rounded-lg border border-[#26264A] bg-[#0B0B1A] p-3 text-xs">
                                <p className="font-semibold text-slate-300">
                                    Visão interna (nunca exibida no PDF/portal)
                                </p>
                                <div className="mt-2 flex justify-between text-slate-400">
                                    <span>Custo total estimado</span>
                                    <span className="font-mono text-slate-200">
                                        {formatMoney(quote.cost_total_cents, quote.currency)}
                                    </span>
                                </div>
                                <div className="mt-1 flex justify-between text-slate-400">
                                    <span>Margem estimada</span>
                                    <span className="font-mono font-semibold text-emerald-300">
                                        {margin_bps !== null ? `${(margin_bps / 100).toFixed(1)}%` : '—'}
                                    </span>
                                </div>
                            </div>
                        </div>

                        {revisions.length > 0 && (
                            <div className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                                <h2 className="text-sm font-semibold text-white">Revisões relacionadas</h2>
                                <ul className="mt-3 space-y-2 text-xs">
                                    {revisions.map((rev) => (
                                        <li key={rev.id} className="flex items-center justify-between">
                                            <Link
                                                href={`/quotes/${rev.id}`}
                                                className="text-violet-300 hover:underline"
                                            >
                                                Revisão {rev.revision}
                                            </Link>
                                            <StatusBadge status={rev.status} />
                                        </li>
                                    ))}
                                </ul>
                            </div>
                        )}
                    </aside>
                </div>
            </div>
        </BackofficeLayout>
    );
}
