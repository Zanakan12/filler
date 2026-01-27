"use client";

import { useEffect, useRef, useState } from "react";

interface Piece {
  width: number;
  height: number;
  cells: string[];
}

interface GameState {
  width: number;
  height: number;
  p1_score: number;
  p2_score: number;
  grid: string[];
  piece?: Piece;
}

export default function Home() {
  const [gameState, setGameState] = useState<GameState | null>(null);
  const [history, setHistory] = useState<GameState[]>([]);
  const [isReplaying, setIsReplaying] = useState(false);
  const [gameId, setGameId] = useState(0); // Used to force reconnection
  const [loading, setLoading] = useState(false);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const pieceCanvasRef = useRef<HTMLCanvasElement>(null);

  // Ref for event queue to smooth out live playback
  const eventQueue = useRef<GameState[]>([]);
  const historyRef = useRef<GameState[]>([]);
  const isReplayingRef = useRef(false);
  const replayTimeoutRef = useRef<NodeJS.Timeout | null>(null);

  // Sync ref
  useEffect(() => { isReplayingRef.current = isReplaying; }, [isReplaying]);

  // Live Playback Loop
  useEffect(() => {
    const interval = setInterval(() => {
      if (isReplayingRef.current) return;

      // Process one event per tick from queue
      const nextState = eventQueue.current.shift();
      if (nextState) {
        setGameState(nextState);
        renderGrid(nextState);
        if (nextState.piece) renderPiece(nextState.piece);

        // Update history
        setHistory(prev => [...prev, nextState]);
        historyRef.current.push(nextState);
      }
    }, 50); // 50ms = 20fps playback speed for live events

    return () => clearInterval(interval);
  }, []);

  // Event Source
  useEffect(() => {
    // Small delay to ensure backend is ready if we just restarted it
    const timer = setTimeout(() => {
      const evtSource = new EventSource("http://localhost:8080/events");
      evtSource.onmessage = (event) => {
        try {
          const data = JSON.parse(event.data);
          // Push to queue for smooth playback
          eventQueue.current.push(data);
        } catch (e) { }
      };

      evtSource.onerror = () => {
        // Optional: handle connection errors
        evtSource.close();
      };

      return () => evtSource.close();
    }, 1000);

    return () => clearTimeout(timer);
  }, [gameId]); // Re-connect when gameId changes

  const startNewGame = async (map: string) => {
    setLoading(true);
    try {
      await fetch('/api/game', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ map })
      });

      // Reset local state
      setGameState(null);
      setHistory([]);
      eventQueue.current = [];
      historyRef.current = [];
      setIsReplaying(false);
      if (replayTimeoutRef.current) clearTimeout(replayTimeoutRef.current);

      // Trigger reconnection
      setGameId(prev => prev + 1);
    } catch (e) {
      console.error("Failed to start game", e);
    } finally {
      setLoading(false);
    }
  };

  const startReplay = () => {
    if (history.length === 0) return;
    setIsReplaying(true);
    let index = 0;

    const playNext = () => {
      if (!isReplayingRef.current) return;

      if (index >= history.length) {
        setIsReplaying(false);
        return;
      }

      const state = history[index];
      setGameState(state);
      renderGrid(state);
      if (state.piece) renderPiece(state.piece);

      index++;
      replayTimeoutRef.current = setTimeout(playNext, 100); // 100ms per step in replay
    };

    playNext();
  };

  const renderGrid = (state: GameState) => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const cellSize = 20;
    const padding = 2;
    const w = state.width * cellSize;
    const h = state.height * cellSize;

    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }

    ctx.fillStyle = "#2d2d2d";
    ctx.fillRect(0, 0, w, h);

    for (let y = 0; y < state.height; y++) {
      const row = state.grid[y];
      for (let x = 0; x < state.width; x++) {
        const cell = row ? row[x] : '.';
        let color = "#ffffff";
        let symbol = "";

        if (cell === '@' || cell === 'a') {
          color = "#1E88E5";
          symbol = "@";
        } else if (cell === '$' || cell === 's') {
          color = "#E53935";
          symbol = "$";
        } else {
          color = "#ffffff";
        }

        const cx = x * cellSize + cellSize / 2;
        const cy = y * cellSize + cellSize / 2;
        const radius = (cellSize / 2) - padding;

        ctx.beginPath();
        ctx.arc(cx, cy, radius, 0, 2 * Math.PI, false);
        ctx.fillStyle = color;
        ctx.fill();

        if (symbol) {
          ctx.fillStyle = "#fff";
          ctx.font = `${radius}px Arial`;
          ctx.textAlign = "center";
          ctx.textBaseline = "middle";
          ctx.fillText(symbol, cx, cy);
        }
      }
    }
  };

  const renderPiece = (piece: Piece) => {
    const canvas = pieceCanvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const cellSize = 20;
    const padding = 2;
    const w = piece.width * cellSize;
    const h = piece.height * cellSize;

    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }

    ctx.clearRect(0, 0, w, h);

    for (let y = 0; y < piece.height; y++) {
      const row = piece.cells[y];
      for (let x = 0; x < piece.width; x++) {
        let char = row ? row[x] : '.';
        if (char !== '.') {
          ctx.fillStyle = "#666";
          const cx = x * cellSize + cellSize / 2;
          const cy = y * cellSize + cellSize / 2;
          const radius = (cellSize / 2) - padding;
          ctx.beginPath();
          ctx.arc(cx, cy, radius, 0, 2 * Math.PI, false);
          ctx.fill();
        }
      }
    }
  };

  return (
    <main className="flex min-h-screen flex-col items-center p-8 bg-[#1a1a1a] text-white font-sans max-w">
      <h1 className="text-3xl font-bold mb-8">Filler Visualizer</h1>

      <div className="flex flex-col lg:flex-row gap-8 w-full max-w-6xl justify-center">

        <div className="bg-white rounded-xl p-6 shadow-xl w-fit h-fit">
          <h2 className="text-black font-semibold mb-4 text-center">Anfield</h2>
          <canvas ref={canvasRef} className="rounded" />
          {!gameState && <div className="text-black text-center mt-4">Waiting for game data...</div>}
        </div>

        <div className="flex flex-col gap-6 w-80">

          <div className="bg-white rounded-xl p-4 shadow-lg text-black">
            <h3 className="font-bold mb-2">New Game</h3>
            <div className="grid grid-cols-3 gap-2">
              <button disabled={loading} onClick={() => startNewGame('map00')} className="bg-blue-600 hover:bg-blue-700 text-white rounded py-1 px-2 text-sm disabled:opacity-50">Map 00</button>
              <button disabled={loading} onClick={() => startNewGame('map01')} className="bg-blue-600 hover:bg-blue-700 text-white rounded py-1 px-2 text-sm disabled:opacity-50">Map 01</button>
              <button disabled={loading} onClick={() => startNewGame('map02')} className="bg-blue-600 hover:bg-blue-700 text-white rounded py-1 px-2 text-sm disabled:opacity-50">Map 02</button>
            </div>
            {loading && <div className="text-xs text-center mt-2 text-gray-500">Starting container...</div>}
          </div>

          <div className="bg-white rounded-xl overflow-hidden shadow-lg">
            <div className="bg-[#1E88E5] p-3 flex justify-between items-center">
              <span className="font-bold text-white">Player 1 (@)</span>
              <span className="bg-white text-[#1E88E5] font-bold px-2 rounded">{gameState?.p1_score ?? 0}</span>
            </div>
            <div className="p-4 bg-gray-100 flex flex-col gap-2">
              <div className="text-black text-sm">Piece Preview:</div>
              <canvas ref={pieceCanvasRef} className="self-center" />
            </div>
          </div>

          <div className="bg-white rounded-xl overflow-hidden shadow-lg">
            <div className="bg-[#E53935] p-3 flex justify-between items-center">
              <span className="font-bold text-white">Player 2 ($)</span>
              <span className="bg-white text-[#E53935] font-bold px-2 rounded">{gameState?.p2_score ?? 0}</span>
            </div>
          </div>

          <button
            onClick={startReplay}
            disabled={isReplaying || history.length === 0}
            className="bg-zinc-700 hover:bg-zinc-600 text-white font-bold py-3 px-4 rounded-xl transition disabled:opacity-50 disabled:cursor-not-allowed"
          >
            {isReplaying ? "Replaying..." : "Restart Animation"}
          </button>

        </div>
      </div>
    </main>
  );
}
