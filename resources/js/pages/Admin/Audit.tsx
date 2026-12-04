import { Link } from '@inertiajs/react';

import { t, type Locale } from '../../i18n';

interface AuditEntry {
    id: number;
    action: string;
    resource_type: string;
    resource_id: number | null;
    organization_id: number | null;
    user_id: number | null;
}

interface Props {
    logs: AuditEntry[];
    locale?: Locale;
}

export default function Audit({ logs, locale = 'en-US' }: Props) {
    return (
        <div className="mx-auto min-h-screen max-w-3xl px-6 py-10">
            <header className="flex items-center justify-between">
                <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'auditLogs')}</h1>
                <Link href="/admin" className="text-sm text-zinc-500 hover:underline">
                    ← {t(locale, 'platformAdmin')}
                </Link>
            </header>

            {logs.length === 0 ? (
                <p className="mt-8 text-sm text-zinc-400">{t(locale, 'noAudit')}</p>
            ) : (
                <ul className="mt-8 divide-y divide-zinc-100 text-sm dark:divide-zinc-900">
                    {logs.map((entry) => (
                        <li key={entry.id} className="flex justify-between py-2">
                            <span>
                                {entry.action}{' '}
                                <span className="text-zinc-400">
                                    ({entry.resource_type} #{entry.resource_id ?? '—'})
                                </span>
                            </span>
                            <span className="text-zinc-400">
                                org {entry.organization_id ?? '—'} · user {entry.user_id ?? '—'}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}
