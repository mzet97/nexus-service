import { useEffect, useState } from 'react';

import { detectLocale, locales, saveLocale, t, type Locale } from '../i18n';

interface Props {
    laravelVersion: string;
    capability_total: number;
    capability_available: number;
    gumroad_url: string | null;
}

const DONATE_EXAMPLES = [
    { revenue: 'US$5,000/mo', due: 'US$0', note: 'Below the threshold — free, nothing to report.' },
    { revenue: 'US$30,000/mo', due: 'US$300/mo', note: '1% of that month’s gross revenue.' },
    { revenue: 'US$100,000/mo', due: 'US$1,000/mo', note: 'Self-reported, in good faith. No DRM, no phone-home.' },
];

const SKIP_LIST = [
    ['Authentication & sessions', 'Register, login, verification, password reset — already wired and tested.'],
    ['Organizations & RBAC', 'Multi-tenancy with membership-proven isolation and five roles.'],
    ['Billing that activates itself', 'Stripe hosted checkout; signed webhooks drive the subscription state machine.'],
    ['Usage metering', 'Idempotent per-tenant counters with plan limits enforced before calls.'],
    ['Durable workflows', 'Onboarding, trials, export and deletion that survive worker restarts.'],
    ['Admin, audit & API keys', 'Platform console, append-only audit trail, hashed keys shown exactly once.'],
];

const CODE_SAMPLE = `// Steps persist; the sleep survives restarts.
#[workflow]
impl OnboardUser {
    async fn handle(self, run: &Run) -> Result<()> {
        run.step("provision initial organization", …).await?;
        run.sleep(3.days()).await?;
        let projects = run.step("count projects", …).await?;
        if projects == 0 {
            run.step("flag getting-started tips", …).await?;
        }
        Ok(())
    }
}`;

export default function Welcome({ laravelVersion, capability_total, capability_available, gumroad_url }: Props) {
    const [locale, setLocale] = useState<Locale>('en-US');

    useEffect(() => {
        setLocale(detectLocale());
    }, []);

    const changeLocale = (next: Locale) => {
        setLocale(next);
        saveLocale(next);
    };

    const buyHref = gumroad_url ?? '#early-access';

    return (
        <div className="min-h-screen bg-[#0F172A] font-sans text-slate-50 antialiased">
            <header className="mx-auto flex max-w-6xl items-center justify-between px-6 py-5">
                <span className="font-semibold tracking-tight">Laravel Rust SaaS Kit</span>
                <nav className="flex items-center gap-5 text-sm text-slate-400" aria-label="Main">
                    <a href="/features" className="hover:text-white">
                        Features
                    </a>
                    <a href="/docs" className="hover:text-white">
                        Docs
                    </a>
                    <a href="/dashboard" className="hover:text-white">
                        Live demo
                    </a>
                    <label className="sr-only" htmlFor="locale">
                        Language
                    </label>
                    <select
                        id="locale"
                        value={locale}
                        onChange={(e) => changeLocale(e.target.value as Locale)}
                        className="rounded-md border border-slate-700 bg-transparent px-2 py-1 text-xs"
                    >
                        {locales.map((l) => (
                            <option key={l.id} value={l.id}>
                                {l.label}
                            </option>
                        ))}
                    </select>
                </nav>
            </header>

            <main className="mx-auto max-w-6xl px-6">
                {/* Asymmetric hero: copy left, real code right. */}
                <section className="grid items-center gap-10 py-14 lg:grid-cols-5">
                    <div className="lg:col-span-3">
                        <p className="text-xs font-medium tracking-widest text-slate-400 uppercase">
                            Built on Laravel for Rust v{laravelVersion} · Independent product, not affiliated with the
                            Laravel team
                        </p>
                        <h1 className="mt-4 text-4xl font-semibold tracking-tight sm:text-5xl">
                            Ship your SaaS in Rust. Skip rebuilding the foundations.
                        </h1>
                        <p className="mt-4 max-w-xl text-slate-400">
                            {t(locale, 'tagline')} Auth, organizations, billing, durable workflows, admin and an AI
                            gateway — {capability_available} of {capability_total} capabilities implemented and covered
                            by automated tests, running in the live demo.
                        </p>
                        <div className="mt-8 flex flex-wrap gap-3">
                            <a
                                href="/dashboard"
                                className="rounded-lg bg-[#22C55E] px-5 py-2.5 text-sm font-semibold text-[#0F172A] hover:bg-green-400"
                            >
                                {t(locale, 'viewDemo')}
                            </a>
                            <a
                                href={buyHref}
                                className="rounded-lg border border-slate-600 px-5 py-2.5 text-sm font-medium hover:border-slate-400"
                            >
                                Get the kit
                            </a>
                        </div>
                        <p className="mt-4 text-xs text-slate-500">
                            Demo account: demo@example.com · Release benchmark: p95 5.99 ms over 900 requests, 0
                            failures (lightweight endpoints — scope in benchmarks/).
                        </p>
                    </div>
                    <div className="lg:col-span-2">
                        <div className="rounded-xl border border-slate-700 bg-[#1B2336] shadow-2xl">
                            <div className="border-b border-slate-700 px-4 py-2 font-mono text-xs text-slate-400">
                                src/workflows/onboard_user.rs
                            </div>
                            <pre className="overflow-x-auto p-4 font-mono text-[11px] leading-6 text-slate-300">
                                {CODE_SAMPLE}
                            </pre>
                        </div>
                    </div>
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">What you don’t rebuild</h2>
                    <dl className="mt-8 grid gap-x-10 gap-y-6 sm:grid-cols-2">
                        {SKIP_LIST.map(([title, body]) => (
                            <div key={title}>
                                <dt className="font-medium text-slate-100">{title}</dt>
                                <dd className="mt-1 text-sm leading-6 text-slate-400">{body}</dd>
                            </div>
                        ))}
                    </dl>
                    <p className="mt-8 text-sm text-slate-400">
                        Every item is verifiable: see the{' '}
                        <a href="/features" className="text-green-400 underline">
                            capability matrix
                        </a>
                        , the{' '}
                        <a href="/docs" className="text-green-400 underline">
                            documentation
                        </a>
                        , or run it in the{' '}
                        <a href="/dashboard" className="text-green-400 underline">
                            live demo
                        </a>
                        .
                    </p>
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">Fair-code pricing, in plain math</h2>
                    <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-400">
                        One license for the whole kit. In months where revenue from apps built with the kit exceeds
                        US$10,000, you donate 1% of that month’s gross revenue to the project. There is no paid edition
                        and nothing is charged on this page.
                    </p>
                    <div className="mt-8 overflow-x-auto">
                        <table className="w-full min-w-lg text-left text-sm">
                            <thead>
                                <tr className="border-b border-slate-700 text-slate-400">
                                    <th className="py-2 pr-4 font-medium">Your revenue</th>
                                    <th className="py-2 pr-4 font-medium">Donation due</th>
                                    <th className="py-2 font-medium">How it works</th>
                                </tr>
                            </thead>
                            <tbody>
                                {DONATE_EXAMPLES.map((row) => (
                                    <tr key={row.revenue} className="border-b border-slate-800">
                                        <td className="py-3 pr-4 font-mono text-slate-100">{row.revenue}</td>
                                        <td className="py-3 pr-4 font-mono text-green-400">{row.due}</td>
                                        <td className="py-3 text-slate-400">{row.note}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">Build it yourself, or start here</h2>
                    <div className="mt-8 grid gap-8 sm:grid-cols-2">
                        <div>
                            <h3 className="font-medium text-slate-300">From scratch</h3>
                            <ul className="mt-3 list-disc space-y-2 pl-5 text-sm leading-6 text-slate-400">
                                <li>Weeks of auth, tenancy and billing glue before your first feature.</li>
                                <li>Webhook signature, idempotency and state bugs discovered in production.</li>
                                <li>Security surface you must audit alone, tenant by tenant.</li>
                            </ul>
                        </div>
                        <div>
                            <h3 className="font-medium text-green-400">With this kit</h3>
                            <ul className="mt-3 list-disc space-y-2 pl-5 text-sm leading-6 text-slate-300">
                                <li>97 automated tests covering tenancy, billing, workflows and security gates.</li>
                                <li>
                                    Stripe proven end-to-end in sandbox: checkout paid, webhooks signed, plan activated.
                                </li>
                                <li>Customer modules live outside the core — upgrades stay possible.</li>
                            </ul>
                        </div>
                    </div>
                </section>

                <section id="early-access" className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">Get the kit</h2>
                    <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-400">
                        The full source is open under the fair-code license. Commercial distribution runs through
                        Gumroad (merchant of record, global taxes handled there).
                    </p>
                    <div className="mt-6 flex flex-wrap gap-3">
                        <a
                            href={buyHref}
                            className="rounded-lg bg-[#22C55E] px-5 py-2.5 text-sm font-semibold text-[#0F172A] hover:bg-green-400"
                        >
                            {gumroad_url ? 'Buy on Gumroad' : t(locale, 'earlyAccess')}
                        </a>
                        <a
                            href="/docs/getting-the-kit"
                            className="rounded-lg border border-slate-600 px-5 py-2.5 text-sm font-medium hover:border-slate-400"
                        >
                            After you buy: activation guide
                        </a>
                    </div>
                    {!gumroad_url && (
                        <p className="mt-3 text-xs text-slate-500">
                            Checkout opens at launch; the button joins Early Access until the product page is live.
                        </p>
                    )}
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">Questions</h2>
                    <dl className="mt-6 space-y-6">
                        {[
                            [
                                'Is it really open source?',
                                'It is fair-code: source-available under one license with a revenue donation clause. We say so openly — it is not OSI-approved open source.',
                            ],
                            [
                                'What do I pay to start?',
                                'Nothing. The clause only applies in months above US$10,000 of attributable revenue.',
                            ],
                            [
                                'Can I see it working first?',
                                'Yes — the live demo is the real app: billing, files, webhooks, AI and workflows run against real data.',
                            ],
                            [
                                'What if Laravel for Rust changes?',
                                'The kit pins laravel-rust 0.1.4 and documents its upgrade guides; customer code stays outside the core.',
                            ],
                        ].map(([q, a]) => (
                            <div key={q}>
                                <dt className="font-medium">{q}</dt>
                                <dd className="mt-1 text-sm leading-6 text-slate-400">{a}</dd>
                            </div>
                        ))}
                    </dl>
                </section>
            </main>

            <footer className="border-t border-slate-800 py-6 text-center text-xs text-slate-500">
                Laravel Rust SaaS Kit — fair-code: 1% donation in months above US$10,000 revenue (draft license, legal
                review pending). Independent product, not affiliated with the Laravel team.
            </footer>
        </div>
    );
}
