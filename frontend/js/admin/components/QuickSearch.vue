<script setup>
import { computed, nextTick, onMounted, ref, useTemplateRef, watch } from 'vue';
import { router } from '@inertiajs/vue3';
import AppIcon from './AppIcon.vue';
import BaseDialog from './BaseDialog.vue';
import ProductThumb from './ProductThumb.vue';
import ScanButton from './ScanButton.vue';
import { openMove, ui } from '../lib/actions';
import { n, normalize } from '../lib/format';
import { loadProducts, products, searchProducts } from '../lib/products';

const PLACES = [
    { text: 'فاتورة جديدة', icon: 'receipt', href: '/admin/invoices/new' },
    { text: 'إدخال بضاعة', icon: 'plus', run: () => openMove('in') },
    { text: 'إخراج أو بيع', icon: 'minus', run: () => openMove('out') },
    { text: 'نقل بين المقرين', icon: 'swap', run: () => openMove('transfer') },
    { text: 'جرد وتصحيح', icon: 'check', run: () => openMove('adjust') },
    { text: 'منتج جديد', icon: 'box', href: '/admin/products/new' },
    { text: 'المنتجات', icon: 'box', href: '/admin/products' },
    { text: 'الفواتير', icon: 'receipt', href: '/admin/invoices' },
    { text: 'تقرير الأرباح', icon: 'chart', href: '/admin/reports' },
    { text: 'المصاريف', icon: 'wallet', href: '/admin/expenses' },
    { text: 'التقييمات', icon: 'star', href: '/admin/reviews' },
    { text: 'الأرشيف', icon: 'archive', href: '/admin/archive' },
    { text: 'الفئات', icon: 'tag', href: '/admin/categories' },
    { text: 'سجل الحركات', icon: 'history', href: '/admin/log' },
    { text: 'الإعدادات وسعر الدولار', icon: 'settings', href: '/admin/settings' },
];

const text = ref('');
const active = ref(0);
const box = useTemplateRef('box');
const list = useTemplateRef('list');

const results = computed(() => {
    const query = normalize(text.value);
    if (!query) return PLACES.slice(0, 7);
    const out = searchProducts(products.value, text.value, 8).map((p) => ({
        text: p.name,
        hint: `${n(p.total)} قطعة`,
        product: p,
        href: `/admin/products/${p.id}`,
    }));
    const number = query.replace(/^#/, '');
    if (/^\d{1,9}$/.test(number)) out.push({ text: `الفاتورة رقم ${number}`, icon: 'receipt', href: `/admin/invoices/${number}` });
    out.push(...PLACES.filter((place) => normalize(place.text).includes(query)).slice(0, 4));
    out.push({ text: `ابحث في الفواتير عن «${text.value.trim()}»`, icon: 'search', href: `/admin/invoices?q=${encodeURIComponent(text.value.trim())}` });
    return out;
});
watch(results, () => (active.value = 0));

onMounted(() => {
    loadProducts();
    box.value.focus();
});

function go(item) {
    if (!item) return;
    ui.search = false;
    if (item.run) item.run();
    else router.visit(item.href);
}
async function move(by) {
    active.value = (active.value + by + results.value.length) % results.value.length;
    await nextTick();
    list.value.children[active.value]?.scrollIntoView({ block: 'nearest' });
}
</script>

<template>
    <BaseDialog @close="ui.search = false">
        <div class="top">
            <input
                ref="box"
                v-model="text"
                type="search"
                class="in"
                placeholder="منتج، رقم فاتورة، أو قسم"
                aria-label="بحث سريع"
                role="combobox"
                aria-expanded="true"
                aria-controls="search-results"
                :aria-activedescendant="'search-' + active"
                autocomplete="off"
                enterkeyhint="go"
                @keydown.down.prevent="move(1)"
                @keydown.up.prevent="move(-1)"
                @keydown.enter.prevent="go(results[active])"
            />
            <ScanButton @code="text = $event" />
            <button type="button" class="b icon ghost" aria-label="إغلاق" @click="ui.search = false"><AppIcon name="x" /></button>
        </div>
        <ul id="search-results" ref="list" role="listbox" aria-label="النتائج">
            <li
                v-for="(item, index) in results"
                :id="'search-' + index"
                :key="item.text + index"
                role="option"
                :aria-selected="index === active"
                @mousemove="active = index"
                @click="go(item)"
            >
                <ProductThumb v-if="item.product" :src="item.product.image" :name="item.text" :size="32" />
                <AppIcon v-else :name="item.icon" />
                <span class="grow">{{ item.text }}</span>
                <small v-if="item.hint" class="muted num">{{ item.hint }}</small>
            </li>
        </ul>
    </BaseDialog>
</template>

<style scoped>
.top {
    display: flex;
    gap: 8px;
    padding: 12px;
    border-bottom: 1px solid var(--line);
}
ul {
    max-height: min(56dvh, 460px);
    margin: 0;
    padding: 0;
    overflow-y: auto;
    list-style: none;
}
li {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 48px;
    padding: 6px 16px;
    cursor: pointer;
}
li[aria-selected='true'] {
    background: var(--amber-soft);
}
</style>
