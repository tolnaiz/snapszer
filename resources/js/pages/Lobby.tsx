import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { CardFace } from '../snapszer/cards';
import { Shell } from '../snapszer/shell';

interface Props {
    nickname: string | null;
    currentRoom: string | null;
}

export default function Lobby({ nickname, currentRoom }: Props) {
    const form = useForm({ nickname: nickname ?? '', code: '' });

    function create(event: FormEvent) {
        event.preventDefault();
        form.post('/rooms');
    }

    function playComputer() {
        form.post('/rooms/computer');
    }

    function join() {
        const code = form.data.code.trim().toUpperCase();
        if (code) {
            form.post(`/rooms/${encodeURIComponent(code)}/players`);
        } else {
            form.setError('code', 'Enter the room code your friend sent you.');
        }
    }

    return (
        <Shell>
            <Head title="Snapszer" />

            <div className="mb-6 flex justify-center pt-4">
                <div className="-rotate-12">
                    <CardFace card={{ suit: 'hearts', rank: 'ace' }} size="md" />
                </div>
                <div className="-mx-4 -translate-y-2">
                    <CardFace card={{ suit: 'leaves', rank: 'king' }} size="md" />
                </div>
                <div className="rotate-12">
                    <CardFace card={{ suit: 'acorns', rank: 'queen' }} size="md" />
                </div>
            </div>
            <h1 className="text-center font-serif text-5xl text-amber-100 drop-shadow">Snapszer</h1>
            <p className="mt-2 text-center text-stone-200">
                A two-player Hungarian card game. No account needed, just a nickname.
            </p>

            {currentRoom && (
                <Link
                    href={`/rooms/${currentRoom}`}
                    className="mt-6 block rounded-lg bg-amber-100 px-4 py-3 text-amber-900 hover:bg-amber-200"
                >
                    You are still seated in room <strong>{currentRoom}</strong>. Back to your table →
                </Link>
            )}

            <form onSubmit={create} className="mt-6 space-y-6 rounded-2xl bg-stone-50 p-6 text-stone-900 shadow-xl">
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
                </label>

                <button
                    type="submit"
                    disabled={form.processing}
                    className="w-full rounded-lg bg-emerald-700 px-4 py-3 text-lg font-medium text-white hover:bg-emerald-800 disabled:opacity-50"
                >
                    Create a room
                </button>

                <button
                    type="button"
                    onClick={playComputer}
                    disabled={form.processing}
                    className="-mt-3 w-full rounded-lg border border-emerald-700 px-4 py-3 text-lg font-medium text-emerald-800 hover:bg-emerald-50 disabled:opacity-50"
                >
                    Play against the computer
                </button>

                <div className="flex items-center gap-3 text-sm text-stone-500">
                    <span className="h-px flex-1 bg-stone-300" /> or join a friend{' '}
                    <span className="h-px flex-1 bg-stone-300" />
                </div>

                <div>
                    <div className="flex gap-2">
                        <input
                            value={form.data.code}
                            onChange={(event) => form.setData('code', event.target.value.toUpperCase())}
                            placeholder="ROOM CODE"
                            maxLength={8}
                            aria-label="Room code"
                            className="block w-full rounded-lg border border-stone-300 px-3 py-2 text-lg tracking-[0.3em] uppercase"
                        />
                        <button
                            type="button"
                            onClick={join}
                            disabled={form.processing}
                            className="rounded-lg border border-emerald-700 px-5 font-medium text-emerald-800 hover:bg-emerald-50 disabled:opacity-50"
                        >
                            Join
                        </button>
                    </div>
                    {form.errors.code && <span className="text-sm text-red-600">{form.errors.code}</span>}
                </div>
            </form>
        </Shell>
    );
}
