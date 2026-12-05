import type { ReactNode } from 'react';

export function EmptyState({
    title,
    description,
    action,
    surface = 'dark',
}: {
    title: string;
    description: string;
    action?: ReactNode;
    surface?: 'dark' | 'light';
}) {
    const classes =
        surface === 'light'
            ? 'rounded-2xl border border-dashed border-slate-300 bg-white p-8 text-center text-slate-600'
            : 'rounded-xl border border-dashed border-[#26264A] bg-[#121226]/60 p-8 text-center text-slate-400';

    return (
        <div className={classes}>
            <p className={`text-sm font-medium ${surface === 'light' ? 'text-slate-900' : 'text-slate-200'}`}>
                {title}
            </p>
            <p className="mt-1 text-xs">{description}</p>
            {action && <div className="mt-4 flex justify-center">{action}</div>}
        </div>
    );
}
