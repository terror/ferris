import { App } from '@/app';
import '@/index.css';
import { Checker } from '@/lib/checker';
import { Navigation } from '@/lib/navigation';
import { Runner } from '@/lib/runner';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

const origin = location.origin.replace(/^http/, 'ws');

const checker = new Checker(`${origin}/api/check`);

const runner = new Runner(`${origin}/api/run`);

const navigation = new Navigation(runner);

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App checker={checker} navigation={navigation} runner={runner} />
  </StrictMode>
);
