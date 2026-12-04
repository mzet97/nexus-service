interface Props {
    laravelVersion?: string;
}

const METRICS = [
    { label: 'Revenue This Month', value: 'R$ 24.580', delta: '↑ 18.6% vs last month', up: true },
    { label: 'Completed Jobs', value: '87', delta: '↑ 12.4% vs last month', up: true },
    { label: 'Pending Payouts', value: 'R$ 3.420', delta: '↓ 4.3% vs last month', up: false },
    { label: 'Active Crew', value: '6', delta: '— 0% vs last month', up: true },
];

const TREND = [42, 48, 55, 61, 67, 64, 71, 68];
const STAFF = [
    { name: 'Alex K.', value: 7850 },
    { name: 'Maria L.', value: 6420 },
    { name: 'Devon P.', value: 5230 },
    { name: 'Sam R.', value: 5080 },
];

const FEATURES = [
    ['CRM completo', 'Clientes PF/PJ, contatos, locais de atendimento, histórico e pipeline comercial.'],
    ['Orçamentos que convertem', 'Proposta aprovada vira ordem de serviço ou contrato — uma única vez, sem duplicar.'],
    [
        'Ordens de serviço com checklist',
        'A OS não conclui com item obrigatório pendente. Templates prontos para CFTV, redes e manutenção.',
    ],
    ['Manutenção preventiva automática', 'Contratos geram ordens recorrentes sozinhos, com alerta de atraso.'],
    [
        'App do técnico (PWA)',
        'Agenda do dia, checklist, fotos e relatório no celular — feito para campo, não para escritório.',
    ],
    ['Portal do cliente', 'Seu cliente aprova orçamento, acompanha serviços e baixa relatórios sem ligar para você.'],
    [
        'Financeiro sem planilha',
        'A receber, a pagar, fluxo de caixa e margem por contrato, em centavos — nada de float.',
    ],
    [
        'Automações e IA',
        'Workflows duráveis e assistente com dados autorizados da sua empresa, com custo controlado por plano.',
    ],
];

const PLANS = [
    {
        name: 'Starter',
        price: 'R$ 79/mês',
        features: ['Até 3 usuários', 'CRM e orçamentos', 'Chamados e ordens de serviço', 'Agenda e portal do cliente'],
    },
    {
        name: 'Professional',
        price: 'R$ 199/mês',
        features: [
            'Até 15 usuários',
            'Tudo do Starter',
            'Contratos e manutenção preventiva',
            'Equipamentos, estoque e cobranças',
            'Automações predefinidas',
        ],
    },
    {
        name: 'Business',
        price: 'R$ 399/mês',
        features: [
            'Até 30 usuários',
            'Tudo do Professional',
            'Multi-filiais e automações avançadas',
            'Assistente de IA e API pública',
            'Relatórios avançados',
        ],
    },
];

export default function Welcome(_props: Props) {
    return (
        <div className="min-h-screen bg-[#0B0B1A] font-sans text-zinc-100 antialiased">
            <header className="mx-auto flex max-w-6xl items-center justify-between px-6 py-5">
                <span className="flex items-center gap-2 font-semibold tracking-tight">
                    <span className="flex h-8 w-8 items-center justify-center rounded-lg bg-gradient-to-br from-violet-500 to-fuchsia-500 font-bold text-white">
                        N
                    </span>
                    Nexus Service
                </span>
                <nav className="flex items-center gap-5 text-sm text-zinc-400" aria-label="Main">
                    <a href="#recursos" className="hover:text-white">
                        Recursos
                    </a>
                    <a href="#campo" className="hover:text-white">
                        App do técnico
                    </a>
                    <a href="#planos" className="hover:text-white">
                        Planos
                    </a>
                    <a
                        href="/login"
                        className="rounded-lg bg-violet-600 px-4 py-2 font-medium text-white hover:bg-violet-500"
                    >
                        Entrar
                    </a>
                </nav>
            </header>

            <main className="mx-auto max-w-6xl px-6">
                {/* Hero + dashboard preview, in the language of the reference design */}
                <section className="grid items-center gap-10 py-12 lg:grid-cols-5">
                    <div className="lg:col-span-2">
                        <p className="text-xs font-medium tracking-widest text-violet-300 uppercase">
                            Field Service Management
                        </p>
                        <h1 className="mt-4 text-4xl font-semibold tracking-tight sm:text-5xl">
                            Manage your service business. Automate your operations.
                        </h1>
                        <p className="mt-4 text-zinc-400">
                            Clientes, orçamentos, contratos, ordens de serviço, técnicos em campo e cobranças em uma
                            única plataforma — sem planilha, sem grupo de WhatsApp, sem esquecer manutenção.
                        </p>
                        <div className="mt-8 flex flex-wrap gap-3">
                            <a
                                href="/login"
                                className="rounded-lg bg-violet-600 px-5 py-2.5 text-sm font-semibold text-white hover:bg-violet-500"
                            >
                                Ver a demonstração
                            </a>
                            <a
                                href="#planos"
                                className="rounded-lg border border-zinc-700 px-5 py-2.5 text-sm font-medium hover:border-zinc-500"
                            >
                                Ver planos
                            </a>
                        </div>
                        <p className="mt-4 text-xs text-zinc-500">
                            Demo: demo@example.com · números abaixo são dados de demonstração identificados.
                        </p>
                    </div>

                    <div className="lg:col-span-3" aria-label="Pré-visualização do painel (dados demo)">
                        <div className="rounded-2xl border border-white/10 bg-[#12122B] p-5 shadow-2xl">
                            <div className="flex items-center justify-between">
                                <h2 className="font-semibold">Income &amp; Analytics</h2>
                                <span className="rounded-md border border-white/10 px-2 py-1 text-xs text-zinc-400">
                                    May 12 – Jun 8 (demo)
                                </span>
                            </div>
                            <div className="mt-4 grid grid-cols-2 gap-3 xl:grid-cols-4">
                                {METRICS.map((m) => (
                                    <div key={m.label} className="rounded-xl bg-white/5 p-3">
                                        <p className="text-[11px] text-zinc-400">{m.label}</p>
                                        <p className="mt-1 text-lg font-semibold">{m.value}</p>
                                        <p className={`text-[11px] ${m.up ? 'text-violet-300' : 'text-zinc-500'}`}>
                                            {m.delta}
                                        </p>
                                    </div>
                                ))}
                            </div>
                            <div className="mt-4 rounded-xl bg-white/5 p-4">
                                <div className="flex items-center justify-between">
                                    <p className="text-sm font-medium">Revenue Trend</p>
                                    <span className="text-xs text-zinc-500">Weekly</span>
                                </div>
                                <div className="mt-3 flex h-28 items-end gap-2">
                                    {TREND.map((v, i) => (
                                        <div
                                            key={i}
                                            className="flex-1 rounded-t bg-gradient-to-t from-violet-700/70 to-cyan-400/70"
                                            style={{ height: `${v}%` }}
                                        />
                                    ))}
                                </div>
                            </div>
                            <div className="mt-4 grid gap-3 sm:grid-cols-2">
                                <div className="rounded-xl bg-white/5 p-4">
                                    <p className="text-sm font-medium">Income by Staff</p>
                                    <ul className="mt-3 space-y-2">
                                        {STAFF.map((s) => (
                                            <li key={s.name} className="text-xs">
                                                <span className="flex justify-between text-zinc-400">
                                                    <span>{s.name}</span>
                                                    <span className="text-zinc-200">
                                                        R$ {s.value.toLocaleString('pt-BR')}
                                                    </span>
                                                </span>
                                                <span className="mt-1 block h-2 rounded bg-white/10">
                                                    <span
                                                        className="block h-2 rounded bg-violet-500"
                                                        style={{ width: `${(s.value / 7850) * 100}%` }}
                                                    />
                                                </span>
                                            </li>
                                        ))}
                                    </ul>
                                </div>
                                <div className="rounded-xl bg-white/5 p-4">
                                    <p className="text-sm font-medium">Jobs by Type</p>
                                    <div className="mt-3 flex items-center gap-3">
                                        <div
                                            className="flex h-24 w-24 shrink-0 items-center justify-center rounded-full"
                                            style={{
                                                background:
                                                    'conic-gradient(#7C3AED 0 40%, #2563EB 40% 70%, #14B8A6 70% 90%, #EC4899 90% 100%)',
                                            }}
                                        >
                                            <div className="flex h-14 w-14 items-center justify-center rounded-full bg-[#12122B] text-center">
                                                <span>
                                                    <strong className="block text-sm">87</strong>
                                                    <span className="text-[9px] text-zinc-400">Total Jobs</span>
                                                </span>
                                            </div>
                                        </div>
                                        <ul className="space-y-1 text-xs text-zinc-400">
                                            <li>● Instalação CFTV — 40%</li>
                                            <li>● Manutenção — 30%</li>
                                            <li>● Redes — 20%</li>
                                            <li>● Controle de acesso — 10%</li>
                                        </ul>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </section>

                <section id="recursos" className="border-t border-white/10 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">
                        Tudo que hoje está espalhado, em um só lugar
                    </h2>
                    <dl className="mt-8 grid gap-x-10 gap-y-6 sm:grid-cols-2">
                        {FEATURES.map(([title, body]) => (
                            <div key={title}>
                                <dt className="font-medium text-violet-200">{title}</dt>
                                <dd className="mt-1 text-sm leading-6 text-zinc-400">{body}</dd>
                            </div>
                        ))}
                    </dl>
                </section>

                {/* Field app — light section, like the reference */}
                <section id="campo" className="-mx-6 bg-zinc-100 px-6 py-14 text-zinc-900">
                    <div className="mx-auto grid max-w-6xl items-center gap-10 lg:grid-cols-2">
                        <div>
                            <h2 className="text-2xl font-semibold tracking-tight">Feito para quem está no campo</h2>
                            <p className="mt-3 text-sm leading-6 text-zinc-600">
                                O técnico abre o dia no celular: ordens agendadas, checklist por toque, fotos do
                                serviço, anotações e conclusão com aprovação do cliente. Nada de papel, nada de
                                "chegando na empresa eu lanço".
                            </p>
                            <ol className="mt-6 space-y-3 text-sm">
                                {[
                                    ['Work Completed', 'O técnico executa e marca o checklist item a item.'],
                                    ['Proof Submitted', 'Fotos, notas e relatório sobem na hora.'],
                                    ['Verified', 'A central confere as evidências.'],
                                    ['Approved', 'Cliente aprova e a ordem fecha — com histórico.'],
                                ].map(([t, b], i) => (
                                    <li key={t} className="flex gap-3">
                                        <span className="flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-blue-600 text-xs font-semibold text-white">
                                            {i + 1}
                                        </span>
                                        <span>
                                            <strong>{t}</strong> — {b}
                                        </span>
                                    </li>
                                ))}
                            </ol>
                        </div>
                        <div className="mx-auto w-full max-w-xs rounded-[2rem] border border-zinc-200 bg-white p-4 shadow-xl">
                            <p className="text-xs font-medium text-zinc-500">Task #OS-1048 · Instalação de câmeras</p>
                            <p className="mt-1 font-semibold">Condomínio Vista Alegre</p>
                            <span className="mt-2 inline-block rounded-full bg-emerald-50 px-2 py-0.5 text-xs font-medium text-emerald-700">
                                Em andamento
                            </span>
                            <ul className="mt-4 space-y-2 text-sm">
                                {[
                                    'Câmeras montadas e apontadas',
                                    'Cabeamento testado',
                                    'NVR gravando',
                                    'Acesso remoto testado',
                                ].map((item, i) => (
                                    <li
                                        key={item}
                                        className="flex items-center gap-2 rounded-lg border border-zinc-200 px-3 py-2"
                                    >
                                        <span
                                            className={`flex h-5 w-5 items-center justify-center rounded text-xs ${i < 3 ? 'bg-emerald-500 text-white' : 'border border-zinc-300'}`}
                                        >
                                            {i < 3 ? '✓' : ''}
                                        </span>
                                        {item}
                                    </li>
                                ))}
                            </ul>
                            <button className="mt-4 w-full rounded-xl bg-blue-600 py-3 text-sm font-semibold text-white">
                                Submit for Review
                            </button>
                        </div>
                    </div>
                </section>

                {/* Customer portal — light blue, like the reference */}
                <section className="py-14">
                    <div className="grid items-center gap-10 lg:grid-cols-2">
                        <div className="rounded-2xl bg-white p-5 text-zinc-900 shadow-xl">
                            <p className="text-xs font-medium tracking-wide text-blue-600 uppercase">Customer Portal</p>
                            <h3 className="mt-1 font-semibold">Welcome back</h3>
                            <div className="mt-4 grid gap-3 sm:grid-cols-2">
                                <div className="rounded-xl border border-zinc-200 p-3">
                                    <p className="text-xs font-medium text-zinc-500">Recent Orders</p>
                                    <ul className="mt-2 space-y-1 text-xs">
                                        <li>
                                            OS-2026-0015 · <span className="text-emerald-600">Completed</span>
                                        </li>
                                        <li>
                                            OS-2026-0014 · <span className="text-blue-600">In progress</span>
                                        </li>
                                        <li>
                                            OS-2026-0013 · <span className="text-emerald-600">Completed</span>
                                        </li>
                                    </ul>
                                </div>
                                <div className="rounded-xl border border-zinc-200 p-3">
                                    <p className="text-xs font-medium text-zinc-500">Proposals</p>
                                    <ul className="mt-2 space-y-1 text-xs">
                                        <li>16 câmeras — aguardando aprovação</li>
                                        <li>Contrato anual — aprovado</li>
                                    </ul>
                                </div>
                            </div>
                            <div className="mt-3 rounded-xl bg-blue-700 p-4 text-white">
                                <p className="text-sm font-medium">Need help?</p>
                                <p className="text-xs text-blue-200">Nosso time responde em horário comercial.</p>
                            </div>
                        </div>
                        <div>
                            <h2 className="text-2xl font-semibold tracking-tight">Seu cliente se atende sozinho</h2>
                            <p className="mt-3 text-sm leading-6 text-zinc-400">
                                Cada cliente ganha um portal próprio: aprova orçamentos, acompanha ordens de serviço,
                                baixa relatórios técnicos e consulta cobranças. Menos ligação e WhatsApp para a sua
                                equipe — e o cliente enxerga profissionalismo, não improviso.
                            </p>
                            <a
                                href="/login"
                                className="mt-6 inline-block rounded-lg bg-violet-600 px-5 py-2.5 text-sm font-semibold text-white hover:bg-violet-500"
                            >
                                Experimentar a demo
                            </a>
                        </div>
                    </div>
                </section>

                <section id="planos" className="border-t border-white/10 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">Planos</h2>
                    <p className="mt-2 text-sm text-zinc-400">
                        Preços experimentais e configuráveis — nada fica gravado no código.
                    </p>
                    <div className="mt-8 grid gap-4 md:grid-cols-3">
                        {PLANS.map((plan) => (
                            <article key={plan.name} className="rounded-2xl border border-white/10 bg-[#12122B] p-5">
                                <h3 className="font-medium text-violet-200">{plan.name}</h3>
                                <p className="mt-1 text-xl font-semibold">{plan.price}</p>
                                <ul className="mt-4 space-y-1.5 text-sm text-zinc-400">
                                    {plan.features.map((f) => (
                                        <li key={f}>• {f}</li>
                                    ))}
                                </ul>
                            </article>
                        ))}
                    </div>
                    <p className="mt-6 text-xs text-zinc-500">
                        Enterprise: limites personalizados, integrações especiais e implantação dedicada — fale com a
                        gente.
                    </p>
                </section>
            </main>

            <footer className="border-t border-white/10 py-6 text-center text-xs text-zinc-500">
                Nexus Service — Manage your service business. Automate your operations. Grow your recurring revenue.
                Construído sobre o Laravel Rust SaaS Kit.
            </footer>
        </div>
    );
}
