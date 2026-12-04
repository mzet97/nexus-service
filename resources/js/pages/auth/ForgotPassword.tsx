import { Form, Link } from '@inertiajs/react';

export default function ForgotPassword() {
    return (
        <div className="flex min-h-screen items-center justify-center px-6">
            <div className="w-full max-w-sm">
                <h1 className="text-2xl font-semibold tracking-tight">Forgot password</h1>
                <p className="mt-1 text-sm text-zinc-500">
                    Enter your email and we'll send you a reset link. Back to{' '}
                    <Link href="/login" className="underline">
                        log in
                    </Link>
                    .
                </p>
                <Form method="post" action="/forgot-password" className="mt-6 space-y-4">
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
                            <button
                                disabled={processing}
                                className="w-full rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-white dark:text-zinc-900"
                            >
                                Send reset link
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </div>
    );
}
