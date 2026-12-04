import { Form, usePage } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface Endpoint {
    id: number;
    url: string;
    events: string | null;
}

interface Props {
    endpoints: Endpoint[];
}

export default function Webhooks({ endpoints }: Props) {
    const { status } = usePage().props as unknown as { status?: string };

    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight">Webhooks</h1>
                <p className="text-sm text-zinc-500">
                    Signed deliveries (HMAC over timestamp + payload). Internal addresses are rejected.
                </p>

                {status && (
                    <p className="mt-4 rounded-lg bg-amber-50 p-3 text-sm break-all text-amber-800 dark:bg-amber-950 dark:text-amber-200">
                        {status}
                    </p>
                )}

                <Form method="post" action="/settings/webhooks" className="mt-8 space-y-2">
                    <label className="sr-only" htmlFor="wh-url">
                        Endpoint URL
                    </label>
                    <input
                        id="wh-url"
                        name="url"
                        type="url"
                        required
                        placeholder="https://example.com/hooks"
                        className="w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                    />
                    <label className="sr-only" htmlFor="wh-events">
                        Events
                    </label>
                    <input
                        id="wh-events"
                        name="events"
                        placeholder="Events, comma-separated (default: all)"
                        className="w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                    />
                    <button className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white dark:bg-white dark:text-zinc-900">
                        Create webhook
                    </button>
                </Form>

                {endpoints.length === 0 ? (
                    <p className="mt-10 text-sm text-zinc-400">No webhooks yet.</p>
                ) : (
                    <ul className="mt-8 divide-y divide-zinc-100 dark:divide-zinc-900">
                        {endpoints.map((endpoint) => (
                            <li key={endpoint.id} className="flex items-center justify-between py-3">
                                <div>
                                    <p className="font-medium break-all">{endpoint.url}</p>
                                    <p className="text-xs text-zinc-400">events: {endpoint.events ?? 'all'}</p>
                                </div>
                                <Form method="delete" action={`/settings/webhooks/${endpoint.id}`}>
                                    <button className="text-sm text-red-600 hover:underline">Delete</button>
                                </Form>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AppLayout>
    );
}
