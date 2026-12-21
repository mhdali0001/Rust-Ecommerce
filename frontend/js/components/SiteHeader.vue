<script setup>
import { nextTick, onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue';
import AppButton from './AppButton.vue';
import BrandWordmark from './BrandWordmark.vue';
import LangSwitcher from './LangSwitcher.vue';
import SiteLink from './SiteLink.vue';
import { useSite } from '../composables/useSite';

const NAV_PAGES = ['shop', 'story', 'catalogs', 'usage', 'faq', 'contact'];

const { common, pageKey, paths, newTab, whatsappUrl } = useSite();

const menuOpen = ref(false);
const menu = useTemplateRef('menu');
const openButton = useTemplateRef('openButton');
const closeButton = useTemplateRef('closeButton');

async function openMenu() {
    menuOpen.value = true;
    document.documentElement.classList.add('menu-open');
    await nextTick();
    closeButton.value.focus();
}

function closeMenu({ returnFocus = true } = {}) {
    if (!menuOpen.value) return;
    menuOpen.value = false;
    document.documentElement.classList.remove('menu-open');
    if (returnFocus) openButton.value.focus();
}

function onMenuClick(event) {
    // Links to other tabs (WhatsApp) leave the menu open.
    if (event.target.closest('a:not([target])')) closeMenu({ returnFocus: false });
}

function trapFocus(event) {
    const focusable = [...menu.value.querySelectorAll('a[href], button:not([disabled])')].filter(
        (element) => element.offsetParent !== null,
    );
    const first = focusable[0];
    const last = focusable.at(-1);
    if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        first.focus();
    }
}

const onKeydown = (event) => event.key === 'Escape' && closeMenu();
const onDesktop = (event) => event.matches && closeMenu({ returnFocus: false });
let desktop;

onMounted(() => {
    document.addEventListener('keydown', onKeydown);
    desktop = window.matchMedia('(min-width: 1024px)');
    desktop.addEventListener('change', onDesktop);
});
onBeforeUnmount(() => {
    document.removeEventListener('keydown', onKeydown);
    desktop.removeEventListener('change', onDesktop);
});
</script>

<template>
    <header class="site-header">
        <div class="bar">
            <SiteLink class="logo" :href="paths.home" :aria-label="common.header.homeLink"><BrandWordmark /></SiteLink>
            <nav class="primary" :aria-label="common.nav.label">
                <ul>
                    <li v-for="key in NAV_PAGES" :key="key">
                        <SiteLink :href="paths[key]" :aria-current="key === pageKey ? 'page' : null">
                            {{ common.nav[key] }}
                        </SiteLink>
                    </li>
                </ul>
            </nav>
            <div class="actions">
                <LangSwitcher place="header" class="desktop-only" />
                <AppButton small class="desktop-only" :href="`${paths.home}#magazalar`">
                    {{ common.header.buy }}
                </AppButton>
                <button
                    ref="openButton"
                    type="button"
                    class="menu-btn"
                    aria-controls="mobile-menu"
                    :aria-expanded="menuOpen"
                    :aria-label="common.header.menuOpen"
                    @click="openMenu"
                >
                    <span class="bars" aria-hidden="true"><span></span><span></span><span></span></span>
                </button>
            </div>
        </div>
    </header>
    <div
        id="mobile-menu"
        ref="menu"
        class="mobile-menu"
        role="dialog"
        aria-modal="true"
        :hidden="!menuOpen"
        :aria-label="common.header.menuLabel"
        @keydown.tab="trapFocus"
        @click="onMenuClick"
    >
        <div class="bar">
            <SiteLink class="logo" :href="paths.home" :aria-label="common.header.homeLink"><BrandWordmark /></SiteLink>
            <button
                ref="closeButton"
                type="button"
                class="menu-btn"
                :aria-label="common.header.menuClose"
                @click="closeMenu()"
            >
                <span class="cross" aria-hidden="true"><span></span><span></span></span>
            </button>
        </div>
        <nav class="mobile-nav" :aria-label="common.nav.label">
            <ul>
                <li v-for="key in NAV_PAGES" :key="key">
                    <SiteLink :href="paths[key]" :aria-current="key === pageKey ? 'page' : null">
                        {{ common.nav[key] }}
                    </SiteLink>
                </li>
            </ul>
        </nav>
        <div class="mobile-foot">
            <LangSwitcher place="menu" />
            <AppButton class="full" :href="`${paths.home}#magazalar`">{{ common.header.buy }}</AppButton>
            <AppButton
                variant="secondary"
                class="full"
                target="_blank"
                rel="noopener"
                data-umami-event="whatsapp_click"
                data-umami-event-location="menu"
                :href="whatsappUrl"
            >
                {{ common.whatsapp.button }} <span class="visually-hidden">{{ newTab }}</span>
            </AppButton>
        </div>
    </div>
</template>

<style scoped>
.site-header {
    position: sticky;
    top: 0;
    z-index: 50;
    background: var(--ham);
    border-bottom: var(--border-hairline) solid var(--line);
}
.bar {
    box-sizing: border-box;
    max-width: var(--container);
    height: var(--nav-height);
    margin: 0 auto;
    padding-inline: var(--gutter);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
}
.logo {
    display: inline-flex;
    align-items: center;
    flex-shrink: 0;
    min-height: 44px;
    height: 22px;
    color: var(--ink);
}
.logo .wordmark {
    height: 22px;
}
.primary {
    display: none;
}
.primary ul {
    display: flex;
    gap: var(--space-4);
    list-style: none;
    margin: 0;
    padding: 0;
}
.primary a {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    color: var(--ink-muted);
    font-size: 14px;
    text-decoration: none;
}
.primary a:hover {
    color: var(--ink);
}
.primary a[aria-current='page'],
.mobile-nav a[aria-current='page'] {
    text-decoration: underline;
    text-decoration-color: var(--amber);
    text-decoration-thickness: 2px;
    text-underline-offset: 8px;
}
.primary a[aria-current='page'] {
    color: var(--ink);
    font-weight: 500;
}
.actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
}
.actions .desktop-only {
    display: none;
}
.menu-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 48px;
    height: 48px;
    padding: 0;
    background: transparent;
    border: 0;
    border-radius: var(--radius-0);
    color: var(--ink);
    cursor: pointer;
}
.bars,
.cross {
    position: relative;
    display: block;
    width: 24px;
    height: 18px;
}
.bars span,
.cross span {
    position: absolute;
    inset-inline: 0;
    height: 2px;
    background: currentColor;
}
.bars span:nth-child(1) {
    top: 0;
}
.bars span:nth-child(2) {
    top: 8px;
}
.bars span:nth-child(3) {
    top: 16px;
}
.cross span {
    top: 8px;
}
.cross span:nth-child(1) {
    transform: rotate(45deg);
}
.cross span:nth-child(2) {
    transform: rotate(-45deg);
}
.mobile-menu {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: flex;
    flex-direction: column;
    background: var(--ham);
    overflow-y: auto;
}
.mobile-menu[hidden] {
    display: none;
}
.mobile-menu .bar {
    flex-shrink: 0;
    width: 100%;
    border-bottom: var(--border-hairline) solid var(--line);
}
.mobile-nav {
    box-sizing: border-box;
    width: 100%;
    max-width: var(--container);
    margin: 0 auto;
    padding: var(--space-4) var(--gutter) 0;
}
.mobile-nav ul {
    list-style: none;
    margin: 0;
    padding: 0;
}
.mobile-nav li + li {
    border-top: var(--border-hairline) solid var(--line);
}
.mobile-nav a {
    display: flex;
    align-items: center;
    min-height: 56px;
    color: var(--ink);
    font-size: var(--fs-kb-h3-mobile);
    font-weight: 500;
    text-decoration: none;
}
.mobile-nav a[aria-current='page'] {
    color: var(--oud);
}
.mobile-foot {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    width: 100%;
    max-width: var(--container);
    margin: auto auto 0;
    padding: var(--space-4) var(--gutter) var(--space-5);
}
.mobile-foot .full {
    width: 100%;
}
@media (min-width: 1024px) {
    .logo,
    .logo .wordmark {
        height: 26px;
    }
    .primary,
    .actions .desktop-only {
        display: block;
    }
    .actions a.desktop-only {
        display: inline-flex;
    }
    .menu-btn {
        display: none;
    }
}
[dir='rtl'] .bar {
    direction: ltr;
}
[dir='rtl'] .primary ul {
    direction: rtl;
}
</style>
