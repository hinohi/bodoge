import { expose } from 'comlink';

export type Player = 0 | 1;
export type WallKind = 'horizontal' | 'vertical';
export type Wall = { kind: WallKind; row: number; col: number };
export type Action = { kind: 'move'; cell: number } | Wall;
type State = {
  pawns: [number, number];
  walls: Wall[];
  remaining: [number, number];
  turn: Player;
};
export type View = {
  state: State;
  winner: Player | null;
  actions: Action[];
};

const loadEngine = () => import('crate-quoridor');

const api = {
  async initialState(): Promise<View> {
    return (await loadEngine()).initial_state();
  },
  async play(state: State, action: Action): Promise<View> {
    return (await loadEngine()).play_action(state, action);
  },
  async playCpu(state: State): Promise<View> {
    const wasm = await loadEngine();
    return wasm.play_action(state, wasm.cpu_action(state));
  },
};

export type QuoridorWorker = typeof api;
expose(api);
