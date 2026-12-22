import { Editor } from '@/components/editor';
import { Header } from '@/components/header';

export function App() {
  return (
    <div className='flex h-dvh flex-col'>
      <Header />
      <main className='min-h-0 flex-1'>
        <Editor />
      </main>
    </div>
  );
}
