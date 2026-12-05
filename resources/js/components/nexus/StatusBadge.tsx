const STATUS_MAP: Record<string, { label: string; tone: string }> = {
    draft: { label: 'Rascunho', tone: 'bg-zinc-800 text-zinc-300 border-zinc-700' },
    sent: { label: 'Enviada', tone: 'bg-blue-500/15 text-blue-300 border-blue-500/30' },
    viewed: { label: 'Visualizada', tone: 'bg-indigo-500/15 text-indigo-300 border-indigo-500/30' },
    approved: { label: 'Aprovada', tone: 'bg-emerald-500/15 text-emerald-300 border-emerald-500/30' },
    rejected: { label: 'Recusada', tone: 'bg-rose-500/15 text-rose-300 border-rose-500/30' },
    expired: { label: 'Expirada', tone: 'bg-amber-500/15 text-amber-300 border-amber-500/30' },
    converted: { label: 'Convertida em OS', tone: 'bg-violet-500/15 text-violet-300 border-violet-500/30' },
    scheduled: { label: 'Agendada', tone: 'bg-sky-500/15 text-sky-300 border-sky-500/30' },
    assigned: { label: 'Atribuída', tone: 'bg-indigo-500/15 text-indigo-300 border-indigo-500/30' },
    en_route: { label: 'Em deslocamento', tone: 'bg-cyan-500/15 text-cyan-300 border-cyan-500/30' },
    on_site: { label: 'No local', tone: 'bg-violet-500/15 text-violet-300 border-violet-500/30' },
    in_progress: { label: 'Em execução', tone: 'bg-violet-500/20 text-violet-200 border-violet-500/40' },
    paused: { label: 'Pausada', tone: 'bg-amber-500/15 text-amber-300 border-amber-500/30' },
    awaiting_parts: { label: 'Aguardando peças', tone: 'bg-amber-500/15 text-amber-300 border-amber-500/30' },
    awaiting_approval: { label: 'Aguardando aprovação', tone: 'bg-amber-500/15 text-amber-300 border-amber-500/30' },
    completed: { label: 'Concluída', tone: 'bg-emerald-500/15 text-emerald-300 border-emerald-500/30' },
    canceled: { label: 'Cancelada', tone: 'bg-rose-500/15 text-rose-300 border-rose-500/30' },
    active: { label: 'Ativo', tone: 'bg-emerald-500/15 text-emerald-300 border-emerald-500/30' },
    maintenance: { label: 'Manutenção', tone: 'bg-amber-500/15 text-amber-300 border-amber-500/30' },
    retired: { label: 'Desativado', tone: 'bg-zinc-800 text-zinc-400 border-zinc-700' },
    open: { label: 'Aberto', tone: 'bg-sky-500/15 text-sky-300 border-sky-500/30' },
    triaged: { label: 'Triado', tone: 'bg-indigo-500/15 text-indigo-300 border-indigo-500/30' },
    waiting_customer: { label: 'Aguard. cliente', tone: 'bg-amber-500/15 text-amber-300 border-amber-500/30' },
    resolved: { label: 'Resolvido', tone: 'bg-emerald-500/15 text-emerald-300 border-emerald-500/30' },
    closed: { label: 'Encerrado', tone: 'bg-zinc-800 text-zinc-300 border-zinc-700' },
};

const LIGHT_STATUS_MAP: Record<string, string> = {
    draft: 'bg-slate-100 text-slate-700 border-slate-200',
    sent: 'bg-blue-50 text-blue-700 border-blue-200',
    viewed: 'bg-indigo-50 text-indigo-700 border-indigo-200',
    approved: 'bg-emerald-50 text-emerald-700 border-emerald-200',
    rejected: 'bg-rose-50 text-rose-700 border-rose-200',
    expired: 'bg-amber-50 text-amber-800 border-amber-200',
    converted: 'bg-violet-50 text-violet-700 border-violet-200',
    scheduled: 'bg-sky-50 text-sky-700 border-sky-200',
    assigned: 'bg-indigo-50 text-indigo-700 border-indigo-200',
    en_route: 'bg-cyan-50 text-cyan-800 border-cyan-200',
    on_site: 'bg-violet-50 text-violet-700 border-violet-200',
    in_progress: 'bg-blue-50 text-blue-700 border-blue-200',
    paused: 'bg-amber-50 text-amber-800 border-amber-200',
    awaiting_parts: 'bg-amber-50 text-amber-800 border-amber-200',
    awaiting_approval: 'bg-amber-50 text-amber-800 border-amber-200',
    completed: 'bg-emerald-50 text-emerald-700 border-emerald-200',
    canceled: 'bg-rose-50 text-rose-700 border-rose-200',
    active: 'bg-emerald-50 text-emerald-700 border-emerald-200',
    maintenance: 'bg-amber-50 text-amber-800 border-amber-200',
    retired: 'bg-slate-100 text-slate-600 border-slate-200',
    open: 'bg-sky-50 text-sky-700 border-sky-200',
    triaged: 'bg-indigo-50 text-indigo-700 border-indigo-200',
    waiting_customer: 'bg-amber-50 text-amber-800 border-amber-200',
    resolved: 'bg-emerald-50 text-emerald-700 border-emerald-200',
    closed: 'bg-slate-100 text-slate-700 border-slate-200',
};

export function StatusBadge({ status, surface = 'dark' }: { status: string; surface?: 'dark' | 'light' }) {
    const entry = STATUS_MAP[status] ?? {
        label: status,
        tone: 'bg-zinc-800 text-zinc-300 border-zinc-700',
    };
    const tone =
        surface === 'light' ? (LIGHT_STATUS_MAP[status] ?? 'bg-slate-100 text-slate-700 border-slate-200') : entry.tone;

    return (
        <span
            className={`inline-flex shrink-0 items-center whitespace-nowrap rounded-full border px-2.5 py-0.5 text-xs font-medium ${tone}`}
        >
            {entry.label}
        </span>
    );
}
