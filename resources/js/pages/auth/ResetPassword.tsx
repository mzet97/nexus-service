import { Form } from '@inertiajs/react';

interface Props {
    token: string;
    email: string;
}

export default function ResetPassword({ token, email }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center px-6">
            <div className="w-full max-w-sm">
                <h1 className="text-2xl font-semibold tracking-tight">Reset password</h1>
                <p className="mt-1 text-sm text-zinc-500">Choose a new password for {email}.</p>
                <Form method="post" action="/reset-password" className="mt-6 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <input type="hidden" name="token" value={token} />
                            <input type="hidden" name="email" value={email} />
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
                                Reset password
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </div>
    );
}
