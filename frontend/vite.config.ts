
import process from 'node:process';
import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

const basePath = process.argv.includes('dev')
    ? ''
    : (process.env.BASE_PATH ?? '').replace(/\/+$/, '');

export default defineConfig({
    // Vite uses a trailing slash for its public base.
    base: basePath ? `${basePath}/` : '/',

    plugins: [
        sveltekit({
            adapter: adapter({
                fallback: '404.html'
            }),
            paths: {
                // SvelteKit expects the base without a trailing slash.
                base: basePath as `/${string}` | ''
            },
            compilerOptions: {
                runes: ({ filename }) =>
                    filename.split(/[/\\]/).includes('node_modules')
                        ? undefined
                        : true
            }
        })
    ],

    server: {
        proxy: {
            '/api': {
                target: 'http://127.0.0.1:8787',
                changeOrigin: true
            }
        }
    }
});
