<script setup>
import { computed } from 'vue';
import SiteLink from '../SiteLink.vue';
import ProductPhoto from './ProductPhoto.vue';
import StarRating from './StarRating.vue';
import { fill } from '../../lib/shop';

const props = defineProps({
    product: { type: Object, required: true },
    texts: { type: Object, required: true },
    eager: { type: Boolean, default: false },
    /** Product names in lists under a page heading are h2, inside a section h3. */
    heading: { type: String, default: 'h2' },
});
defineEmits(['add']);

const badge = computed(() => {
    const { status, popular } = props.product;
    if (status === 'out') return { kind: 'out', text: props.texts.status.out };
    if (popular) return { kind: 'popular', text: props.texts.status.popular };
    if (status === 'low') return { kind: 'low', text: props.texts.status.low };
    return null;
});
</script>

<template>
    <article class="card" :class="{ gone: product.status === 'out' }">
        <SiteLink :href="product.path" class="link">
            <span class="frame">
                <ProductPhoto :src="product.thumb" :name="product.name" :eager="eager" />
                <span v-if="badge" class="badge" :class="badge.kind">{{ badge.text }}</span>
            </span>
            <component :is="heading" class="name" dir="auto">{{ product.name }}</component>
        </SiteLink>
        <StarRating
            v-if="product.rating"
            :value="product.rating.avg"
            :size="14"
            :label="fill(texts.reviews.outOf, { n: product.rating.avg })"
        />
        <div class="foot">
            <bdi class="price" :class="{ ask: !product.priceText }">{{ product.priceText ?? texts.item.askPrice }}</bdi>
            <button v-if="product.status !== 'out'" type="button" class="add" @click="$emit('add', product)">
                <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
                <span class="visually-hidden">{{ texts.item.add }}: {{ product.name }}</span>
            </button>
        </div>
    </article>
</template>

<style scoped>
.card {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
    height: 100%;
}
.link {
    display: flex;
    flex-direction: column;
    gap: 12px;
    color: var(--ink);
    text-decoration: none;
}
.frame {
    position: relative;
    display: block;
    border: var(--border-hairline) solid var(--line);
    background: var(--paper);
    transition: border-color 0.2s ease;
}
.link:hover .frame {
    border-color: var(--ink);
}
.gone .photo {
    opacity: 0.55;
}
.name {
    overflow: hidden;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    font-family: var(--font-arabic);
    font-size: 15px;
    line-height: 1.6;
    font-weight: 500;
}
.link:hover .name {
    text-decoration: underline;
    text-decoration-color: var(--amber);
    text-decoration-thickness: 2px;
    text-underline-offset: 6px;
}
.badge {
    position: absolute;
    inset-block-start: 0;
    inset-inline-start: 0;
    padding: 4px 10px;
    font-size: 12px;
    font-weight: 500;
    line-height: 1.5;
}
.popular {
    background: var(--amber-soft);
    color: var(--amber-text);
}
.low {
    background: var(--gul-soft);
    color: var(--gul);
}
.out {
    background: var(--ink);
    color: var(--ham);
}
.foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1);
    min-height: 44px;
    margin-top: auto;
}
.price {
    font-size: 15px;
    font-variant-numeric: tabular-nums;
}
.ask {
    color: var(--ink-muted);
    font-size: 14px;
}
.add {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex: none;
    width: 44px;
    height: 44px;
    padding: 0;
    border: var(--border-hairline) solid var(--line-strong);
    border-radius: 0;
    background: transparent;
    color: var(--ink);
    cursor: pointer;
    transition:
        background-color 0.2s ease,
        color 0.2s ease;
}
.add:hover {
    border-color: var(--ink);
    background: var(--ink);
    color: var(--ham);
}
.add svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
}
</style>
