import { Head, Link, router, useForm, usePoll } from '@inertiajs/react';
import { useConnectionStatus, usePresenceChannel } from '@laravel/echo-react';
import { type FormEvent, useEffect, useRef, useState } from 'react';

import { isRealtime } from '../snapszer/realtime';
import { Panel, Shell } from '../snapszer/shell';
import { Table } from '../snapszer/table';
import type { PlayerView, RoomView, Seat } from '../snapszer/types';

interface Props {
    nickname: string | null;
    room: RoomView;
    game: PlayerView | null;
}

export default function Room({ nickname, room, game }: Props) {
    if (room.you === null) {
        return <Visitor nickname={nickname} room={room} />;
    }

    return <SeatedRoom room={room} you={room.you} game={game} />;
}

function Visitor({ nickname, room }: { nickname: string | null; room: RoomView }) {
    const form = useForm({ nickname: nickname ?? '' });
    const host = room.players.find((player) => player !== null);

    function join(event: FormEvent) {
        event.preventDefault();
        form.post(`/rooms/${room.code}/players`);
    }

    return (
        <Shell>
            <Head title={`Room ${room.code}`} />
            <h1 className="font-serif text-4xl text-amber-100">Room {room.code}</h1>

            {room.status === 'waiting' ? (
                <form onSubmit={join} className="mt-6 space-y-4 rounded-2xl bg-stone-50 p-6 text-stone-900 shadow-xl">
                    <p className="text-stone-700">
                        {host ? (
                            <>
                                <strong>{host.nickname}</strong> is waiting for an opponent.
                            </>
                        ) : (
                            'This room is waiting for players.'
                        )}
                    </p>
                    <label className="block">
                        <span className="text-sm font-medium text-stone-700">Your nickname</span>
                        <input
                            value={form.data.nickname}
                            onChange={(event) => form.setData('nickname', event.target.value)}
                            maxLength={20}
                            autoFocus
                            required
                            className="mt-1 block w-full rounded-lg border border-stone-300 px-3 py-2 text-lg"
                        />
                        {form.errors.nickname && <span className="text-sm text-red-600">{form.errors.nickname}</span>}
                        {'code' in form.errors && (
                            <span className="text-sm text-red-600">{(form.errors as Record<string, string>).code}</span>
                        )}
                    </label>
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="w-full rounded-lg bg-emerald-700 px-4 py-3 text-lg font-medium text-white hover:bg-emerald-800 disabled:opacity-50"
                    >
                        Take a seat
                    </button>
                </form>
            ) : (
                <p className="mt-6 text-stone-200">This room already has two players.</p>
            )}

            <Link href="/" className="mt-6 inline-block text-amber-100 underline">
                Back to the lobby
            </Link>
        </Shell>
    );
}

interface SeatedProps {
    room: RoomView;
    you: Seat;
    game: PlayerView | null;
}

function SeatedRoom(props: SeatedProps) {
    if (props.room.players.some((player) => player?.is_computer)) {
        return <ComputerRoom {...props} />;
    }

    return isRealtime() ? <LiveRoom {...props} /> : <PolledRoom {...props} />;
}

function LiveRoom(props: SeatedProps) {
    const opponentOnline = useOpponentOnline(props.room.code, props.you);
    const connection = useResyncOnReconnect();

    return <Seated {...props} opponentOnline={opponentOnline} connection={connection} />;
}

// The computer can move before the websocket has connected, so ask for its moves while it is on turn...
function ComputerRoom(props: SeatedProps) {
    const { start, stop } = usePoll(1000, { only: ['room', 'game'] }, { autoStart: false });
    const waiting = props.game !== null && props.game.turn !== null && props.game.turn !== props.you;

    useEffect(() => {
        if (!waiting) return;
        start();

        return stop;
    }, [waiting, start, stop]);

    return <Seated {...props} opponentOnline={null} connection="connected" />;
}

// Without a websocket server, keep both tables in step by asking for our view every two seconds...
function PolledRoom(props: SeatedProps) {
    usePoll(2000, { only: ['room', 'game'] });

    return <Seated {...props} opponentOnline={null} connection="connected" />;
}

function Seated({
    room,
    you,
    game,
    opponentOnline,
    connection,
}: SeatedProps & { opponentOnline: boolean | null; connection: string }) {
    const opponent = room.players[you === 0 ? 1 : 0];

    function leave() {
        const question = opponent?.is_computer
            ? 'Leave the table? This ends the match.'
            : room.status === 'playing'
              ? 'Leave the table? This ends the match for both of you.'
              : 'Leave this room?';
        if (window.confirm(question)) {
            router.delete(`/rooms/${room.code}/players`);
        }
    }

    return (
        <Shell wide>
            <Head title={`Snapszer · ${room.code}`} />

            <header className="mb-4 flex flex-wrap items-center justify-between gap-2">
                <Link href="/" className="font-serif text-2xl text-amber-100">
                    Snapszer
                </Link>
                <div className="flex items-center gap-3 text-sm">
                    <span className="rounded bg-black/30 px-2 py-1 font-mono tracking-widest">{room.code}</span>
                    <button type="button" onClick={leave} className="text-stone-200 underline hover:text-red-300">
                        Leave
                    </button>
                </div>
            </header>

            {connection !== 'connected' && (
                <p role="status" className="mb-4 rounded-lg bg-amber-100 px-4 py-2 text-amber-900">
                    {connection === 'connecting' || connection === 'reconnecting'
                        ? 'Reconnecting to the live game…'
                        : 'Lost the live connection. Moves still work; reload the page to resync.'}
                </p>
            )}

            {room.status === 'waiting' && <WaitingRoom code={room.code} />}

            {room.status === 'abandoned' && (
                <Panel className="mx-auto max-w-md">
                    <p className="text-lg">Your opponent left the table, so the match is over.</p>
                    <Link
                        href="/"
                        className="mt-4 inline-block rounded-lg bg-emerald-700 px-4 py-2 font-medium text-white"
                    >
                        Back to the lobby
                    </Link>
                </Panel>
            )}

            {room.status === 'playing' && game && (
                <Table
                    code={room.code}
                    game={game}
                    me={room.players[you]?.nickname ?? 'You'}
                    opponent={opponent?.nickname ?? 'Opponent'}
                    opponentOnline={opponentOnline}
                />
            )}
        </Shell>
    );
}

function WaitingRoom({ code }: { code: string }) {
    const [copied, setCopied] = useState(false);
    const link = typeof window === 'undefined' ? `/rooms/${code}` : `${window.location.origin}/rooms/${code}`;

    async function copy() {
        await navigator.clipboard.writeText(link);
        setCopied(true);
    }

    return (
        <Panel className="mx-auto max-w-lg">
            <p>Waiting for your opponent. Send them this code or link:</p>
            <p className="my-4 font-mono text-5xl tracking-[0.3em] text-emerald-900">{code}</p>
            <div className="mx-auto flex max-w-md gap-2">
                <input
                    readOnly
                    value={link}
                    aria-label="Invite link"
                    className="min-w-0 flex-1 rounded-lg border border-stone-400 bg-white/80 px-3 py-2 text-sm"
                />
                <button type="button" onClick={copy} className="rounded-lg bg-emerald-700 px-4 py-2 text-white">
                    {copied ? 'Copied' : 'Copy link'}
                </button>
            </div>
        </Panel>
    );
}

/** Tracks the opponent on the room's presence channel. */
function useOpponentOnline(code: string, you: Seat) {
    const [seats, setSeats] = useState<Seat[]>([]);
    const { channel } = usePresenceChannel(`tables.${code}`);

    useEffect(() => {
        type Member = { seat: Seat };
        channel()
            ?.here((members: Member[]) => setSeats(members.map((member) => member.seat)))
            .joining((member: Member) => setSeats((current) => [...current, member.seat]))
            .leaving((member: Member) => setSeats((current) => current.filter((seat) => seat !== member.seat)));
    }, [channel]);

    return seats.includes(you === 0 ? 1 : 0);
}

/** Events sent while the socket was down are lost, so reload our view once it is back. */
function useResyncOnReconnect() {
    const status = useConnectionStatus();
    const lostConnection = useRef(false);

    useEffect(() => {
        if (status === 'connected' && lostConnection.current) {
            lostConnection.current = false;
            router.reload({ only: ['room', 'game'] });
        } else if (status === 'reconnecting' || status === 'disconnected' || status === 'failed') {
            lostConnection.current = true;
        }
    }, [status]);

    return status;
}
