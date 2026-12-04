import AppLayout from '../../layouts/AppLayout';
import type { Locale } from '../../i18n';

interface Run {
    id: string;
    workflow: string;
    status: string;
    error: string | null;
    created_at: string;
    finished_at: string | null;
}

interface Props {
    runs: Run[];
    by_status: Record<string, number>;
    locale?: Locale;
}

const statusStyle: Record<string, string> = {
    completed: 'bg-emerald-100 text-emerald-700 dark:bg-emerald-950 dark:text-emerald-300',
    running: 'bg-sky-100 text-sky-700 dark:bg-sky-950 dark:text-sky-300',
    sleeping: 'bg-amber-100 text-amber-700 dark:bg-amber-950 dark:text-amber-300',
    waiting: 'bg-amber-100 text-amber-700 dark:bg-amber-950 dark:text-amber-300',
    failed: 'bg-red-100 text-red-700 dark:bg-red-950 dark:text-red-300',
};

export default function WorkflowsIndex({ runs, by_status }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-4xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight">Workflows</h1>
                <p className="mt-1 text-sm text-zinc-500">
                    Durable workflow runs from the framework’s own <code className="font-mono">workflow_runs</code>{' '}
                    table — the same state the queue worker advances. Onboarding sleeps for days and resumes after
                    restarts.
                </p>

                <div className="mt-6 flex flex-wrap gap-2" aria-label="Runs by status">
                    {Object.entries(by_status).map(([status, count]) => (
                        <span
                            key={status}
                            className={`rounded-full px-3 py-1 text-xs font-medium ${statusStyle[status] ?? 'bg-zinc-100 text-zinc-600 dark:bg-zinc-900'}`}
                        >
                            {status}: {count}
                        </span>
                    ))}
                    {runs.length === 0 && <span className="text-sm text-zinc-400">No runs yet.</span>}
                </div>

                {runs.length === 0 ? (
                    <p className="mt-8 rounded-xl border border-dashed border-zinc-200 p-8 text-center text-sm text-zinc-400 dark:border-zinc-800">
                        No workflow runs yet. Registering a user starts the onboarding workflow automatically.
                    </p>
                ) : (
                    <div className="mt-6 overflow-x-auto">
                        <table className="w-full min-w-xl text-left text-sm">
                            <thead>
                                <tr className="border-b border-zinc-200 text-zinc-500 dark:border-zinc-800">
                                    <th className="py-2 pr-4 font-medium">Workflow</th>
                                    <th className="py-2 pr-4 font-medium">Status</th>
                                    <th className="py-2 pr-4 font-medium">Started</th>
                                    <th className="py-2 font-medium">Finished</th>
                                </tr>
                            </thead>
                            <tbody>
                                {runs.map((run) => (
                                    <tr key={run.id} className="border-b border-zinc-100 dark:border-zinc-900">
                                        <td className="py-3 pr-4 font-mono text-xs">{run.workflow}</td>
                                        <td className="py-3 pr-4">
                                            <span
                                                className={`rounded-full px-2 py-0.5 text-xs ${statusStyle[run.status] ?? 'bg-zinc-100 text-zinc-600 dark:bg-zinc-900'}`}
                                            >
                                                {run.status}
                                            </span>
                                            {run.error && (
                                                <span className="ml-2 text-xs text-red-500">{run.error}</span>
                                            )}
                                        </td>
                                        <td className="py-3 pr-4 text-zinc-500">
                                            {new Date(run.created_at).toLocaleString()}
                                        </td>
                                        <td className="py-3 text-zinc-500">
                                            {run.finished_at ? new Date(run.finished_at).toLocaleString() : '—'}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
        </AppLayout>
    );
}
