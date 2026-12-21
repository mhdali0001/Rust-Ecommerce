import '../css/app.css';
import '../css/admin.css';
import { createInertiaApp } from '@inertiajs/vue3';
import AdminLayout from './admin/AdminLayout.vue';

const pages = import.meta.glob('./admin/pages/*.vue');

createInertiaApp({
    resolve: (name) => pages[`./admin/pages/${name}.vue`](),
    layout: (name) => (name === 'Login' ? null : AdminLayout),
    progress: { color: '#D29A32' },
});
