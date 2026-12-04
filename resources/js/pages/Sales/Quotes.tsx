import { Form } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface Quote {
    id: number;
    customer_id: number;
    title: string;
    status: string;
    total_cents: number;
}

interface Customer {
    id: number;
    name: string;
}

interface Props {
    quotes: Quote[];
    customers: Customer[];
    organization: { name: string };
}

const money = (cents: number) =>
    new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' }).format(cents / 100);

const NEXT: Record<string, string[]> = {
    draft: ['sent', 'canceled'],
    sent: ['approved', 'rejected', 'expired'],
    viewed: ['approved', 'rejected', 'expired'],
};

export default function Quotes({ quotes, customers, organization }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <header>
                    <h1 className="text-2xl font-semibold tracking-tight">Quotes</h1>
                    <p className="text-sm text-zinc-500">
                        {organization.name} · Proposals — approved quotes convert to work orders exactly once.
                    </p>
                </header>

                <Form method="post" action="/quotes" className="mt-8 grid gap-2">
                    {({ errors }) => (
                        <>
                            <label className="sr-only" htmlFor="customer_id">
                                Customer
                            </label>
                            <select
                                id="customer_id"
                                name="customer_id"
                                required
                                className="rounded-lg border border-zinc-200 bg-transparent px-3 py-2 text-sm dark:border-zinc-800"
                            >
                                {customers.map((c) => (
                                    <option key={c.id} value={c.id}>
                                        {c.name}
                                    </option>
                                ))}
                            </select>
                            <label className="sr-only" htmlFor="title">
                                Title
                            </label>
                            <input
                                id="title"
                                name="title"
                                required
                                placeholder="Quote title (e.g. 16 cameras installation)"
                                className="rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                            />
                            {errors.title && <p className="text-xs text-red-600">{errors.title}</p>}
                            <div className="grid grid-cols-3 gap-2">
                                <input
                                    name="item_description"
                                    required
                                    placeholder="Item description"
                                    className="col-span-3 rounded-lg border border-zinc-200 px-3 py-2 text-sm sm:col-span-1 dark:border-zinc-800"
                                />
                                <input
                                    name="quantity"
                                    type="number"
                                    min="1"
                                    defaultValue="1"
                                    placeholder="Qty"
                                    className="rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                <input
                                    name="unit_price_cents"
                                    type="number"
                                    min="0"
                                    required
                                    placeholder="Unit price (cents)"
                                    className="rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                            </div>
                            <button className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white dark:bg-white dark:text-zinc-900">
                                Create draft quote
                            </button>
                        </>
                    )}
                </Form>

                {quotes.length === 0 ? (
                    <p className="mt-10 rounded-xl border border-dashed border-zinc-200 p-8 text-center text-sm text-zinc-400 dark:border-zinc-800">
                        No quotes yet.
                    </p>
                ) : (
                    <ul className="mt-8 divide-y divide-zinc-100 dark:divide-zinc-900">
                        {quotes.map((quote) => (
                            <li key={quote.id} className="flex flex-wrap items-center justify-between gap-2 py-3">
                                <div>
                                    <span className="font-medium">{quote.title}</span>{' '}
                                    <span className="rounded-full bg-zinc-100 px-2 py-0.5 text-xs text-zinc-500 dark:bg-zinc-900">
                                        {quote.status}
                                    </span>
                                    <p className="text-xs text-zinc-500">{money(quote.total_cents)}</p>
                                </div>
                                <div className="flex gap-2">
                                    {(NEXT[quote.status] ?? []).map((to) => (
                                        <Form key={to} method="post" action={`/quotes/${quote.id}/transition`}>
                                            <input type="hidden" name="to" value={to} />
                                            <button className="rounded-md border border-zinc-200 px-2 py-1 text-xs dark:border-zinc-800">
                                                {to}
                                            </button>
                                        </Form>
                                    ))}
                                    {quote.status === 'approved' && (
                                        <Form method="post" action={`/quotes/${quote.id}/convert`}>
                                            <button className="rounded-md bg-violet-600 px-2 py-1 text-xs font-medium text-white">
                                                Convert to work order
                                            </button>
                                        </Form>
                                    )}
                                </div>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AppLayout>
    );
}
