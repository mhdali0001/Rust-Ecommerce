import SiteLayout from './layouts/SiteLayout.vue';
import { countUp, heroZoom, parallax, reveal } from './directives';

const pages = import.meta.glob('./pages/*.vue');

/** Options shared by the browser entry (app.js) and the prerender entry (ssr.js). */
export const inertiaOptions = {
    resolve: (name) => pages[`./pages/${name}.vue`](),
    layout: () => SiteLayout,
    progress: { color: '#D29A32' },
    withApp(app) {
        app.directive('reveal', reveal);
        app.directive('parallax', parallax);
        app.directive('hero-zoom', heroZoom);
        app.directive('count-up', countUp);
    },
};
