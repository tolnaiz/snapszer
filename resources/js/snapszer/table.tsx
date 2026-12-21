import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { CardBack, CardFace, SUITS, cardName } from './cards';
import { Panel, cardSlot } from './shell';
import type { Card, MoveKind, PlayedCard, PlayerView, Suit } from './types';
import { sameCard } from './types';

interface TableProps {
    code: string;
    game: PlayerView;
    me: string;
    opponent: string;
    opponentOnline: boolean | null;
}

export function Table({ code, game, me, opponent, opponentOnline }: TableProps) {
    const [announcing, setAnnouncing] = useState<Suit | null>(null);
    const [busy, setBusy] = useState(false);
    const errors = usePage().props.errors as Record<string, string>;
    const seat = game.seat;
    const other = seat === 0 ? 1 : 0;
    const myTurn = game.turn === seat;
    const leading = myTurn && game.trick.length === 0 && game.phase.kind === 'playing';
    const error = errors.kind ?? errors.card;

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

    function isPlayable(card: Card) {
        if (busy) return false;
        if (announcing) {
            return card.suit === announcing && (card.rank === 'king' || card.rank === 'queen');
        }
        return game.legal_cards.some((legal) => sameCard(legal, card));
    }

    return (
        <div className="space-y-3">
            <PlayerBar
                name={opponent}
                online={opponentOnline}
                active={game.turn === other}
                detail={`Tricks: ${game.opponent_tricks} · Match: ${game.match_score[other]}`}
            />

            <div className="flex h-16 justify-center sm:h-24">
                {Array.from({ length: game.opponent_hand_count }, (_, index) => (
                    <CardBack key={index} size="sm" className={index > 0 ? '-ml-6 sm:-ml-7' : ''} />
                ))}
            </div>

            <section className="grid grid-cols-[auto_1fr] items-center gap-3 sm:grid-cols-[auto_1fr_auto] sm:gap-6">
                <Talon game={game} you={seat} opponent={opponent} />

                <div className="flex min-h-40 items-center justify-center gap-3 sm:min-h-52 sm:gap-5">
                    <TrickSlot played={game.trick.find((played) => played.seat === other)} />
                    <TrickSlot played={game.trick.find((played) => played.seat === seat)} />
                </div>

                <Panel className="col-span-2 mx-auto w-64 sm:col-span-1 sm:w-56">
                    <p className="font-semibold">{describeTurn(game, opponent)}</p>
                    <p className="mt-1 text-sm">
                        Trump: <strong>{SUITS[game.trump_suit].name}</strong>
                    </p>
                    <p className="text-sm">
                        Match to {game.match_target}: {game.match_score[seat]} – {game.match_score[other]}
                    </p>
                    {game.marriages.length > 0 && (
                        <p className="mt-1 text-xs">
                            {game.marriages
                                .map(
                                    (marriage) =>
                                        `${marriage.seat === seat ? 'You' : opponent}: ${SUITS[marriage.suit].name} ${marriage.points}`,
                                )
                                .join(' · ')}
                        </p>
                    )}
                    {game.last_trick && <LastTrick trick={game.last_trick} />}
                </Panel>
            </section>

            {error && (
                <p role="alert" className="rounded-lg bg-red-900/80 px-3 py-2 text-center">
                    {error}
                </p>
            )}

            <div
                data-testid="hand"
                className="flex min-h-32 flex-wrap items-end justify-center gap-1.5 pt-4 sm:min-h-48 sm:gap-2"
            >
                {game.hand.map((card) => (
                    <CardFace
                        key={cardName(card)}
                        card={card}
                        size="lg"
                        playable={isPlayable(card)}
                        highlighted={announcing !== null && isPlayable(card)}
                        onClick={() => (announcing ? move('announce', card) : move('play_card', card))}
                    />
                ))}
            </div>

            {leading && (
                <div className="flex flex-wrap justify-center gap-2 text-sm">
                    {game.can_announce.map((suit) => (
                        <ActionButton
                            key={suit}
                            active={announcing === suit}
                            disabled={busy}
                            onClick={() => setAnnouncing(announcing === suit ? null : suit)}
                        >
                            {announcing === suit
                                ? 'Cancel'
                                : `Announce ${SUITS[suit].name} ${suit === game.trump_suit ? 40 : 20}`}
                        </ActionButton>
                    ))}
                    {game.can_exchange && (
                        <ActionButton disabled={busy} onClick={() => move('exchange_trump_jack')}>
                            Swap the trump alsó
                        </ActionButton>
                    )}
                    {game.can_close && (
                        <ActionButton disabled={busy} onClick={() => move('close_talon')}>
                            Close the talon
                        </ActionButton>
                    )}
                    {game.can_declare_66 && (
                        <ActionButton disabled={busy} onClick={() => move('declare_66')}>
                            Claim 66 ({game.my_points})
                        </ActionButton>
                    )}
                </div>
            )}
            {announcing && (
                <p className="text-center text-sm text-amber-200">
                    Now lead the király or felső of {SUITS[announcing].name}.
                </p>
            )}

            <PlayerBar
                name={me}
                online
                active={myTurn}
                detail={`Points: ${game.my_points} · Tricks: ${game.my_tricks} · Match: ${game.match_score[seat]}`}
            />

            {game.phase.kind !== 'playing' && (
                <DealOver game={game} opponent={opponent} busy={busy} onNext={() => move('next_deal')} />
            )}
        </div>
    );
}

function PlayerBar({
    name,
    online,
    active,
    detail,
}: {
    name: string;
    online: boolean | null;
    active: boolean;
    detail: string;
}) {
    return (
        <section
            className={`flex flex-wrap items-center justify-between gap-2 rounded-xl px-4 py-2 ${active ? 'bg-black/45 ring-2 ring-amber-300/70' : 'bg-black/30'}`}
        >
            <div className="flex items-center gap-2">
                {online !== null && (
                    <span
                        className={`size-2.5 rounded-full ${online ? 'bg-lime-400' : 'bg-stone-400'}`}
                        title={online ? 'Online' : 'Offline'}
                    />
                )}
                <strong>{name}</strong>
                {online === false && <span className="text-sm text-stone-300">(offline, can come back)</span>}
            </div>
            <span className="text-sm text-stone-200">{detail}</span>
        </section>
    );
}

function Talon({ game, you, opponent }: { game: PlayerView; you: number; opponent: string }) {
    const stock = game.talon_count - (game.trump_card ? 1 : 0);

    return (
        <div className="flex flex-col items-center gap-1">
            <div className="relative h-28 w-28 sm:h-40 sm:w-40">
                {game.trump_card && (
                    <div className="absolute top-[13px] left-[40px] sm:top-[33px] sm:left-[68px]">
                        <CardFace card={game.trump_card} size="sm" sideways />
                    </div>
                )}
                {stock > 0 ? (
                    <div className={`absolute top-0 left-0 ${game.closed_by !== null ? '-rotate-[20deg]' : ''}`}>
                        <CardBack size="md" />
                    </div>
                ) : (
                    !game.trump_card && <img src={cardSlot} alt="" className="w-16 opacity-60 sm:w-24" />
                )}
            </div>
            <span className="text-xs text-stone-200">
                {game.closed_by !== null
                    ? `Closed by ${game.closed_by === you ? 'you' : opponent}`
                    : `Talon: ${game.talon_count}`}
            </span>
        </div>
    );
}

function TrickSlot({ played }: { played?: PlayedCard }) {
    return (
        <div className="relative w-16 sm:w-24">
            <img src={cardSlot} alt="" className="block w-full opacity-50" />
            {played && (
                <div className="absolute inset-0">
                    <CardFace card={played.card} size="md" />
                </div>
            )}
        </div>
    );
}

function LastTrick({ trick }: { trick: PlayedCard[] }) {
    return (
        <div className="mt-2">
            <p className="text-xs">Last trick</p>
            <div className="mt-1 flex justify-center gap-1">
                {trick.map((played) => (
                    <CardFace key={cardName(played.card)} card={played.card} size="sm" />
                ))}
            </div>
        </div>
    );
}

function ActionButton({
    children,
    active,
    disabled,
    onClick,
}: {
    children: React.ReactNode;
    active?: boolean;
    disabled?: boolean;
    onClick: () => void;
}) {
    return (
        <button
            type="button"
            disabled={disabled}
            onClick={onClick}
            className={`rounded-lg px-4 py-2 font-medium shadow disabled:opacity-50 ${active ? 'bg-amber-300 text-stone-900' : 'bg-amber-100 text-stone-900 hover:bg-amber-200'}`}
        >
            {children}
        </button>
    );
}

function DealOver({
    game,
    opponent,
    busy,
    onNext,
}: {
    game: PlayerView;
    opponent: string;
    busy: boolean;
    onNext: () => void;
}) {
    const phase = game.phase;
    if (phase.kind === 'playing') return null;
    const won = phase.winner === game.seat;
    const other = game.seat === 0 ? 1 : 0;
    const matchOver = phase.kind === 'match_over';
    const title = matchOver
        ? won
            ? 'You won the match!'
            : `${opponent} won the match`
        : won
          ? 'You won the deal'
          : `${opponent} won the deal`;

    return (
        <div className="fixed inset-0 z-10 flex items-center justify-center bg-black/50 p-4">
            <Panel className="w-full max-w-md">
                <p className="font-serif text-3xl">{title}</p>
                <p className="mt-2">
                    {won ? 'You' : opponent} {phase.reason}: {phase.game_points} game point
                    {phase.game_points === 1 ? '' : 's'}.
                </p>
                <p className="mt-1 text-sm">
                    Card points: you {phase.points[game.seat]}, {opponent} {phase.points[other]}
                </p>
                <p className="text-sm">
                    Match: you {game.match_score[game.seat]} – {game.match_score[other]} {opponent}
                </p>
                <button
                    type="button"
                    disabled={busy}
                    onClick={onNext}
                    className="mt-4 rounded-lg bg-emerald-800 px-6 py-2.5 font-medium text-white hover:bg-emerald-900 disabled:opacity-50"
                >
                    {matchOver ? 'Play a new match' : 'Next deal'}
                </button>
            </Panel>
        </div>
    );
}

function describeTurn(game: PlayerView, opponent: string) {
    if (game.phase.kind !== 'playing') return 'The deal is over.';
    if (game.turn !== game.seat) return `${opponent} is thinking…`;
    return game.trick.length === 0 ? 'Your lead' : 'Your turn to answer';
}
