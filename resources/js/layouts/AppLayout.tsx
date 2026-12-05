import type { ReactNode } from 'react';

import BackofficeLayout from './BackofficeLayout';

/**
 * Compatibility alias forwarding inherited SaaS Kit pages into the Nexus
 * Business Backoffice shell (`BackofficeLayout`).
 */
export default function AppLayout({ children }: { children: ReactNode }) {
    return <BackofficeLayout>{children}</BackofficeLayout>;
}
