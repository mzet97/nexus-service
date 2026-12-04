import { Form } from '@inertiajs/react';
import AppLayout from '../../layouts/AppLayout';

import { t, type Locale } from '../../i18n';

interface Project {
    id: number;
    name: string;
    description: string | null;
    status: string;
}

interface Organization {
    id: number;
    name: string;
    slug: string;
}

interface Props {
    projects: Project[];
    organization: Organization;
    locale?: Locale;
}

export default function Index({ projects, organization, locale = 'en-US' }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <header className="flex items-center justify-between">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'projects')}</h1>
                        <p className="text-sm text-zinc-500">
                            {organization.name} · {t(locale, 'exampleModule')}
                        </p>
                    </div>
                    <a href="/" className="text-sm text-zinc-500 hover:underline">
                        ← {t(locale, 'backHome')}
                    </a>
                </header>

                <Form method="post" action="/projects" className="mt-8 flex gap-2">
                    {({ errors }) => (
                        <>
                            <div className="w-full">
                                <label className="sr-only" htmlFor="name">
                                    Project name
                                </label>
                                <input
                                    id="name"
                                    name="name"
                                    required
                                    placeholder={t(locale, 'newProjectName')}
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

                {projects.length === 0 ? (
                    <p className="mt-10 rounded-xl border border-dashed border-zinc-200 p-8 text-center text-sm text-zinc-400 dark:border-zinc-800">
                        {t(locale, 'noProjects')}
                    </p>
                ) : (
                    <ul className="mt-8 divide-y divide-zinc-100 dark:divide-zinc-900">
                        {projects.map((project) => (
                            <li key={project.id} className="flex items-center justify-between py-3">
                                <div>
                                    <p className="font-medium">{project.name}</p>
                                    {project.description && (
                                        <p className="text-sm text-zinc-500">{project.description}</p>
                                    )}
                                </div>
                                <span className="rounded-full bg-zinc-100 px-2 py-0.5 text-xs text-zinc-500 dark:bg-zinc-900">
                                    {project.status}
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AppLayout>
    );
}
