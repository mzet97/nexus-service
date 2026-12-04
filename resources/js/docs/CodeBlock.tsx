import { useState } from 'react';

/**
 * Next.js-docs-style code block: file name bar, copy button, black surface.
 * Snippets in the registry are copied from real files in this repository;
 * the `file` label always names that source so readers can verify them.
 */
export default function CodeBlock({ file, children }: { file: string; children: string }) {
    const [copied, setCopied] = useState(false);

    const copy = async () => {
        try {
            await navigator.clipboard.writeText(children);
            setCopied(true);
            setTimeout(() => setCopied(false), 2000);
        } catch {
            setCopied(false);
        }
    };

    return (
        <div className="overflow-hidden rounded-lg border border-zinc-800 bg-[#0a0a0a]">
            <div className="flex items-center justify-between border-b border-zinc-800 px-4 py-2">
                <span className="font-mono text-xs text-zinc-500">{file}</span>
                <button
                    type="button"
                    onClick={copy}
                    aria-label={`Copy code from ${file}`}
                    className="rounded-md border border-zinc-800 px-2 py-1 text-xs text-zinc-400 transition hover:border-zinc-600 hover:text-white"
                >
                    {copied ? 'Copied' : 'Copy'}
                </button>
            </div>
            <pre className="overflow-x-auto p-4 font-mono text-[13px] leading-6 text-zinc-100">{children}</pre>
        </div>
    );
}
