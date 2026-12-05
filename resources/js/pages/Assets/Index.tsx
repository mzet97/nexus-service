import { Form, Link } from '@inertiajs/react';
import { Cpu, Plus, QrCode } from 'lucide-react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { PageHeader } from '../../components/nexus/PageHeader';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface AssetRow {
    id: number;
    asset_tag: string;
    qr_code: string;
    qr_path: string;
    category: string;
    name: string;
    manufacturer: string | null;
    model: string | null;
    serial_number: string | null;
    installed_at: string | null;
    warranty_until: string | null;
    status: string;
    customer_id: number;
    customer_name: string;
    location_label: string | null;
}

interface Customer {
    id: number;
    name: string;
}

interface Location {
    id: number;
    customer_id: number;
    label: string;
}

interface Props {
    assets: AssetRow[];
    customers: Customer[];
    locations: Location[];
    can_manage: boolean;
    organization: { name: string };
}

const CATEGORY_LABELS: Record<string, string> = {
    cctv_camera: 'Câmera CFTV',
    nvr_dvr: 'Gravador NVR/DVR',
    access_control: 'Controle de Acesso',
    network_switch: 'Switch / Rede',
    ups_power: 'Nobreak / Energia',
    alarm_panel: 'Central de Alarme',
    other: 'Outro',
};

export default function AssetsIndex({ assets, customers, locations, can_manage, organization }: Props) {
    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-6xl px-6 py-8">
                <PageHeader
                    title="Equipamentos e ativos"
                    subtitle={`${organization.name} · Base instalada com etiqueta QR autorizada (requer login e valida isolamento da empresa).`}
                />

                {can_manage && customers.length > 0 && (
                    <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
                            <Cpu className="h-4 w-4 text-violet-400" />
                            Cadastrar equipamento instalado
                        </h2>
                        <Form method="post" action="/assets" className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="asset_customer">
                                    Cliente
                                </label>
                                <select
                                    id="asset_customer"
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
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="asset_name">
                                    Nome do equipamento
                                </label>
                                <input
                                    id="asset_name"
                                    name="name"
                                    required
                                    placeholder="Ex.: NVR Intelbras 16 canais Portaria"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="asset_category">
                                    Categoria
                                </label>
                                <select
                                    id="asset_category"
                                    name="category"
                                    defaultValue="cctv_camera"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    {Object.entries(CATEGORY_LABELS).map(([k, label]) => (
                                        <option key={k} value={k}>
                                            {label}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="asset_serial">
                                    Número de série
                                </label>
                                <input
                                    id="asset_serial"
                                    name="serial_number"
                                    placeholder="Ex.: SN-8849201"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 font-mono text-sm text-white placeholder:text-slate-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="asset_manufacturer">
                                    Fabricante
                                </label>
                                <input
                                    id="asset_manufacturer"
                                    name="manufacturer"
                                    placeholder="Intelbras / Hikvision"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="asset_model">
                                    Modelo
                                </label>
                                <input
                                    id="asset_model"
                                    name="model"
                                    placeholder="NVD 3316"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="asset_location">
                                    Local (opcional)
                                </label>
                                <select
                                    id="asset_location"
                                    name="service_location_id"
                                    defaultValue=""
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="">Sem local específico</option>
                                    {locations.map((l) => (
                                        <option key={l.id} value={l.id}>
                                            {l.label}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="asset_warranty">
                                    Garantia até
                                </label>
                                <input
                                    id="asset_warranty"
                                    name="warranty_until"
                                    type="date"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white [color-scheme:dark]"
                                />
                            </div>
                            <div className="sm:col-span-2 lg:col-span-4">
                                <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                    <Plus className="h-4 w-4" />
                                    Registrar equipamento
                                </button>
                            </div>
                        </Form>
                    </section>
                )}

                <section className="mt-8">
                    {assets.length === 0 ? (
                        <EmptyState
                            title="Nenhum equipamento registrado"
                            description="Cadastre câmeras, NVRs, controladores de acesso ou switches para rastrear histórico e imprimir etiquetas QR."
                        />
                    ) : (
                        <div className="grid gap-4 md:grid-cols-2">
                            {assets.map((asset) => (
                                <article key={asset.id} className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                                    <div className="flex items-start justify-between gap-3">
                                        <div>
                                            <div className="flex flex-wrap items-center gap-2">
                                                <span className="font-mono text-xs font-semibold text-violet-300">
                                                    {asset.asset_tag}
                                                </span>
                                                <StatusBadge status={asset.status} />
                                                <span className="rounded bg-[#0B0B1A] px-2 py-0.5 text-[11px] text-slate-300">
                                                    {CATEGORY_LABELS[asset.category] ?? asset.category}
                                                </span>
                                            </div>
                                            <h3 className="mt-1.5 text-sm font-semibold text-white">{asset.name}</h3>
                                            <p className="text-xs text-slate-400">
                                                {asset.customer_name}
                                                {asset.location_label ? ` · ${asset.location_label}` : ''}
                                            </p>
                                            {(asset.manufacturer || asset.model || asset.serial_number) && (
                                                <p className="mt-1 font-mono text-[11px] text-slate-400">
                                                    {[asset.manufacturer, asset.model, asset.serial_number]
                                                        .filter(Boolean)
                                                        .join(' · ')}
                                                </p>
                                            )}
                                        </div>
                                        <Link
                                            href={`/assets/${asset.id}`}
                                            className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-violet-500/40 bg-violet-600/20 px-3 py-1.5 text-xs font-medium text-violet-200 hover:bg-violet-600/30"
                                        >
                                            <QrCode className="h-3.5 w-3.5" />
                                            Ficha & QR
                                        </Link>
                                    </div>
                                </article>
                            ))}
                        </div>
                    )}
                </section>
            </div>
        </BackofficeLayout>
    );
}
