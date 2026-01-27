# Filler Web Visualizer

A modern, real-time visualizer for the Filler game, built with Next.js and Rust.

## Features
- **Real-time Visualization**: Watch the game unfold move by move.
- **Game Control**: Start new games with different maps directly from the UI.
- **Replay System**: Replay past games at adjustable speeds.
- **Player Stats**: Live score tracking and piece preview.

## Prerequisites
- **Docker**: Must be installed and running.
- **Node.js**: Version 18+ recommended.

## Installation

1. Navigate to the visualizer directory:
   ```bash
   cd web_visualizer
   ```

2. Install dependencies:
   ```bash
   npm install
   ```

## Usage

### 1. Build the Docker Image
Ensure you have built the game Docker image from the project root:
```bash
cd ..
cd docker_image
docker build -t filler .
```

### 2. Start the Development Server
From the `web_visualizer` directory:
```bash
npm run dev
```
Open [http://localhost:3000](http://localhost:3000) in your browser.

### 3. Run a Game
You can start a game in two ways:

**Option A: via UI (Recommended)**
- Click on "Map 00", "Map 01", or "Map 02" in the "New Game" panel.
- This automatically manages the Docker container for you.

**Option B: Manual Docker Run**
Run the following command from the project root:
```bash
docker run -v $(pwd)/solution:/filler/solution -p 8080:8080 --rm --name filler_backend filler bash -c "./linux_game_engine -f maps/map00 -p1 solution/target/release/solution -p2 linux_robots/bender | ./visualizer/target/release/visualizer"
```

## API Documentation

The visualizer provides an API to control the game execution.

### POST `/api/game`
Starts a new game container with the specified map.

**Request Body:**
```json
{
  "map": "map00" // Options: "map00", "map01", "map02"
}
```

**Response:**
```json
{
  "success": true,
  "map": "map00"
}
```
