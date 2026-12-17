import react from '@vitejs/plugin-react';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';

const page = (p: string) => fileURLToPath(new URL(p, import.meta.url));
// Relative addresses, so the folder works from any host and any path.
export default defineConfig(({ isSsrBuild }) => ({
  base: './', plugins: [react()],
  build: { target: 'es2022', assetsInlineLimit: 0, ...(isSsrBuild ? {} : { rollupOptions: { input: { home: page('index.html'), docs: page('docs/index.html') } } }) },
}));
