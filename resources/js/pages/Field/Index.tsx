import { Form } from '@inertiajs/react';
import { CheckCircle2, Play } from 'lucide-react';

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

interface Order {
    id: number;
    title: string;
    status: string;
    scheduled_for: string | null;
    timezone?: string;
    checklist: ChecklistItem[];
}

interface Props {
    orders: Order[];
    assigned_only?: boolean;
    organization: { name: string };
}

/**
 * Surface C — Technician Field View (online mode).
 * Mobile-first light theme with >= 48px touch targets, idempotent checklist
 * updates (`completed` + `expected_version` + `operation_id`), and strict
 * per-technician scoping enforced by the backend.
 */
export default function FieldIndex({ orders, assigned_only = false, organization }: Props) {
    const active = orders.filter((o) => !['completed', 'canceled'].includes(o.status));

    return (
        <TechnicianLayout organizationName={organization.name} assignedOnly={assigned_only}>
            <div className="space-y-4">
                {active.length === 0 ? (
                    <EmptyState
                        surface="light"
                        title="Nenhum atendimento pendente"
                        description="Todas as ordens atribuídas a você foram concluídas ou não há visitas agendadas."
                    />
                ) : (
                    active.map((order) => {
                        const pending = order.checklist.filter((i) => i.required && !i.done).length;
                        const canStart = ['scheduled', 'assigned', 'paused', 'awaiting_parts'].includes(order.status);
                        const canComplete = ['on_site', 'in_progress', 'paused'].includes(order.status);

                        return (
                            <article
                                key={order.id}
                                className="rounded-2xl border border-slate-200 bg-white p-4 shadow-sm"
                            >
                                <div className="flex items-start justify-between gap-2">
                                    <div>
                                        <h2 className="text-base font-semibold text-slate-900">{order.title}</h2>
                                        {order.scheduled_for && (
                                            <p className="mt-0.5 text-xs text-slate-500">
                                                Agendada: {order.scheduled_for}
                                                {order.timezone ? ` · ${order.timezone}` : ''}
                                            </p>
                                        )}
                                    </div>
                                    <StatusBadge status={order.status} surface="light" />
                                </div>

                                {canStart && (
                                    <Form method="post" action={`/work-orders/${order.id}/transition`} className="mt-3">
                                        <input type="hidden" name="to" value="in_progress" />
                                        <button className="flex min-h-12 w-full items-center justify-center gap-2 rounded-xl bg-blue-600 text-sm font-semibold text-white active:bg-blue-700">
                                            <Play className="h-4 w-4" />
                                            Iniciar atendimento
                                        </button>
                                    </Form>
                                )}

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
                    Modo online ativo · Sincronização offline e instalação PWA entram nas próximas releases (SPEC-017 /
                    SPEC-018).
                </p>
            </div>
        </TechnicianLayout>
    );
}
