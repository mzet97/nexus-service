import { Form } from '@inertiajs/react';
import { LogOut, ShieldCheck } from 'lucide-react';
import type { ReactNode } from 'react';

/**
 * Surface D — Customer Portal (SPEC-016 / SPEC-032 / SPEC-034):
 * Isolated light self-service surface backed by a dedicated HttpOnly
 * PortalSession cookie, completely separated from internal backoffice views.
 */
export default function PortalLayout({ customerName, children }: { customerName: string; children: ReactNode }) {
    return (
        <div className="min-h-screen bg-[#F8FAFC] font-sans text-slate-900 antialiased">
            <header className="border-b border-slate-200 bg-white">
                <div className="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-3 px-4 py-4">
                    <div>
                        <p className="flex items-center gap-1.5 text-xs font-semibold tracking-wider text-blue-700 uppercase">
                            <ShieldCheck className="h-3.5 w-3.5" />
                            <span>Portal do Cliente · Sessão Protegida</span>
                        </p>
                        <h1 className="mt-0.5 text-xl font-semibold text-slate-900">Olá, {customerName}</h1>
                    </div>
                    <Form method="post" action="/portal/logout">
                        <button className="inline-flex min-h-10 items-center gap-1.5 rounded-lg border border-slate-300 bg-white px-3 py-1.5 text-xs font-medium text-slate-700 hover:bg-slate-50">
                            <LogOut className="h-3.5 w-3.5" />
                            <span>Encerrar sessão</span>
                        </button>
                    </Form>
                </div>
            </header>

            <main className="mx-auto max-w-3xl space-y-6 px-4 py-6">{children}</main>

            <footer className="mx-auto max-w-3xl px-4 pb-8 text-center text-xs text-slate-500">
                Ambiente exclusivo da sua empresa. Em caso de dúvida ou necessidade de revogar o acesso, contate seu
                prestador de serviço.
            </footer>
        </div>
    );
}
