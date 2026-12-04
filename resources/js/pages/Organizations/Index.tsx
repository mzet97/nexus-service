import { Form } from '@inertiajs/react';
import AppLayout from '../../layouts/AppLayout';

import { t, type Locale } from '../../i18n';

interface Organization {
    id: number;
    name: string;
    slug: string;
}

interface Membership {
    id: number;
    organization_id: number;
    role: string;
}

interface Props {
    organizations: Organization[];
    memberships: Membership[];
    active_organization_id: number | null;
    locale?: Locale;
}

export default function Index({ organizations, memberships, active_organization_id, locale = 'en-US' }: Props) {
    const roleFor = (id: number) => memberships.find((m) => m.organization_id === id)?.role ?? 'member';

    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <header className="flex items-center justify-between">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'organizationsTitle')}</h1>
                        <p className="text-sm text-zinc-500">{t(locale, 'organizationsNote')}</p>
                    </div>
                    <a href="/dashboard" className="text-sm text-zinc-500 hover:underline">
                        ← {t(locale, 'backDashboard')}
                    </a>
                </header>

                <Form method="post" action="/organizations" className="mt-8 flex gap-2">
                    {({ errors }) => (
                        <>
                            <div className="w-full">
                                <label className="sr-only" htmlFor="org-name">
                                    Organization name
                                </label>
                                <input
                                    id="org-name"
                                    name="name"
                                    required
                                    placeholder={t(locale, 'newOrganizationName')}
                                    className="w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                {errors.name && <p className="mt-1 text-xs text-red-600">{errors.name}</p>}
                            </div>
                            <button className="shrink-0 rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white dark:bg-white dark:text-zinc-900">
                                Create
                            </button>
                        </>
                    )}
                </Form>

                {organizations.length === 0 ? (
                    <p className="mt-10 rounded-xl border border-dashed border-zinc-200 p-8 text-center text-sm text-zinc-400 dark:border-zinc-800">
                        {t(locale, 'noOrganizations')}
                    </p>
                ) : (
                    <ul className="mt-8 divide-y divide-zinc-100 dark:divide-zinc-900">
                        {organizations.map((org) => (
                            <li key={org.id} className="flex items-center justify-between py-3">
                                <div>
                                    <p className="font-medium">{org.name}</p>
                                    <p className="text-sm text-zinc-500">{org.slug}</p>
                                </div>
                                <span className="flex items-center gap-2">
                                    {org.id === active_organization_id && (
                                        <span className="rounded-full bg-emerald-100 px-2 py-0.5 text-xs text-emerald-700 dark:bg-emerald-950 dark:text-emerald-300">
                                            {t(locale, 'active')}
                                        </span>
                                    )}
                                    <span className="rounded-full bg-zinc-100 px-2 py-0.5 text-xs text-zinc-500 dark:bg-zinc-900">
                                        {roleFor(org.id)}
                                    </span>
                                    <Form method="post" action={`/organizations/${org.id}/switch`}>
                                        <button className="text-xs text-zinc-500 underline">
                                            {t(locale, 'switch')}
                                        </button>
                                    </Form>
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AppLayout>
    );
}
