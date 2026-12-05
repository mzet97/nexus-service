import { Link, router } from '@inertiajs/react';
import { AlertTriangle, Calendar, CalendarClock, CheckCircle2, Clock, UserCheck } from 'lucide-react';
import { useState, type FormEvent } from 'react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { PageHeader } from '../../components/nexus/PageHeader';
import { StatCard } from '../../components/nexus/StatCard';
import { StatusBadge } from '../../components/nexus/StatusBadge';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface ScheduledOrder {
    id: number;
    order_number: string;
    customer_id: number;
    customer_name: string;
    title: string;
    status: string;
    priority: string;
    assigned_user_id: number | null;
    assigned_user_name: string | null;
    scheduled_for: string | null;
    scheduled_start_at: string | null;
    scheduled_end_at: string | null;
    local_date: string | null;
    local_window: string | null;
    timezone: string;
    conflict_override_reason: string | null;
    version: number;
}

interface Technician {
    id: number;
    name: string;
    email: string;
    role: string;
    scheduled_count: number;
}

interface Props {
    date: string;
    view: 'day' | 'week';
    window_start: string;
    window_end: string;
    unassigned: ScheduledOrder[];
    scheduled: ScheduledOrder[];
    technicians: Technician[];
    can_assign: boolean;
    can_reschedule: boolean;
    organization: { name: string };
}

const PRIORITY_BADGE: Record<string, { label: string; cls: string }> = {
    urgent: { label: 'Urgente', cls: 'bg-rose-500/20 text-rose-200 border-rose-500/40' },
    high: { label: 'Alta', cls: 'bg-amber-500/20 text-amber-200 border-amber-500/40' },
    normal: { label: 'Normal', cls: 'bg-slate-700/60 text-slate-200 border-slate-600' },
    low: { label: 'Baixa', cls: 'bg-zinc-800 text-zinc-400 border-zinc-700' },
};

const TIMEZONES = [
    'America/Sao_Paulo',
    'America/Manaus',
    'America/Fortaleza',
    'America/Recife',
    'America/Belem',
    'America/Cuiaba',
    'America/Rio_Branco',
];

export default function Scheduling({
    date,
    view,
    window_start,
    window_end,
    unassigned,
    scheduled,
    technicians,
    can_assign,
    can_reschedule,
    organization,
}: Props) {
    const allOrders = [...unassigned, ...scheduled];
    const [selectedOrderId, setSelectedOrderId] = useState<number>(allOrders[0]?.id ?? 0);
    const [assignedUserId, setAssignedUserId] = useState<number>(technicians[0]?.id ?? 0);
    const [startLocal, setStartLocal] = useState<string>(`${date}T09:00`);
    const [endLocal, setEndLocal] = useState<string>(`${date}T11:00`);
    const [timezone, setTimezone] = useState<string>('America/Sao_Paulo');
    const [priority, setPriority] = useState<string>('normal');
    const [forceOverride, setForceOverride] = useState<boolean>(false);
    const [overrideReason, setOverrideReason] = useState<string>('');
    const [submitting, setSubmitting] = useState<boolean>(false);
    const [feedbackError, setFeedbackError] = useState<string | null>(null);

    function navigateWindow(nextDate: string, nextView: 'day' | 'week') {
        router.get('/scheduling', { date: nextDate, view: nextView }, { preserveState: true, replace: true });
    }

    function selectForDispatch(order: ScheduledOrder) {
        setSelectedOrderId(order.id);
        setAssignedUserId(order.assigned_user_id ?? technicians[0]?.id ?? 0);
        setPriority(order.priority || 'normal');
        setTimezone(order.timezone || 'America/Sao_Paulo');
        if (order.local_date) {
            setStartLocal(`${order.local_date}T09:00`);
            setEndLocal(`${order.local_date}T11:00`);
        }
        setForceOverride(false);
        setOverrideReason('');
        setFeedbackError(null);
    }

    function handleDispatch(event: FormEvent) {
        event.preventDefault();
        if (!selectedOrderId || !assignedUserId) return;
        setSubmitting(true);
        setFeedbackError(null);

        router.post(
            `/scheduling/work-orders/${selectedOrderId}/dispatch`,
            {
                assigned_user_id: assignedUserId,
                scheduled_start_at: startLocal,
                scheduled_end_at: endLocal,
                timezone,
                priority,
                force_override: forceOverride,
                override_reason: forceOverride ? overrideReason : undefined,
            },
            {
                preserveScroll: true,
                onFinish: () => setSubmitting(false),
                onError: (errors) => {
                    const first = Object.values(errors)[0];
                    setFeedbackError(typeof first === 'string' ? first : 'Não foi possível agendar a OS.');
                },
            },
        );
    }

    const scheduledByTech = new Map<number, ScheduledOrder[]>();
    for (const order of scheduled) {
        if (order.assigned_user_id != null) {
            const list = scheduledByTech.get(order.assigned_user_id) ?? [];
            list.push(order);
            scheduledByTech.set(order.assigned_user_id, list);
        }
    }

    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-6xl px-6 py-8">
                <PageHeader
                    title="Agenda e despacho"
                    subtitle={`${organization.name} · Janela ${window_start}${view === 'week' ? ` até ${window_end}` : ''} · Detecção transacional de conflitos de técnico no servidor.`}
                    actions={
                        <div className="flex flex-wrap items-center gap-2">
                            <input
                                type="date"
                                aria-label="Data base da agenda"
                                value={date}
                                onChange={(e) => navigateWindow(e.target.value, view)}
                                className="rounded-lg border border-[#26264A] bg-[#121226] px-3 py-1.5 text-xs text-white [color-scheme:dark]"
                            />
                            <div className="inline-flex rounded-lg border border-[#26264A] bg-[#121226] p-0.5 text-xs">
                                <button
                                    type="button"
                                    onClick={() => navigateWindow(date, 'day')}
                                    className={`rounded-md px-2.5 py-1 font-medium ${
                                        view === 'day' ? 'bg-violet-600 text-white' : 'text-slate-300 hover:text-white'
                                    }`}
                                >
                                    Dia
                                </button>
                                <button
                                    type="button"
                                    onClick={() => navigateWindow(date, 'week')}
                                    className={`rounded-md px-2.5 py-1 font-medium ${
                                        view === 'week' ? 'bg-violet-600 text-white' : 'text-slate-300 hover:text-white'
                                    }`}
                                >
                                    Semana
                                </button>
                            </div>
                            <Link
                                href="/work-orders"
                                className="rounded-lg border border-[#26264A] bg-[#121226] px-3 py-1.5 text-xs font-medium text-slate-200 hover:border-violet-500/50"
                            >
                                Ver todas as OS
                            </Link>
                        </div>
                    }
                />

                <div className="mt-6 grid gap-4 sm:grid-cols-3">
                    <StatCard
                        label="Fila sem agenda"
                        value={String(unassigned.length)}
                        hint="OS abertas aguardando técnico ou janela"
                    />
                    <StatCard
                        label="Agendadas na janela"
                        value={String(scheduled.length)}
                        hint={view === 'day' ? `Dia ${window_start}` : `${window_start} a ${window_end}`}
                    />
                    <StatCard
                        label="Equipe disponível"
                        value={String(technicians.length)}
                        hint="Membros ativos na organização"
                    />
                </div>

                {can_assign && allOrders.length > 0 && technicians.length > 0 && (
                    <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <div className="flex flex-wrap items-center justify-between gap-2">
                            <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
                                <CalendarClock className="h-4 w-4 text-violet-400" />
                                Despachar ou reagendar ordem de serviço
                            </h2>
                            <span className="text-xs text-slate-400">
                                Intervalos sobrepostos retornam conflito (409) salvo justificativa autorizada.
                            </span>
                        </div>

                        {feedbackError && (
                            <div className="mt-3 flex items-center gap-2 rounded-lg border border-rose-500/40 bg-rose-500/10 px-3 py-2 text-xs text-rose-200">
                                <AlertTriangle className="h-4 w-4 shrink-0" />
                                <span>{feedbackError}</span>
                            </div>
                        )}

                        <form onSubmit={handleDispatch} className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                            <div className="lg:col-span-2">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="dispatch_order">
                                    Ordem de serviço
                                </label>
                                <select
                                    id="dispatch_order"
                                    value={selectedOrderId}
                                    onChange={(e) => setSelectedOrderId(Number(e.target.value))}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    {allOrders.map((o) => (
                                        <option key={o.id} value={o.id}>
                                            {o.order_number} · {o.title}
                                        </option>
                                    ))}
                                </select>
                            </div>

                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="dispatch_tech">
                                    Técnico
                                </label>
                                <select
                                    id="dispatch_tech"
                                    value={assignedUserId}
                                    onChange={(e) => setAssignedUserId(Number(e.target.value))}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    {technicians.map((t) => (
                                        <option key={t.id} value={t.id}>
                                            {t.name} ({t.role})
                                        </option>
                                    ))}
                                </select>
                            </div>

                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="dispatch_priority">
                                    Prioridade
                                </label>
                                <select
                                    id="dispatch_priority"
                                    value={priority}
                                    onChange={(e) => setPriority(e.target.value)}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    <option value="low">Baixa</option>
                                    <option value="normal">Normal</option>
                                    <option value="high">Alta</option>
                                    <option value="urgent">Urgente</option>
                                </select>
                            </div>

                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="dispatch_start">
                                    Início
                                </label>
                                <input
                                    id="dispatch_start"
                                    type="datetime-local"
                                    required
                                    value={startLocal}
                                    onChange={(e) => setStartLocal(e.target.value)}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white [color-scheme:dark]"
                                />
                            </div>

                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="dispatch_end">
                                    Término
                                </label>
                                <input
                                    id="dispatch_end"
                                    type="datetime-local"
                                    required
                                    value={endLocal}
                                    onChange={(e) => setEndLocal(e.target.value)}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white [color-scheme:dark]"
                                />
                            </div>

                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="dispatch_tz">
                                    Fuso horário (IANA)
                                </label>
                                <select
                                    id="dispatch_tz"
                                    value={timezone}
                                    onChange={(e) => setTimezone(e.target.value)}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                >
                                    {TIMEZONES.map((tz) => (
                                        <option key={tz} value={tz}>
                                            {tz}
                                        </option>
                                    ))}
                                </select>
                            </div>

                            <div className="flex items-end">
                                <button
                                    type="submit"
                                    disabled={submitting}
                                    className="inline-flex w-full items-center justify-center gap-2 whitespace-nowrap rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500 disabled:opacity-50"
                                >
                                    <CheckCircle2 className="h-4 w-4 shrink-0" />
                                    {submitting ? 'Salvando...' : 'Confirmar despacho'}
                                </button>
                            </div>

                            {can_reschedule && (
                                <div className="flex flex-col justify-end sm:col-span-2 lg:col-span-4">
                                    <label className="flex items-center gap-2 text-xs text-amber-200">
                                        <input
                                            type="checkbox"
                                            checked={forceOverride}
                                            onChange={(e) => setForceOverride(e.target.checked)}
                                            className="rounded border-amber-500/50 bg-[#0B0B1A]"
                                        />
                                        Autorizar sobreposição de agenda com justificativa auditada
                                    </label>
                                    {forceOverride && (
                                        <input
                                            type="text"
                                            required
                                            minLength={5}
                                            value={overrideReason}
                                            onChange={(e) => setOverrideReason(e.target.value)}
                                            placeholder="Motivo da sobreposição (ex.: Emergência SLA cliente VIP)"
                                            className="mt-2 w-full rounded-lg border border-amber-500/40 bg-[#0B0B1A] px-3 py-1.5 text-xs text-white placeholder:text-slate-500"
                                        />
                                    )}
                                </div>
                            )}
                        </form>
                    </section>
                )}

                <div className="mt-8 grid gap-6 lg:grid-cols-3">
                    <section className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
                            <Clock className="h-4 w-4 text-amber-400" />
                            Fila sem agendamento ({unassigned.length})
                        </h2>
                        <div className="mt-4 space-y-3">
                            {unassigned.length === 0 ? (
                                <EmptyState
                                    title="Fila zerada"
                                    description="Todas as ordens abertas já possuem técnico e janela definidos."
                                />
                            ) : (
                                unassigned.map((order) => {
                                    const p = PRIORITY_BADGE[order.priority] ?? PRIORITY_BADGE.normal;
                                    return (
                                        <article
                                            key={order.id}
                                            className="rounded-lg border border-[#26264A] bg-[#0B0B1A] p-3.5"
                                        >
                                            <div className="flex items-start justify-between gap-2">
                                                <div>
                                                    <span className="font-mono text-xs text-violet-300">
                                                        {order.order_number}
                                                    </span>
                                                    <h3 className="text-sm font-medium text-white">{order.title}</h3>
                                                    <p className="text-xs text-slate-400">{order.customer_name}</p>
                                                </div>
                                                <span
                                                    className={`shrink-0 rounded-full border px-2 py-0.5 text-[11px] font-medium ${p.cls}`}
                                                >
                                                    {p.label}
                                                </span>
                                            </div>
                                            <div className="mt-3 flex items-center justify-between gap-2">
                                                <StatusBadge status={order.status} />
                                                {can_assign && (
                                                    <button
                                                        type="button"
                                                        onClick={() => selectForDispatch(order)}
                                                        className="rounded-md border border-violet-500/40 bg-violet-600/20 px-2.5 py-1 text-xs font-medium text-violet-200 hover:bg-violet-600/30"
                                                    >
                                                        Selecionar
                                                    </button>
                                                )}
                                            </div>
                                        </article>
                                    );
                                })
                            )}
                        </div>
                    </section>

                    <section className="space-y-4 lg:col-span-2">
                        <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
                            <Calendar className="h-4 w-4 text-violet-400" />
                            Quadro por técnico ({window_start}
                            {view === 'week' ? ` – ${window_end}` : ''})
                        </h2>

                        {technicians.length === 0 ? (
                            <EmptyState
                                title="Nenhum membro cadastrado"
                                description="Convide técnicos em Empresa e equipe para despachar atendimentos."
                            />
                        ) : (
                            <div className="grid gap-4 sm:grid-cols-2">
                                {technicians.map((tech) => {
                                    const techOrders = scheduledByTech.get(tech.id) ?? [];
                                    return (
                                        <div
                                            key={tech.id}
                                            className="rounded-xl border border-[#26264A] bg-[#121226] p-4"
                                        >
                                            <div className="flex items-center justify-between gap-2 border-b border-[#26264A] pb-3">
                                                <div className="min-w-0">
                                                    <p className="flex items-center gap-1.5 truncate text-sm font-semibold text-white">
                                                        <UserCheck className="h-4 w-4 shrink-0 text-violet-400" />
                                                        {tech.name}
                                                    </p>
                                                    <p className="truncate text-xs text-slate-400">
                                                        {tech.role} · {tech.email}
                                                    </p>
                                                </div>
                                                <span className="shrink-0 rounded-full bg-violet-600/20 px-2.5 py-0.5 font-mono text-xs text-violet-200">
                                                    {techOrders.length} OS
                                                </span>
                                            </div>

                                            <div className="mt-3 space-y-2.5">
                                                {techOrders.length === 0 ? (
                                                    <p className="py-4 text-center text-xs text-slate-500">
                                                        Sem visitas agendadas neste período.
                                                    </p>
                                                ) : (
                                                    techOrders.map((order) => {
                                                        const p =
                                                            PRIORITY_BADGE[order.priority] ?? PRIORITY_BADGE.normal;
                                                        return (
                                                            <div
                                                                key={order.id}
                                                                className="rounded-lg border border-[#26264A] bg-[#0B0B1A] p-3"
                                                            >
                                                                <div className="flex items-center justify-between gap-2">
                                                                    <span className="font-mono text-xs font-medium text-violet-300">
                                                                        {order.order_number} ·{' '}
                                                                        {order.local_window ?? order.scheduled_for}
                                                                    </span>
                                                                    <span
                                                                        className={`shrink-0 rounded-full border px-2 py-0.5 text-[10px] font-medium ${p.cls}`}
                                                                    >
                                                                        {p.label}
                                                                    </span>
                                                                </div>
                                                                <p className="mt-1 text-sm font-medium text-white">
                                                                    {order.title}
                                                                </p>
                                                                <p className="text-xs text-slate-400">
                                                                    {order.customer_name} · {order.timezone}
                                                                </p>
                                                                {order.conflict_override_reason && (
                                                                    <p className="mt-1.5 flex items-center gap-1 text-[11px] text-amber-300">
                                                                        <AlertTriangle className="h-3.5 w-3.5 shrink-0" />
                                                                        Sobreposição autorizada:{' '}
                                                                        {order.conflict_override_reason}
                                                                    </p>
                                                                )}
                                                                <div className="mt-2.5 flex items-center justify-between gap-2">
                                                                    <StatusBadge status={order.status} />
                                                                    {can_reschedule && (
                                                                        <button
                                                                            type="button"
                                                                            onClick={() => selectForDispatch(order)}
                                                                            className="text-xs font-medium text-violet-300 hover:text-violet-200"
                                                                        >
                                                                            Reagendar
                                                                        </button>
                                                                    )}
                                                                </div>
                                                            </div>
                                                        );
                                                    })
                                                )}
                                            </div>
                                        </div>
                                    );
                                })}
                            </div>
                        )}
                    </section>
                </div>
            </div>
        </BackofficeLayout>
    );
}
