import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

interface Results {
    projects: { id: number; name: string }[];
    files: { id: number; name: string }[];
    organizations: { id: number; name: string }[];
}

const EMPTY: Results = { projects: [], files: [], organizations: [] };

/** Ctrl+K palette over the tenant-filtered /search endpoint (session auth). */
export default function CommandPalette() {
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState('');
    const [results, setResults] = useState<Results>(EMPTY);
    const inputRef = useRef<HTMLInputElement>(null);

    useEffect(() => {
        const onKey = (e: KeyboardEvent) => {
            if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
                e.preventDefault();
                setOpen((v) => !v);
            }
            if (e.key === 'Escape') setOpen(false);
        };
        window.addEventListener('keydown', onKey);
        return () => window.removeEventListener('keydown', onKey);
    }, []);

    useEffect(() => {
        if (open) inputRef.current?.focus();
    }, [open]);

    useEffect(() => {
        if (!open || query.trim().length < 2) {
            setResults(EMPTY);
            return;
        }
        const timer = setTimeout(async () => {
            try {
                const res = await fetch(`/search?q=${encodeURIComponent(query.trim())}`, {
                    headers: { Accept: 'application/json' },
                });
                if (res.ok) setResults(await res.json());
            } catch {
                setResults(EMPTY);
            }
        }, 200);
        return () => clearTimeout(timer);
    }, [open, query]);

    if (!open) return null;

    const go = (href: string) => {
        setOpen(false);
        router.visit(href);
    };

    const groups: [string, { id: number; name: string }[], string][] = [
        ['Projects', results.projects, '/projects'],
        ['Files', results.files, '/files'],
        ['Organizations', results.organizations, '/organizations'],
    ];

    return (
        <div
            className="fixed inset-0 z-50 flex items-start justify-center bg-black/50 pt-24"
            role="dialog"
            aria-modal="true"
            aria-label="Command palette"
            onClick={() => setOpen(false)}
        >
            <div
                className="w-full max-w-lg rounded-xl border border-zinc-200 bg-white shadow-2xl dark:border-zinc-800 dark:bg-zinc-950"
                onClick={(e) => e.stopPropagation()}
            >
                <label className="sr-only" htmlFor="palette-input">
                    Search projects, files and organizations
                </label>
                <input
                    id="palette-input"
                    ref={inputRef}
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                    placeholder="Search projects, files, organizations…"
                    className="w-full rounded-t-xl border-b border-zinc-100 px-4 py-3 text-sm outline-none dark:border-zinc-900"
                />
                <div className="max-h-80 overflow-y-auto p-2">
                    {groups.map(([label, items, href]) =>
                        items.length > 0 ? (
                            <div key={label} className="mb-2">
                                <p className="px-2 py-1 text-xs font-medium tracking-wide text-zinc-400 uppercase">
                                    {label}
                                </p>
                                {items.map((item) => (
                                    <button
                                        key={item.id}
                                        onClick={() => go(href)}
                                        className="block w-full rounded-md px-2 py-1.5 text-left text-sm hover:bg-zinc-100 dark:hover:bg-zinc-900"
                                    >
                                        {item.name}
                                    </button>
                                ))}
                            </div>
                        ) : null,
                    )}
                    {query.trim().length >= 2 &&
                        results.projects.length + results.files.length + results.organizations.length === 0 && (
                            <p className="px-2 py-3 text-sm text-zinc-400">No results in your organizations.</p>
                        )}
                </div>
            </div>
        </div>
    );
}
