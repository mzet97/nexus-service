import { Link } from '@inertiajs/react';

interface Capability {
    name: string;
    framework: string;
    edition: string;
    status: string;
    description: string;
    used_in: string;
}

interface Props {
    capabilities: Capability[];
    flag_states: { early_access: boolean; beta_workflows: boolean } | null;
}

const statusStyle: Record<string, string> = {
    available: 'bg-emerald-950 text-emerald-300',
    in_progress: 'bg-amber-950 text-amber-300',
    planned: 'bg-zinc-900 text-zinc-400',
};

const groups = [
    {
        id: 'live-demo',
        title: 'Live Demo',
        note: 'Native framework behavior resolved for your account right now.',
    },
    {
        id: 'community',
        title: 'Every Build',
        note: 'Included in every build under the fair-code license: auth, typed models, Inertia frontend, queue jobs, CLI and Docker.',
    },
    {
        id: 'pro',
        title: 'Full Build',
        note: 'Open source with the project donation clause — nothing here charges you. Available only means implemented and covered by automated tests.',
    },
] as const;

function CapabilityCard({ c }: { c: Capability }) {
    return (
        <article className="rounded-lg border border-zinc-800 bg-zinc-950 p-5">
            <div className="flex items-start justify-between gap-3">
                <h3 className="font-medium text-zinc-50">{c.name}</h3>
                <span className={`shrink-0 rounded-full px-2 py-0.5 text-xs ${statusStyle[c.status]}`}>
                    {c.status.replace('_', ' ')}
                </span>
            </div>
            <p className="mt-1 text-xs text-zinc-500">Framework: {c.framework}</p>
            <p className="mt-2 text-sm leading-6 text-zinc-400">{c.description}</p>
            <p className="mt-3 text-xs text-zinc-500">
                In this kit: <span className="text-zinc-300">{c.used_in}</span>
            </p>
        </article>
    );
}

export default function Features({ capabilities, flag_states }: Props) {
    const byEdition = (edition: string) => capabilities.filter((c) => c.edition === edition);

    return (
        <div className="min-h-screen bg-black font-sans text-zinc-100 antialiased">
            <header className="sticky top-0 z-10 border-b border-zinc-800 bg-black/80 backdrop-blur">
                <div className="mx-auto flex max-w-7xl items-center justify-between px-6 py-4">
                    <Link href="/" className="font-semibold tracking-tight text-white">
                        Laravel Rust SaaS Kit
                    </Link>
                    <nav className="flex gap-5 text-sm text-zinc-400">
                        <Link href="/features" className="font-medium text-white">
                            Features
                        </Link>
                        <Link href="/docs" className="hover:text-white">
                            Docs
                        </Link>
                        <Link href="/dashboard" className="hover:text-white">
                            Demo
                        </Link>
                    </nav>
                </div>
            </header>

            <div className="mx-auto grid max-w-7xl gap-10 px-6 py-8 lg:grid-cols-[220px_minmax(0,1fr)_200px]">
                <aside className="hidden lg:block">
                    <nav aria-label="Features" className="sticky top-24 space-y-6">
                        <div>
                            <p className="text-xs font-semibold tracking-wider text-zinc-500 uppercase">On this page</p>
                            <ul className="mt-2 space-y-1">
                                {groups.map((group) => (
                                    <li key={group.id}>
                                        <a
                                            href={`#${group.id}`}
                                            className="block rounded-md px-2 py-1 text-sm text-zinc-400 hover:text-white"
                                        >
                                            {group.title}
                                        </a>
                                    </li>
                                ))}
                                <li>
                                    <Link
                                        href="/docs"
                                        className="block rounded-md px-2 py-1 text-sm text-zinc-400 hover:text-white"
                                    >
                                        Documentation →
                                    </Link>
                                </li>
                            </ul>
                        </div>
                        <div>
                            <p className="text-xs font-semibold tracking-wider text-zinc-500 uppercase">
                                Status legend
                            </p>
                            <ul className="mt-2 space-y-1.5 px-2 text-xs text-zinc-400">
                                <li>
                                    <span className={`mr-2 rounded-full px-2 py-0.5 ${statusStyle.available}`}>
                                        available
                                    </span>
                                    implemented + tested
                                </li>
                                <li>
                                    <span className={`mr-2 rounded-full px-2 py-0.5 ${statusStyle.in_progress}`}>
                                        in progress
                                    </span>
                                    partially delivered
                                </li>
                                <li>
                                    <span className={`mr-2 rounded-full px-2 py-0.5 ${statusStyle.planned}`}>
                                        planned
                                    </span>
                                    specified only
                                </li>
                            </ul>
                        </div>
                    </nav>
                </aside>

                <main className="min-w-0">
                    <nav aria-label="Breadcrumb" className="text-xs text-zinc-500">
                        <Link href="/" className="hover:underline">
                            Home
                        </Link>{' '}
                        / <span className="text-zinc-300">Features</span>
                    </nav>

                    <h1 className="mt-3 text-4xl font-bold tracking-tight text-white">
                        Every framework capability, mapped
                    </h1>
                    <p className="mt-2 max-w-3xl leading-7 text-zinc-400">
                        This page is generated from the kit's capability catalog (also at{' '}
                        <code className="rounded border border-zinc-800 bg-zinc-900 px-1 py-0.5 text-[13px] text-zinc-100">
                            GET /api/capabilities
                        </code>
                        ). A capability is marked <strong className="text-zinc-100">available</strong> only when it is
                        implemented and covered by automated tests — everything else is honestly labeled in progress or
                        planned, per edition. Deep dives live in the{' '}
                        <Link href="/docs" className="text-[#3291ff] hover:underline">
                            documentation
                        </Link>
                        .
                    </p>

                    <nav aria-label="Sections" className="mt-6 flex flex-wrap gap-2 lg:hidden">
                        {groups.map((group) => (
                            <a
                                key={group.id}
                                href={`#${group.id}`}
                                className="rounded-full border border-zinc-800 px-3 py-1 text-xs text-zinc-400"
                            >
                                {group.title}
                            </a>
                        ))}
                    </nav>

                    <section id="live-demo" className="mt-10 scroll-mt-24">
                        <h2 className="text-xl font-semibold text-white">Live demo: native feature flags</h2>
                        <p className="mt-1 text-sm text-zinc-500">{groups[0].note}</p>
                        <div className="mt-4 rounded-lg border border-zinc-800 bg-zinc-950 p-5">
                            {flag_states ? (
                                <p className="text-sm leading-6 text-zinc-400">
                                    Resolved for your account just now by Laravel's feature-flag store:{' '}
                                    <code className="rounded border border-zinc-800 bg-zinc-900 px-1 py-0.5 text-[13px] text-zinc-100">
                                        early_access = {String(flag_states.early_access)}
                                    </code>
                                    ,{' '}
                                    <code className="rounded border border-zinc-800 bg-zinc-900 px-1 py-0.5 text-[13px] text-zinc-100">
                                        beta_workflows = {String(flag_states.beta_workflows)}
                                    </code>
                                    . Both default to off until an operator activates them — flags control rollout,
                                    never billing rights.
                                </p>
                            ) : (
                                <p className="text-sm leading-6 text-zinc-400">
                                    <Link href="/login" className="text-[#3291ff] hover:underline">
                                        Log in
                                    </Link>{' '}
                                    to see feature flags resolved live for your account.
                                </p>
                            )}
                        </div>
                    </section>

                    <section id="community" className="mt-12 scroll-mt-24">
                        <h2 className="text-xl font-semibold text-white">Included in every build</h2>
                        <p className="mt-1 text-sm text-zinc-500">{groups[1].note}</p>
                        <div className="mt-5 grid gap-4 sm:grid-cols-2">
                            {byEdition('Community').map((c) => (
                                <CapabilityCard key={c.name} c={c} />
                            ))}
                        </div>
                    </section>

                    <section id="pro" className="mt-12 scroll-mt-24">
                        <h2 className="text-xl font-semibold text-white">Full build — every feature</h2>
                        <p className="mt-1 text-sm text-zinc-500">{groups[2].note}</p>
                        <div className="mt-5 grid gap-4 sm:grid-cols-2">
                            {byEdition('Pro').map((c) => (
                                <CapabilityCard key={c.name} c={c} />
                            ))}
                        </div>
                    </section>
                </main>

                <aside className="hidden xl:block">
                    <nav aria-label="Catalog" className="sticky top-24">
                        <p className="text-xs font-semibold tracking-wider text-zinc-500 uppercase">Catalog</p>
                        <ul className="mt-2 space-y-1 text-sm text-zinc-400">
                            <li>{capabilities.length} capabilities mapped</li>
                            <li>{byEdition('Community').length} in every build</li>
                            <li>{byEdition('Pro').length} in the full build</li>
                            <li>{capabilities.filter((c) => c.status === 'available').length} available today</li>
                        </ul>
                        <p className="mt-4 text-xs leading-5 text-zinc-500">
                            Source of truth:{' '}
                            <code className="rounded border border-zinc-800 bg-zinc-900 px-1 py-0.5 text-[11px] text-zinc-300">
                                src/support/catalog.rs
                            </code>
                        </p>
                    </nav>
                </aside>
            </div>
        </div>
    );
}
