import { Form, Link, usePage } from '@inertiajs/react';
import { ClipboardCheck, LayoutGrid, LogOut, Wrench } from 'lucide-react';
import type { ReactNode } from 'react';

/**
 * Surface C — Technician Field App (SPEC-002 / SPEC-034):
 * High-contrast light mode engineered for outdoor/field readability with
 * >= 44px touch targets and a mobile bottom bar.
 */
export default function TechnicianLayout({
    organizationName,
    assignedOnly,
    children,
}: {
    organizationName: string;
    assignedOnly?: boolean;
    children: ReactNode;
}) {
    const { url } = usePage();

    return (
        <div className="min-h-screen bg-[#F4F5F8] pb-24 font-sans text-slate-900 antialiased">
            <header className="sticky top-0 z-20 border-b border-slate-200 bg-white/95 px-4 py-3 backdrop-blur">
                <div className="mx-auto flex max-w-xl items-center justify-between gap-2">
                    <div>
                        <p className="text-[11px] font-semibold tracking-wider text-blue-700 uppercase">
                            {organizationName}
                        </p>
                        <h1 className="text-lg font-semibold text-slate-900">Atendimentos em campo</h1>
                    </div>
                    <div className="flex items-center gap-2">
                        <span className="shrink-0 whitespace-nowrap rounded-full border border-emerald-200 bg-emerald-50 px-2.5 py-1 text-[11px] font-medium text-emerald-700">
                            {assignedOnly ? 'Minhas OS' : 'Online'}
                        </span>
                        <Form method="post" action="/logout">
                            <button
                                aria-label="Sair"
                                className="flex min-h-10 min-w-10 items-center justify-center rounded-xl border border-slate-200 text-slate-600 hover:bg-slate-50"
                            >
                                <LogOut className="h-4 w-4" />
                            </button>
                        </Form>
                    </div>
                </div>
            </header>

            <main className="mx-auto max-w-xl px-3 py-4">{children}</main>

            <nav
                aria-label="Navegação do técnico"
                className="fixed inset-x-0 bottom-0 z-20 border-t border-slate-200 bg-white px-2 py-2 shadow-lg"
            >
                <div className="mx-auto grid max-w-xl grid-cols-3 gap-1">
                    <Link
                        href="/field"
                        className={`flex min-h-11 flex-col items-center justify-center gap-0.5 rounded-xl text-xs font-medium ${
                            url.startsWith('/field') ? 'bg-blue-50 text-blue-700' : 'text-slate-600'
                        }`}
                    >
                        <Wrench className="h-4 w-4" />
                        <span>Hoje</span>
                    </Link>
                    <Link
                        href="/work-orders"
                        className={`flex min-h-11 flex-col items-center justify-center gap-0.5 rounded-xl text-xs font-medium ${
                            url.startsWith('/work-orders') ? 'bg-blue-50 text-blue-700' : 'text-slate-600'
                        }`}
                    >
                        <ClipboardCheck className="h-4 w-4" />
                        <span>Ordens</span>
                    </Link>
                    <Link
                        href="/dashboard"
                        className="flex min-h-11 flex-col items-center justify-center gap-0.5 rounded-xl text-xs font-medium text-slate-600"
                    >
                        <LayoutGrid className="h-4 w-4" />
                        <span>Painel</span>
                    </Link>
                </div>
            </nav>
        </div>
    );
}
