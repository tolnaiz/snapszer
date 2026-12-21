// Mirrors the JSON from src/game/lobby.rs and src/game/engine/mod.rs.

export type Seat = 0 | 1;
export type Suit = 'hearts' | 'bells' | 'leaves' | 'acorns';
export type Rank = 'jack' | 'queen' | 'king' | 'ten' | 'ace';

export interface Card {
    suit: Suit;
    rank: Rank;
}

export interface PlayedCard {
    seat: Seat;
    card: Card;
}

export interface Marriage {
    seat: Seat;
    suit: Suit;
    points: number;
}

export interface DealResult {
    winner: Seat;
    game_points: number;
    points: [number, number];
    reason: string;
}

export type Phase = { kind: 'playing' } | ({ kind: 'deal_over' } & DealResult) | ({ kind: 'match_over' } & DealResult);

export interface PlayerView {
    seat: Seat;
    hand: Card[];
    opponent_hand_count: number;
    trump_suit: Suit;
    trump_card: Card | null;
    talon_count: number;
    closed_by: Seat | null;
    trick: PlayedCard[];
    last_trick: PlayedCard[] | null;
    turn: Seat | null;
    dealer: Seat;
    my_points: number;
    my_tricks: number;
    opponent_tricks: number;
    marriages: Marriage[];
    match_score: [number, number];
    match_target: number;
    phase: Phase;
    legal_cards: Card[];
    can_close: boolean;
    can_exchange: boolean;
    can_announce: Suit[];
    can_declare_66: boolean;
}

export type RoomStatus = 'waiting' | 'playing' | 'abandoned';

export interface PlayerInfo {
    nickname: string;
    is_computer: boolean;
}

export interface RoomView {
    code: string;
    status: RoomStatus;
    you: Seat | null;
    players: [PlayerInfo | null, PlayerInfo | null];
}

export type MoveKind = 'play_card' | 'announce' | 'close_talon' | 'exchange_trump_jack' | 'declare_66' | 'next_deal';

export const sameCard = (a: Card, b: Card) => a.suit === b.suit && a.rank === b.rank;
