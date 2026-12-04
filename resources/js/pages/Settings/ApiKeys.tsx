import { Form, usePage } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface ApiKey {
    id: number;
    name: string;
    scopes: string | null;
    expires_at: string | null;
}

interface Props {
    keys: ApiKey[];
}

export default function ApiKeys({ keys }: Props) {
    const { status } = usePage().props as unknown as { status?: string };

    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight">API Keys</h1>
                <p className="text-sm text-zinc-500">
                    Only hashes are stored. The full token is shown exactly once, right after creation.
                </p>

                {status && (
                    <p className="mt-4 rounded-lg bg-amber-50 p-3 text-sm break-all text-amber-800 dark:bg-amber-950 dark:text-amber-200">
                        {status}
                    </p>
                )}

                <Form method="post" action="/settings/api-keys" className="mt-8 flex gap-2">
                    <label className="sr-only" htmlFor="key-name">
                        Key name
                    </label>
                    <input
                        id="key-name"
                        name="name"
                        required
                        placeholder="Key name (e.g. CI)"
                        className="w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                    />
                    <button className="shrink-0 rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white dark:bg-white dark:text-zinc-900">
                        Create key
                    </button>
                </Form>

                {keys.length === 0 ? (
                    <p className="mt-10 text-sm text-zinc-400">No API keys yet.</p>
                ) : (
                    <ul className="mt-8 divide-y divide-zinc-100 dark:divide-zinc-900">
                        {keys.map((key) => (
                            <li key={key.id} className="flex items-center justify-between py-3">
                                <div>
                                    <p className="font-medium">{key.name}</p>
                                    <p className="text-xs text-zinc-400">
                                        scopes: {key.scopes ?? 'all'} · expires: {key.expires_at ?? 'never'}
                                    </p>
                                </div>
                                <Form method="delete" action={`/settings/api-keys/${key.id}`}>
                                    <button className="text-sm text-red-600 hover:underline">Revoke</button>
                                </Form>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AppLayout>
    );
}
