import { Form } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface AppNotification {
    id: number;
    title: string;
    body: string | null;
    read_at: string | null;
}

interface Props {
    notifications: AppNotification[];
    unread: number;
}

export default function Index({ notifications, unread }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight">Notifications</h1>
                <p className="text-sm text-zinc-500">{unread} unread</p>

                {notifications.length === 0 ? (
                    <p className="mt-10 rounded-xl border border-dashed border-zinc-200 p-8 text-center text-sm text-zinc-400 dark:border-zinc-800">
                        No notifications yet.
                    </p>
                ) : (
                    <ul className="mt-8 divide-y divide-zinc-100 dark:divide-zinc-900">
                        {notifications.map((n) => (
                            <li key={n.id} className="flex items-start justify-between gap-4 py-3">
                                <div>
                                    <p className={`font-medium ${n.read_at ? 'text-zinc-400' : ''}`}>{n.title}</p>
                                    {n.body && <p className="text-sm text-zinc-500">{n.body}</p>}
                                </div>
                                {!n.read_at && (
                                    <Form method="post" action={`/notifications/${n.id}/read`}>
                                        <button className="shrink-0 text-sm text-zinc-500 hover:underline">
                                            Mark read
                                        </button>
                                    </Form>
                                )}
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AppLayout>
    );
}
