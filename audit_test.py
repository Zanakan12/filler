
import subprocess
import os
import sys

# Configuration
PROJECT_ROOT = os.path.dirname(os.path.abspath(__file__))
GAME_ENGINE = os.path.join(PROJECT_ROOT, "docker_image/linux_game_engine")
ROBOTS_DIR = os.path.join(PROJECT_ROOT, "docker_image/linux_robots")
MAPS_DIR = os.path.join(PROJECT_ROOT, "docker_image/maps")
PLAYER_SRC = os.path.join(PROJECT_ROOT, "solution")
PLAYER_BIN = os.path.join(PLAYER_SRC, "target/release/solution")

def build_player():
    print("Building player...")
    try:
        subprocess.run(["cargo", "build", "--release"], cwd=PLAYER_SRC, check=True)
        print("Build successful.")
    except (subprocess.CalledProcessError, FileNotFoundError):
        if os.path.exists(PLAYER_BIN):
            print("Warning: 'cargo' build failed or not found, but existing binary found. Using it.")
        else:
            print("Error: Build failed and no binary found at", PLAYER_BIN)
            sys.exit(1)

def run_match(runner, p1, p2, map_name):
    """
    Runs a single match and returns the winner ('p1' or 'p2' or None).
    """
    cmd = [
        runner,
        "-f", os.path.join(MAPS_DIR, map_name),
        "-p1", p1,
        "-p2", p2
    ]
    
    try:
        result = subprocess.run(cmd, capture_output=True, text=True)
        output = result.stdout
        
        if "Player1 won!" in output:
            return "p1"
        elif "Player2 won!" in output:
            return "p2"
        elif "Draw!" in output: # Assuming "Draw!" or similar for draws
            return "draw"

        # Fallback to score check just in case
        o_score = -1
        x_score = -1
        
        for line in output.splitlines():
            if "Player1" in line and ":" in line:
                try:
                    # Example: Player1 (path): 204
                    parts = line.split(":")
                    if len(parts) >= 2:
                        o_score = int(parts[-1].strip())
                except:
                    pass
            if "Player2" in line and ":" in line:
                try:
                    parts = line.split(":")
                    if len(parts) >= 2:
                        x_score = int(parts[-1].strip())
                except:
                    pass
        
        if o_score > -1 and x_score > -1:
            if o_score > x_score:
                return "p1"
            elif x_score > o_score:
                return "p2"
            else:
                return "draw"
            
    except Exception as e:
        print(f"Error running match: {e}")
        return None

def run_test_series(test_name, opponent_name, map_name, total_games=5, win_threshold=4):
    print(f"\nRunning {test_name}: Player vs {opponent_name} on {map_name}")
    opponent_path = os.path.join(ROBOTS_DIR, opponent_name)
    wins = 0
    
    for i in range(total_games):
        # Swap positions to be fair, though audit says "changing the position... so that student player can be p1 and p2"
        # We will alternate.
        # i starts at 0.
        # If i is even: Player is P1
        # If i is odd: Player is P2
        
        if i % 2 == 0:
            winner = run_match(GAME_ENGINE, PLAYER_BIN, opponent_path, map_name)
            if winner == "p1":
                wins += 1
                result = "WIN"
            else:
                result = "LOSS"
            print(f"  Game {i+1} (Player is P1): {result}")
        else:
            winner = run_match(GAME_ENGINE, opponent_path, PLAYER_BIN, map_name)
            if winner == "p2":
                wins += 1
                result = "WIN"
            else:
                result = "LOSS"
            print(f"  Game {i+1} (Player is P2): {result}")
            
    print(f"  Result: {wins}/{total_games} wins.")
    if wins >= win_threshold:
        print(f"  [PASS] {test_name}")
        return True
    else:
        print(f"  [FAIL] {test_name} (Required: {win_threshold})")
        return False

def main():
    if not os.path.exists(GAME_ENGINE):
        print(f"Error: Game engine not found at {GAME_ENGINE}")
        sys.exit(1)

    build_player()
    
    # 1. Functional - One match vs wall_e
    print("\n--- Functional Check ---")
    winner = run_match(GAME_ENGINE, PLAYER_BIN, os.path.join(ROBOTS_DIR, "wall_e"), "map00")
    if winner is not None:
         print(f"  [PASS] Basic execution test (Game completed)")
    else:
         print(f"  [FAIL] Basic execution test (Game crashed or no output)")
         sys.exit(1)

    all_passed = True

    # 2. wall_e on map00
    if not run_test_series("Test vs wall_e", "wall_e", "map00"):
        all_passed = False

    # 3. h2_d2 on map01
    if not run_test_series("Test vs h2_d2", "h2_d2", "map01"):
        all_passed = False

    # 4. bender on map02
    if not run_test_series("Test vs bender", "bender", "map02"):
        all_passed = False

    # Bonus: terminator on map02
    print("\n--- Bonus Check ---")
    if not run_test_series("Test vs terminator", "terminator", "map02"):
        print("  [WARN] Bonus test failed.")
    else:
        print("  [PASS] Bonus test passed!")

    print("\n---------------------------------------------------")
    if all_passed:
        print("AUDIT RESULT: PASS ✅")
        sys.exit(0)
    else:
        print("AUDIT RESULT: FAIL ❌")
        sys.exit(1)

if __name__ == "__main__":
    main()
