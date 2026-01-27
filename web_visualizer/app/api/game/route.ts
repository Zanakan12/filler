
import { NextResponse } from 'next/server';
import { exec } from 'child_process';
import util from 'util';

const execPromise = util.promisify(exec);

export async function POST(request: Request) {
  try {
    const body = await request.json();
    const { map } = body;

    if (!['map00', 'map01', 'map02'].includes(map)) {
      return NextResponse.json({ error: 'Invalid map selection' }, { status: 400 });
    }

    // 1. Kill existing container (ignore error if not found)
    try {
      await execPromise('docker rm -f filler_backend');
    } catch (e) {
      // Ignore
    }

    // 2. Start new game container
    // Note: We use the absolute path for solution, assuming the project root is two levels up from web_visualizer 
    // BUT, since we are running this from the Next.js process, CWD is project/web_visualizer.
    // So the project root is '..'.
    // We need the absolute path for the volume mount.
    const projectRoot = process.cwd() + '/..'; 
    
    // Command reconstruction
    const command = `docker run -d --rm --name filler_backend -v "${projectRoot}/solution":/filler/solution -p 8080:8080 --entrypoint /bin/bash filler -c "./linux_game_engine -f maps/${map} -p1 solution/target/release/solution -p2 linux_robots/bender | ./visualizer/target/release/visualizer"`;

    console.log("Executing:", command);
    await execPromise(command);

    return NextResponse.json({ success: true, map });
  } catch (error) {
    console.error(error);
    return NextResponse.json({ error: 'Failed to start game' }, { status: 500 });
  }
}
