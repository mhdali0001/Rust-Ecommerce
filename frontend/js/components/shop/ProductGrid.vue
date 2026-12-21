<script setup>
import ProductCard from './ProductCard.vue';

defineProps({
    products: { type: Array, required: true },
    texts: { type: Object, required: true },
    heading: { type: String, default: 'h2' },
    /** The first rows are on screen at once: load their pictures right away. */
    eager: { type: Number, default: 0 },
});
defineEmits(['add']);
</script>

<template>
    <ul class="grid">
        <li v-for="(product, index) in products" :key="product.id">
            <ProductCard
                :product="product"
                :texts="texts"
                :heading="heading"
                :eager="index < eager"
                @add="$emit('add', $event)"
            />
        </li>
    </ul>
</template>

<style scoped>
.grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 150px), 1fr));
    gap: var(--space-3) var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
}
@media (min-width: 761px) {
    .grid {
        grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
        gap: var(--space-5) var(--space-3);
    }
}
</style>
