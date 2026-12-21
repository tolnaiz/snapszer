import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { echo } from '@inertiajs/react/echo';

import { setUpRealtime } from './snapszer/realtime';

const realtime = setUpRealtime();

void createInertiaApp({
    serverHead: true,
    // Live props reload when the server broadcasts a matching event over Reverb.
    ...(realtime ? { live: echo() } : {}),
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
