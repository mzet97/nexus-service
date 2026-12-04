import { Form, Link } from '@inertiajs/react';

interface ChecklistItem {
    id: number;
    label: string;
    required: boolean;
    done: boolean;
}

interface Order {
    id: number;
    title: string;
    status: string;
    scheduled_for: string | null;
    checklist: ChecklistItem[];
}

interface Props {
    orders: Order[];
    organization: { name: string };
}

/** Technician field view (SPEC-017 slice): light, mobile-first, big
 * touch targets — deliberately different from the dark admin panel. */
export default function FieldIndex({ orders, organization }: Props) {
    const active = orders.filter((o) => !['completed', 'canceled'].includes(o.status));

    return (
        <div className="min-h-screen bg-zinc-100 font-sans text-zinc-900 antialiased">
            <header className="sticky top-0 border-b border-zinc-200 bg-white px-4 py-3">
                <p className="text-xs font-medium tracking-wide text-zinc-500 uppercase">{organization.name}</p>
                <h1 className="text-lg font-semibold">Today&apos;s work</h1>
            </header>

            <main className="mx-auto max-w-xl space-y-3 px-3 py-4">
                {active.length === 0 ? (
                    <p className="rounded-2xl bg-white p-6 text-center text-sm text-zinc-500 shadow-sm">
                        Nothing scheduled. Enjoy the quiet — or check with dispatch.
                    </p>
                ) : (
                    active.map((order) => {
                        const pending = order.checklist.filter((i) => i.required && !i.done).length;
                        return (
                            <article key={order.id} className="rounded-2xl bg-white p-4 shadow-sm">
                                <div className="flex items-start justify-between gap-2">
                                    <h2 className="font-semibold">{order.title}</h2>
                                    <span className="rounded-full bg-blue-50 px-2 py-0.5 text-xs font-medium text-blue-700">
                                        {order.status}
                                    </span>
                                </div>
                                {order.scheduled_for && (
                                    <p className="mt-1 text-xs text-zinc-500">Scheduled: {order.scheduled_for}</p>
                                )}

                                <ul className="mt-3 space-y-2">
                                    {order.checklist.map((item) => (
                                        <li key={item.id}>
                                            <Form method="post" action={`/checklist/${item.id}/toggle`}>
                                                <button className="flex w-full items-center gap-3 rounded-xl border border-zinc-200 px-3 py-3 text-left text-sm active:bg-zinc-50">
                                                    <span
                                                        className={`flex h-6 w-6 shrink-0 items-center justify-center rounded-md border ${
                                                            item.done
                                                                ? 'border-emerald-500 bg-emerald-500 text-white'
                                                                : 'border-zinc-300'
                                                        }`}
                                                    >
                                                        {item.done ? '✓' : ''}
                                                    </span>
                                                    <span className={item.done ? 'text-zinc-400 line-through' : ''}>
                                                        {item.label}
                                                    </span>
                                                </button>
                                            </Form>
                                        </li>
                                    ))}
                                </ul>

                                <Form method="post" action={`/work-orders/${order.id}/transition`} className="mt-4">
                                    <input type="hidden" name="to" value="completed" />
                                    <button
                                        disabled={pending > 0}
                                        className="w-full rounded-xl bg-emerald-600 py-3 text-sm font-semibold text-white disabled:bg-zinc-300"
                                    >
                                        {pending > 0
                                            ? `Complete (${pending} required item${pending > 1 ? 's' : ''} pending)`
                                            : 'Complete work order'}
                                    </button>
                                </Form>
                            </article>
                        );
                    })
                )}

                <p className="pt-2 text-center text-xs text-zinc-400">
                    <Link href="/work-orders" className="underline">
                        Back to the office view
                    </Link>{' '}
                    · Offline sync arrives with SPEC-018; this view needs connection today.
                </p>
            </main>
        </div>
    );
}
