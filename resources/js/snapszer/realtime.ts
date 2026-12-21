import { configureEcho } from '@laravel/echo-react';

interface ReverbClient {
    key: string;
    host: string;
    port: number;
    scheme: string;
}

let enabled = false;

/**
 * Connects Echo to the Reverb server the backend reports in the shared `reverb` prop.
 * Without one (no websocket server attached), the game falls back to polling.
 */
export function setUpRealtime(): boolean {
    if (typeof document === 'undefined') return false;

    const page = document.querySelector('script[data-page="app"]')?.textContent;
    const reverb = (page ? JSON.parse(page)?.props?.reverb : null) as ReverbClient | null;
    if (!reverb?.key) return false;

    configureEcho({
        broadcaster: 'reverb',
        namespace: false,
        key: reverb.key,
        wsHost: reverb.host,
        wsPort: reverb.port,
        wssPort: reverb.port,
        forceTLS: reverb.scheme === 'https',
        enabledTransports: ['ws', 'wss'],
    });
    enabled = true;

    return true;
}

export const isRealtime = () => enabled;
