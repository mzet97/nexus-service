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

export default function Dashboard({ name, projects, checklist, metrics, organization_id, locale = 'en-US' }: Props) {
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

                {checklist && (
                    <section
                        className="mt-8 rounded-xl border border-zinc-200 p-5 dark:border-zinc-800"
                        aria-label="Guided tour"
                    >
                        <h2 className="font-medium">Try the whole kit in 5 minutes</h2>
                        <p className="mt-1 text-sm text-zinc-500">
                            Every step runs against real data in your organization. Press Ctrl+K anywhere to search.
                        </p>
                        <ol className="mt-4 space-y-2">
                            {TOUR.map((step) => (
                                <li key={step.key} className="flex items-center gap-3 text-sm">
                                    <span
                                        aria-hidden
                                        className={`flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-xs ${
                                            checklist[step.key]
                                                ? 'bg-emerald-100 text-emerald-700 dark:bg-emerald-950 dark:text-emerald-300'
                                                : 'bg-zinc-100 text-zinc-400 dark:bg-zinc-900'
                                        }`}
                                    >
                                        {checklist[step.key] ? '✓' : '·'}
                                    </span>
                                    {checklist[step.key] ? (
                                        <span className="text-zinc-400 line-through">{step.label}</span>
                                    ) : (
                                        <Link href={step.href} className="hover:underline">
                                            {step.label} →
                                        </Link>
                                    )}
                                </li>
                            ))}
                        </ol>
                    </section>
                )}

                <section className="mt-8">
                    <div className="flex items-center justify-between">
                        <h2 className="font-medium">
                            {t(locale, 'yourProjects')} ·{' '}
                            {plural(locale, projects.length, {
                                one: t(locale, 'projectsCountOne'),
                                other: t(locale, 'projectsCountOther'),
                            })}
                        </h2>
                        <Link href="/projects" className="text-sm text-zinc-500 hover:underline">
                            {t(locale, 'manageProjects')} →
                        </Link>
                    </div>
                    {projects.length === 0 ? (
                        <p className="mt-4 rounded-xl border border-dashed border-zinc-200 p-8 text-center text-sm text-zinc-400 dark:border-zinc-800">
                            {t(locale, 'noProjects')}{' '}
                            <Link href="/projects" className="underline">
                                Create one
                            </Link>
                        </p>
                    ) : (
                        <ul className="mt-4 divide-y divide-zinc-100 dark:divide-zinc-900">
                            {projects.map((project) => (
                                <li key={project.id} className="flex items-center justify-between py-3">
                                    <span className="font-medium">{project.name}</span>
                                    <span className="rounded-full bg-zinc-100 px-2 py-0.5 text-xs text-zinc-500 dark:bg-zinc-900">
                                        {project.status}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>
        </AppLayout>
    );
}
