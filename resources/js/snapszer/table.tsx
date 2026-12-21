import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { CardBack, CardFace, RANKS, SUITS, cardName } from './cards';
import type { Card, MoveKind, PlayerView, Suit } from './types';
import { sameCard } from './types';

interface TableProps {
    code: string;
    game: PlayerView;
    me: string;
    opponent: string;
    opponentOnline: boolean;
}

export function Table({ code, game, me, opponent, opponentOnline }: TableProps) {
    const [announcing, setAnnouncing] = useState<Suit | null>(null);
    const [busy, setBusy] = useState(false);
    const errors = usePage().props.errors as Record<string, string>;
    const seat = game.seat;
    const other = seat === 0 ? 1 : 0;
    const myTurn = game.turn === seat;
    const leading = myTurn && game.trick.length === 0;

    function move(kind: MoveKind, card?: Card) {
        setBusy(true);
        router.post(
            `/rooms/${code}/moves`,
            { kind, suit: card?.suit ?? null, rank: card?.rank ?? null },
            {
                preserveScroll: true,
                preserveState: true,
                onFinish: () => {
                    setBusy(false);
                    setAnnouncing(null);
                },
            },
        );
    }

    function clickCard(card: Card) {
        if (announcing) {
            move('announce', card);
        } else {
            move('play_card', card);
        }
    }

    function isPlayable(card: Card) {
        if (busy) return false;
        if (announcing) {
            return card.suit === announcing && (card.rank === 'king' || card.rank === 'queen');
        }
        return game.legal_cards.some((legal) => sameCard(legal, card));
    }

    const phase = game.phase;
    const status = describeTurn(game, opponent);
    const error = errors.kind ?? errors.card;

    return (
        <div className="space-y-4">
            <section className="flex items-center justify-between rounded-xl bg-emerald-900/90 px-4 py-3 text-emerald-50">
                <div className="flex items-center gap-2">
                    <span
                        className={`size-2.5 rounded-full ${opponentOnline ? 'bg-lime-400' : 'bg-stone-400'}`}
                        title={opponentOnline ? 'Online' : 'Offline'}
                    />
                    <strong>{opponent}</strong>
                    {!opponentOnline && <span className="text-sm text-emerald-200">(offline, can come back)</span>}
                </div>
                <span className="text-sm">Tricks: {game.opponent_tricks}</span>
            </section>

            <div className="flex justify-center gap-1">
                {Array.from({ length: game.opponent_hand_count }, (_, index) => (
                    <CardBack key={index} small />
                ))}
            </div>

            <section className="grid gap-4 rounded-2xl bg-emerald-800 p-6 text-emerald-50 shadow-inner md:grid-cols-[auto_1fr_auto]">
                <div className="flex items-center gap-4">
                    <div className="relative h-32 w-40">
                        {game.trump_card && (
                            <div className="absolute top-6 left-20">
                                <CardFace card={game.trump_card} sideways small />
                            </div>
                        )}
                        {game.talon_count > 1 && game.closed_by === null && (
                            <div className="absolute top-0 left-0">
                                <CardBack />
                            </div>
                        )}
                        {game.closed_by !== null && game.talon_count > 0 && (
                            <div className="absolute top-0 left-0 -rotate-12">
                                <CardBack />
                            </div>
                        )}
                    </div>
                    <div className="text-sm">
                        <p>
                            Trump: {SUITS[game.trump_suit].symbol} {SUITS[game.trump_suit].name}
                        </p>
                        <p>Talon: {game.talon_count}</p>
                        {game.closed_by !== null && (
                            <p className="font-medium text-amber-300">
                                Closed by {game.closed_by === seat ? 'you' : opponent}
                            </p>
                        )}
                    </div>
                </div>

                <div className="flex min-h-36 items-center justify-center gap-4">
                    {game.trick.map((played) => (
                        <div key={cardName(played.card)} className="text-center text-xs">
                            <CardFace card={played.card} />
                            <span>{played.seat === seat ? me : opponent}</span>
                        </div>
                    ))}
                    {game.trick.length === 0 && <p className="text-emerald-200">{status}</p>}
                </div>

                <div className="text-sm">
                    <p className="font-medium">Match (to {game.match_target})</p>
                    <p>
                        {me}: {game.match_score[seat]}
                    </p>
                    <p>
                        {opponent}: {game.match_score[other]}
                    </p>
                    {game.last_trick && (
                        <div className="mt-3">
                            <p className="text-emerald-200">Last trick</p>
                            <div className="mt-1 flex gap-1">
                                {game.last_trick.map((played) => (
                                    <CardFace key={cardName(played.card)} card={played.card} small />
                                ))}
                            </div>
                        </div>
                    )}
                </div>
            </section>

            {game.marriages.length > 0 && (
                <p className="text-center text-sm text-stone-600">
                    Marriages:{' '}
                    {game.marriages
                        .map(
                            (marriage) =>
                                `${marriage.seat === seat ? me : opponent} ${SUITS[marriage.suit].symbol} ${marriage.points}`,
                        )
                        .join(', ')}
                </p>
            )}

            {error && (
                <p role="alert" className="text-center text-red-700">
                    {error}
                </p>
            )}

            <section className="rounded-xl bg-white p-4 shadow">
                <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                    <div>
                        <strong>{me}</strong>
                        <span className="ml-3 text-sm text-stone-600">
                            Points: {game.my_points} · Tricks: {game.my_tricks}
                        </span>
                    </div>
                    <p className={`text-sm font-medium ${myTurn ? 'text-emerald-700' : 'text-stone-500'}`}>
                        {game.trick.length > 0 || phase.kind !== 'playing' ? status : ''}
                    </p>
                </div>

                <div className="flex flex-wrap justify-center gap-2 pt-3">
                    {game.hand.map((card) => (
                        <CardFace
                            key={cardName(card)}
                            card={card}
                            playable={isPlayable(card)}
                            highlighted={announcing !== null && isPlayable(card)}
                            onClick={() => clickCard(card)}
                        />
                    ))}
                </div>

                {leading && phase.kind === 'playing' && (
                    <div className="mt-4 flex flex-wrap justify-center gap-2 text-sm">
                        {game.can_announce.map((suit) => (
                            <button
                                key={suit}
                                type="button"
                                disabled={busy}
                                onClick={() => setAnnouncing(announcing === suit ? null : suit)}
                                className={`rounded-lg border px-3 py-2 ${announcing === suit ? 'border-amber-500 bg-amber-100' : 'border-stone-300 hover:bg-stone-100'}`}
                            >
                                {announcing === suit
                                    ? 'Cancel announcement'
                                    : `Announce ${SUITS[suit].symbol} ${suit === game.trump_suit ? 40 : 20}`}
                            </button>
                        ))}
                        {game.can_exchange && (
                            <button
                                type="button"
                                disabled={busy}
                                onClick={() => move('exchange_trump_jack')}
                                className="rounded-lg border border-stone-300 px-3 py-2 hover:bg-stone-100"
                            >
                                Swap trump {RANKS.jack.name.toLowerCase()}
                            </button>
                        )}
                        {game.can_close && (
                            <button
                                type="button"
                                disabled={busy}
                                onClick={() => move('close_talon')}
                                className="rounded-lg border border-stone-300 px-3 py-2 hover:bg-stone-100"
                            >
                                Close the talon
                            </button>
                        )}
                    </div>
                )}
                {announcing && (
                    <p className="mt-2 text-center text-sm text-amber-800">
                        Now lead the king or queen of {SUITS[announcing].name}.
                    </p>
                )}
            </section>

            {phase.kind !== 'playing' && (
                <DealOver game={game} me={me} opponent={opponent} busy={busy} onNext={() => move('next_deal')} />
            )}
        </div>
    );
}

function DealOver({
    game,
    me,
    opponent,
    busy,
    onNext,
}: {
    game: PlayerView;
    me: string;
    opponent: string;
    busy: boolean;
    onNext: () => void;
}) {
    const phase = game.phase;
    if (phase.kind === 'playing') return null;
    const won = phase.winner === game.seat;
    const matchOver = phase.kind === 'match_over';

    return (
        <div className="fixed inset-0 z-10 flex items-center justify-center bg-black/40 p-4">
            <div className="w-full max-w-sm rounded-2xl bg-white p-6 text-center shadow-xl">
                <p className="font-serif text-3xl">
                    {matchOver
                        ? won
                            ? 'You won the match!'
                            : `${opponent} won the match`
                        : won
                          ? 'You won the deal'
                          : `${opponent} won the deal`}
                </p>
                <p className="mt-2 text-stone-600">
                    {won ? 'You' : opponent} {phase.reason} and scored {phase.game_points} game point
                    {phase.game_points === 1 ? '' : 's'}.
                </p>
                <p className="mt-2 text-sm text-stone-600">
                    Card points: {me} {phase.points[game.seat]}, {opponent} {phase.points[game.seat === 0 ? 1 : 0]}
                </p>
                <p className="mt-1 text-sm text-stone-600">
                    Match: {me} {game.match_score[game.seat]} – {game.match_score[game.seat === 0 ? 1 : 0]} {opponent}
                </p>
                <button
                    type="button"
                    disabled={busy}
                    onClick={onNext}
                    className="mt-5 w-full rounded-lg bg-emerald-700 px-4 py-3 font-medium text-white hover:bg-emerald-800 disabled:opacity-50"
                >
                    {matchOver ? 'Play a new match' : 'Next deal'}
                </button>
            </div>
        </div>
    );
}

function describeTurn(game: PlayerView, opponent: string) {
    if (game.phase.kind !== 'playing') return 'The deal is over.';
    if (game.turn !== game.seat) return `Waiting for ${opponent}…`;
    return game.trick.length === 0 ? 'Your lead.' : 'Your turn to answer.';
}
