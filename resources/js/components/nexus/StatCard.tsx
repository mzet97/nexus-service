import type { ReactNode } from 'react';

export function StatCard({
    label,
    value,
    hint,
    icon,
}: {
    label: string;
    value: string;
    hint?: string;
    icon?: ReactNode;
}) {
    return (
        <div className="rounded-xl border border-[#26264A] bg-[#121226] p-4 shadow-sm">
            <div className="flex items-center justify-between gap-2">
                <p className="text-xs font-medium text-slate-400">{label}</p>
                {icon && <span className="text-violet-400">{icon}</span>}
            </div>
            <p className="mt-2 font-mono text-2xl font-semibold tracking-tight text-white tabular-nums">{value}</p>
            {hint && <p className="mt-1 text-xs text-slate-400">{hint}</p>}
        </div>
    );
}
