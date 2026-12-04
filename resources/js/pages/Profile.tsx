import { Form } from '@inertiajs/react';
import AppLayout from '../layouts/AppLayout';

import { t, type Locale } from '../i18n';

interface Props {
    name: string;
    email: string;
    locale?: Locale;
}

export default function Profile({ name, email, locale = 'en-US' }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'profile')}</h1>
                <p className="text-sm text-zinc-500">{t(locale, 'profileNote')}</p>

                <Form method="post" action="/profile" className="mt-8 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="name" className="text-sm font-medium">
                                    Name
                                </label>
                                <input
                                    id="name"
                                    name="name"
                                    defaultValue={name}
                                    required
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                {errors.name && <p className="mt-1 text-xs text-red-600">{errors.name}</p>}
                            </div>
                            <div>
                                <label htmlFor="email" className="text-sm font-medium">
                                    Email
                                </label>
                                <input
                                    id="email"
                                    value={email}
                                    disabled
                                    className="mt-1 w-full rounded-lg border border-zinc-200 bg-zinc-50 px-3 py-2 text-sm text-zinc-400 dark:border-zinc-800 dark:bg-zinc-900"
                                />
                            </div>
                            <button
                                disabled={processing}
                                className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-white dark:text-zinc-900"
                            >
                                {t(locale, 'saveProfile')}
                            </button>
                        </>
                    )}
                </Form>

                <h2 className="mt-12 font-medium">{t(locale, 'changePassword')}</h2>
                <Form method="post" action="/profile/password" className="mt-4 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="current_password" className="text-sm font-medium">
                                    Current password
                                </label>
                                <input
                                    id="current_password"
                                    name="current_password"
                                    type="password"
                                    required
                                    autoComplete="current-password"
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                {errors.current_password && (
                                    <p className="mt-1 text-xs text-red-600">{errors.current_password}</p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="password" className="text-sm font-medium">
                                    New password
                                </label>
                                <input
                                    id="password"
                                    name="password"
                                    type="password"
                                    required
                                    autoComplete="new-password"
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                {errors.password && <p className="mt-1 text-xs text-red-600">{errors.password}</p>}
                            </div>
                            <div>
                                <label htmlFor="password_confirmation" className="text-sm font-medium">
                                    Confirm new password
                                </label>
                                <input
                                    id="password_confirmation"
                                    name="password_confirmation"
                                    type="password"
                                    required
                                    autoComplete="new-password"
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                            </div>
                            <button
                                disabled={processing}
                                className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-white dark:text-zinc-900"
                            >
                                {t(locale, 'updatePassword')}
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
