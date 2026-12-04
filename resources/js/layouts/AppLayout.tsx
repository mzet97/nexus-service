import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import CommandPalette from '../components/CommandPalette';

const nav = [
    { href: '/dashboard', label: 'Dashboard' },
    { href: '/customers', label: 'Customers' },
    { href: '/quotes', label: 'Quotes' },
    { href: '/work-orders', label: 'Work Orders' },
    { href: '/field', label: 'Field (PWA)' },
    { href: '/projects', label: 'Projects' },
    { href: '/organizations', label: 'Organizations' },
    { href: '/billing', label: 'Billing & Usage' },
    { href: '/files', label: 'Files' },
    { href: '/workflows', label: 'Workflows' },
    { href: '/notifications', label: 'Notifications' },
    { href: '/settings/api-keys', label: 'API Keys' },
    { href: '/settings/webhooks', label: 'Webhooks' },
    { href: '/ai', label: 'AI Playground' },
    { href: '/profile', label: 'Profile' },
    { href: '/admin', label: 'Platform Admin' },
];

export default function AppLayout({ children }: { children: ReactNode }) {
    const { url } = usePage();

    return (
        <div className="flex min-h-screen bg-black text-zinc-100">
            <aside className="hidden w-56 shrink-0 border-r border-zinc-100 px-4 py-6 md:block dark:border-zinc-900">
                <Link href="/dashboard" className="px-2 font-semibold tracking-tight">
                    Nexus Service
                </Link>
                <nav aria-label="App" className="mt-6 space-y-1">
                    {nav.map((item) => (
                        <Link
                            key={item.href}
                            href={item.href}
                            className={`block rounded-md px-2 py-1.5 text-sm ${
                                url.startsWith(item.href)
                                    ? 'bg-violet-600 font-medium text-white'
                                    : 'text-zinc-500 hover:text-zinc-900 dark:hover:text-white'
                            }`}
                        >
                            {item.label}
                        </Link>
                    ))}
                </nav>
                <Form method="post" action="/logout" className="mt-8 px-2">
                    <button className="text-sm text-zinc-500 hover:underline">Log out</button>
                </Form>
            </aside>

            <div className="min-w-0 flex-1">
                <nav
                    aria-label="App"
                    className="flex flex-wrap gap-2 border-b border-zinc-100 px-6 py-3 md:hidden dark:border-zinc-900"
                >
                    {nav.map((item) => (
                        <Link
                            key={item.href}
                            href={item.href}
                            className="rounded-full border border-zinc-200 px-3 py-1 text-xs text-zinc-500 dark:border-zinc-800"
                        >
                            {item.label}
                        </Link>
                    ))}
                </nav>
                {children}
            </div>
            <CommandPalette />
        </div>
    );
}
