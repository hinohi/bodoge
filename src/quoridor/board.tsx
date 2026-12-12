import type { Action, View, Wall } from './worker';

const SIDE = 9;
const CELLS = Array.from({ length: SIDE * SIDE }, (_, cell) => cell);
export type Mode = Action['kind'];

function wallPosition(wall: Wall) {
  return { left: `${((wall.col + 1) / SIDE) * 100}%`, top: `${((wall.row + 1) / SIDE) * 100}%` };
}

export function Board({
  view,
  actions,
  onAction,
}: {
  view: View;
  actions: Action[];
  onAction: (action: Action) => void;
}) {
  const moves = new Set(actions.flatMap((action) => (action.kind === 'move' ? [action.cell] : [])));
  return (
    <section className="quoridor-board" aria-label="Quoridor board">
      {CELLS.map((cell) => {
        const row = Math.floor(cell / SIDE);
        const col = cell % SIDE;
        const pawn = view.state.pawns.indexOf(cell);
        const goal = row === 0 ? 0 : row === SIDE - 1 ? 1 : undefined;
        return (
          <button
            type="button"
            key={cell}
            className="quoridor-cell"
            data-goal={goal}
            aria-label={`Row ${row + 1}, column ${col + 1}${pawn >= 0 ? `: Player ${pawn + 1} pawn` : ''}`}
            disabled={!moves.has(cell)}
            onClick={() => onAction({ kind: 'move', cell })}
          >
            {pawn >= 0 && (
              <span className="quoridor-pawn" data-player={pawn} aria-hidden="true">
                {pawn + 1}
              </span>
            )}
          </button>
        );
      })}
      {view.state.walls.map((wall) => (
        <span
          key={`${wall.row}:${wall.col}:${wall.kind}`}
          role="img"
          aria-label={`Placed ${wall.kind} wall at row ${wall.row + 1}, column ${wall.col + 1}`}
          className="quoridor-wall"
          data-kind={wall.kind}
          style={wallPosition(wall)}
        />
      ))}
      {actions.map((action) =>
        action.kind === 'move' ? null : (
          <button
            type="button"
            className="quoridor-anchor"
            data-kind={action.kind}
            key={`${action.row}:${action.col}:${action.kind}`}
            style={wallPosition(action)}
            aria-label={`Place ${action.kind} wall at row ${action.row + 1}, column ${action.col + 1}`}
            onClick={() => onAction(action)}
          />
        ),
      )}
    </section>
  );
}
