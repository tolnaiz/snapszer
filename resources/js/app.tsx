import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { echo } from '@inertiajs/react/echo';
import { configureEcho } from '@laravel/echo-react';

// Connects to Reverb using the VITE_REVERB_* values from .env.
configureEcho({
    broadcaster: 'reverb',
    namespace: false,
});

void createInertiaApp({
    serverHead: true,
    // Live props reload when the server broadcasts a matching event over Reverb.
    live: echo(),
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
