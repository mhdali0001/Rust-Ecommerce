<script setup>
import { computed } from 'vue';
import { Link, usePage } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import BrandWordmark from '../../components/BrandWordmark.vue';
import PageHead from '../components/PageHead.vue';
import ProfitValue from '../components/ProfitValue.vue';
import { act } from '../lib/actions';
import { locationName, money, n, percent, when } from '../lib/format';

const props = defineProps({
    invoice: { type: Object, required: true },
    items: { type: Array, required: true },
    /** { cost, value, state } */
    profit: { type: Object, required: true },
    shop: { type: Object, required: true },
});
const settings = usePage().props.settings;
const cancelled = computed(() => props.invoice.status === 'cancelled');
const place = computed(() => locationName(props.invoice.location_id));
const pieces = computed(() => props.items.reduce((sum, item) => sum + item.qty, 0));
const contact = computed(() => [props.shop.phone, props.shop.address].filter(Boolean).join(' · '));
const print = () => window.print();

const cancel = () =>
    act(
        'cancel-invoice',
        { id: props.invoice.id },
        {
            confirm: `إلغاء الفاتورة رقم ${props.invoice.id} وإرجاع كمياتها إلى ${place.value}؟`,
            label: 'إلغاء الفاتورة',
            danger: true,
        },
    );
</script>

<template>
    <PageHead class="no-print" :title="'فاتورة رقم ' + invoice.id" :lead="`${when(invoice.created_at)} · ${place}`">
        <Link class="b" href="/admin/invoices"><AppIcon name="back" /> الفواتير</Link>
        <button type="button" class="b primary" @click="print"><AppIcon name="printer" /> طباعة</button>
    </PageHead>

    <div class="layout">
        <article class="paper" :class="{ void: cancelled }">
            <header>
                <div>
                    <BrandWordmark class="logo" />
                    <b>{{ settings.shop_name }}</b>
                    <small v-if="contact">{{ contact }}</small>
                </div>
                <p>فاتورة بيع <b class="num">#{{ invoice.id }}</b></p>
            </header>
            <dl>
                <div><dt>التاريخ</dt><dd class="num"><bdi>{{ invoice.created_at.slice(0, 16) }}</bdi></dd></div>
                <div><dt>العميل</dt><dd>{{ invoice.customer || 'عميل نقدي' }}<small v-if="invoice.phone" dir="ltr">{{ invoice.phone }}</small></dd></div>
                <div><dt>صادرة من</dt><dd>{{ place }}</dd></div>
            </dl>
            <table>
                <thead><tr><th>المنتج</th><th class="c">الكمية</th><th class="e">السعر</th><th class="e">المجموع</th></tr></thead>
                <tbody>
                    <tr v-for="item in items" :key="item.id">
                        <td>{{ item.product_name }}<small v-if="item.product_code" dir="ltr">{{ item.product_code }}</small></td>
                        <td class="c num">{{ n(item.qty) }}</td>
                        <td class="e num">{{ money(item.price) }}</td>
                        <td class="e num"><b>{{ money(item.total) }}</b></td>
                    </tr>
                </tbody>
            </table>
            <div class="sum">
                <p><span>عدد القطع</span><b class="num">{{ n(pieces) }}</b></p>
                <template v-if="invoice.discount > 0">
                    <p><span>المجموع</span><b class="num">{{ money(invoice.subtotal) }}</b></p>
                    <p><span>الخصم</span><b class="num">{{ money(invoice.discount) }}</b></p>
                </template>
                <p class="total"><span>الإجمالي</span><b class="num">{{ money(invoice.total) }}</b></p>
            </div>
            <p v-if="invoice.note" class="remark">ملاحظة: {{ invoice.note }}</p>
            <footer v-if="shop.footer">{{ shop.footer }}</footer>
            <strong v-if="cancelled" class="stamp">ملغاة</strong>
        </article>

        <div class="stack no-print">
            <p v-if="cancelled" class="note"><AppIcon name="ban" /> أُلغيت هذه الفاتورة {{ when(invoice.cancelled_at) }} وأُرجعت كمياتها إلى المخزون.</p>
            <template v-else>
                <section class="card">
                    <div class="card-head"><h2>ملخص داخلي</h2><small class="muted">لا يُطبع ولا يراه الزبون</small></div>
                    <div class="figures inside">
                        <div class="figure"><span>التكلفة</span><b class="num">{{ profit.state === 'none' ? '—' : (profit.state === 'partial' ? '≈ ' : '') + money(profit.cost) }}</b></div>
                        <div class="figure"><span>الربح</span><b class="num"><ProfitValue :value="profit.value" :state="profit.state" /></b></div>
                        <div class="figure"><span>هامش الربح</span><b class="num">{{ profit.state === 'full' && invoice.total > 0 ? percent(Math.round((profit.value / invoice.total) * 100)) : '—' }}</b></div>
                    </div>
                    <p v-if="invoice.usd_rate !== null || profit.state !== 'full'" class="pad muted">
                        <template v-if="invoice.usd_rate !== null">التكلفة محسوبة بسعر صرف <bdi>$1 = {{ n(invoice.usd_rate) }}</bdi>. </template>
                        <template v-if="profit.state !== 'full'">بعض منتجات هذه الفاتورة بلا تكلفة معروفة: أضف تكلفة المنتج بالدولار من صفحته، ثم أكمل التكاليف من الإعدادات.</template>
                    </p>
                </section>
                <section class="card pad row between">
                    <span class="grow"><b>إلغاء الفاتورة</b><small class="muted block">تُرجَع الكميات إلى {{ place }} وتبقى الفاتورة في السجل</small></span>
                    <button type="button" class="b danger" @click="cancel"><AppIcon name="ban" /> إلغاء الفاتورة</button>
                </section>
            </template>
        </div>
    </div>
</template>

<style scoped>
.layout {
    display: grid;
    gap: var(--gap);
}
.paper {
    position: relative;
    padding: var(--space-4) var(--space-3);
    border: 1px solid var(--line);
    background: var(--paper);
}
header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    padding-bottom: var(--space-3);
    border-bottom: 3px solid var(--oud);
}
header .logo {
    display: block;
    height: 22px;
    margin-bottom: 8px;
    color: var(--oud);
}
header p {
    margin: 0;
    text-align: end;
}
header p b {
    display: block;
    font-size: 24px;
}
small,
.block {
    display: block;
    color: var(--ink-muted);
}
dl {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: var(--space-2);
    margin: var(--space-3) 0;
}
dt {
    color: var(--ink-muted);
    font-size: 13px;
}
dd {
    margin: 0;
    font-weight: 500;
}
table {
    width: 100%;
    border-collapse: collapse;
}
th {
    padding: 8px 6px;
    border-bottom: 1px solid var(--ink);
    font-size: 13px;
    font-weight: 500;
    text-align: start;
}
td {
    padding: 10px 6px;
    border-bottom: 1px solid var(--line);
}
th:first-child,
td:first-child {
    padding-inline-start: 0;
}
th:last-child,
td:last-child {
    padding-inline-end: 0;
}
.c {
    text-align: center;
}
.e {
    text-align: end;
}
.sum {
    width: min(280px, 100%);
    margin: var(--space-2) 0 0 auto;
}
[dir='rtl'] .sum {
    margin: var(--space-2) auto 0 0;
}
.sum p {
    display: flex;
    justify-content: space-between;
    margin: 0;
    padding-block: 4px;
}
.sum .total {
    margin-top: 8px;
    padding-top: 12px;
    border-top: 1px solid var(--ink);
    font-size: 20px;
}
.remark {
    margin: var(--space-3) 0 0;
}
footer {
    margin-top: var(--space-4);
    padding-top: var(--space-2);
    border-top: 1px solid var(--line);
    color: var(--ink-muted);
    font-size: 14px;
    text-align: center;
    white-space: pre-line;
}
.void > :not(.stamp) {
    opacity: 0.45;
}
.stamp {
    position: absolute;
    top: 42%;
    left: 50%;
    padding: 4px 28px;
    border: 4px solid var(--danger);
    color: var(--danger);
    font-size: 32px;
    transform: translate(-50%, -50%) rotate(-12deg);
}
.inside {
    grid-template-columns: repeat(3, minmax(0, 1fr));
    border: 0;
}
p.pad {
    margin: 0;
    font-size: 14px;
}
.note {
    margin: 0;
}
@media (min-width: 1100px) {
    .layout {
        grid-template-columns: minmax(0, 1.35fr) minmax(360px, 1fr);
        align-items: start;
    }
}
@media print {
    .layout {
        display: block;
    }
    .paper {
        padding: 0;
        border: 0;
    }
}
</style>
