<script setup>
import { computed, ref, watch } from 'vue';
import AppButton from '../components/AppButton.vue';
import SiteLink from '../components/SiteLink.vue';
import PageHeader from '../components/catalogs/PageHeader.vue';
import CartDrawer from '../components/shop/CartDrawer.vue';
import ProductGrid from '../components/shop/ProductGrid.vue';
import { useCart } from '../composables/useCart';
import { useSite } from '../composables/useSite';
import { normalize, plural } from '../lib/shop';

const props = defineProps({
    content: { type: Object, required: true },
    shop: { type: Object, required: true },
    products: { type: Array, required: true },
    category: { type: String, default: null },
    occasions: { type: Array, required: true },
});

const { locale, paths, whatsappUrl } = useSite();
const { add, notify } = useCart();
const t = computed(() => props.content.filters);

const search = ref('');
const occasion = ref('');
const sort = ref('');

function reset() {
    search.value = '';
    occasion.value = '';
}
watch(() => props.category, reset);

const searchable = computed(
    () => new Map(props.products.map((p) => [p.id, normalize([p.name, p.category, p.text, ...p.occasions].join(' '))])),
);

const shown = computed(() => {
    const words = normalize(search.value).split(/\s+/).filter(Boolean);
    const list = props.products.filter(
        (p) =>
            words.every((word) => searchable.value.get(p.id).includes(word)) &&
            (!occasion.value || p.occasions.includes(occasion.value)),
    );
    if (!sort.value) return list;
    const direction = sort.value === 'up' ? 1 : -1;
    // Products without a price stay at the end either way.
    return list.sort((a, b) => (b.price > 0) - (a.price > 0) || (a.price - b.price) * direction);
});

function addToCart(product) {
    add(product);
    notify(props.content.cart.added);
}
</script>

<template>
    <div>
        <PageHeader
            :eyebrow="content.header.eyebrow"
            :heading="category ?? content.header.heading"
            :lead="category ? '' : content.header.lead"
        />

        <section v-if="shop.closed || !shop.categories.length" class="container state">
            <h2>{{ shop.closed ? content.closed.heading : content.empty.heading }}</h2>
            <p>{{ shop.closed ? content.closed.text : content.empty.text }}</p>
            <AppButton :href="whatsappUrl" target="_blank" rel="noopener">WhatsApp</AppButton>
        </section>

        <div v-else class="container shop">
            <nav class="categories" :aria-label="t.categories">
                <ul>
                    <li>
                        <SiteLink :href="paths.shop" :aria-current="category ? null : 'page'">{{ t.all }}</SiteLink>
                    </li>
                    <li v-for="item in shop.categories" :key="item.path">
                        <SiteLink :href="item.path" :aria-current="item.name === category ? 'page' : null">
                            <bdi>{{ item.name }}</bdi> <small>{{ item.n }}</small>
                        </SiteLink>
                    </li>
                </ul>
            </nav>

            <form class="filters" role="search" :aria-label="t.label" @submit.prevent>
                <input
                    v-model="search"
                    type="search"
                    class="az-control"
                    enterkeyhint="search"
                    :placeholder="t.search"
                    :aria-label="t.search"
                />
                <select v-if="occasions.length" v-model="occasion" class="az-control" :aria-label="t.occasion">
                    <option value="">{{ t.allOccasions }}</option>
                    <option v-for="name in occasions" :key="name" :value="name">
                        {{ content.occasions[name] ?? name }}
                    </option>
                </select>
                <select v-model="sort" class="az-control" :aria-label="t.sort">
                    <option value="">{{ t.sortDefault }}</option>
                    <option value="up">{{ t.sortUp }}</option>
                    <option value="down">{{ t.sortDown }}</option>
                </select>
            </form>

            <p class="count" aria-live="polite">{{ plural(t.count, shown.length, locale) }}</p>

            <ProductGrid v-if="shown.length" :products="shown" :texts="content" :eager="4" @add="addToCart" />
            <div v-else class="none">
                <p>{{ t.none }}</p>
                <AppButton variant="secondary" @click="reset">{{ t.reset }}</AppButton>
            </div>
        </div>

        <CartDrawer :texts="content" :shop="shop" />
    </div>
</template>

<style scoped>
.shop {
    padding-bottom: var(--section-space-mobile);
}
.state {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding-block: 0 var(--section-space);
}
.state p,
.none p {
    margin: 0;
    color: var(--ink-muted);
}
.categories {
    margin-inline: calc(var(--gutter) * -1);
    border-block: 1px solid var(--line);
    overflow-x: auto;
    scrollbar-width: none;
}
.categories ul {
    display: flex;
    gap: var(--space-3);
    width: max-content;
    margin: 0;
    padding: 0 var(--gutter);
    list-style: none;
}
.categories a {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-height: 56px;
    color: var(--ink-muted);
    font-size: 15px;
    text-decoration: none;
    white-space: nowrap;
}
.categories a:hover {
    color: var(--ink);
}
.categories a[aria-current='page'] {
    color: var(--ink);
    font-weight: 500;
    box-shadow: inset 0 -3px var(--amber);
}
.categories small {
    font-size: 12px;
    font-weight: 400;
}
.filters {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-1);
    margin-top: var(--space-3);
}
.filters input,
.filters select:only-of-type {
    grid-column: 1 / -1;
}
.count {
    margin: var(--space-2) 0;
    color: var(--ink-muted);
    font-size: 14px;
}
.none {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding-block: var(--space-4);
}
@media (min-width: 761px) {
    .categories {
        margin-inline: 0;
    }
    .categories ul {
        padding: 0;
    }
    .filters {
        display: flex;
    }
    .filters select {
        width: auto;
        min-width: 180px;
    }
    .shop {
        padding-bottom: var(--section-space);
    }
}
</style>
