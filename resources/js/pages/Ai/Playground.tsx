import { Form } from '@inertiajs/react';
import AppLayout from '../../layouts/AppLayout';

interface Props {
    reply: string | null;
    provider: string | null;
}

export default function Playground({ reply, provider }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-2xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight">AI Playground</h1>
                <p className="mt-1 text-sm text-zinc-500">
                    Optional gateway demo. Locally it answers through the fake provider; configure{' '}
                    <code>AI_PROVIDER=openai-compatible</code> with <code>AI_BASE_URL</code>, <code>AI_API_KEY</code>{' '}
                    and <code>AI_MODEL</code> for live answers. Every call is metered per organization.
                </p>

                <Form method="post" action="/ai" className="mt-8 space-y-3">
                    {({ processing }) => (
                        <>
                            <label className="sr-only" htmlFor="message">
                                Message
                            </label>
                            <textarea
                                id="message"
                                name="message"
                                required
                                rows={4}
                                placeholder="Ask something…"
                                className="w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                            />
                            <button
                                disabled={processing}
                                className="rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-white dark:text-zinc-900"
                            >
                                Send
                            </button>
                        </>
                    )}
                </Form>

                {reply && (
                    <section className="mt-8 rounded-xl border border-zinc-200 p-5 dark:border-zinc-800">
                        <p className="text-xs text-zinc-400">Provider: {provider}</p>
                        <p className="mt-2 text-sm whitespace-pre-wrap">{reply}</p>
                    </section>
                )}
            </div>
        </AppLayout>
    );
}
