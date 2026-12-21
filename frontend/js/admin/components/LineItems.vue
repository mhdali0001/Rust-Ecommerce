<script setup>
import { computed, onMounted, ref } from 'vue';
import AppIcon from './AppIcon.vue';
import EmptyState from './EmptyState.vue';
import LocationName from './LocationName.vue';
import ProductThumb from './ProductThumb.vue';
import QtyStepper from './QtyStepper.vue';
import ScanButton from './ScanButton.vue';
import { toast } from '../lib/actions';
import { money, n } from '../lib/format';
import { byCode, searchProducts } from '../lib/products';

/** Location, product search and the lines of a sale. Lines: { product, qty, price }. */
const props = defineProps({
    products: { type: Array, required: true },
    /** A product to start with. */
    first: { type: Number, default: null },
});
const lines = defineModel('lines', { type: Array, required: true });
const place = defineModel('place', { type: Number, required: true });

const search = ref('');
const found = computed(() => searchProducts(props.products, search.value, 6));
const have = (product) => product[`q${place.value}`];
const short = (line) => Number(line.qty) > have(line.product);

function add(product) {
    search.value = '';
    const line = lines.value.find((item) => item.product.id === product.id);
    if (line) line.qty = Number(line.qty) + 1;
    else lines.value.push({ product, qty: 1, price: product.price || '' });
}
function onCode(code) {
    const product = byCode(props.products, code);
    if (product) add(product);
    else toast({ type: 'err', msg: `لا يوجد منتج بالكود ${code}` });
}
onMounted(() => {
    const product = props.products.find((item) => item.id === props.first);
    if (!product) return;
    if (!product.q1 && product.q2) place.value = 2;
    add(product);
});
</script>

<template>
    <div class="fields">
        <div class="f">
            <span id="place-label" class="label">البيع من</span>
            <div class="seg" role="radiogroup" aria-labelledby="place-label">
                <label v-for="item in $page.props.locations" :key="item.id">
                    <input v-model="place" type="radio" name="place" :value="item.id" /><span>{{ item.name }}</span>
                </label>
            </div>
        </div>
        <div class="f search">
            <label for="line-search">إضافة منتج</label>
            <div class="in-row">
                <input
                    id="line-search"
                    v-model="search"
                    type="search"
                    class="in"
                    autocomplete="off"
                    enterkeyhint="search"
                    placeholder="ابحث بالاسم أو الكود ثم Enter"
                    @keydown.enter.prevent="found[0] && add(found[0])"
                    @keydown.esc="search = ''"
                />
                <ScanButton @code="onCode" />
            </div>
            <ul v-if="search" class="found">
                <li v-for="product in found" :key="product.id">
                    <button type="button" @click="add(product)">
                        <ProductThumb :src="product.image" :name="product.name" :size="36" />
                        <span class="grow">{{ product.name }} <small v-if="product.price > 0" class="muted num">{{ money(product.price) }}</small></span>
                        <span class="num" :class="have(product) > 0 ? 'muted' : 'bad-text'">{{ have(product) > 0 ? `متوفر ${n(have(product))}` : 'غير متوفر هنا' }}</span>
                    </button>
                </li>
                <li v-if="!found.length" class="none muted">لا يوجد منتج بهذا الاسم أو الكود</li>
            </ul>
        </div>

        <EmptyState v-if="!lines.length" icon="receipt" text="لم تُضف منتجات بعد" />
        <ul v-else class="lines">
            <li v-for="(line, index) in lines" :key="line.product.id">
                <div class="what">
                    <ProductThumb :src="line.product.image" :name="line.product.name" />
                    <div class="grow">
                        <b>{{ line.product.name }}</b>
                        <small :class="short(line) ? 'bad-text' : 'muted'"><LocationName :id="place" /> المتوفر {{ n(have(line.product)) }}</small>
                    </div>
                    <button type="button" class="b icon sm ghost" :aria-label="'حذف ' + line.product.name" @click="lines.splice(index, 1)"><AppIcon name="x" /></button>
                </div>
                <div class="numbers">
                    <QtyStepper v-model="line.qty" :aria-label="'كمية ' + line.product.name" />
                    <input v-model="line.price" type="number" class="in" min="0" step="0.01" inputmode="decimal" placeholder="السعر" :aria-label="'سعر القطعة من ' + line.product.name" />
                    <b class="num">{{ money((Number(line.qty) || 0) * (Number(line.price) || 0)) }}</b>
                </div>
            </li>
        </ul>
    </div>
</template>

<style scoped>
.search {
    position: relative;
}
.found {
    position: absolute;
    inset-inline: 0;
    inset-block-start: calc(100% + 4px);
    z-index: 6;
    margin: 0;
    padding: 0;
    border: 1px solid var(--ink);
    background: var(--paper);
    list-style: none;
}
.found li + li {
    border-top: 1px solid var(--line);
}
.found button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    min-height: 48px;
    padding: 6px 10px;
    border: 0;
    background: transparent;
    color: inherit;
    font-size: 15px;
    text-align: start;
    cursor: pointer;
}
.found button:hover,
.found button:focus-visible {
    background: var(--amber-soft);
}
.none {
    padding: 12px;
}
.lines {
    margin: 0;
    padding: 0;
    list-style: none;
}
.lines > li {
    display: grid;
    gap: 12px;
    padding-block: var(--space-2);
    border-top: 1px solid var(--line);
}
.what {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
}
.what b {
    font-weight: 500;
}
.what small {
    display: flex;
    gap: 6px;
}
.numbers {
    display: grid;
    grid-template-columns: 148px minmax(80px, 1fr) minmax(80px, auto);
    align-items: center;
    gap: 8px;
}
.numbers > b {
    text-align: end;
}
@media (min-width: 1200px) {
    .lines > li {
        grid-template-columns: minmax(0, 1fr) 380px;
        align-items: center;
    }
}
</style>
