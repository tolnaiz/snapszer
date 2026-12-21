import type { Card, Rank, Suit } from './types';

// GUESS: Hungarian suit and rank names, with emoji standing in for real card art.
export const SUITS: Record<Suit, { name: string; symbol: string; color: string }> = {
    hearts: { name: 'Piros', symbol: '❤️', color: 'text-red-600' },
    bells: { name: 'Tök', symbol: '🔔', color: 'text-amber-600' },
    leaves: { name: 'Zöld', symbol: '🍃', color: 'text-green-700' },
    acorns: { name: 'Makk', symbol: '🌰', color: 'text-amber-900' },
};

export const RANKS: Record<Rank, { name: string; short: string; points: number }> = {
    jack: { name: 'Alsó', short: 'Al', points: 2 },
    queen: { name: 'Felső', short: 'F', points: 3 },
    king: { name: 'Király', short: 'K', points: 4 },
    ten: { name: 'Tízes', short: '10', points: 10 },
    ace: { name: 'Ász', short: 'Ász', points: 11 },
};

export const cardName = (card: Card) => `${SUITS[card.suit].name} ${RANKS[card.rank].name.toLowerCase()}`;

interface CardFaceProps {
    card: Card;
    onClick?: () => void;
    playable?: boolean;
    highlighted?: boolean;
    small?: boolean;
    sideways?: boolean;
}

export function CardFace({ card, onClick, playable, highlighted, small, sideways }: CardFaceProps) {
    const suit = SUITS[card.suit];
    const rank = RANKS[card.rank];
    const size = small ? 'h-20 w-14 text-xs' : 'h-32 w-22 text-sm';
    const ring = highlighted
        ? 'ring-4 ring-amber-400 -translate-y-3'
        : playable
          ? 'hover:-translate-y-3 hover:ring-2 hover:ring-emerald-400 cursor-pointer'
          : onClick
            ? 'opacity-60 cursor-not-allowed'
            : '';

    return (
        <button
            type="button"
            title={cardName(card)}
            aria-label={cardName(card)}
            disabled={!onClick || !playable}
            onClick={onClick}
            className={`relative flex shrink-0 flex-col justify-between rounded-lg border border-stone-300 bg-stone-50 p-1.5 shadow-md transition ${size} ${ring} ${suit.color} ${sideways ? 'rotate-90' : ''} disabled:cursor-default`}
        >
            <span className="self-start leading-none font-semibold">
                {rank.short}
                <br />
                {suit.symbol}
            </span>
            <span className={`self-center ${small ? 'text-xl' : 'text-3xl'}`}>{suit.symbol}</span>
            <span className="self-end text-[0.65rem] leading-none text-stone-500">{rank.name}</span>
        </button>
    );
}

export function CardBack({ small }: { small?: boolean }) {
    return (
        <div
            className={`shrink-0 rounded-lg border border-emerald-900 bg-[repeating-linear-gradient(45deg,#065f46_0_6px,#047857_6px_12px)] shadow-md ${small ? 'h-20 w-14' : 'h-32 w-22'}`}
        />
    );
}
