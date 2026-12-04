import { Form, Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { detectLocale, t, type Locale } from '../../i18n';

export default function Register() {
    const [locale, setLocale] = useState<Locale>('en-US');

    useEffect(() => {
        setLocale(detectLocale());
    }, []);

    return (
        <div className="flex min-h-screen items-center justify-center px-6">
            <div className="w-full max-w-sm">
                <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'createAccount')}</h1>
                <p className="mt-1 text-sm text-zinc-500">
                    {t(locale, 'alreadyRegistered')}{' '}
                    <Link href="/login" className="underline">
                        Log in
                    </Link>
                </p>
                <Form method="post" action="/register" className="mt-6 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="name" className="text-sm font-medium">
                                    Name
                                </label>
                                <input
                                    id="name"
                                    name="name"
                                    required
                                    autoComplete="name"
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
                                    name="email"
                                    type="email"
                                    required
                                    autoComplete="email"
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                {errors.email && <p className="mt-1 text-xs text-red-600">{errors.email}</p>}
                            </div>
                            <div>
                                <label htmlFor="password" className="text-sm font-medium">
                                    Password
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
                                    Confirm password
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
                                className="w-full rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-white dark:text-zinc-900"
                            >
                                {t(locale, 'registerSubmit')}
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </div>
    );
}
