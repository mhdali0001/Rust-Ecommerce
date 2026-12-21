<script setup>
import { computed, onMounted, reactive, ref, useTemplateRef, watch } from 'vue';
import { Link, usePage } from '@inertiajs/vue3';
import AppIcon from './AppIcon.vue';
import BaseDialog from './BaseDialog.vue';
import ProductThumb from './ProductThumb.vue';
import QtyStepper from './QtyStepper.vue';
import ScanButton from './ScanButton.vue';
import { act, toast, ui } from '../lib/actions';
import { money, n } from '../lib/format';
import { byCode, loadProducts, products, searchProducts } from '../lib/products';

const TYPES = [
    { key: 'in', icon: 'plus', label: 'إدخال' },
    { key: 'out', icon: 'minus', label: 'إخراج' },
    { key: 'transfer', icon: 'swap', label: 'نقل' },
    { key: 'adjust', icon: 'check', label: 'جرد' },
];

const locations = computed(() => usePage().props.locations);
const form = reactive({
    type: ui.move.type,
    product_id: ui.move.product,
    from_loc: 1,
    to_loc: ui.move.type === 'transfer' ? 2 : 1,
    qty: ui.move.type === 'adjust' ? '' : 1,
    price: '',
    customer: '',
    note: '',
    make_invoice: true,
});
const search = ref('');
const searchBox = useTemplateRef('searchBox');

const product = computed(() => products.value?.find((item) => item.id === form.product_id));
const found = computed(() => searchProducts(products.value, search.value, 6));
const stockAt = (location) => product.value?.[`q${location}`] ?? 0;
const sale = computed(() => form.type === 'out' && form.make_invoice);
const total = computed(() => (Number(form.price) || 0) * (Number(form.qty) || 0));

/** What the shelf will hold afterwards, or why this is not possible. */
const outcome = computed(() => {
    if (!product.value || form.qty === '') return null;
    const qty = Number(form.qty);
    if (form.type === 'in') return { text: `يصبح الرصيد ${n(stockAt(form.to_loc) + qty)}` };
    if (form.type === 'adjust') {
        const difference = qty - stockAt(form.to_loc);
        return { text: difference ? `المسجل ${n(stockAt(form.to_loc))} — الفرق ${difference > 0 ? '+' : '−'}${n(Math.abs(difference))}` : 'مطابق للمسجل' };
    }
    const left = stockAt(form.from_loc) - qty;
    return left < 0 ? { bad: true, text: `المتوفر ${n(stockAt(form.from_loc))} فقط` } : { text: `يبقى ${n(left)}` };
});
const ready = computed(() => product.value && form.qty !== '' && Number(form.qty) >= (form.type === 'adjust' ? 0 : 1) && !outcome.value?.bad);

onMounted(async () => {
    await loadProducts();
    if (!form.product_id) searchBox.value?.focus();
    // Take out from where there is something to take.
    if (product.value && !stockAt(1) && stockAt(2)) pickSide(2);
});

function pickSide(location) {
    form.from_loc = location;
    if (form.type === 'transfer') form.to_loc = location === 1 ? 2 : 1;
}
watch(product, (item) => (form.price = item?.price || ''), { immediate: true });
watch(
    () => form.type,
    (type) => {
        if (type === 'adjust') form.qty = '';
        else if (form.qty === '' || Number(form.qty) < 1) form.qty = 1;
        if (type === 'transfer' && form.from_loc === form.to_loc) form.to_loc = form.from_loc === 1 ? 2 : 1;
    },
);

function choose(item) {
    form.product_id = item.id;
    search.value = '';
}
function onCode(code) {
    const item = byCode(products.value, code);
    if (item) choose(item);
    else toast({ type: 'err', msg: `لا يوجد منتج بالكود ${code}` });
}

async function save() {
    if (!ready.value) return;
    const type = form.type;
    const data = { ...form, make_invoice: sale.value };
    if (type === 'in' || type === 'adjust') delete data.from_loc;
    if (type === 'out') delete data.to_loc;
    if (await act('move', data)) ui.move = null;
}
</script>

<template>
    <BaseDialog title="حركة مخزون" @close="ui.move = null">
        <form autocomplete="off" @submit.prevent="save">
            <div class="dlg-body">
                <div class="seg" role="radiogroup" aria-label="نوع الحركة">
                    <label v-for="type in TYPES" :key="type.key">
                        <input v-model="form.type" type="radio" name="type" :value="type.key" />
                        <span><AppIcon :name="type.icon" />{{ type.label }}</span>
                    </label>
                </div>

                <div v-if="product" class="chosen">
                    <ProductThumb :src="product.image" :name="product.name" :size="52" />
                    <div class="grow">
                        <b>{{ product.name }}</b>
                        <small class="muted">
                            <template v-for="(place, index) in locations" :key="place.id">
                                {{ index ? ' · ' : '' }}{{ place.name }} <b class="num">{{ n(stockAt(place.id)) }}</b>
                            </template>
                        </small>
                    </div>
                    <button type="button" class="b sm" @click="form.product_id = null">تغيير</button>
                </div>
                <div v-else class="f">
                    <label for="move-search">المنتج</label>
                    <div class="in-row">
                        <input
                            id="move-search"
                            ref="searchBox"
                            v-model="search"
                            type="search"
                            class="in"
                            placeholder="اكتب الاسم أو الكود"
                            enterkeyhint="search"
                            @keydown.enter.prevent="found[0] && choose(found[0])"
                        />
                        <ScanButton @code="onCode" />
                    </div>
                    <ul v-if="found.length" class="found">
                        <li v-for="item in found" :key="item.id">
                            <button type="button" @click="choose(item)">
                                <ProductThumb :src="item.image" :name="item.name" :size="36" />
                                <span class="grow">{{ item.name }}</span>
                                <span class="num muted">{{ n(item.total) }}</span>
                            </button>
                        </li>
                    </ul>
                    <small v-else-if="products === null">جارٍ تحميل المنتجات…</small>
                    <small v-else-if="search">لا يوجد منتج بهذا الاسم أو الكود</small>
                </div>

                <div class="fields cols">
                    <div v-if="form.type === 'out' || form.type === 'transfer'" class="f">
                        <label for="move-from">من</label>
                        <select id="move-from" class="in" :value="form.from_loc" @change="pickSide(Number($event.target.value))">
                            <option v-for="place in locations" :key="place.id" :value="place.id">{{ place.name }}</option>
                        </select>
                    </div>
                    <div v-if="form.type !== 'out'" class="f">
                        <label for="move-to">{{ form.type === 'adjust' ? 'المقر الذي عددته' : 'إلى' }}</label>
                        <select id="move-to" v-model="form.to_loc" class="in" :disabled="form.type === 'transfer'">
                            <option v-for="place in locations" :key="place.id" :value="place.id">{{ place.name }}</option>
                        </select>
                    </div>
                    <div class="f">
                        <label for="move-qty">{{ form.type === 'adjust' ? 'العدد الفعلي' : 'الكمية' }}</label>
                        <QtyStepper id="move-qty" v-model="form.qty" :min="form.type === 'adjust' ? 0 : 1" />
                        <small v-if="outcome" aria-live="polite" :class="{ 'bad-text': outcome.bad }">{{ outcome.text }}</small>
                    </div>
                    <div class="f" :class="{ full: form.type === 'transfer' }">
                        <label for="move-note">ملاحظة <span class="muted">(اختياري)</span></label>
                        <input id="move-note" v-model="form.note" class="in" maxlength="200" placeholder="بيع، تالف، هدية…" />
                    </div>
                </div>

                <fieldset v-if="form.type === 'out'" class="sale">
                    <label class="check"><input v-model="form.make_invoice" type="checkbox" /> <b>إنشاء فاتورة بيع</b></label>
                    <div v-if="form.make_invoice" class="fields cols">
                        <div class="f">
                            <label for="move-price">سعر القطعة</label>
                            <input id="move-price" v-model="form.price" type="number" class="in" min="0" step="0.01" inputmode="decimal" />
                        </div>
                        <div class="f">
                            <label for="move-customer">العميل <span class="muted">(اختياري)</span></label>
                            <input id="move-customer" v-model="form.customer" class="in" maxlength="100" />
                        </div>
                    </div>
                    <p v-if="form.make_invoice" class="row between">
                        <span>إجمالي الفاتورة <b>{{ money(total) }}</b></span>
                        <Link class="link" :href="'/admin/invoices/new' + (form.product_id ? '?product=' + form.product_id : '')" @click="ui.move = null">
                            فاتورة بعدة منتجات
                        </Link>
                    </p>
                </fieldset>
            </div>
            <div class="dlg-foot">
                <button type="submit" class="b primary" :disabled="!ready || ui.busy">
                    <AppIcon name="ok" /> {{ sale ? 'بيع وإنشاء الفاتورة' : 'حفظ الحركة' }}
                </button>
                <button type="button" class="b" @click="ui.move = null">إلغاء</button>
            </div>
        </form>
    </BaseDialog>
</template>

<style scoped>
.chosen {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px;
    border: 1px solid var(--line-strong);
    background: var(--paper);
}
.chosen small {
    display: block;
}
.found {
    margin: 0;
    padding: 0;
    border: 1px solid var(--line-strong);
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
    padding: 6px 10px;
    border: 0;
    background: transparent;
    color: inherit;
    text-align: start;
    cursor: pointer;
}
.found button:hover,
.found button:focus-visible {
    background: var(--amber-soft);
}
.sale {
    display: grid;
    gap: 12px;
    margin: 0;
    padding: var(--space-2);
    border: 1px solid var(--line);
    background: var(--ham-raised);
}
.sale p {
    margin: 0;
}
</style>
