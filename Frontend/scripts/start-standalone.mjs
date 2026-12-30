import { cpSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { spawn } from 'node:child_process';

const cwd = process.cwd();
const standaloneDir = join(cwd, '.next', 'standalone');
const serverJs = join(standaloneDir, 'server.js');

if (!existsSync(serverJs)) {
  console.error('Standalone build not found at .next/standalone/server.js. Run "npm run build" first.');
  process.exit(1);
}

const publicSrc = join(cwd, 'public');
const publicDst = join(standaloneDir, 'public');
if (existsSync(publicSrc)) {
  cpSync(publicSrc, publicDst, { recursive: true, force: true });
}

const staticSrc = join(cwd, '.next', 'static');
const staticDst = join(standaloneDir, '.next', 'static');
if (existsSync(staticSrc)) {
  cpSync(staticSrc, staticDst, { recursive: true, force: true });
}

const child = spawn(process.execPath, [serverJs], {
  stdio: 'inherit',
  env: {
    ...process.env,
    PORT: process.env.PORT || '3000',
    HOSTNAME: process.env.HOSTNAME || '0.0.0.0',
  },
});

for (const signal of ['SIGINT', 'SIGTERM']) {
  process.on(signal, () => {
    child.kill(signal);
  });
}

child.on('exit', (code) => {
  process.exit(code ?? 0);
});
