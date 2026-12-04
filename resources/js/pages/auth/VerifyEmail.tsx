import { Form } from '@inertiajs/react';

interface Props {
    email: string;
}

export default function VerifyEmail({ email }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center px-6">
            <div className="w-full max-w-sm text-center">
                <h1 className="text-2xl font-semibold tracking-tight">Verify your email</h1>
                <p className="mt-2 text-sm text-zinc-500">
                    We sent a verification link to <strong>{email}</strong>. Open it to finish setting up your account.
                </p>
                <Form method="post" action="/verify-email" className="mt-6">
                    <button className="w-full rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white dark:bg-white dark:text-zinc-900">
                        Resend verification link
                    </button>
                </Form>
            </div>
        </div>
    );
}
