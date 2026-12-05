import { Link, usePage } from '@inertiajs/react';
import { Activity, ArrowLeft, ShieldAlert } from 'lucide-react';
import type { ReactNode } from 'react';

/**
 * Surface E — Platform Console (SPEC-034 / SPEC-036):
 * Dedicated shell strictly for Nexus Platform Administrators, separated from
 * tenant business backoffice navigation.
 */
export default function PlatformConsoleLayout({ children }: { children: ReactNode }) {
    const { url } = usePage();

    return (
        <div className="min-h-screen bg-slate-950 text-slate-100 antialiased">
            <header className="border-b border-amber-500/20 bg-slate-900">
                <div className="mx-auto flex max-w-5xl flex-wrap items-center justify-between gap-3 px-6 py-4">
                    <div className="flex items-center gap-3">
                        <span className="inline-flex items-center gap-1.5 rounded-full border border-amber-500/40 bg-amber-500/10 px-2.5 py-0.5 text-xs font-semibold text-amber-300">
                            <ShieldAlert className="h-3.5 w-3.5" />
                            Platform Console
                        </span>
                        <nav aria-label="Platform Console" className="flex items-center gap-2 text-sm">
                            <Link
                                href="/admin"
                                className={`rounded-md px-2.5 py-1 ${
                                    url === '/admin'
                                        ? 'bg-slate-800 font-medium text-white'
                                        : 'text-slate-400 hover:text-white'
                                }`}
                            >
                                Visão geral
                            </Link>
                            <Link
                                href="/admin/audit"
                                className={`inline-flex items-center gap-1 rounded-md px-2.5 py-1 ${
                                    url.startsWith('/admin/audit')
                                        ? 'bg-slate-800 font-medium text-white'
                                        : 'text-slate-400 hover:text-white'
                                }`}
                            >
                                <Activity className="h-3.5 w-3.5" />
                                Auditoria
                            </Link>
                        </nav>
                    </div>
                    <Link
                        href="/dashboard"
                        className="inline-flex items-center gap-1.5 text-xs text-slate-400 hover:text-white"
                    >
                        <ArrowLeft className="h-3.5 w-3.5" />
                        Voltar ao backoffice
                    </Link>
                </div>
            </header>
            <main className="mx-auto max-w-5xl px-6 py-8">{children}</main>
        </div>
    );
}
