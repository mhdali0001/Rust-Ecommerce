import { defineConfig } from 'vite';
import vue from '@vitejs/plugin-vue';

export default defineConfig(({ isSsrBuild }) => ({
    // The server delivers public/ itself, and the built files from /build/.
    base: '/build/',
    publicDir: false,
    plugins: [
        vue({
            template: {
                // Keep /images, /flags and /catalogs URLs as they are: they are served from public/.
                transformAssetUrls: { base: null, includeAbsolute: false },
            },
        }),
    ],
    // Bundle dependencies into the prerender script, so it runs from storage/ssr on its own.
    ssr: { noExternal: true },
    build: isSsrBuild
        ? { outDir: 'storage/ssr', emptyOutDir: true, rolldownOptions: { input: 'frontend/js/ssr.js' } }
        : {
              outDir: 'public/build',
              emptyOutDir: true,
              manifest: 'manifest.json',
              // Two separate apps: visitors never download the dashboard.
              rolldownOptions: { input: ['frontend/js/app.js', 'frontend/js/admin.js'] },
          },
}));
