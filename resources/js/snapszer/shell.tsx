import type { ReactNode } from 'react';

import felt from '../../images/felt.webp';
import panel from '../../images/panel.webp';
import cardSlot from '../../images/card-slot.webp';

export { cardSlot };

export function Shell({ children, wide }: { children: ReactNode; wide?: boolean }) {
    return (
        <div
            className="min-h-screen bg-[#0b4a14] bg-cover bg-center px-3 py-6 text-stone-50 sm:px-4"
            style={{ backgroundImage: `url(${felt})` }}
        >
            <main className={`mx-auto ${wide ? 'max-w-5xl' : 'max-w-md'}`}>{children}</main>
        </div>
    );
}

/** The yellow message card from the artwork, for status text and dialogs. */
export function Panel({ children, className = '' }: { children: ReactNode; className?: string }) {
    return (
        <div
            className={`bg-[length:100%_100%] bg-no-repeat px-[12%] py-[16%] text-center text-stone-900 ${className}`}
            style={{ backgroundImage: `url(${panel})` }}
        >
            {children}
        </div>
    );
}
