import type { Card, Rank, Suit } from './types';

const images = import.meta.glob<string>('../../images/cards/*.webp', { eager: true, import: 'default' });
const image = (name: string) => images[`../../images/cards/${name}.webp`];

export const SUITS: Record<Suit, { name: string; file: string }> = {
    hearts: { name: 'Piros', file: 'piros' },
    bells: { name: 'Tök', file: 'tok' },
    leaves: { name: 'Zöld', file: 'zold' },
    acorns: { name: 'Makk', file: 'makk' },
};

export const RANKS: Record<Rank, { name: string; file: string; points: number }> = {
    jack: { name: 'Alsó', file: 'also', points: 2 },
    queen: { name: 'Felső', file: 'felso', points: 3 },
    king: { name: 'Király', file: 'kiraly', points: 4 },
    ten: { name: 'Tízes', file: '10', points: 10 },
    ace: { name: 'Ász', file: 'asz', points: 11 },
};

export const cardName = (card: Card) => `${SUITS[card.suit].name} ${RANKS[card.rank].name.toLowerCase()}`;
export const cardImage = (card: Card) => image(`${SUITS[card.suit].file}${RANKS[card.rank].file}`);
export const cardBack = image('hatlap');

export type CardSize = 'sm' | 'md' | 'lg';

// The artwork is 226×379, so heights follow from the widths...
export const CARD_SIZES: Record<CardSize, string> = {
    sm: 'w-12 sm:w-14',
    md: 'w-16 sm:w-24',
    lg: 'w-16 sm:w-28',
};

interface CardFaceProps {
    card: Card;
    size?: CardSize;
    onClick?: () => void;
    playable?: boolean;
    highlighted?: boolean;
    sideways?: boolean;
}

export function CardFace({ card, size = 'md', onClick, playable, highlighted, sideways }: CardFaceProps) {
    const state = highlighted
        ? '-translate-y-4 ring-4 ring-amber-300'
        : playable
          ? 'cursor-pointer hover:-translate-y-4 hover:ring-4 hover:ring-lime-300/80'
          : onClick
            ? 'brightness-75'
            : '';

    return (
        <button
            type="button"
            title={cardName(card)}
            aria-label={cardName(card)}
            disabled={!onClick || !playable}
            onClick={onClick}
            className={`block shrink-0 rounded-[7%/4%] shadow-lg shadow-black/40 transition duration-150 ${CARD_SIZES[size]} ${state} ${sideways ? 'rotate-90' : ''} disabled:cursor-default`}
        >
            <img src={cardImage(card)} alt="" draggable={false} className="block w-full rounded-[7%/4%]" />
        </button>
    );
}

export function CardBack({ size = 'md', className = '' }: { size?: CardSize; className?: string }) {
    return (
        <img
            src={cardBack}
            alt=""
            draggable={false}
            className={`block shrink-0 rounded-[7%/4%] shadow-lg shadow-black/40 ${CARD_SIZES[size]} ${className}`}
        />
    );
}
