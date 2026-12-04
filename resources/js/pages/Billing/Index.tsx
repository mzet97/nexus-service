import { Form } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface Plan {
    slug: string;
    name: string;
    monthly_cents: number;
    currency: string;
}

interface Props {
    plan_slug: string;
    status: string;
    provider: string;
    plans: Plan[];
    api_usage: number;
    ai_usage: number;
}

export default function Index({ plan_slug, status, provider, plans, api_usage, ai_usage }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight">Billing & Usage</h1>
                <p className="text-sm text-zinc-500">
                    Current plan: <strong>{plan_slug}</strong> · Status: {status} · Provider: {provider}
                </p>

                <dl className="mt-6 grid grid-cols-2 gap-4">
                    <div className="rounded-xl border border-zinc-200 p-4 dark:border-zinc-800">
                        <dt className="text-xs text-zinc-400">API requests this month</dt>
                        <dd className="mt-1 text-2xl font-semibold">{api_usage}</dd>
                    </div>
                    <div className="rounded-xl border border-zinc-200 p-4 dark:border-zinc-800">
                        <dt className="text-xs text-zinc-400">AI tokens this month</dt>
                        <dd className="mt-1 text-2xl font-semibold">{ai_usage}</dd>
                    </div>
                </dl>

                <h2 className="mt-10 font-medium">Plans</h2>
                <div className="mt-4 grid gap-4 sm:grid-cols-2">
                    {plans.map((plan) => (
                        <article key={plan.slug} className="rounded-xl border border-zinc-200 p-5 dark:border-zinc-800">
                            <h3 className="font-medium">{plan.name}</h3>
                            <p className="mt-1 text-xl font-semibold">
                                {plan.monthly_cents === 0
                                    ? 'Free'
                                    : `${plan.currency} ${(plan.monthly_cents / 100).toFixed(2)}/mo`}
                            </p>
                            {plan_slug === plan.slug ? (
                                <p className="mt-4 text-sm text-emerald-600">Current plan</p>
                            ) : (
                                <Form method="post" action="/billing/subscribe" className="mt-4">
                                    <input type="hidden" name="plan_slug" value={plan.slug} />
                                    <button className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white dark:bg-white dark:text-zinc-900">
                                        Subscribe
                                    </button>
                                </Form>
                            )}
                        </article>
                    ))}
                </div>

                {status !== 'none' && status !== 'canceled' && (
                    <Form method="post" action="/billing/cancel" className="mt-8">
                        <button className="text-sm text-red-600 hover:underline">Cancel subscription</button>
                    </Form>
                )}
            </div>
        </AppLayout>
    );
}
