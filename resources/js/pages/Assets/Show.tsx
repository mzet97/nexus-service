import { Form, Link } from '@inertiajs/react';
import { ArrowLeft, CalendarClock, ClipboardList, QrCode, ShieldCheck } from 'lucide-react';

import { PageHeader } from '../../components/nexus/PageHeader';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface Props {
    asset: {
        id: number;
        asset_tag: string;
        qr_code: string;
        qr_path: string;
        qr_svg_url: string;
        category: string;
        name: string;
        manufacturer: string | null;
        model: string | null;
        serial_number: string | null;
        installed_at: string | null;
        warranty_until: string | null;
        status: string;
        notes: string | null;
        customer_name: string;
        location_label: string | null;
    };
    work_orders: { id: number; order_number: string; title: string; status: string; scheduled_for: string | null }[];
    preventive_plans: { id: number; title: string; frequency_days: number; next_run_on: string; active: boolean }[];
    can_manage: boolean;
}

export default function AssetShow({ asset, work_orders, preventive_plans, can_manage }: Props) {
    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-5xl px-6 py-8">
                <Link
                    href="/assets"
                    className="mb-4 inline-flex items-center gap-1.5 text-xs font-medium text-slate-400 hover:text-white"
                >
                    <ArrowLeft className="h-3.5 w-3.5" />
                    Voltar para equipamentos
                </Link>

                <PageHeader
                    title={`${asset.asset_tag} · ${asset.name}`}
                    subtitle={`${asset.customer_name}${asset.location_label ? ` · ${asset.location_label}` : ''}`}
                    actions={<StatusBadge status={asset.status} />}
                />

                <div className="mt-6 grid gap-6 lg:grid-cols-3">
                    <section className="rounded-xl border border-[#26264A] bg-[#121226] p-5 lg:col-span-2">
                        <h2 className="text-sm font-semibold text-white">Especificações técnicas</h2>
                        <dl className="mt-4 grid gap-3 text-xs sm:grid-cols-2">
                            <div className="rounded-lg bg-[#0B0B1A] p-3">
                                <dt className="text-slate-400">Fabricante / Modelo</dt>
                                <dd className="mt-1 font-medium text-white">
                                    {[asset.manufacturer, asset.model].filter(Boolean).join(' ') || 'Não informado'}
                                </dd>
                            </div>
                            <div className="rounded-lg bg-[#0B0B1A] p-3">
                                <dt className="text-slate-400">Número de série</dt>
                                <dd className="mt-1 font-mono font-medium text-white">
                                    {asset.serial_number ?? 'Não informado'}
                                </dd>
                            </div>
                            <div className="rounded-lg bg-[#0B0B1A] p-3">
                                <dt className="text-slate-400">Instalação</dt>
                                <dd className="mt-1 font-medium text-white">{asset.installed_at ?? 'Não informada'}</dd>
                            </div>
                            <div className="rounded-lg bg-[#0B0B1A] p-3">
                                <dt className="text-slate-400">Garantia até</dt>
                                <dd className="mt-1 font-medium text-white">
                                    {asset.warranty_until ?? 'Sem garantia registrada'}
                                </dd>
                            </div>
                        </dl>

                        {can_manage && (
                            <div className="mt-5 flex flex-wrap gap-2 border-t border-[#26264A] pt-4">
                                {[
                                    { value: 'active', label: 'Marcar como Ativo' },
                                    { value: 'maintenance', label: 'Em manutenção' },
                                    { value: 'retired', label: 'Desativar / Baixar' },
                                ].map((btn) => (
                                    <Form key={btn.value} method="post" action={`/assets/${asset.id}/status`}>
                                        <input type="hidden" name="status" value={btn.value} />
                                        <button
                                            disabled={asset.status === btn.value}
                                            className="rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-1.5 text-xs font-medium text-slate-200 hover:border-violet-500/50 disabled:opacity-40"
                                        >
                                            {btn.label}
                                        </button>
                                    </Form>
                                ))}
                            </div>
                        )}
                    </section>

                    <section className="flex flex-col items-center rounded-xl border border-[#26264A] bg-[#121226] p-5 text-center">
                        <h2 className="flex items-center gap-1.5 text-sm font-semibold text-white">
                            <QrCode className="h-4 w-4 text-violet-400" />
                            Etiqueta QR autorizada
                        </h2>
                        <div className="mt-4 rounded-xl bg-white p-3">
                            <img
                                src={asset.qr_svg_url}
                                alt={`QR Code ${asset.asset_tag}`}
                                width={180}
                                height={180}
                                className="block"
                            />
                        </div>
                        <p className="mt-3 font-mono text-xs text-violet-300">{asset.asset_tag}</p>
                        <p className="mt-1 flex items-center gap-1 text-[11px] text-slate-400">
                            <ShieldCheck className="h-3.5 w-3.5 text-emerald-400" />
                            Acesso autenticado e restrito à empresa
                        </p>
                        <a
                            href={asset.qr_svg_url}
                            download={`${asset.asset_tag}.svg`}
                            className="mt-3 rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-1.5 text-xs font-medium text-slate-200 hover:border-violet-500/50"
                        >
                            Baixar etiqueta SVG
                        </a>
                    </section>
                </div>

                <div className="mt-6 grid gap-6 md:grid-cols-2">
                    <section className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
                            <ClipboardList className="h-4 w-4 text-violet-400" />
                            Histórico de ordens de serviço ({work_orders.length})
                        </h2>
                        {work_orders.length === 0 ? (
                            <p className="mt-3 text-xs text-slate-400">Nenhuma OS vinculada a este equipamento.</p>
                        ) : (
                            <ul className="mt-3 space-y-2">
                                {work_orders.map((wo) => (
                                    <li
                                        key={wo.id}
                                        className="flex items-center justify-between gap-2 rounded-lg bg-[#0B0B1A] p-3 text-xs"
                                    >
                                        <div>
                                            <span className="font-mono text-violet-300">{wo.order_number}</span>{' '}
                                            <span className="font-medium text-white">{wo.title}</span>
                                        </div>
                                        <StatusBadge status={wo.status} />
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>

                    <section className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
                            <CalendarClock className="h-4 w-4 text-violet-400" />
                            Planos preventivos vinculados ({preventive_plans.length})
                        </h2>
                        {preventive_plans.length === 0 ? (
                            <p className="mt-3 text-xs text-slate-400">Nenhum plano preventivo vinculado.</p>
                        ) : (
                            <ul className="mt-3 space-y-2">
                                {preventive_plans.map((p) => (
                                    <li
                                        key={p.id}
                                        className="flex items-center justify-between gap-2 rounded-lg bg-[#0B0B1A] p-3 text-xs"
                                    >
                                        <div>
                                            <p className="font-medium text-white">{p.title}</p>
                                            <p className="text-slate-400">
                                                A cada {p.frequency_days} dias · Próxima: {p.next_run_on}
                                            </p>
                                        </div>
                                        <StatusBadge status={p.active ? 'active' : 'paused'} />
                                    </li>
                                ))}
                            </ul>
                        )}
                    </section>
                </div>
            </div>
        </BackofficeLayout>
    );
}
