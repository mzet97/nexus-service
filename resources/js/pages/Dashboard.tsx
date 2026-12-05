import { Link, router } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';
import { useEcho } from '@laravel/echo-react';

import { plural, t, type Locale } from '../i18n';

interface Project {
    id: number;
    name: string;
    status: string;
}

interface Checklist {
    has_project: boolean;
    has_member: boolean;
    has_file: boolean;
    has_api_key: boolean;
    has_webhook: boolean;
    has_subscription: boolean;
}

interface RecentOrder {
    id: number;
    title: string;
    status: string;
}

interface RecentQuote {
    id: number;
    title: string;
    status: string;
    total_cents: number;
}

interface Metrics {
    customers: number;
    open_work_orders: number;
    completed_work_orders: number;
    approved_quotes_cents: number;
}

interface Props {
    name: string;
    projects: Project[];
    checklist?: Checklist;
    metrics?: Metrics;
    recent_orders?: RecentOrder[];
    recent_quotes?: RecentQuote[];
    organization_id?: number;
    locale?: Locale;
}

const TOUR: { key: keyof Checklist; label: string; href: string }[] = [
    { key: 'has_project', label: 'Create your first project', href: '/projects' },
    { key: 'has_member', label: 'Invite a teammate', href: '/organizations' },
    { key: 'has_file', label: 'Upload a file (signed downloads)', href: '/files' },
    { key: 'has_api_key', label: 'Create an API key (shown once)', href: '/settings/api-keys' },
    { key: 'has_webhook', label: 'Register a webhook endpoint', href: '/settings/webhooks' },
    { key: 'has_subscription', label: 'Start a subscription', href: '/billing' },
];

export default function Dashboard({
    name,
    projects,
    checklist,
    metrics,
    recent_orders = [],
    recent_quotes = [],
    organization_id,
    locale = 'en-US',
}: Props) {
    // Live updates (SPEC-020): reload when the organization channel
    // reports a new project or member. Guests never reach this page.
    useEcho(organization_id ? `organizations.${organization_id}` : 'noop', 'ProjectCreated', () => {
        if (organization_id) router.reload({ only: ['projects'] });
    });
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <header className="flex items-center justify-between">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'dashboard')}</h1>
                        <p className="text-sm text-zinc-500">
                            {t(locale, 'welcomeBack')}, {name}.
                        </p>
                    </div>
                    <nav className="flex items-center gap-4 text-sm text-zinc-500">
                        <Link href="/organizations" className="hover:underline">
                            Organizations
                        </Link>
                        <Link href="/ai" className="hover:underline">
                            AI Playground
                        </Link>
                        <Link href="/profile" className="hover:underline">
                            Profile
                        </Link>
                    </nav>
                </header>

                {metrics && (
                    <section aria-label="Business metrics" className="mt-8 grid grid-cols-2 gap-3 xl:grid-cols-4">
                        {[
                            ['Customers', String(metrics.customers)],
                            ['Open work orders', String(metrics.open_work_orders)],
                            ['Completed jobs', String(metrics.completed_work_orders)],
                            [
                                'Approved quotes',
                                new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' }).format(
                                    metrics.approved_quotes_cents / 100,
                                ),
                            ],
                        ].map(([label, value]) => (
                            <div key={label} className="rounded-xl bg-violet-600/10 p-4 dark:bg-violet-500/10">
                                <p className="text-xs text-zinc-500">{label}</p>
                                <p className="mt-1 text-xl font-semibold">{value}</p>
                            </div>
                        ))}
                    </section>
                )}

                <section className="mt-8 grid gap-6 lg:grid-cols-2">
                    <div>
                        <div className="flex items-center justify-between">
                            <h2 className="font-medium">Recent work orders</h2>
                            <Link href="/work-orders" className="text-sm text-zinc-500 hover:underline">
                                All work orders →
                            </Link>
                        </div>
                        {recent_orders.length === 0 ? (
                            <p className="mt-4 rounded-xl border border-dashed border-zinc-200 p-6 text-center text-sm text-zinc-400 dark:border-zinc-800">
                                No work orders yet.{' '}
                                <Link href="/quotes" className="underline">
                                    Convert an approved quote
                                </Link>
                            </p>
                        ) : (
                            <ul className="mt-4 divide-y divide-zinc-100 dark:divide-zinc-900">
                                {recent_orders.map((order) => (
                                    <li key={order.id} className="flex items-center justify-between py-3">
                                        <span className="font-medium">{order.title}</span>
                                        <span className="rounded-full bg-zinc-100 px-2 py-0.5 text-xs text-zinc-500 dark:bg-zinc-900">
                                            {order.status}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </div>
                    <div>
                        <div className="flex items-center justify-between">
                            <h2 className="font-medium">Recent quotes</h2>
                            <Link href="/quotes" className="text-sm text-zinc-500 hover:underline">
                                All quotes →
                            </Link>
                        </div>
                        {recent_quotes.length === 0 ? (
                            <p className="mt-4 rounded-xl border border-dashed border-zinc-200 p-6 text-center text-sm text-zinc-400 dark:border-zinc-800">
                                No quotes yet.{' '}
                                <Link href="/customers" className="underline">
                                    Add a customer first
                                </Link>
                            </p>
                        ) : (
                            <ul className="mt-4 divide-y divide-zinc-100 dark:divide-zinc-900">
                                {recent_quotes.map((quote) => (
                                    <li key={quote.id} className="flex items-center justify-between py-3">
                                        <span className="font-medium">{quote.title}</span>
                                        <span className="text-xs text-zinc-500">
                                            {quote.status} ·{' '}
                                            {new Intl.NumberFormat('pt-BR', {
                                                style: 'currency',
                                                currency: 'BRL',
                                            }).format(quote.total_cents / 100)}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        )}
                    </div>
                </section>
            </div>
        </AppLayout>
    );
}
