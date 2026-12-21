<script setup>
import { computed } from 'vue';
import AppButton from '../components/AppButton.vue';
import SiteLink from '../components/SiteLink.vue';
import CartDrawer from '../components/shop/CartDrawer.vue';
import ProductGallery from '../components/shop/ProductGallery.vue';
import ProductGrid from '../components/shop/ProductGrid.vue';
import ProductReviews from '../components/shop/ProductReviews.vue';
import StarRating from '../components/shop/StarRating.vue';
import { productMessage, useCart } from '../composables/useCart';
import { useSite } from '../composables/useSite';
import { fill, plural, whatsapp } from '../lib/shop';

const props = defineProps({
    content: { type: Object, required: true },
    shop: { type: Object, required: true },
    item: { type: Object, required: true },
    reviews: { type: Array, required: true },
    related: { type: Array, required: true },
    reviewToken: { type: Object, required: true },
    policy: { type: Object, required: true },
});

const { common, locale, paths, newTab } = useSite();
const { add, notify } = useCart();
const t = computed(() => props.content.item);
const available = computed(() => props.item.status !== 'out');
const orderUrl = computed(() =>
    whatsapp(props.shop.whatsapp, productMessage(props.content.message, props.item, available.value)),
);

const terms = computed(() => {
    const { daysMin, daysMax, feeMin, feeMax, feeMinText, feeMaxText, returnDays } = props.policy;
    const out = [];
    if (daysMax > 0) {
        const text = daysMin > 0 && daysMin < daysMax ? t.value.days : t.value.sameDay;
        out.push(fill(text, { min: daysMin, max: daysMax }));
    }
    if (feeMin !== null && feeMax !== null && feeMin !== feeMax) {
        out.push(fill(t.value.feeRange, { min: feeMinText, max: feeMaxText }));
    } else if ((feeMin ?? feeMax) === 0) {
        out.push(t.value.feeFree);
    } else if (feeMin !== null || feeMax !== null) {
        out.push(fill(t.value.fee, { fee: feeMinText ?? feeMaxText }));
    }
    out.push(returnDays > 0 ? fill(t.value.returns, { n: returnDays }) : t.value.noReturns);
    return out;
});

function addToCart(product) {
    add(product);
    notify(props.content.cart.added);
}

async function share() {
    const { url, name } = props.item;
    if (navigator.share) return navigator.share({ title: name, text: name, url }).catch(() => {});
    try {
        await navigator.clipboard.writeText(url);
        notify(t.value.copied);
    } catch {
        window.prompt(t.value.share, url);
    }
}
</script>

<template>
    <div>
        <div class="container">
            <nav class="crumbs" :aria-label="common.pages.shop">
                <SiteLink :href="paths.shop">{{ common.pages.shop }}</SiteLink>
                <template v-if="item.category">
                    <span aria-hidden="true">/</span>
                    <SiteLink :href="item.categoryPath"><bdi>{{ item.category }}</bdi></SiteLink>
                </template>
            </nav>

            <div class="product">
                <ProductGallery :key="item.id" :name="item.name" :pictures="item.gallery" :texts="t" />

                <div class="info">
                    <p v-if="item.popular && available" class="eyebrow">{{ content.status.popular }}</p>
                    <h1 dir="auto">{{ item.name }}</h1>
                    <a v-if="item.rating" href="#reviews-title" class="rating">
                        <StarRating
                            :value="item.rating.avg"
                            :size="18"
                            :label="fill(content.reviews.outOf, { n: item.rating.avg })"
                        />
                        <span>{{ plural(content.reviews.count, item.rating.n, locale) }}</span>
                    </a>
                    <p class="price" :class="{ ask: !item.priceText }"><bdi>{{ item.priceText ?? t.askPrice }}</bdi></p>
                    <p class="status" :class="item.status">{{ content.status[item.status] }}</p>

                    <div class="buttons">
                        <AppButton v-if="available" class="action" @click="addToCart(item)">{{ t.add }}</AppButton>
                        <AppButton
                            class="action"
                            :variant="available ? 'secondary' : 'primary'"
                            target="_blank"
                            rel="noopener"
                            data-umami-event="shop_order"
                            :href="orderUrl"
                        >
                            {{ available ? t.order : t.askStock }} <span class="visually-hidden">{{ newTab }}</span>
                        </AppButton>
                    </div>
                    <p class="hint">{{ t.orderHint }}</p>

                    <template v-if="item.text">
                        <h2>{{ t.description }}</h2>
                        <p class="text" dir="auto">{{ item.text }}</p>
                    </template>

                    <dl v-if="item.brand || item.occasions.length">
                        <template v-if="item.brand">
                            <dt>{{ t.brand }}</dt>
                            <dd><bdi>{{ item.brand }}</bdi></dd>
                        </template>
                        <template v-if="item.occasions.length">
                            <dt>{{ t.occasions }}</dt>
                            <dd>{{ item.occasions.map((name) => content.occasions[name] ?? name).join(' · ') }}</dd>
                        </template>
                    </dl>

                    <h2>{{ t.terms }}</h2>
                    <ul class="terms">
                        <li v-for="line in terms" :key="line">{{ line }}</li>
                    </ul>
                    <AppButton variant="ghost" @click="share">{{ t.share }}</AppButton>
                </div>
            </div>
        </div>

        <ProductReviews
            :key="item.id"
            :product="item"
            :reviews="reviews"
            :token="reviewToken"
            :texts="content.reviews"
        />

        <section v-if="related.length" class="related" aria-labelledby="related-title">
            <div class="container">
                <h2 id="related-title">{{ t.related }}</h2>
                <ProductGrid :products="related" :texts="content" heading="h3" @add="addToCart" />
            </div>
        </section>

        <CartDrawer :texts="content" :shop="shop" />
    </div>
</template>

<style scoped>
.crumbs {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-height: 56px;
    color: var(--ink-muted);
    font-size: 14px;
}
.crumbs a {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    color: var(--ink-muted);
}
.product {
    display: grid;
    gap: var(--space-4);
}
.info {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    min-width: 0;
}
.info > * {
    margin: 0;
}
h1 {
    font-family: var(--font-arabic);
    font-size: var(--fs-kb-h2-mobile);
    line-height: 1.4;
    overflow-wrap: anywhere;
}
.info h2 {
    margin-top: var(--space-2);
    font-size: 18px;
}
.rating {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-height: 32px;
    font-size: 14px;
}
.price {
    font-size: 26px;
    font-weight: 500;
    line-height: 1.3;
    font-variant-numeric: tabular-nums;
}
.price.ask {
    color: var(--ink-muted);
    font-size: 20px;
}
.status {
    padding-inline-start: 12px;
    border-inline-start: 3px solid var(--success);
    font-size: 15px;
}
.status.low {
    border-color: var(--amber);
}
.status.out {
    border-color: var(--danger);
}
.buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    width: 100%;
}
.action {
    flex: 1 1 200px;
}
.hint {
    color: var(--ink-muted);
    font-size: 14px;
}
.text {
    font-family: var(--font-arabic);
    line-height: 1.8;
    white-space: pre-line;
    overflow-wrap: anywhere;
}
dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 6px var(--space-2);
}
dt {
    color: var(--ink-muted);
}
dd {
    margin: 0;
}
.terms {
    padding-inline-start: 20px;
}
.terms li {
    padding-block: 2px;
}
.terms li::marker {
    color: var(--amber);
}
.related {
    padding-block: var(--section-space-mobile);
    border-top: 1px solid var(--line);
}
.related h2 {
    margin-bottom: var(--space-3);
    font-size: var(--fs-kb-h2-mobile);
}
@media (min-width: 900px) {
    .product {
        grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
        gap: var(--space-8);
        padding-top: var(--space-2);
    }
    h1 {
        font-size: var(--fs-kb-h2);
    }
    .related {
        padding-block: var(--section-space);
    }
}
</style>
