import { Form, Link } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';
import type { Locale } from '../../i18n';

interface Customer {
    id: number;
    name: string;
    kind: string;
    email: string | null;
    phone: string | null;
    document: string | null;
}

interface Organization {
    id: number;
    name: string;
    slug: string;
}

interface Props {
    customers: Customer[];
    organization: Organization;
    locale?: Locale;
}

export default function Customers({ customers, organization }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <header>
                    <h1 className="text-2xl font-semibold tracking-tight">Customers</h1>
                    <p className="text-sm text-zinc-500">
                        {organization.name} · CRM — every customer belongs to this organization only.
                    </p>
                </header>

                <Form method="post" action="/customers" className="mt-8 grid gap-2 sm:grid-cols-2">
                    {({ errors }) => (
                        <>
                            <div className="sm:col-span-2">
                                <label className="sr-only" htmlFor="name">
                                    Customer name
                                </label>
                                <input
                                    id="name"
                                    name="name"
                                    required
                                    placeholder="Customer name (company or person)"
                                    className="w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                {errors.name && <p className="mt-1 text-xs text-red-600">{errors.name}</p>}
                            </div>
                            <label className="sr-only" htmlFor="kind">
                                Kind
                            </label>
                            <select
                                id="kind"
                                name="kind"
                                className="rounded-lg border border-zinc-200 bg-transparent px-3 py-2 text-sm dark:border-zinc-800"
                            >
                                <option value="company">Company (PJ)</option>
                                <option value="individual">Individual (PF)</option>
                            </select>
                            <label className="sr-only" htmlFor="document">
                                Document (CPF/CNPJ)
                            </label>
                            <input
                                id="document"
                                name="document"
                                placeholder="CPF/CNPJ (optional)"
                                className="rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                            />
                            <label className="sr-only" htmlFor="email">
                                Email
                            </label>
                            <input
                                id="email"
                                name="email"
                                type="email"
                                placeholder="Email (optional)"
                                className="rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                            />
                            <label className="sr-only" htmlFor="phone">
                                Phone
                            </label>
                            <input
                                id="phone"
                                name="phone"
                                placeholder="Phone (optional)"
                                className="rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                            />
                            <button className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white sm:col-span-2 dark:bg-white dark:text-zinc-900">
                                Add customer
                            </button>
                        </>
                    )}
                </Form>

                {customers.length === 0 ? (
                    <p className="mt-10 rounded-xl border border-dashed border-zinc-200 p-8 text-center text-sm text-zinc-400 dark:border-zinc-800">
                        No customers yet. Add your first customer above — it will only ever be visible inside{' '}
                        {organization.name}.
                    </p>
                ) : (
                    <ul className="mt-8 divide-y divide-zinc-100 dark:divide-zinc-900">
                        {customers.map((customer) => (
                            <li key={customer.id} className="flex items-center justify-between py-3">
                                <div>
                                    <span className="font-medium">{customer.name}</span>
                                    <span className="ml-2 rounded-full bg-zinc-100 px-2 py-0.5 text-xs text-zinc-500 dark:bg-zinc-900">
                                        {customer.kind === 'individual' ? 'PF' : 'PJ'}
                                    </span>
                                    <p className="text-xs text-zinc-500">
                                        {[customer.document, customer.email, customer.phone]
                                            .filter(Boolean)
                                            .join(' · ') || 'No contact details yet'}
                                    </p>
                                </div>
                                <Form method="delete" action={`/customers/${customer.id}`}>
                                    <button className="text-sm text-zinc-400 hover:text-red-500">Delete</button>
                                </Form>
                            </li>
                        ))}
                    </ul>
                )}

                <p className="mt-8 text-xs text-zinc-500">
                    Next in the CRM: contacts, addresses and service locations per customer.{' '}
                    <Link href="/projects" className="underline">
                        See the example Projects module
                    </Link>
                    .
                </p>
            </div>
        </AppLayout>
    );
}
