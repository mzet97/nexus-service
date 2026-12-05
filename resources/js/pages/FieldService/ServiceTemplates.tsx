import { Form, Link } from '@inertiajs/react';
import { Clock, GitBranch, ListChecks, Plus, Power } from 'lucide-react';
import { useState } from 'react';

import { EmptyState } from '../../components/nexus/EmptyState';
import { PageHeader } from '../../components/nexus/PageHeader';
import BackofficeLayout from '../../layouts/BackofficeLayout';

interface ChecklistEntry {
    label: string;
    required: boolean;
}

interface TemplateRow {
    id: number;
    code: string;
    name: string;
    version: number;
    estimated_minutes: number;
    active: boolean;
    checklist: ChecklistEntry[];
    checklist_lines: string;
}

interface Props {
    templates: TemplateRow[];
    can_manage: boolean;
    organization: { name: string };
}

export default function ServiceTemplates({ templates, can_manage, organization }: Props) {
    const [revisingId, setRevisingId] = useState<number | null>(null);

    return (
        <BackofficeLayout>
            <div className="mx-auto max-w-5xl px-6 py-8">
                <PageHeader
                    title="Templates de serviço versionados"
                    subtitle={`${organization.name} · Publicar uma nova versão (v2, v3...) preserva intactos os checklists de ordens de serviço já abertas.`}
                    actions={
                        <Link
                            href="/work-orders"
                            className="rounded-lg border border-[#26264A] bg-[#121226] px-3.5 py-2 text-xs font-medium text-slate-200 hover:border-violet-500/50"
                        >
                            Ir para ordens de serviço
                        </Link>
                    }
                />

                {can_manage && (
                    <section className="mt-6 rounded-xl border border-[#26264A] bg-[#121226] p-5">
                        <h2 className="flex items-center gap-2 text-sm font-semibold text-white">
                            <ListChecks className="h-4 w-4 text-violet-400" />
                            Criar novo template (v1)
                        </h2>
                        <Form method="post" action="/service-templates" className="mt-4 grid gap-3 sm:grid-cols-3">
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="tpl_code">
                                    Código
                                </label>
                                <input
                                    id="tpl_code"
                                    name="code"
                                    required
                                    placeholder="Ex.: CFTV-PREV"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 font-mono text-sm uppercase text-white placeholder:text-slate-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="tpl_name">
                                    Nome do procedimento
                                </label>
                                <input
                                    id="tpl_name"
                                    name="name"
                                    required
                                    placeholder="Ex.: Preventiva CFTV Condomínios"
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500"
                                />
                            </div>
                            <div>
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="tpl_minutes">
                                    Duração estimada (min)
                                </label>
                                <input
                                    id="tpl_minutes"
                                    name="estimated_minutes"
                                    type="number"
                                    min={5}
                                    max={1440}
                                    defaultValue={90}
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white"
                                />
                            </div>
                            <div className="sm:col-span-3">
                                <label className="mb-1 block text-xs text-slate-400" htmlFor="tpl_lines">
                                    Itens do checklist (um por linha; inicie com <code>?</code> para item opcional)
                                </label>
                                <textarea
                                    id="tpl_lines"
                                    name="checklist_lines"
                                    required
                                    rows={4}
                                    placeholder={
                                        'Verificar gravação no NVR e retenção de dias\nLimpar lentes e conferir foco noturno\nTestar acesso remoto com o síndico\n? Registrar foto do rack fechado'
                                    }
                                    className="w-full rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-2 text-sm text-white placeholder:text-slate-500"
                                />
                            </div>
                            <div className="sm:col-span-3">
                                <button className="inline-flex items-center gap-2 rounded-lg bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-500">
                                    <Plus className="h-4 w-4" />
                                    Publicar template v1
                                </button>
                            </div>
                        </Form>
                    </section>
                )}

                <section className="mt-8">
                    {templates.length === 0 ? (
                        <EmptyState
                            title="Nenhum template personalizado cadastrado"
                            description="Crie o primeiro checklist versionado acima para padronizar os atendimentos da sua equipe."
                        />
                    ) : (
                        <ul className="space-y-4">
                            {templates.map((tpl) => {
                                const isRevising = revisingId === tpl.id;
                                return (
                                    <li key={tpl.id} className="rounded-xl border border-[#26264A] bg-[#121226] p-5">
                                        <div className="flex flex-wrap items-start justify-between gap-3">
                                            <div>
                                                <div className="flex flex-wrap items-center gap-2">
                                                    <span className="rounded bg-violet-600/20 px-2 py-0.5 font-mono text-xs font-semibold text-violet-200">
                                                        {tpl.code} v{tpl.version}
                                                    </span>
                                                    <h3 className="text-sm font-semibold text-white">{tpl.name}</h3>
                                                    <span
                                                        className={`rounded-full border px-2 py-0.5 text-[11px] font-medium ${
                                                            tpl.active
                                                                ? 'border-emerald-500/30 bg-emerald-500/15 text-emerald-300'
                                                                : 'border-zinc-700 bg-zinc-800 text-zinc-400'
                                                        }`}
                                                    >
                                                        {tpl.active ? 'Ativo' : 'Arquivado'}
                                                    </span>
                                                </div>
                                                <p className="mt-1 flex items-center gap-2 text-xs text-slate-400">
                                                    <Clock className="h-3.5 w-3.5" />
                                                    Estimativa: {tpl.estimated_minutes} min · {tpl.checklist.length}{' '}
                                                    {tpl.checklist.length === 1 ? 'item' : 'itens'}
                                                </p>
                                            </div>

                                            {can_manage && (
                                                <div className="flex flex-wrap items-center gap-2">
                                                    <button
                                                        type="button"
                                                        onClick={() => setRevisingId(isRevising ? null : tpl.id)}
                                                        className="inline-flex items-center gap-1.5 rounded-lg border border-violet-500/40 bg-violet-600/20 px-3 py-1.5 text-xs font-medium text-violet-200 hover:bg-violet-600/30"
                                                    >
                                                        <GitBranch className="h-3.5 w-3.5" />
                                                        Publicar v{tpl.version + 1}
                                                    </button>
                                                    <Form method="post" action={`/service-templates/${tpl.id}/toggle`}>
                                                        <button className="inline-flex items-center gap-1.5 rounded-lg border border-[#26264A] bg-[#0B0B1A] px-3 py-1.5 text-xs font-medium text-slate-300 hover:border-slate-500">
                                                            <Power className="h-3.5 w-3.5" />
                                                            {tpl.active ? 'Desativar' : 'Ativar'}
                                                        </button>
                                                    </Form>
                                                </div>
                                            )}
                                        </div>

                                        <ul className="mt-3 space-y-1 border-t border-[#26264A] pt-3 text-xs text-slate-300">
                                            {tpl.checklist.map((item, idx) => (
                                                <li key={`${tpl.id}-${idx}`} className="flex items-center gap-2">
                                                    <span className="text-violet-400">•</span>
                                                    <span>{item.label}</span>
                                                    {item.required ? (
                                                        <span className="rounded bg-amber-500/15 px-1.5 py-0.5 text-[10px] text-amber-300">
                                                            Obrigatório
                                                        </span>
                                                    ) : (
                                                        <span className="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-400">
                                                            Opcional
                                                        </span>
                                                    )}
                                                </li>
                                            ))}
                                        </ul>

                                        {isRevising && (
                                            <Form
                                                method="post"
                                                action={`/service-templates/${tpl.id}/version`}
                                                onSuccess={() => setRevisingId(null)}
                                                className="mt-4 space-y-3 rounded-lg border border-violet-500/30 bg-[#0B0B1A] p-4"
                                            >
                                                <p className="text-xs font-medium text-violet-200">
                                                    Nova revisão imutável v{tpl.version + 1} (não altera ordens já
                                                    abertas com v{tpl.version})
                                                </p>
                                                <div className="grid gap-3 sm:grid-cols-2">
                                                    <div>
                                                        <label className="mb-1 block text-xs text-slate-400">
                                                            Nome
                                                        </label>
                                                        <input
                                                            name="name"
                                                            defaultValue={tpl.name}
                                                            required
                                                            className="w-full rounded-lg border border-[#26264A] bg-[#121226] px-3 py-1.5 text-sm text-white"
                                                        />
                                                    </div>
                                                    <div>
                                                        <label className="mb-1 block text-xs text-slate-400">
                                                            Duração estimada (min)
                                                        </label>
                                                        <input
                                                            name="estimated_minutes"
                                                            type="number"
                                                            min={5}
                                                            max={1440}
                                                            defaultValue={tpl.estimated_minutes}
                                                            className="w-full rounded-lg border border-[#26264A] bg-[#121226] px-3 py-1.5 text-sm text-white"
                                                        />
                                                    </div>
                                                </div>
                                                <div>
                                                    <label className="mb-1 block text-xs text-slate-400">
                                                        Itens do checklist (um por linha; <code>?</code> para opcional)
                                                    </label>
                                                    <textarea
                                                        name="checklist_lines"
                                                        defaultValue={tpl.checklist_lines}
                                                        rows={4}
                                                        required
                                                        className="w-full rounded-lg border border-[#26264A] bg-[#121226] px-3 py-2 text-sm text-white"
                                                    />
                                                </div>
                                                <div className="flex items-center gap-2">
                                                    <button className="rounded-lg bg-violet-600 px-3.5 py-1.5 text-xs font-medium text-white hover:bg-violet-500">
                                                        Confirmar v{tpl.version + 1}
                                                    </button>
                                                    <button
                                                        type="button"
                                                        onClick={() => setRevisingId(null)}
                                                        className="rounded-lg border border-[#26264A] px-3 py-1.5 text-xs text-slate-300"
                                                    >
                                                        Cancelar
                                                    </button>
                                                </div>
                                            </Form>
                                        )}
                                    </li>
                                );
                            })}
                        </ul>
                    )}
                </section>
            </div>
        </BackofficeLayout>
    );
}
