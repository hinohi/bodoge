import { type Remote, wrap } from 'comlink';
import { useEffect, useState } from 'react';
import { Board, type Mode } from './board';
import type { Action, Player, QuoridorWorker, View } from './worker';
import './style.css';

type Controller = 'human' | 'cpu';
const PLAYERS = [0, 1] as const;
const MODES = [
  { kind: 'move', label: 'Move pawn' },
  { kind: 'horizontal', label: 'Horizontal wall' },
  { kind: 'vertical', label: 'Vertical wall' },
] as const;

function Round({
  seats,
  onSeatChange,
}: {
  seats: [Controller, Controller];
  onSeatChange: (player: Player, seat: Controller) => void;
}) {
  const [ready, setReady] = useState<{ engine: Remote<QuoridorWorker>; view: View } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [mode, setMode] = useState<Mode>('move');
  const [queued, setQueued] = useState<Action | null>(null);
  const view = ready?.view;
  const cpuTurn = view?.winner === null && seats[view.state.turn] === 'cpu';
  const humanTurn = view?.winner === null && !cpuTurn && !queued && !error;
  const actions = humanTurn ? view.actions.filter((action) => action.kind === mode) : [];

  useEffect(() => {
    let worker: Worker | undefined;
    let active = true;
    const onError = () => {
      if (active) setError('Could not load the game. Try starting a new game.');
    };
    try {
      worker = new Worker(new URL('./worker.ts', import.meta.url), { name: 'quoridor', type: 'module' });
      worker.addEventListener('error', onError);
      const engine = wrap<QuoridorWorker>(worker);
      engine.initialState().then((view) => {
        if (active) setReady({ engine, view });
      }, onError);
    } catch {
      onError();
    }
    return () => {
      active = false;
      worker?.terminate();
    };
  }, []);

  useEffect(() => {
    if (!ready || error || (!queued && !cpuTurn)) return;
    let active = true;
    const { engine, view } = ready;
    async function play() {
      try {
        const next = queued ? await engine.play(view.state, queued) : await engine.playCpu(view.state);
        if (!active) return;
        setReady({ engine, view: next });
        setMode('move');
        setQueued(null);
      } catch {
        if (active) setError('Could not complete the turn. Try starting a new game.');
      }
    }
    const timer = window.setTimeout(play, queued ? 0 : 180);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [ready, error, queued, cpuTurn]);

  let status = 'Loading game…';
  if (view && view.winner !== null) status = `Player ${view.winner + 1} wins!`;
  else if (view) {
    const player = `Player ${view.state.turn + 1}`;
    status = cpuTurn ? `${player} (CPU) is thinking…` : `${player}’s turn`;
  }

  return (
    <>
      <div className="quoridor-players">
        {PLAYERS.map((player) => (
          <section className="quoridor-player" data-player={player} key={player} aria-label={`Player ${player + 1}`}>
            <label className="quoridor-player-label">
              <span>Player {player + 1}</span>
              <span className="select is-small">
                <select
                  aria-label={`Player ${player + 1} controller`}
                  value={seats[player]}
                  disabled={queued !== null && !error}
                  onChange={(event) => onSeatChange(player, event.target.value === 'cpu' ? 'cpu' : 'human')}
                >
                  <option value="human">Human</option>
                  <option value="cpu">CPU</option>
                </select>
              </span>
            </label>
            <p className="quoridor-player-detail">
              {view ? `${view.state.remaining[player]} walls left` : '—'} ·{' '}
              {player === 0 ? '↑ Top edge' : '↓ Bottom edge'}
            </p>
          </section>
        ))}
      </div>
      {error ? (
        <p className="quoridor-status" role="alert">
          {error}
        </p>
      ) : (
        <p className="quoridor-status" role="status">
          {status}
        </p>
      )}
      <fieldset className="quoridor-modes" aria-label="Turn action">
        {MODES.map(({ kind, label }) => (
          <button
            type="button"
            className={`button is-small${mode === kind ? ' is-link' : ''}`}
            key={kind}
            aria-pressed={mode === kind}
            disabled={!humanTurn || !view.actions.some((action) => action.kind === kind)}
            onClick={() => setMode(kind)}
          >
            {label}
          </button>
        ))}
      </fieldset>
      {view && <Board view={view} actions={actions} onAction={setQueued} />}
    </>
  );
}

export default function Quoridor() {
  const [game, setGame] = useState(0);
  const [seats, setSeats] = useState<[Controller, Controller]>(['human', 'cpu']);

  function changeSeat(player: Player, seat: Controller) {
    setSeats(([first, second]) => (player === 0 ? [seat, second] : [first, seat]));
  }

  return (
    <section className="quoridor-page">
      <header className="quoridor-header">
        <div>
          <h1 className="title is-2 mb-2">Quoridor</h1>
          <p>Race to the opposite edge.</p>
        </div>
        <button type="button" className="button" onClick={() => setGame((current) => current + 1)}>
          New game
        </button>
      </header>
      <Round key={game} seats={seats} onSeatChange={changeSeat} />
      <details className="quoridor-rules">
        <summary>How to play</summary>
        <p>
          On your turn, move your pawn to a highlighted square or choose a wall orientation and select a highlighted
          intersection.
        </p>
        <p>
          Jump over the other pawn when it is adjacent. If the straight jump is blocked by a wall or the edge, you can
          move to either open square beside that pawn.
        </p>
        <p>
          Walls span two squares. They may not cross or overlap, and both players must always have a route to their goal
          edge.
        </p>
      </details>
    </section>
  );
}
