import type { ReactNode } from 'react';

export function Shell({ children, wide }: { children: ReactNode; wide?: boolean }) {
    return (
        <div className="min-h-screen bg-stone-100 px-4 py-8 text-stone-900">
            <main className={`mx-auto ${wide ? 'max-w-5xl' : 'max-w-md'}`}>{children}</main>
        </div>
    );
}
