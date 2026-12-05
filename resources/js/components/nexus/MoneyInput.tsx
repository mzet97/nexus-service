import { useState } from 'react';

/**
 * Formats integer cents in BRL (`R$ 1.250,00`) using standard Intl.
 */
export function formatMoney(cents: number, currency = 'BRL'): string {
    return new Intl.NumberFormat('pt-BR', { style: 'currency', currency }).format(cents / 100);
}

/**
 * Parses a localized BRL string (e.g. `150,00`, `1.250,50`, `150.00`, `150`)
 * into integer minor units using string manipulation (never floating-point
 * multiplication drift). Returns `null` for negative or malformed input.
 */
function parseToCents(raw: string): number | null {
    const cleaned = raw.replace(/[R$\s]/g, '').trim();
    if (!cleaned) return 0;
    if (cleaned.startsWith('-')) return null;

    // Normalize pt-BR (`1.234,56`) and dot decimal (`1234.56`).
    let normalized = cleaned;
    if (cleaned.includes(',')) {
        normalized = cleaned.replace(/\./g, '').replace(',', '.');
    }

    if (!/^\d+(\.\d{0,2})?$/.test(normalized)) {
        return null;
    }

    const [wholePart, fracPart = ''] = normalized.split('.');
    const paddedFrac = (fracPart + '00').slice(0, 2);
    const whole = Number.parseInt(wholePart, 10);
    const frac = Number.parseInt(paddedFrac, 10);
    if (!Number.isSafeInteger(whole) || whole > 9_999_999_999) {
        return null;
    }
    return whole * 100 + frac;
}

/**
 * Business-friendly BRL money input (`FIND-007`): the operator types Reais
 * (e.g. `150,00`), while the form submits integer cents in a hidden field.
 */
export function MoneyInput({
    id,
    name,
    defaultCents = 0,
    placeholder = '0,00',
    required = false,
}: {
    id: string;
    name: string;
    defaultCents?: number;
    placeholder?: string;
    required?: boolean;
}) {
    const [display, setDisplay] = useState(() =>
        defaultCents > 0 ? (defaultCents / 100).toFixed(2).replace('.', ',') : '',
    );
    const [cents, setCents] = useState<number>(defaultCents);
    const [invalid, setInvalid] = useState(false);

    return (
        <div>
            <div className="relative flex items-center">
                <span className="pointer-events-none absolute left-3 text-xs font-medium text-slate-400">R$</span>
                <input
                    id={id}
                    type="text"
                    inputMode="decimal"
                    value={display}
                    required={required}
                    placeholder={placeholder}
                    onChange={(e) => {
                        const value = e.target.value;
                        setDisplay(value);
                        const parsed = parseToCents(value);
                        if (parsed === null) {
                            setInvalid(true);
                        } else {
                            setInvalid(false);
                            setCents(parsed);
                        }
                    }}
                    className={`w-full rounded-lg border bg-[#0B0B1A] py-2 pr-3 pl-9 font-mono text-sm text-white placeholder:text-slate-500 focus:ring-2 focus:ring-violet-500 focus:outline-none ${
                        invalid ? 'border-rose-500' : 'border-[#26264A]'
                    }`}
                />
                <input type="hidden" name={name} value={cents} />
            </div>
            {invalid && <p className="mt-1 text-xs text-rose-400">Informe um valor válido em reais (ex.: 150,00).</p>}
        </div>
    );
}
