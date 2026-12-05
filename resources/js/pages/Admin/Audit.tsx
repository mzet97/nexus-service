import { Link } from '@inertiajs/react';

import { t, type Locale } from '../../i18n';
import PlatformConsoleLayout from '../../layouts/PlatformConsoleLayout';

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

export default function Audit({ logs, locale = 'pt-BR' }: Props) {
    return (
        <PlatformConsoleLayout>
            <header className="flex items-center justify-between">
                <h1 className="text-2xl font-semibold tracking-tight text-white">{t(locale, 'auditLogs')}</h1>
                <Link href="/admin" className="text-sm text-amber-300 hover:underline">
                    ← {t(locale, 'platformAdmin')}
                </Link>
            </header>

            {logs.length === 0 ? (
                <p className="mt-8 text-sm text-slate-400">{t(locale, 'noAudit')}</p>
            ) : (
                <ul className="mt-8 divide-y divide-slate-800 text-sm">
                    {logs.map((entry) => (
                        <li key={entry.id} className="flex justify-between py-2.5">
                            <span className="text-slate-200">
                                {entry.action}{' '}
                                <span className="text-slate-400">
                                    ({entry.resource_type} #{entry.resource_id ?? '—'})
                                </span>
                            </span>
                            <span className="text-slate-400">
                                org {entry.organization_id ?? '—'} · user {entry.user_id ?? '—'}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </PlatformConsoleLayout>
    );
}
