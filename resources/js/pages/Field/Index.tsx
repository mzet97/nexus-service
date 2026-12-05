import { Form, router } from '@inertiajs/react';
import { Camera, CheckCircle2, MapPin, Navigation, Paperclip, Pause, Play } from 'lucide-react';
import { useState, type ChangeEvent } from 'react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import TechnicianLayout from '../../layouts/TechnicianLayout';

interface ChecklistItem {
    id: number;
    label: string;
    required: boolean;
    done: boolean;
    version: number;
}

interface EvidenceItem {
    id: number;
    filename: string;
    mime_type: string;
    download_url: string;
}

interface Order {
    id: number;
    order_number?: string;
    priority?: string;
    title: string;
    status: string;
    scheduled_for: string | null;
    scheduled_window?: string | null;
    timezone?: string;
    checklist: ChecklistItem[];
    evidences?: EvidenceItem[];
}

interface Props {
    orders: Order[];
    assigned_only?: boolean;
    organization: { name: string };
}

/**
 * Surface C — Technician Field View (Installable PWA, SPEC-008 + SPEC-017).
 * Mobile-first light theme with >= 48px touch targets, full field lifecycle
 * (`en_route -> on_site -> in_progress -> completed`), idempotent checklist
 * updates, private evidence uploads, and strict per-technician backend scoping.
 */
export default function FieldIndex({ orders, assigned_only = false, organization }: Props) {
    const active = orders.filter((o) => !['completed', 'canceled'].includes(o.status));
    const [uploadingId, setUploadingId] = useState<number | null>(null);
    const [uploadMessage, setUploadMessage] = useState<string | null>(null);

    function handlePhotoUpload(orderId: number, event: ChangeEvent<HTMLInputElement>) {
        const file = event.target.files?.[0];
        event.target.value = '';
        if (!file) return;
        if (file.size > 5 * 1024 * 1024) {
            setUploadMessage('Arquivo excede o limite máximo de 5 MiB.');
            return;
        }
        setUploadMessage(null);
        setUploadingId(orderId);

        const reader = new FileReader();
        reader.onload = () => {
            const result = typeof reader.result === 'string' ? reader.result : '';
            const base64 = result.includes(',') ? result.split(',')[1] : result;
            router.post(
                `/work-orders/${orderId}/evidences`,
                {
                    filename: file.name,
                    mime_type: file.type || 'image/jpeg',
                    content_base64: base64,
                    kind: file.type === 'application/pdf' ? 'document' : 'photo',
                },
                {
                    preserveScroll: true,
                    onFinish: () => setUploadingId(null),
                    onError: () =>
                        setUploadMessage('Não foi possível enviar a evidência (aceitos: JPEG, PNG, WEBP, PDF).'),
                },
            );
        };
        reader.readAsDataURL(file);
    }

    return (
        <TechnicianLayout organizationName={organization.name} assignedOnly={assigned_only}>
            <div className="space-y-4">
                {uploadMessage && (
                    <div className="rounded-xl border border-rose-200 bg-rose-50 px-3 py-2 text-xs text-rose-700">
                        {uploadMessage}
                    </div>
                )}

                {active.length === 0 ? (
                    <EmptyState
                        surface="light"
                        title="Nenhum atendimento pendente"
                        description="Todas as ordens atribuídas a você foram concluídas ou não há visitas agendadas."
                    />
                ) : (
                    active.map((order) => {
                        const pending = order.checklist.filter((i) => i.required && !i.done).length;
                        const canEnRoute = ['scheduled', 'assigned'].includes(order.status);
                        const canOnSite = ['scheduled', 'assigned', 'en_route'].includes(order.status);
                        const canStart = [
                            'scheduled',
                            'assigned',
                            'en_route',
                            'on_site',
                            'paused',
                            'awaiting_parts',
                        ].includes(order.status);
                        const canPause = order.status === 'in_progress';
                        const canComplete = ['on_site', 'in_progress', 'paused'].includes(order.status);
                        const evidences = order.evidences ?? [];

                        return (
                            <article
                                key={order.id}
                                className="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm"
                            >
                                <div className="flex items-start justify-between gap-2">
                                    <div className="min-w-0">
                                        <span className="font-mono text-[11px] font-semibold text-blue-700">
                                            {order.order_number ?? `OS-${String(order.id).padStart(4, '0')}`}
                                        </span>
                                        <h2 className="text-base font-semibold text-slate-900">{order.title}</h2>
                                        {(order.scheduled_window || order.scheduled_for) && (
                                            <p className="mt-0.5 text-xs text-slate-500">
                                                Agenda: {order.scheduled_window ?? order.scheduled_for}
                                                {order.timezone ? ` · ${order.timezone}` : ''}
                                            </p>
                                        )}
                                    </div>
                                    <StatusBadge status={order.status} surface="light" />
                                </div>

                                <div className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2">
                                    {canEnRoute && (
                                        <Form method="post" action={`/work-orders/${order.id}/transition`}>
                                            <input type="hidden" name="to" value="en_route" />
                                            <button className="flex min-h-12 w-full items-center justify-center gap-2 rounded-xl border border-cyan-300 bg-cyan-50 text-sm font-semibold text-cyan-900 active:bg-cyan-100">
                                                <Navigation className="h-4 w-4" />
                                                Em deslocamento
                                            </button>
                                        </Form>
                                    )}
                                    {canOnSite && (
                                        <Form method="post" action={`/work-orders/${order.id}/transition`}>
                                            <input type="hidden" name="to" value="on_site" />
                                            <button className="flex min-h-12 w-full items-center justify-center gap-2 rounded-xl border border-violet-300 bg-violet-50 text-sm font-semibold text-violet-900 active:bg-violet-100">
                                                <MapPin className="h-4 w-4" />
                                                Cheguei ao local
                                            </button>
                                        </Form>
                                    )}
                                    {canStart && (
                                        <Form
                                            method="post"
                                            action={`/work-orders/${order.id}/transition`}
                                            className="sm:col-span-2"
                                        >
                                            <input type="hidden" name="to" value="in_progress" />
                                            <button className="flex min-h-12 w-full items-center justify-center gap-2 rounded-xl bg-blue-600 text-sm font-semibold text-white active:bg-blue-700">
                                                <Play className="h-4 w-4" />
                                                {order.status === 'paused'
                                                    ? 'Retomar atendimento'
                                                    : 'Iniciar atendimento'}
                                            </button>
                                        </Form>
                                    )}
                                    {canPause && (
                                        <Form
                                            method="post"
                                            action={`/work-orders/${order.id}/transition`}
                                            className="sm:col-span-2"
                                        >
                                            <input type="hidden" name="to" value="paused" />
                                            <button className="flex min-h-12 w-full items-center justify-center gap-2 rounded-xl border border-amber-300 bg-amber-50 text-sm font-semibold text-amber-900 active:bg-amber-100">
                                                <Pause className="h-4 w-4" />
                                                Pausar execução
                                            </button>
                                        </Form>
                                    )}
                                </div>

                                {order.checklist.length > 0 && (
                                    <ul className="mt-3 space-y-2">
                                        {order.checklist.map((item) => (
                                            <li key={item.id}>
                                                <Form method="post" action={`/checklist/${item.id}/toggle`}>
                                                    <input
                                                        type="hidden"
                                                        name="completed"
                                                        value={item.done ? 'false' : 'true'}
                                                    />
                                                    <input type="hidden" name="expected_version" value={item.version} />
                                                    <input
                                                        type="hidden"
                                                        name="operation_id"
                                                        value={`field-${order.id}-item-${item.id}-v${item.version}`}
                                                    />
                                                    <button className="flex min-h-12 w-full items-center gap-3 rounded-xl border border-slate-200 px-3 py-3 text-left text-sm active:bg-slate-50">
                                                        <span
                                                            className={`flex h-6 w-6 shrink-0 items-center justify-center rounded-md border ${
                                                                item.done
                                                                    ? 'border-emerald-600 bg-emerald-600 text-white'
                                                                    : 'border-slate-300 bg-white'
                                                            }`}
                                                        >
                                                            {item.done ? '✓' : ''}
                                                        </span>
                                                        <span
                                                            className={
                                                                item.done
                                                                    ? 'text-slate-400 line-through'
                                                                    : 'font-medium text-slate-800'
                                                            }
                                                        >
                                                            {item.label}
                                                            {item.required ? ' *' : ''}
                                                        </span>
                                                    </button>
                                                </Form>
                                            </li>
                                        ))}
                                    </ul>
                                )}

                                <div className="mt-3 rounded-xl border border-slate-200 bg-slate-50 p-3">
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <span className="flex items-center gap-1.5 text-xs font-semibold text-slate-700">
                                            <Paperclip className="h-3.5 w-3.5" />
                                            Evidências privadas ({evidences.length})
                                        </span>
                                        <label className="inline-flex min-h-10 cursor-pointer items-center gap-1.5 rounded-lg border border-blue-200 bg-white px-3 py-1.5 text-xs font-semibold text-blue-700 active:bg-blue-50">
                                            <Camera className="h-4 w-4" />
                                            {uploadingId === order.id ? 'Enviando...' : 'Anexar foto/PDF'}
                                            <input
                                                type="file"
                                                accept="image/jpeg,image/png,image/webp,application/pdf"
                                                capture="environment"
                                                className="hidden"
                                                onChange={(e) => handlePhotoUpload(order.id, e)}
                                            />
                                        </label>
                                    </div>
                                    {evidences.length > 0 && (
                                        <div className="mt-2 flex flex-wrap gap-1.5">
                                            {evidences.map((ev) => (
                                                <a
                                                    key={ev.id}
                                                    href={ev.download_url}
                                                    target="_blank"
                                                    rel="noopener noreferrer"
                                                    className="rounded-md border border-slate-200 bg-white px-2 py-1 text-xs font-medium text-blue-700 underline"
                                                >
                                                    {ev.filename}
                                                </a>
                                            ))}
                                        </div>
                                    )}
                                </div>

                                {canComplete && (
                                    <Form
                                        method="post"
                                        action={`/work-orders/${order.id}/transition`}
                                        className="mt-4 space-y-2"
                                    >
                                        <input type="hidden" name="to" value="completed" />
                                        <textarea
                                            name="report"
                                            rows={2}
                                            placeholder="Resumo técnico do atendimento (opcional)"
                                            className="w-full rounded-xl border border-slate-200 bg-slate-50 px-3 py-2 text-sm text-slate-900 placeholder:text-slate-400"
                                        />
                                        <button
                                            disabled={pending > 0}
                                            className="flex min-h-12 w-full items-center justify-center gap-2 rounded-xl bg-emerald-600 text-sm font-semibold text-white disabled:bg-slate-300 disabled:text-slate-600"
                                        >
                                            <CheckCircle2 className="h-4 w-4" />
                                            {pending > 0
                                                ? `Concluir OS (${pending} ${pending > 1 ? 'itens obrigatórios pendentes' : 'item obrigatório pendente'})`
                                                : 'Concluir ordem de serviço'}
                                        </button>
                                    </Form>
                                )}
                            </article>
                        );
                    })
                )}

                <p className="pt-2 text-center text-xs text-slate-500">
                    PWA instalável ativo (shell estático seguro) · Fila de sincronização offline entra na SPEC-018.
                </p>
            </div>
        </TechnicianLayout>
    );
}
