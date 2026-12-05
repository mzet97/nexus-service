import { Form, Link, router } from '@inertiajs/react';
import {
    AlertTriangle,
    CalendarClock,
    Camera,
    FileDown,
    FileText,
    ListChecks,
    Paperclip,
    Plus,
    RotateCcw,
    Smartphone,
} from 'lucide-react';
import { useState, type ChangeEvent } from 'react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { PageHeader } from '../../components/nexus/PageHeader';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface ChecklistItem {
    id: number;
    label: string;
    required: boolean;
    done: boolean;
    version: number;
}

interface EvidenceItem {
    id: number;
    kind: string;
    caption: string | null;
    filename: string;
    mime_type: string;
    size_bytes: number;
    download_url: string;
}

interface Order {
    id: number;
    order_number?: string;
    priority?: string;
    customer_id: number;
    title: string;
    status: string;
    scheduled_for: string | null;
    scheduled_window?: string | null;
    timezone?: string;
    conflict_override_reason?: string | null;
    report: string | null;
    checklist: ChecklistItem[];
    evidences?: EvidenceItem[];
}

interface Customer {
    id: number;
    name: string;
}

interface ServiceTemplateOption {
    id: number;
    code: string;
    name: string;
    version: number;
}

interface Props {
    orders: Order[];
    customers?: Customer[];
    service_templates?: ServiceTemplateOption[];
    can_reopen?: boolean;
    organization: { name: string };
}

const TRANSITION_LABELS: Record<string, string> = {
    en_route: 'Em deslocamento',
    on_site: 'No local',
    in_progress: 'Iniciar execução',
    paused: 'Pausar',
    awaiting_parts: 'Aguardando peças',
    completed: 'Concluir OS',
    canceled: 'Cancelar',
};

const PRIORITY_BADGE: Record<string, { label: string; cls: string }> = {
    urgent: { label: 'Urgente', cls: 'bg-rose-500/20 text-rose-200 border-rose-500/40' },
    high: { label: 'Alta', cls: 'bg-amber-500/20 text-amber-200 border-amber-500/40' },
    normal: { label: 'Normal', cls: 'bg-slate-700/60 text-slate-200 border-slate-600' },
    low: { label: 'Baixa', cls: 'bg-zinc-800 text-zinc-400 border-zinc-700' },
};

export default function WorkOrders({
    orders,
    customers = [],
    service_templates = [],
    can_reopen = false,
    organization,
}: Props) {
    const customerMap = new Map(customers.map((c) => [c.id, c.name]));
    const [uploadingOrderId, setUploadingOrderId] = useState<number | null>(null);
    const [uploadError, setUploadError] = useState<string | null>(null);

    function handleEvidenceFile(orderId: number, event: ChangeEvent<HTMLInputElement>) {
        const file = event.target.files?.[0];
        event.target.value = '';
        if (!file) return;
        if (file.size > 5 * 1024 * 1024) {
            setUploadError('Arquivo excede o limite de 5 MiB.');
            return;
        }
        setUploadError(null);
        setUploadingOrderId(orderId);

        const reader = new FileReader();
        reader.onload = () => {
            const result = typeof reader.result === 'string' ? reader.result : '';
            const base64 = result.includes(',') ? result.split(',')[1] : result;
            router.post(
                `/work-orders/${orderId}/evidences`,
                {
                    filename: file.name,
                    mime_type: file.type || 'image/png',
                    content_base64: base64,
                    kind: file.type === 'application/pdf' ? 'document' : 'photo',
                },
                {
                    preserveScroll: true,
                    onFinish: () => setUploadingOrderId(null),
                    onError: () => setUploadError('Falha ao enviar evidência (verifique formato JPEG/PNG/WEBP/PDF).'),
                },
            );
        };
        reader.readAsDataURL(file);
    }

    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-5xl px-6 py-8">
                <PageHeader
                    title="Ordens de serviço"
                    subtitle={`${organization.name} · Conclusão bloqueada no servidor enquanto houver item obrigatório pendente; evidências armazenadas em disco privado.`}
                    actions={
                        <div className="flex flex-wrap items-center gap-2">
                            <Link
                                href="/scheduling"
                                className="inline-flex items-center gap-1.5 rounded-lg border border-[#26264A] bg-[#121226] px-3 py-2 text-xs font-medium text-slate-200 hover:border-violet-500/50"
                            >
                                <CalendarClock className="h-3.5 w-3.5" />
                                Agenda
                            </Link>
                            <Link
                                href="/service-templates"
                                className="inline-flex items-center gap-1.5 rounded-lg border border-[#26264A] bg-[#121226] px-3 py-2 text-xs font-medium text-slate-200 hover:border-violet-500/50"
                            >
                                <ListChecks className="h-3.5 w-3.5" />
                                Templates
                            </Link>
                            <Link
                                href="/field"
                                className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-3.5 py-2 text-sm font-medium text-white hover:bg-violet-500"
                            >
                                <Smartphone className="h-4 w-4" />
                                Abrir visão de campo
                            </Link>
                        </div>
                    }
                />

                {uploadError && (
                    <div className="mt-4 flex items-center gap-2 rounded-lg border border-rose-500/40 bg-rose-500/10 px-3 py-2 text-xs text-rose-200">
                        <AlertTriangle className="h-4 w-4 shrink-0" />
                        <span>{uploadError}</span>
                    </div>
                )}

                {customers.length > 0 && (
                    <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="text-sm font-semibold text-white">Abrir ordem de serviço avulsa</h2>
                        <Form
                            method="post"
                            action="/work-orders"
                            className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-6"
                        >
                            <div className="lg:col-span-2">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="wo_customer_id">
                                    Cliente
                                </label>
                                <select
                                    id="wo_customer_id"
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
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="wo_title">
                                    Título do atendimento
                                </label>
                                <input
                                    id="wo_title"
                                    name="title"
                                    required
                                    placeholder="Ex.: Manutenção preventiva CFTV"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="wo_priority">
                                    Prioridade
                                </label>
                                <select
                                    id="wo_priority"
                                    name="priority"
                                    defaultValue="normal"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="low">Baixa</option>
                                    <option value="normal">Normal</option>
                                    <option value="high">Alta</option>
                                    <option value="urgent">Urgente</option>
                                </select>
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="wo_scheduled">
                                    Data prevista
                                </label>
                                <input
                                    id="wo_scheduled"
                                    name="scheduled_for"
                                    type="date"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white [color-scheme:dark]"
                                />
                            </div>
                            <div className="lg:col-span-3">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="wo_template">
                                    Checklist padrão
                                </label>
                                <select
                                    id="wo_template"
                                    name="template"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="cctv_install">Instalação CFTV</option>
                                    <option value="cctv_maintenance">Manutenção CFTV</option>
                                    <option value="network_install">Instalação de Rede</option>
                                    <option value="generic">Atendimento Geral</option>
                                </select>
                            </div>
                            <div className="lg:col-span-3">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="wo_service_template_id">
                                    Ou template versionado da empresa
                                </label>
                                <select
                                    id="wo_service_template_id"
                                    name="service_template_id"
                                    defaultValue=""
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="">Usar checklist padrão ao lado</option>
                                    {service_templates.map((tpl) => (
                                        <option key={tpl.id} value={tpl.id}>
                                            {tpl.code} v{tpl.version} — {tpl.name}
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="sm:col-span-2 lg:col-span-6">
                                <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                    <Plus className="h-4 w-4" />
                                    Criar ordem de serviço
                                </button>
                            </div>
                        </Form>
                    </section>
                )}

                <section className="mt-8">
                    {orders.length === 0 ? (
                        <EmptyState
                            title="Nenhuma ordem de serviço cadastrada"
                            description="Converta um orçamento aprovado ou abra uma nova OS acima."
                        />
                    ) : (
                        <ul className="space-y-4">
                            {orders.map((order) => {
                                const isTerminal = order.status === 'completed' || order.status === 'canceled';
                                const pendingRequired = order.checklist.filter((i) => i.required && !i.done).length;
                                const priorityInfo =
                                    PRIORITY_BADGE[order.priority ?? 'normal'] ?? PRIORITY_BADGE.normal;
                                const evidences = order.evidences ?? [];
                                return (
                                    <li key={order.id} className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                                        <div className="flex flex-wrap items-start justify-between gap-3">
                                            <div>
                                                <div className="flex flex-wrap items-center gap-2">
                                                    <span className="font-mono text-xs font-semibold text-violet-300">
                                                        {order.order_number ??
                                                            `OS-${String(order.id).padStart(4, '0')}`}
                                                    </span>
                                                    <span className="font-semibold text-white">{order.title}</span>
                                                    <StatusBadge status={order.status} />
                                                    <span
                                                        className={`rounded-full border px-2 py-0.5 text-[11px] font-medium ${priorityInfo.cls}`}
                                                    >
                                                        {priorityInfo.label}
                                                    </span>
                                                </div>
                                                <p className="mt-1 text-xs text-slate-400">
                                                    {customerMap.get(order.customer_id) ??
                                                        `Cliente #${order.customer_id}`}
                                                    {order.scheduled_window
                                                        ? ` · Janela: ${order.scheduled_window}`
                                                        : order.scheduled_for
                                                          ? ` · Prevista: ${order.scheduled_for}`
                                                          : ''}
                                                    {order.timezone ? ` (${order.timezone})` : ''}
                                                </p>
                                                {order.conflict_override_reason && (
                                                    <p className="mt-1 flex items-center gap-1 text-xs text-amber-300">
                                                        <AlertTriangle className="h-3.5 w-3.5 shrink-0" />
                                                        Sobreposição de agenda auditada:{' '}
                                                        {order.conflict_override_reason}
                                                    </p>
                                                )}
                                            </div>
                                            <div className="flex flex-wrap items-center gap-2">
                                                <a
                                                    href={`/work-orders/${order.id}/pdf`}
                                                    target="_blank"
                                                    rel="noopener noreferrer"
                                                    className="inline-flex items-center gap-1.5 rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-1.5 text-xs font-medium text-slate-200 hover:border-violet-500/50"
                                                >
                                                    <FileDown className="h-3.5 w-3.5" />
                                                    PDF
                                                </a>
                                                <Link
                                                    href={`/work-orders/${order.id}/report`}
                                                    className="inline-flex items-center gap-1.5 rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-1.5 text-xs font-medium text-slate-200 hover:border-violet-500/50"
                                                >
                                                    <FileText className="h-3.5 w-3.5" />
                                                    Relatório
                                                </Link>
                                            </div>
                                        </div>

                                        {order.checklist.length > 0 && (
                                            <ul className="mt-4 space-y-1.5 border-t border-[#26264A] pt-3">
                                                {order.checklist.map((item) => (
                                                    <li key={item.id} className="flex items-center gap-2.5 text-sm">
                                                        <Form method="post" action={`/checklist/${item.id}/toggle`}>
                                                            <input
                                                                type="hidden"
                                                                name="completed"
                                                                value={item.done ? 'false' : 'true'}
                                                            />
                                                            <input
                                                                type="hidden"
                                                                name="expected_version"
                                                                value={item.version}
                                                            />
                                                            <input
                                                                type="hidden"
                                                                name="operation_id"
                                                                value={`wo-${order.id}-item-${item.id}-v${item.version}`}
                                                            />
                                                            <button
                                                                disabled={isTerminal}
                                                                aria-label={`Marcar ${item.label}`}
                                                                className={`flex h-5 w-5 items-center justify-center rounded border text-xs disabled:opacity-40 ${
                                                                    item.done
                                                                        ? 'border-emerald-500 bg-emerald-500 text-white'
                                                                        : 'border-slate-600 bg-[#0B0B1A]'
                                                                }`}
                                                            >
                                                                {item.done ? '✓' : ''}
                                                            </button>
                                                        </Form>
                                                        <span
                                                            className={
                                                                item.done
                                                                    ? 'text-slate-500 line-through'
                                                                    : 'text-slate-200'
                                                            }
                                                        >
                                                            {item.label}
                                                            {item.required ? ' *' : ''}
                                                        </span>
                                                    </li>
                                                ))}
                                            </ul>
                                        )}

                                        <div className="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-[#26264A] pt-3">
                                            <div className="flex flex-wrap items-center gap-2">
                                                <span className="flex items-center gap-1 text-xs font-medium text-slate-400">
                                                    <Paperclip className="h-3.5 w-3.5" />
                                                    Evidências ({evidences.length})
                                                </span>
                                                {evidences.map((ev) => (
                                                    <a
                                                        key={ev.id}
                                                        href={ev.download_url}
                                                        target="_blank"
                                                        rel="noopener noreferrer"
                                                        className="inline-flex items-center gap-1 rounded-md border border-[#26264A] bg-[#0B0B1A] px-2.5 py-1 text-xs text-violet-200 hover:border-violet-500/50"
                                                    >
                                                        {ev.filename}
                                                    </a>
                                                ))}
                                            </div>
                                            {!isTerminal && (
                                                <label className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border border-[#26264A] bg-[#0B0B1A] px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:border-violet-500/50">
                                                    <Camera className="h-3.5 w-3.5 text-violet-400" />
                                                    {uploadingOrderId === order.id ? 'Enviando...' : 'Anexar foto/PDF'}
                                                    <input
                                                        type="file"
                                                        accept="image/jpeg,image/png,image/webp,application/pdf"
                                                        className="hidden"
                                                        onChange={(e) => handleEvidenceFile(order.id, e)}
                                                    />
                                                </label>
                                            )}
                                        </div>

                                        {!isTerminal && (
                                            <div className="mt-4 flex flex-wrap gap-2">
                                                {[
                                                    'en_route',
                                                    'on_site',
                                                    'in_progress',
                                                    'paused',
                                                    'awaiting_parts',
                                                    'completed',
                                                    'canceled',
                                                ].map((to) => {
                                                    const blockedComplete = to === 'completed' && pendingRequired > 0;
                                                    return (
                                                        <Form
                                                            key={to}
                                                            method="post"
                                                            action={`/work-orders/${order.id}/transition`}
                                                        >
                                                            <input type="hidden" name="to" value={to} />
                                                            <button
                                                                disabled={blockedComplete}
                                                                className={`rounded-lg px-3 py-1.5 text-xs font-medium disabled:opacity-40 ${
                                                                    to === 'completed'
                                                                        ? 'bg-emerald-600 text-white hover:bg-emerald-500'
                                                                        : 'border border-[#26264A] bg-[#0B0B1A] text-slate-200 hover:border-violet-500/50'
                                                                }`}
                                                            >
                                                                {TRANSITION_LABELS[to] ?? to}
                                                            </button>
                                                        </Form>
                                                    );
                                                })}
                                            </div>
                                        )}

                                        {isTerminal && can_reopen && (
                                            <div className="mt-4">
                                                <Form method="post" action={`/work-orders/${order.id}/transition`}>
                                                    <input type="hidden" name="to" value="in_progress" />
                                                    <button className="inline-flex items-center gap-1.5 rounded-lg border border-amber-500/40 bg-amber-500/10 px-3 py-1.5 text-xs font-medium text-amber-200 hover:bg-amber-500/20">
                                                        <RotateCcw className="h-3.5 w-3.5" />
                                                        Reabrir ordem (autorizado)
                                                    </button>
                                                </Form>
                                            </div>
                                        )}

                                        {order.report && (
                                            <p className="mt-3 rounded-lg bg-[#0B0B1A] p-3 text-xs text-slate-300">
                                                <strong className="text-slate-100">Relatório técnico:</strong>{' '}
                                                {order.report}
                                            </p>
                                        )}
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
