import { Form, Link } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface ChecklistItem {
    id: number;
    label: string;
    required: boolean;
    done: boolean;
}

interface Order {
    id: number;
    customer_id: number;
    title: string;
    status: string;
    scheduled_for: string | null;
    report: string | null;
    checklist: ChecklistItem[];
}

interface Props {
    orders: Order[];
    organization: { name: string };
}

export default function WorkOrders({ orders, organization }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <header className="flex items-start justify-between">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">Work Orders</h1>
                        <p className="text-sm text-zinc-500">
                            {organization.name} · Completion is blocked while required checklist items are pending.
                        </p>
                    </div>
                    <Link href="/field" className="rounded-lg bg-violet-600 px-3 py-2 text-sm font-medium text-white">
                        Open field view (PWA)
                    </Link>
                </header>

                {orders.length === 0 ? (
                    <p className="mt-10 rounded-xl border border-dashed border-zinc-200 p-8 text-center text-sm text-zinc-400 dark:border-zinc-800">
                        No work orders yet. Convert an approved quote, or create one from the field view.
                    </p>
                ) : (
                    <ul className="mt-8 space-y-4">
                        {orders.map((order) => (
                            <li key={order.id} className="rounded-xl border border-zinc-200 p-4 dark:border-zinc-800">
                                <div className="flex flex-wrap items-center justify-between gap-2">
                                    <span className="font-medium">{order.title}</span>
                                    <span className="rounded-full bg-zinc-100 px-2 py-0.5 text-xs text-zinc-500 dark:bg-zinc-900">
                                        {order.status}
                                        {order.scheduled_for ? ` · ${order.scheduled_for}` : ''}
                                    </span>
                                </div>
                                {order.checklist.length > 0 && (
                                    <ul className="mt-3 space-y-1">
                                        {order.checklist.map((item) => (
                                            <li key={item.id} className="flex items-center gap-2 text-sm">
                                                <Form method="post" action={`/checklist/${item.id}/toggle`}>
                                                    <button
                                                        aria-label={`Toggle ${item.label}`}
                                                        className={`flex h-5 w-5 items-center justify-center rounded border text-xs ${
                                                            item.done
                                                                ? 'border-emerald-500 bg-emerald-500 text-white'
                                                                : 'border-zinc-300 dark:border-zinc-700'
                                                        }`}
                                                    >
                                                        {item.done ? '✓' : ''}
                                                    </button>
                                                </Form>
                                                <span className={item.done ? 'text-zinc-400 line-through' : ''}>
                                                    {item.label}
                                                    {item.required ? ' *' : ''}
                                                </span>
                                            </li>
                                        ))}
                                    </ul>
                                )}
                                {order.status !== 'completed' && order.status !== 'canceled' && (
                                    <div className="mt-3 flex flex-wrap gap-2">
                                        {['in_progress', 'paused', 'awaiting_parts', 'completed', 'canceled'].map(
                                            (to) => (
                                                <Form
                                                    key={to}
                                                    method="post"
                                                    action={`/work-orders/${order.id}/transition`}
                                                >
                                                    <input type="hidden" name="to" value={to} />
                                                    <button className="rounded-md border border-zinc-200 px-2 py-1 text-xs dark:border-zinc-800">
                                                        {to}
                                                    </button>
                                                </Form>
                                            ),
                                        )}
                                    </div>
                                )}
                                {order.report && <p className="mt-2 text-xs text-zinc-500">Report: {order.report}</p>}
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AppLayout>
    );
}
