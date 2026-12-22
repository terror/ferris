import { App } from '@/app';
import '@/index.css';
import { Runner } from '@/lib/runner';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

const runner = new Runner(`${location.origin.replace(/^http/, 'ws')}/api/run`);

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App runner={runner} />
  </StrictMode>
);
