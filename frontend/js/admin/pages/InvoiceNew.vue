<script setup>
import { computed, reactive, ref } from 'vue';
import { Link } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import EmptyState from '../components/EmptyState.vue';
import LineItems from '../components/LineItems.vue';
import PageHead from '../components/PageHead.vue';
import { act, ui } from '../lib/actions';
import { money } from '../lib/format';

const props = defineProps({
    products: { type: Array, required: true },
    product: { type: Number, default: null },
});

const place = ref(1);
const lines = ref([]);
const form = reactive({ customer: '', phone: '', note: '', discount: '' });

const subtotal = computed(() => lines.value.reduce((sum, line) => sum + (Number(line.qty) || 0) * (Number(line.price) || 0), 0));
const total = computed(() => subtotal.value - (Number(form.discount) || 0));
/** Why the invoice cannot be saved yet. */
const problem = computed(() => {
    if (!lines.value.length) return 'أضف منتجاً واحداً على الأقل';
    const short = lines.value.find((line) => Number(line.qty) > line.product[`q${place.value}`]);
    if (short) return `الكمية المتوفرة من «${short.product.name}» لا تكفي في هذا المقر`;
    if (lines.value.some((line) => !(Number(line.qty) >= 1))) return 'أدخل كمية كل منتج';
    if (total.value < 0) return 'الخصم أكبر من المجموع';
    return null;
});

const save = () =>
    !problem.value &&
    act('create-invoice', {
        ...form,
        location_id: place.value,
        items: lines.value.map((line) => ({ product_id: line.product.id, qty: line.qty, price: line.price || 0 })),
    });
</script>

<template>
    <PageHead title="فاتورة جديدة" lead="تُخصم الكميات من المقر المحدد عند الحفظ">
        <Link class="b" href="/admin/invoices"><AppIcon name="back" /> الفواتير</Link>
    </PageHead>

    <section v-if="!products.length" class="card">
        <EmptyState icon="box" text="أضف منتجات أولاً لتتمكن من إنشاء فاتورة">
            <Link class="b primary" href="/admin/products/new"><AppIcon name="plus" /> إضافة منتج</Link>
        </EmptyState>
    </section>
    <form v-else class="two form" autocomplete="off" @submit.prevent="save">
        <section class="card pad"><LineItems v-model:lines="lines" v-model:place="place" :products="products" :first="props.product" /></section>

        <div class="stack">
            <section class="card pad">
                <h2 class="h2">العميل <span class="muted">(اختياري)</span></h2>
                <div class="fields cols">
                    <div class="f"><label for="customer">الاسم</label><input id="customer" v-model="form.customer" class="in" maxlength="100" /></div>
                    <div class="f"><label for="phone">الجوال</label><input id="phone" v-model="form.phone" type="tel" class="in" maxlength="30" dir="ltr" inputmode="tel" /></div>
                    <div class="f full"><label for="note">ملاحظة</label><input id="note" v-model="form.note" class="in" maxlength="255" placeholder="تغليف هدية، توصيل" /></div>
                </div>
            </section>
            <section class="card pad sum">
                <p><span>المجموع</span><b class="num">{{ money(subtotal) }}</b></p>
                <p><label for="discount">الخصم</label><input id="discount" v-model="form.discount" type="number" class="in" min="0" step="0.01" inputmode="decimal" placeholder="0" /></p>
                <p class="total"><span>الإجمالي</span><b class="num">{{ money(Math.max(0, total)) }}</b></p>
                <button type="submit" class="b primary block" :disabled="Boolean(problem) || ui.busy"><AppIcon name="ok" /> حفظ الفاتورة</button>
                <small aria-live="polite" class="muted">{{ problem }}</small>
            </section>
        </div>
    </form>
</template>

<style scoped>
.sum {
    display: grid;
    gap: 12px;
}
.sum p {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    margin: 0;
}
.sum .in {
    width: 140px;
    text-align: end;
}
.total {
    padding-top: 12px;
    border-top: 1px solid var(--line-strong);
    font-size: 20px;
}
@media (min-width: 900px) {
    .stack {
        position: sticky;
        top: var(--space-3);
    }
}
</style>
