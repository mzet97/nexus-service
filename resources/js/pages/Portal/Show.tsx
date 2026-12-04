import { Form } from '@inertiajs/react';

interface Quote {
    id: number;
    title: string;
    status: string;
    total_cents: number;
}

interface Order {
    id: number;
    title: string;
    status: string;
    scheduled_for: string | null;
}

interface Props {
    customer: { name: string };
    token: string;
    quotes: Quote[];
    orders: Order[];
}

const money = (cents: number) =>
    new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' }).format(cents / 100);

/** Customer portal (SPEC-016 slice): light, self-service, one customer
 * only — reached through a hashed token, never a guessable id. */
export default function PortalShow({ customer, token, quotes, orders }: Props) {
    return (
        <div className="min-h-screen bg-zinc-100 font-sans text-zinc-900 antialiased">
            <header className="border-b border-zinc-200 bg-white px-4 py-4">
                <div className="mx-auto max-w-3xl">
                    <p className="text-xs font-medium tracking-wide text-blue-600 uppercase">Customer portal</p>
                    <h1 className="text-xl font-semibold">Hello, {customer.name}</h1>
                    <p className="text-sm text-zinc-500">Your proposals and service orders, in one place.</p>
                </div>
            </header>

            <main className="mx-auto max-w-3xl space-y-6 px-4 py-6">
                <section>
                    <h2 className="font-semibold">Proposals</h2>
                    {quotes.length === 0 ? (
                        <p className="mt-2 rounded-2xl bg-white p-5 text-sm text-zinc-500 shadow-sm">
                            No proposals yet.
                        </p>
                    ) : (
                        <ul className="mt-2 space-y-3">
                            {quotes.map((quote) => (
                                <li key={quote.id} className="rounded-2xl bg-white p-5 shadow-sm">
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <span className="font-medium">{quote.title}</span>
                                        <span className="rounded-full bg-blue-50 px-2 py-0.5 text-xs font-medium text-blue-700">
                                            {quote.status}
                                        </span>
                                    </div>
                                    <p className="mt-1 text-sm text-zinc-500">Total: {money(quote.total_cents)}</p>
                                    {(quote.status === 'sent' || quote.status === 'viewed') && (
                                        <div className="mt-3 flex gap-2">
                                            <Form method="post" action={`/portal/${token}/quotes/${quote.id}/decide`}>
                                                <input type="hidden" name="decision" value="approved" />
                                                <button className="rounded-lg bg-emerald-600 px-4 py-2 text-sm font-semibold text-white">
                                                    Approve proposal
                                                </button>
                                            </Form>
                                            <Form method="post" action={`/portal/${token}/quotes/${quote.id}/decide`}>
                                                <input type="hidden" name="decision" value="rejected" />
                                                <button className="rounded-lg border border-zinc-300 px-4 py-2 text-sm">
                                                    Reject
                                                </button>
                                            </Form>
                                        </div>
                                    )}
                                </li>
                            ))}
                        </ul>
                    )}
                </section>

                <section>
                    <h2 className="font-semibold">Service orders</h2>
                    {orders.length === 0 ? (
                        <p className="mt-2 rounded-2xl bg-white p-5 text-sm text-zinc-500 shadow-sm">
                            No service orders yet.
                        </p>
                    ) : (
                        <ul className="mt-2 divide-y divide-zinc-100 rounded-2xl bg-white shadow-sm">
                            {orders.map((order) => (
                                <li key={order.id} className="flex items-center justify-between px-5 py-3">
                                    <span className="text-sm font-medium">{order.title}</span>
                                    <span className="text-xs text-zinc-500">
                                        {order.status}
                                        {order.scheduled_for ? ` · ${order.scheduled_for}` : ''}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>

                <p className="text-center text-xs text-zinc-400">
                    This link is private to your company. Ask your provider to rotate it if it was shared by mistake.
                </p>
            </main>
        </div>
    );
}
