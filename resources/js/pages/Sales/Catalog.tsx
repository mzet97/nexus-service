import { Form } from '@inertiajs/react';
import { Package, Plus, Power, Trash2, Wrench } from 'lucide-react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { formatMoney, MoneyInput } from '../../components/nexus/MoneyInput';
import { PageHeader } from '../../components/nexus/PageHeader';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface CatalogItem {
    id: number;
    kind: string;
    sku: string | null;
    name: string;
    description: string | null;
    unit: string;
    cost_cents: number;
    price_cents: number;
    currency: string;
    margin_bps: number | null;
    estimated_minutes: number | null;
    track_inventory: boolean;
    active: boolean;
}

interface Props {
    items: CatalogItem[];
    can_edit: boolean;
    organization: { name: string };
}

export default function Catalog({ items, can_edit, organization }: Props) {
    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-5xl px-6 py-8">
                <PageHeader
                    title="Catálogo de produtos e serviços"
                    subtitle={`${organization.name} · Padronize preços, custos, unidades e margens para montar orçamentos rapidamente.`}
                />

                {can_edit && (
                    <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="text-sm font-semibold text-white">Novo item de catálogo</h2>
                        <Form method="post" action="/catalog" className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="cat_kind">
                                    Tipo
                                </label>
                                <select
                                    id="cat_kind"
                                    name="kind"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="service">Serviço</option>
                                    <option value="product">Produto / Equipamento</option>
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="cat_sku">
                                    Código / SKU (opcional)
                                </label>
                                <input
                                    id="cat_sku"
                                    name="sku"
                                    placeholder="Ex.: CAM-IP4K-01"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 font-mono text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="cat_unit">
                                    Unidade
                                </label>
                                <input
                                    id="cat_unit"
                                    name="unit"
                                    defaultValue="un"
                                    placeholder="un, h, m, kit"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div className="sm:col-span-2 lg:col-span-3">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="cat_name">
                                    Nome do item
                                </label>
                                <input
                                    id="cat_name"
                                    name="name"
                                    required
                                    placeholder="Ex.: Câmera IP Bullet 4K com instalação"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="cat_cost">
                                    Custo unitário (R$)
                                </label>
                                <MoneyInput id="cat_cost" name="cost_cents" placeholder="120,00" />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="cat_price">
                                    Preço de venda (R$)
                                </label>
                                <MoneyInput id="cat_price" name="price_cents" placeholder="250,00" required />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="cat_min">
                                    Tempo estimado (min)
                                </label>
                                <input
                                    id="cat_min"
                                    name="estimated_minutes"
                                    type="number"
                                    min="0"
                                    placeholder="60"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 font-mono text-sm text-white"
                                />
                            </div>
                            <div className="sm:col-span-2 lg:col-span-3">
                                <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                    <Plus className="h-4 w-4" />
                                    Adicionar ao catálogo
                                </button>
                            </div>
                        </Form>
                    </section>
                )}

                <section className="mt-8">
                    {items.length === 0 ? (
                        <EmptyState
                            title="Catálogo vazio"
                            description="Cadastre seus serviços e equipamentos padrão acima para selecioná-los nos orçamentos."
                        />
                    ) : (
                        <div className="overflow-x-auto rounded-xl border border-[#26264A] bg-[#121226]">
                            <table className="w-full text-left text-sm">
                                <thead className="border-b border-[#26264A] text-xs text-slate-400 uppercase">
                                    <tr>
                                        <th className="px-4 py-3">Item</th>
                                        <th className="px-4 py-3">Tipo</th>
                                        <th className="px-4 py-3">Custo</th>
                                        <th className="px-4 py-3">Preço</th>
                                        <th className="px-4 py-3">Margem</th>
                                        <th className="px-4 py-3">Status</th>
                                        {can_edit && <th className="px-4 py-3 text-right">Ações</th>}
                                    </tr>
                                </thead>
                                <tbody className="divide-y divide-[#26264A]">
                                    {items.map((item) => (
                                        <tr key={item.id}>
                                            <td className="px-4 py-3">
                                                <div className="flex items-center gap-2">
                                                    {item.kind === 'product' ? (
                                                        <Package className="h-4 w-4 text-sky-400" />
                                                    ) : (
                                                        <Wrench className="h-4 w-4 text-violet-400" />
                                                    )}
                                                    <div>
                                                        <p className="font-medium text-white">{item.name}</p>
                                                        <p className="font-mono text-[11px] text-slate-400">
                                                            {item.sku ? `${item.sku} · ` : ''}
                                                            Unid: {item.unit}
                                                        </p>
                                                    </div>
                                                </div>
                                            </td>
                                            <td className="px-4 py-3 text-xs text-slate-300">
                                                {item.kind === 'product' ? 'Produto' : 'Serviço'}
                                            </td>
                                            <td className="px-4 py-3 font-mono text-xs text-slate-400 tabular-nums">
                                                {formatMoney(item.cost_cents, item.currency)}
                                            </td>
                                            <td className="px-4 py-3 font-mono text-xs font-medium text-white tabular-nums">
                                                {formatMoney(item.price_cents, item.currency)}
                                            </td>
                                            <td className="px-4 py-3 font-mono text-xs text-emerald-300 tabular-nums">
                                                {item.margin_bps !== null
                                                    ? `${(item.margin_bps / 100).toFixed(1)}%`
                                                    : '—'}
                                            </td>
                                            <td className="px-4 py-3">
                                                <span
                                                    className={`rounded-full px-2 py-0.5 text-[11px] font-medium ${
                                                        item.active
                                                            ? 'bg-emerald-500/15 text-emerald-300'
                                                            : 'bg-slate-800 text-slate-400'
                                                    }`}
                                                >
                                                    {item.active ? 'Ativo' : 'Inativo'}
                                                </span>
                                            </td>
                                            {can_edit && (
                                                <td className="px-4 py-3 text-right">
                                                    <div className="inline-flex items-center gap-1.5">
                                                        <Form method="post" action={`/catalog/${item.id}/toggle`}>
                                                            <button
                                                                aria-label={`Alternar status ${item.name}`}
                                                                className="rounded-lg border border-[#26264A] p-1.5 text-slate-300 hover:border-violet-500/50"
                                                            >
                                                                <Power className="h-3.5 w-3.5" />
                                                            </button>
                                                        </Form>
                                                        <Form method="delete" action={`/catalog/${item.id}`}>
                                                            <button
                                                                aria-label={`Remover ${item.name}`}
                                                                className="rounded-lg border border-[#26264A] p-1.5 text-slate-400 hover:border-rose-500/50 hover:text-rose-400"
                                                            >
                                                                <Trash2 className="h-3.5 w-3.5" />
                                                            </button>
                                                        </Form>
                                                    </div>
                                                </td>
                                            )}
                                        </tr>
                                    ))}
                                </tbody>
                            </table>
                        </div>
                    )}
                </section>
            </div>
        </BackofficeLayout>
    );
}
