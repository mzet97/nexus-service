import { Form, Link, usePage } from '@inertiajs/react';
import {
    Bell,
    Building2,
    CalendarClock,
    CalendarSync,
    ChevronDown,
    ClipboardList,
    Cpu,
    CreditCard,
    FileCheck2,
    FileSpreadsheet,
    FolderOpen,
    Headset,
    KanbanSquare,
    KeyRound,
    LayoutDashboard,
    ListChecks,
    LogOut,
    Package,
    Smartphone,
    UserCircle,
    Users,
    Webhook,
    Workflow,
} from 'lucide-react';
import { useState, type ReactNode } from 'react';

import CommandPalette from '../components/CommandPalette';

interface NavGroup {
    title: string;
    items: { href: string; label: string; icon: ReactNode }[];
}

const BUSINESS_GROUPS: NavGroup[] = [
    {
        title: 'Visão geral',
        items: [{ href: '/dashboard', label: 'Painel operacional', icon: <LayoutDashboard className="h-4 w-4" /> }],
    },
    {
        title: 'Comercial',
        items: [
            { href: '/customers', label: 'Clientes', icon: <Users className="h-4 w-4" /> },
            { href: '/pipeline', label: 'Pipeline', icon: <KanbanSquare className="h-4 w-4" /> },
            { href: '/catalog', label: 'Catálogo', icon: <Package className="h-4 w-4" /> },
            { href: '/quotes', label: 'Orçamentos', icon: <FileSpreadsheet className="h-4 w-4" /> },
            { href: '/contracts', label: 'Contratos & SLA', icon: <FileCheck2 className="h-4 w-4" /> },
        ],
    },
    {
        title: 'Operações',
        items: [
            { href: '/scheduling', label: 'Agenda e despacho', icon: <CalendarClock className="h-4 w-4" /> },
            { href: '/tickets', label: 'Chamados (SLA)', icon: <Headset className="h-4 w-4" /> },
            { href: '/work-orders', label: 'Ordens de serviço', icon: <ClipboardList className="h-4 w-4" /> },
            { href: '/preventive', label: 'Preventivas', icon: <CalendarSync className="h-4 w-4" /> },
            { href: '/assets', label: 'Equipamentos & QR', icon: <Cpu className="h-4 w-4" /> },
            { href: '/service-templates', label: 'Templates de serviço', icon: <ListChecks className="h-4 w-4" /> },
            { href: '/field', label: 'Operação em campo', icon: <Smartphone className="h-4 w-4" /> },
            { href: '/workflows', label: 'Automações', icon: <Workflow className="h-4 w-4" /> },
        ],
    },
    {
        title: 'Configurações',
        items: [
            { href: '/organizations', label: 'Empresa e equipe', icon: <Building2 className="h-4 w-4" /> },
            { href: '/billing', label: 'Plano e assinatura', icon: <CreditCard className="h-4 w-4" /> },
            { href: '/files', label: 'Documentos', icon: <FolderOpen className="h-4 w-4" /> },
            { href: '/notifications', label: 'Notificações', icon: <Bell className="h-4 w-4" /> },
            { href: '/profile', label: 'Meu perfil', icon: <UserCircle className="h-4 w-4" /> },
        ],
    },
];

const ADVANCED_ITEMS = [
    { href: '/settings/api-keys', label: 'Chaves de API', icon: <KeyRound className="h-4 w-4" /> },
    { href: '/settings/webhooks', label: 'Webhooks', icon: <Webhook className="h-4 w-4" /> },
];

/**
 * Surface B — Business Backoffice (SPEC-002 / SPEC-034 / FIND-010):
 * Dark navy + violet workspace with business-oriented PT-BR navigation.
 * Developer tools (API Keys, Webhooks) stay collapsed under Advanced Settings;
 * demo Projects, AI Playground, and Platform Admin are intentionally excluded
 * from the primary business menu.
 */
export default function BackofficeLayout({ children }: { children: ReactNode }) {
    const { url } = usePage();
    const isOnAdvanced = ADVANCED_ITEMS.some((item) => url.startsWith(item.href));
    const [advancedOpen, setAdvancedOpen] = useState(isOnAdvanced);

    return (
        <div className="flex min-h-screen bg-[#0B0B1A] text-slate-100">
            <aside className="hidden w-64 shrink-0 flex-col border-r border-[#26264A] bg-[#0F0F22] px-4 py-5 md:flex">
                <Link
                    href="/dashboard"
                    className="flex items-center gap-2.5 rounded-lg px-2 py-1.5 font-semibold tracking-tight text-white focus-visible:ring-2 focus-visible:ring-violet-500 focus-visible:outline-none"
                >
                    <span className="flex h-8 w-8 items-center justify-center rounded-lg bg-gradient-to-br from-violet-500 to-fuchsia-600 text-sm font-bold text-white shadow-sm">
                        N
                    </span>
                    <div className="leading-tight">
                        <span className="block text-sm font-semibold">Nexus Service</span>
                        <span className="block text-[11px] font-normal text-slate-400">Gestão operacional</span>
                    </div>
                </Link>

                <nav aria-label="Navegação empresarial" className="mt-6 flex-1 space-y-5 overflow-y-auto">
                    {BUSINESS_GROUPS.map((group) => (
                        <div key={group.title}>
                            <p className="px-2 text-[11px] font-semibold tracking-wider text-slate-500 uppercase">
                                {group.title}
                            </p>
                            <div className="mt-1.5 space-y-0.5">
                                {group.items.map((item) => {
                                    const active =
                                        url === item.href || (item.href !== '/dashboard' && url.startsWith(item.href));
                                    return (
                                        <Link
                                            key={item.href}
                                            href={item.href}
                                            className={`flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-sm transition-colors focus-visible:ring-2 focus-visible:ring-violet-500 focus-visible:outline-none ${
                                                active
                                                    ? 'bg-violet-600 font-medium text-white shadow-sm'
                                                    : 'text-slate-300 hover:bg-[#1A1A35] hover:text-white'
                                            }`}
                                        >
                                            {item.icon}
                                            <span>{item.label}</span>
                                        </Link>
                                    );
                                })}
                            </div>
                        </div>
                    ))}

                    <div className="border-t border-[#26264A] pt-3">
                        <button
                            type="button"
                            onClick={() => setAdvancedOpen((v) => !v)}
                            aria-expanded={advancedOpen}
                            className="flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-xs font-medium text-slate-400 hover:bg-[#1A1A35] hover:text-slate-200"
                        >
                            <span>Integrações técnicas</span>
                            <ChevronDown
                                className={`h-3.5 w-3.5 transition-transform ${advancedOpen ? 'rotate-180' : ''}`}
                            />
                        </button>
                        {advancedOpen && (
                            <div className="mt-1 space-y-0.5">
                                {ADVANCED_ITEMS.map((item) => {
                                    const active = url.startsWith(item.href);
                                    return (
                                        <Link
                                            key={item.href}
                                            href={item.href}
                                            className={`flex items-center gap-2.5 rounded-lg px-2.5 py-2 text-sm transition-colors ${
                                                active
                                                    ? 'bg-violet-600 font-medium text-white'
                                                    : 'text-slate-400 hover:bg-[#1A1A35] hover:text-white'
                                            }`}
                                        >
                                            {item.icon}
                                            <span>{item.label}</span>
                                        </Link>
                                    );
                                })}
                            </div>
                        )}
                    </div>
                </nav>

                <Form method="post" action="/logout" className="mt-4 border-t border-[#26264A] pt-3">
                    <button className="flex w-full items-center gap-2 rounded-lg px-2.5 py-2 text-sm text-slate-400 hover:bg-[#1A1A35] hover:text-white">
                        <LogOut className="h-4 w-4" />
                        <span>Sair</span>
                    </button>
                </Form>
            </aside>

            <div className="flex min-w-0 flex-1 flex-col">
                <header className="flex items-center justify-between gap-2 border-b border-[#26264A] bg-[#0F0F22] px-4 py-3 md:hidden">
                    <Link href="/dashboard" className="flex items-center gap-2 font-semibold text-white">
                        <span className="flex h-7 w-7 items-center justify-center rounded-md bg-violet-600 text-xs font-bold">
                            N
                        </span>
                        <span className="text-sm">Nexus Service</span>
                    </Link>
                    <Form method="post" action="/logout">
                        <button className="rounded-lg border border-[#26264A] px-2.5 py-1 text-xs text-slate-300">
                            Sair
                        </button>
                    </Form>
                </header>

                <nav
                    aria-label="Navegação móvel"
                    className="flex gap-1.5 overflow-x-auto border-b border-[#26264A] bg-[#0F0F22] px-4 py-2 md:hidden"
                >
                    {[
                        { href: '/dashboard', label: 'Painel' },
                        { href: '/customers', label: 'Clientes' },
                        { href: '/pipeline', label: 'Pipeline' },
                        { href: '/catalog', label: 'Catálogo' },
                        { href: '/quotes', label: 'Orçamentos' },
                        { href: '/contracts', label: 'Contratos' },
                        { href: '/scheduling', label: 'Agenda' },
                        { href: '/tickets', label: 'Chamados' },
                        { href: '/work-orders', label: 'OS' },
                        { href: '/preventive', label: 'Preventivas' },
                        { href: '/assets', label: 'Ativos' },
                        { href: '/field', label: 'Campo' },
                        { href: '/organizations', label: 'Equipe' },
                        { href: '/billing', label: 'Plano' },
                    ].map((item) => {
                        const active = url === item.href || (item.href !== '/dashboard' && url.startsWith(item.href));
                        return (
                            <Link
                                key={item.href}
                                href={item.href}
                                className={`shrink-0 rounded-full px-3 py-1.5 text-xs font-medium ${
                                    active ? 'bg-violet-600 text-white' : 'border border-[#26264A] text-slate-300'
                                }`}
                            >
                                {item.label}
                            </Link>
                        );
                    })}
                </nav>

                <main className="min-w-0 flex-1">{children}</main>
            </div>
            <CommandPalette />
        </div>
    );
}
