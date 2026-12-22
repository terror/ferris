const url = process.env.FERRIS_URL!;

const socket = new WebSocket(`${url.replace('http', 'ws')}/api/run`);

socket.addEventListener('open', () => {
  socket.send(
    JSON.stringify({ code: 'fn main() {}', kind: 'run', task: 'run' })
  );
});

interface Outcome {
  code?: number;
  kind: string;
}

const outcome = await new Promise<Outcome>((resolve) => {
  setTimeout(() => {
    resolve({ kind: 'no-response' });
  }, 180_000);

  socket.addEventListener('close', () => {
    resolve({ kind: 'disconnected' });
  });

  socket.addEventListener('message', ({ data }) => {
    console.log(data);

    const message = JSON.parse(data);

    if (message.kind === 'finished') {
      resolve(message.outcome);
    }
  });
});

if (outcome.code !== 0) {
  console.error(`run failed: ${outcome.kind}`);
  process.exit(1);
}

process.exit(0);
