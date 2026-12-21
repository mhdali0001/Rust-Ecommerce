<script setup>
import { computed } from 'vue';
import BrandWordmark from './BrandWordmark.vue';
import LangSwitcher from './LangSwitcher.vue';
import SiteLink from './SiteLink.vue';
import StoreList from './StoreList.vue';
import { useSite } from '../composables/useSite';
import { storeLinks } from '../lib/stores';

const CATALOGS = [
    { id: 'oud-amber', nameKey: 'oudAmber' },
    { id: 'misk-gul', nameKey: 'miskGul' },
    { id: 'ev-arac', nameKey: 'evArac' },
    { id: 'misvak', nameKey: 'misvak' },
];
const LEGAL_PAGES = ['kvkk', 'privacy', 'cookies'];

const { common, site, paths, stores, newTab, whatsappUrl } = useSite();
const links = computed(() => storeLinks(stores.value, 'footer'));
const year = new Date().getFullYear();
</script>

<template>
    <footer class="site-footer" :aria-label="common.footer.label">
        <div class="inner">
            <div class="grid">
                <div class="brand">
                    <SiteLink class="logo" :href="paths.home" :aria-label="common.header.homeLink">
                        <BrandWordmark />
                    </SiteLink>
                </div>
                <nav class="col" aria-labelledby="ft-catalogs">
                    <h2 id="ft-catalogs">{{ common.footer.catalogs }}</h2>
                    <ul>
                        <li v-for="catalog in CATALOGS" :key="catalog.id">
                            <SiteLink :href="`${paths.catalogs}#${catalog.id}`">
                                {{ common.catalogs[catalog.nameKey] }}
                            </SiteLink>
                        </li>
                    </ul>
                </nav>
                <nav class="col" aria-labelledby="ft-stores">
                    <h2 id="ft-stores">{{ common.footer.stores }}</h2>
                    <StoreList
                        placement="footer"
                        :links="links"
                        :new-tab-label="newTab"
                        :soon-label="common.stores.soon"
                    />
                </nav>
                <nav class="col" aria-labelledby="ft-company">
                    <h2 id="ft-company">{{ common.footer.company }}</h2>
                    <ul>
                        <li>
                            <SiteLink :href="paths.shop">{{ common.nav.shop }}</SiteLink>
                        </li>
                        <li>
                            <SiteLink :href="paths.story">{{ common.nav.story }}</SiteLink>
                        </li>
                        <li>
                            <SiteLink :href="paths.contact">{{ common.nav.contact }}</SiteLink>
                        </li>
                        <li>
                            <a
                                target="_blank"
                                rel="noopener"
                                data-umami-event="whatsapp_click"
                                data-umami-event-location="footer"
                                :href="whatsappUrl"
                            >
                                <span dir="ltr">WhatsApp: {{ site.contact.whatsapp.number }}</span>
                                <span class="visually-hidden">{{ newTab }}</span>
                            </a>
                        </li>
                        <li>
                            <a :href="`mailto:${site.contact.email}`">{{ site.contact.email }}</a>
                        </li>
                    </ul>
                </nav>
            </div>
            <div class="bottom">
                <nav :aria-label="common.footer.legalNav">
                    <ul class="legal">
                        <li v-for="key in LEGAL_PAGES" :key="key">
                            <SiteLink :href="paths[key]">{{ common.pages[key] }}</SiteLink>
                        </li>
                    </ul>
                </nav>
                <LangSwitcher place="footer" on-dark />
                <p class="copyright">© {{ year }} {{ site.brand.name }}</p>
            </div>
        </div>
    </footer>
</template>

<style scoped>
.site-footer {
    background: var(--ink);
    color: var(--ham);
}
.inner {
    box-sizing: border-box;
    max-width: var(--container);
    margin: 0 auto;
    padding: var(--section-space-mobile) var(--gutter) calc(var(--space-4) + 72px + env(safe-area-inset-bottom, 0px));
}
.grid {
    display: grid;
    grid-template-columns: 1fr;
    gap: var(--space-5);
}
.logo {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    color: var(--ham);
}
.logo .wordmark {
    height: 24px;
}
.col h2 {
    margin: 0 0 var(--space-2);
    font-family: var(--font-display);
    font-size: var(--fs-kb-eyebrow);
    font-weight: 500;
    letter-spacing: var(--ls-kb-eyebrow);
    text-transform: uppercase;
    color: var(--ham);
}
:lang(ar) .col h2 {
    font-family: var(--font-arabic);
    letter-spacing: 0;
    text-transform: none;
}
ul {
    list-style: none;
    margin: 0;
    padding: 0;
}
.col a,
.legal a {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    color: var(--ham);
    font-size: 15px;
    text-decoration: none;
}
.col a:hover,
.legal a:hover {
    color: var(--ham);
    text-decoration: underline;
    text-decoration-color: var(--amber);
    text-decoration-thickness: 2px;
    text-underline-offset: 6px;
}
.store-list {
    color: var(--ham);
}
a:focus-visible {
    outline-color: var(--ham);
}
.bottom {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-top: var(--space-6);
    padding-top: var(--space-3);
    border-top: var(--border-hairline) solid rgba(243, 238, 230, 0.24);
}
.legal {
    display: flex;
    flex-wrap: wrap;
    column-gap: var(--space-3);
}
.copyright {
    margin: 0;
    font-size: 14px;
    color: var(--ham);
}
@media (min-width: 761px) {
    .grid {
        grid-template-columns: repeat(2, 1fr);
    }
    .brand {
        grid-column: 1/-1;
    }
}
@media (min-width: 1024px) {
    .inner {
        padding-top: var(--section-space);
    }
    .grid {
        grid-template-columns: 1.2fr repeat(3, 1fr);
        gap: var(--space-6);
    }
    .brand {
        grid-column: auto;
    }
    .bottom {
        flex-direction: row;
        align-items: center;
        justify-content: space-between;
    }
}
</style>
