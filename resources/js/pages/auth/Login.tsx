import { Form, Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { detectLocale, t, type Locale } from '../../i18n';

export default function Login() {
    const [locale, setLocale] = useState<Locale>('en-US');

    useEffect(() => {
        setLocale(detectLocale());
    }, []);

    return (
        <div className="flex min-h-screen items-center justify-center px-6">
            <div className="w-full max-w-sm">
                <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'logIn')}</h1>
                <p className="mt-1 text-sm text-zinc-500">
                    {t(locale, 'newHere')}{' '}
                    <Link href="/register" className="underline">
                        Create an account
                    </Link>
                </p>
                <Form method="post" action="/login" className="mt-6 space-y-4">
                    {({ errors, processing }) => (
                        <>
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
                                    autoComplete="current-password"
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                            </div>
                            <label className="flex items-center gap-2 text-sm text-zinc-500">
                                <input name="remember" type="checkbox" value="true" /> {t(locale, 'rememberMe')}
                            </label>
                            <button
                                disabled={processing}
                                className="w-full rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-white dark:text-zinc-900"
                            >
                                Log in
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </div>
    );
}
