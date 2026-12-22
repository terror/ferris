import { App } from '@/app';
import '@/index.css';
import { Navigation } from '@/lib/navigation';
import { Runner } from '@/lib/runner';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

const runner = new Runner(`${location.origin.replace(/^http/, 'ws')}/api/run`);

const navigation = new Navigation(runner);

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App navigation={navigation} runner={runner} />
  </StrictMode>
);
