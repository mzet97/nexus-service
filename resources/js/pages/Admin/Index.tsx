import { Link } from '@inertiajs/react';

import { t, type Locale } from '../../i18n';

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

export default function Index({ organizations, users, active_subscriptions, recent_audit, locale = 'en-US' }: Props) {
    return (
        <div className="mx-auto min-h-screen max-w-3xl px-6 py-10">
            <header className="flex items-center justify-between">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'platformAdmin')}</h1>
                    <p className="text-sm text-zinc-500">{t(locale, 'adminNote')}</p>
                </div>
                <Link href="/admin/audit" className="text-sm text-zinc-500 hover:underline">
                    {t(locale, 'auditLogs')} →
                </Link>
            </header>

            <dl className="mt-8 grid grid-cols-3 gap-4">
                {[
                    [t(locale, 'organizationsCount'), organizations],
                    [t(locale, 'usersCount'), users],
                    [t(locale, 'activeSubs'), active_subscriptions],
                ].map(([label, value]) => (
                    <div key={label as string} className="rounded-xl border border-zinc-200 p-4 dark:border-zinc-800">
                        <dt className="text-xs text-zinc-400">{label}</dt>
                        <dd className="mt-1 text-2xl font-semibold">{value}</dd>
                    </div>
                ))}
            </dl>

            <h2 className="mt-10 font-medium">{t(locale, 'recentAudit')}</h2>
            {recent_audit.length === 0 ? (
                <p className="mt-3 text-sm text-zinc-400">{t(locale, 'noAudit')}</p>
            ) : (
                <ul className="mt-3 divide-y divide-zinc-100 text-sm dark:divide-zinc-900">
                    {recent_audit.map((entry) => (
                        <li key={entry.id} className="flex justify-between py-2">
                            <span>{entry.action}</span>
                            <span className="text-zinc-400">
                                {entry.resource_type} · org {entry.organization_id ?? '—'}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}
