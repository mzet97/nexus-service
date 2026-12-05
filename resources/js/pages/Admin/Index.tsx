import { Link } from '@inertiajs/react';

import { t, type Locale } from '../../i18n';
import PlatformConsoleLayout from '../../layouts/PlatformConsoleLayout';

interface AuditEntry {
    id: number;
    action: string;
    resource_type: string;
    organization_id: number | null;
}

interface Props {
    organizations: number;
    users: number;
    active_subscriptions: number;
    recent_audit: AuditEntry[];
    locale?: Locale;
}

export default function Index({ organizations, users, active_subscriptions, recent_audit, locale = 'pt-BR' }: Props) {
    return (
        <PlatformConsoleLayout>
            <header className="flex items-center justify-between">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight text-white">{t(locale, 'platformAdmin')}</h1>
                    <p className="text-sm text-slate-400">{t(locale, 'adminNote')}</p>
                </div>
                <Link href="/admin/audit" className="text-sm text-amber-300 hover:underline">
                    {t(locale, 'auditLogs')} →
                </Link>
            </header>

            <dl className="mt-8 grid gap-4 sm:grid-cols-3">
                {[
                    [t(locale, 'organizationsCount'), organizations],
                    [t(locale, 'usersCount'), users],
                    [t(locale, 'activeSubs'), active_subscriptions],
                ].map(([label, value]) => (
                    <div key={label as string} className="rounded-xl border border-slate-800 bg-slate-900 p-4">
                        <dt className="text-xs text-slate-400">{label}</dt>
                        <dd className="mt-1 font-mono text-2xl font-semibold text-white">{value}</dd>
                    </div>
                ))}
            </dl>

            <h2 className="mt-10 font-medium text-white">{t(locale, 'recentAudit')}</h2>
            {recent_audit.length === 0 ? (
                <p className="mt-3 text-sm text-slate-400">{t(locale, 'noAudit')}</p>
            ) : (
                <ul className="mt-3 divide-y divide-slate-800 text-sm">
                    {recent_audit.map((entry) => (
                        <li key={entry.id} className="flex justify-between py-2.5">
                            <span className="text-slate-200">{entry.action}</span>
                            <span className="text-slate-400">
                                {entry.resource_type} · org {entry.organization_id ?? '—'}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </PlatformConsoleLayout>
    );
}
