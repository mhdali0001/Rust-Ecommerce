// Run by `aromenza prerender`: reads a JSON array of Inertia page objects on stdin
// and writes a JSON array with the HTML of each page to stdout.
import { json } from 'node:stream/consumers';
import { createInertiaApp } from '@inertiajs/vue3';
import { renderToString } from '@vue/server-renderer';
import { inertiaOptions } from './inertia';

const renderPage = await createInertiaApp(inertiaOptions);
const pages = await json(process.stdin);
const output = [];

for (const page of pages) {
    let html;
    await renderPage(page, async (app) => (html = await renderToString(app)));
    output.push(html);
}

process.stdout.write(JSON.stringify(output));
