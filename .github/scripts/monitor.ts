const url = process.env.FERRIS_URL!;

const socket = new WebSocket(`${url.replace('http', 'ws')}/api/run`);

socket.addEventListener('open', () => {
  socket.send(
    JSON.stringify({ code: 'fn main() {}', kind: 'run', task: 'run' })
  );
});

const outcome = await new Promise<string>((resolve) => {
  setTimeout(() => {
    resolve('no response');
  }, 180_000);

  socket.addEventListener('close', () => {
    resolve('disconnected');
  });

  socket.addEventListener('message', ({ data }) => {
    console.log(data);

    if ('execution' in JSON.parse(data)) {
      resolve(data);
    }
  });
});

const { code, kind } = outcome.startsWith('{')
  ? JSON.parse(outcome)
  : { code: undefined, kind: outcome };

if (code !== 0) {
  console.error(`run failed: ${kind}`);
  process.exit(1);
}

process.exit(0);
