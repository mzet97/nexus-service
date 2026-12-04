import { Form, Link } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface StoredFile {
    id: number;
    name: string;
    size_bytes: number;
}

interface Props {
    files: StoredFile[];
    organization: { name: string };
}

export default function Index({ files, organization }: Props) {
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <h1 className="text-2xl font-semibold tracking-tight">Files</h1>
                <p className="text-sm text-zinc-500">
                    {organization.name} · Private by default, signed downloads expire in 5 minutes.
                </p>

                <Form
                    method="post"
                    action="/files"
                    encType="multipart/form-data"
                    className="mt-8 flex items-center gap-2"
                >
                    <label className="sr-only" htmlFor="file">
                        File
                    </label>
                    <input id="file" name="file" type="file" required className="w-full text-sm" />
                    <button className="shrink-0 rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white dark:bg-white dark:text-zinc-900">
                        Upload
                    </button>
                </Form>

                {files.length === 0 ? (
                    <p className="mt-10 rounded-xl border border-dashed border-zinc-200 p-8 text-center text-sm text-zinc-400 dark:border-zinc-800">
                        No files yet. Upload your first one above.
                    </p>
                ) : (
                    <ul className="mt-8 divide-y divide-zinc-100 dark:divide-zinc-900">
                        {files.map((file) => (
                            <li key={file.id} className="flex items-center justify-between py-3">
                                <div>
                                    <p className="font-medium">{file.name}</p>
                                    <p className="text-xs text-zinc-400">{(file.size_bytes / 1024).toFixed(1)} KB</p>
                                </div>
                                <span className="flex gap-3 text-sm">
                                    <a href={`/files/${file.id}/download`} className="text-zinc-500 hover:underline">
                                        Download
                                    </a>
                                    <Form method="delete" action={`/files/${file.id}`}>
                                        <button className="text-red-600 hover:underline">Delete</button>
                                    </Form>
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
                <p className="mt-6 text-xs text-zinc-400">
                    API equivalent: <code>POST /api/v1/files</code> ·{' '}
                    <Link href="/docs/files-and-storage" className="underline">
                        docs
                    </Link>
                </p>
            </div>
        </AppLayout>
    );
}
