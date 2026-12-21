<script setup>
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { Link, usePage } from '@inertiajs/vue3';
import BrandWordmark from '../components/BrandWordmark.vue';
import AppIcon from './components/AppIcon.vue';
import BaseDialog from './components/BaseDialog.vue';
import ConfirmDialog from './components/ConfirmDialog.vue';
import MoveDialog from './components/MoveDialog.vue';
import QuickSearch from './components/QuickSearch.vue';
import ScanDialog from './components/ScanDialog.vue';
import ToastList from './components/ToastList.vue';
import { act, openMove, toast, ui } from './lib/actions';
import { n } from './lib/format';

const NAV = [
    { key: 'home', label: 'الرئيسية', icon: 'home', href: '/admin' },
    { key: 'products', label: 'المنتجات', icon: 'box', href: '/admin/products' },
    { key: 'archive', label: 'الأرشيف', icon: 'archive', href: '/admin/archive', count: 'archived' },
    { key: 'invoices', label: 'الفواتير', icon: 'receipt', href: '/admin/invoices' },
    { key: 'reports', label: 'تقرير الأرباح', icon: 'chart', href: '/admin/reports' },
    { key: 'expenses', label: 'المصاريف', icon: 'wallet', href: '/admin/expenses' },
    { key: 'reviews', label: 'التقييمات', icon: 'star', href: '/admin/reviews', count: 'reviews', alert: true },
    { key: 'log', label: 'سجل الحركات', icon: 'history', href: '/admin/log' },
    { key: 'settings', label: 'الإعدادات', icon: 'settings', href: '/admin/settings' },
];
const TABS = NAV.filter(({ key }) => ['home', 'products', 'invoices', 'reports'].includes(key));

const page = usePage();
const props = computed(() => page.props);
const offline = ref(false);

const current = computed(() => {
    const section = page.url.split('?')[0].split('/')[2] ?? '';
    if (section === 'categories') return 'products';
    if (page.component === 'Product' && props.value.product?.archived_at) return 'archive';
    return section || 'home';
});

watch(
    () => props.value.title,
    (title) => (document.title = `${title} · ${props.value.settings.shop_name}`),
    { immediate: true },
);
watch(
    () => props.value.flash,
    (messages) => messages?.forEach(toast),
    { immediate: true },
);
watch(
    () => page.url,
    () => (ui.menu = false),
);

function onKeydown(event) {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        ui.search = true;
    } else if (event.key === 'Escape') {
        ui.menu = false;
    }
}
const onConnection = () => (offline.value = !navigator.onLine);
onMounted(() => {
    onConnection();
    addEventListener('keydown', onKeydown);
    addEventListener('online', onConnection);
    addEventListener('offline', onConnection);
});
onBeforeUnmount(() => {
    removeEventListener('keydown', onKeydown);
    removeEventListener('online', onConnection);
    removeEventListener('offline', onConnection);
});
</script>

<template>
    <div class="shell">
        <a class="visually-hidden" href="#main">الانتقال إلى المحتوى</a>

        <header class="topbar no-print">
            <Link href="/admin" class="brand" aria-label="الرئيسية"><BrandWordmark /></Link>
            <button type="button" class="tool" aria-label="بحث سريع" @click="ui.search = true"><AppIcon name="search" /></button>
            <button type="button" class="tool" aria-label="القائمة" aria-controls="side" :aria-expanded="ui.menu" @click="ui.menu = !ui.menu">
                <AppIcon :name="ui.menu ? 'x' : 'menu'" />
            </button>
        </header>

        <div v-if="ui.menu" class="scrim no-print" @click="ui.menu = false"></div>

        <aside id="side" class="side no-print" :class="{ open: ui.menu }">
            <Link href="/admin" class="brand" aria-label="الرئيسية"><BrandWordmark /></Link>

            <div class="main-actions">
                <Link href="/admin/invoices/new" class="new"><AppIcon name="receipt" /> فاتورة جديدة</Link>
                <button type="button" class="new second" @click="openMove('in')"><AppIcon name="plus" /> حركة مخزون</button>
                <button type="button" class="find" @click="ui.search = true">
                    <AppIcon name="search" /> <span class="grow">بحث سريع</span> <kbd dir="ltr">Ctrl K</kbd>
                </button>
            </div>

            <nav aria-label="أقسام لوحة التحكم">
                <Link v-for="item in NAV" :key="item.key" :href="item.href" :aria-current="item.key === current ? 'page' : null">
                    <AppIcon :name="item.icon" />
                    <span class="grow">{{ item.label }}</span>
                    <b v-if="item.count && props.counts[item.count]" class="num" :class="{ alert: item.alert }">
                        {{ n(props.counts[item.count]) }}
                    </b>
                </Link>
                <a href="/ar/shop/" target="_blank" rel="noopener"><AppIcon name="store" /> <span class="grow">المتجر</span> <AppIcon name="external" /></a>
            </nav>

            <div class="foot">
                <Link href="/admin/settings#usd" class="rate">
                    <span>سعر الدولار</span>
                    <b class="num">{{ props.settings.usd_rate > 0 ? props.settings.usd_rate.toLocaleString('en-US') : 'حدّده' }}</b>
                </Link>
                <button type="button" class="logout" @click="act('logout')"><AppIcon name="logout" /> تسجيل الخروج</button>
            </div>
        </aside>

        <main id="main" tabindex="-1" class="stack"><slot /></main>

        <nav class="tabs no-print" aria-label="التنقل السريع">
            <template v-for="(item, index) in TABS" :key="item.key">
                <button v-if="index === 2" type="button" class="fab" aria-label="حركة مخزون جديدة" @click="openMove('in')"><AppIcon name="plus" /></button>
                <Link :href="item.href" :aria-current="item.key === current ? 'page' : null">
                    <AppIcon :name="item.icon" /> <span>{{ item.key === 'reports' ? 'الأرباح' : item.label }}</span>
                </Link>
            </template>
        </nav>

        <p v-if="offline" class="offline" role="status">
            <AppIcon name="wifi-off" /> لا يوجد اتصال بالإنترنت — لن يُحفظ أي تعديل حتى يعود
        </p>

        <MoveDialog v-if="ui.move" />
        <QuickSearch v-if="ui.search" />
        <ConfirmDialog v-if="ui.confirm" />
        <BaseDialog v-if="ui.picture" :title="ui.picture.name" @close="ui.picture = null">
            <img :src="ui.picture.src" :alt="ui.picture.name" class="picture" />
        </BaseDialog>
        <ScanDialog v-if="ui.scan" />
        <ToastList />
    </div>
</template>

<style scoped>
.shell {
    min-height: 100dvh;
}
main {
    box-sizing: border-box;
    max-width: 1240px;
    padding: var(--space-2) var(--space-2) calc(96px + env(safe-area-inset-bottom, 0px));
}
main:focus {
    outline: none;
}
.brand {
    display: inline-flex;
    align-items: center;
    color: var(--ham);
}
.brand .wordmark {
    height: 20px;
}
.topbar {
    position: sticky;
    top: 0;
    z-index: 40;
    display: flex;
    align-items: center;
    gap: 4px;
    height: 56px;
    padding-inline: var(--space-2) 6px;
    background: var(--oud);
}
.topbar .brand {
    margin-inline-end: auto;
}
.tool {
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--ham);
    cursor: pointer;
}
.scrim {
    position: fixed;
    inset: 56px 0 0;
    z-index: 48;
    background: rgba(30, 30, 30, 0.5);
}
.side {
    position: fixed;
    inset-block: 56px 0;
    inset-inline-start: 0;
    z-index: 49;
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    width: min(300px, 86vw);
    padding: var(--space-2) 0 calc(var(--space-2) + env(safe-area-inset-bottom, 0px));
    overflow-y: auto;
    background: var(--oud);
    color: var(--ham);
    visibility: hidden;
    transform: translateX(100%);
    transition:
        transform 0.2s ease,
        visibility 0.2s;
}
.side.open {
    visibility: visible;
    transform: none;
}
.side > .brand {
    display: none;
}
.main-actions {
    display: grid;
    gap: 8px;
    padding: 0 var(--space-2) var(--space-2);
}
.new,
.find {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-height: 44px;
    padding: 0 12px;
    border: 1px solid var(--ham);
    border-radius: 0;
    background: var(--ham);
    color: var(--ink);
    font-size: 15px;
    font-weight: 500;
    text-decoration: none;
    cursor: pointer;
}
.new:hover {
    background: var(--paper);
    color: var(--ink);
}
.second,
.second:hover {
    background: transparent;
    color: var(--ham);
}
.second:hover {
    border-color: var(--amber);
}
.find {
    display: none;
    border-color: rgba(243, 238, 230, 0.3);
    background: transparent;
    color: var(--ham);
    font-weight: 400;
    text-align: start;
}
kbd {
    font-family: var(--font-text);
    font-size: 12px;
    opacity: 0.75;
}
.side nav {
    display: grid;
    padding-block: 8px;
    border-block: 1px solid rgba(243, 238, 230, 0.2);
}
.side nav a {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 44px;
    padding: 0 var(--space-2);
    color: var(--ham);
    text-decoration: none;
}
.side nav a:hover {
    background: rgba(243, 238, 230, 0.08);
}
.side nav a[aria-current='page'] {
    background: rgba(243, 238, 230, 0.12);
    box-shadow: inset -4px 0 0 var(--amber);
    font-weight: 600;
}
.side nav b {
    min-width: 24px;
    padding: 0 6px;
    background: rgba(243, 238, 230, 0.16);
    font-size: 13px;
    font-weight: 500;
    line-height: 22px;
    text-align: center;
}
.side nav b.alert {
    background: var(--amber);
    color: var(--ink);
}
.side a:focus-visible,
.side button:focus-visible,
.topbar :focus-visible {
    outline-color: var(--ham);
    outline-offset: -3px;
}
.foot {
    display: grid;
    gap: 4px;
    margin-top: auto;
    padding: var(--space-2) var(--space-2) 0;
}
.rate,
.logout {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 40px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--ham);
    font-size: 14px;
    text-decoration: none;
    cursor: pointer;
}
.rate {
    justify-content: space-between;
}
.rate:hover,
.logout:hover {
    color: var(--ham);
    text-decoration: underline;
    text-decoration-color: var(--amber);
    text-decoration-thickness: 2px;
    text-underline-offset: 6px;
}
.tabs {
    position: fixed;
    inset-inline: 0;
    inset-block-end: 0;
    z-index: 45;
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    align-items: center;
    height: calc(64px + env(safe-area-inset-bottom, 0px));
    padding-bottom: env(safe-area-inset-bottom, 0px);
    border-top: 1px solid var(--line-strong);
    background: var(--ham-raised);
}
.tabs a {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding-block: 8px;
    color: var(--ink-muted);
    font-size: 12px;
    text-decoration: none;
}
.tabs a[aria-current='page'] {
    color: var(--ink);
    font-weight: 600;
    box-shadow: inset 0 3px 0 var(--amber);
}
.fab {
    display: grid;
    place-items: center;
    justify-self: center;
    width: 52px;
    height: 52px;
    padding: 0;
    border: 0;
    border-radius: 0;
    background: var(--ink);
    color: var(--ham);
    cursor: pointer;
}
.offline {
    position: fixed;
    inset-inline: 0;
    inset-block-start: 0;
    z-index: 80;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    margin: 0;
    padding: 10px 16px;
    background: var(--danger);
    color: var(--paper);
    font-size: 14px;
}
.picture {
    width: 100%;
    max-height: 76dvh;
    object-fit: contain;
    background: var(--paper);
}
@media (min-width: 900px) {
    .topbar,
    .tabs,
    .scrim {
        display: none;
    }
    .side {
        inset-block-start: 0;
        width: var(--side);
        padding-top: var(--space-3);
        visibility: visible;
        transform: none;
    }
    .side > .brand {
        display: flex;
        padding: 0 var(--space-2) var(--space-3);
    }
    .find {
        display: flex;
    }
    main {
        margin-inline-start: var(--side);
        padding: var(--space-4) var(--space-4) var(--space-8);
    }
}
@media print {
    main {
        margin: 0;
        padding: 0;
    }
}
</style>
