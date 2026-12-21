<script setup>
import { Link, router } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import EmptyState from '../components/EmptyState.vue';
import FilterBar from '../components/FilterBar.vue';
import LocationName from '../components/LocationName.vue';
import PageHead from '../components/PageHead.vue';
import ProfitValue from '../components/ProfitValue.vue';
import { money, n, when } from '../lib/format';

const props = defineProps({
    invoices: { type: Array, required: true },
    sales: { type: Object, required: true },
    filters: { type: Object, required: true },
});
const NOTE = {
    none: 'أدخل تكلفة المنتجات لمعرفته',
    partial: 'تقريبي — بعض المنتجات بلا تكلفة',
    full: 'بعد خصم التكلفة والخصومات',
};
const filtered = Object.values(props.filters).some(Boolean);
</script>

<template>
    <PageHead title="الفواتير" lead="فواتير البيع وإجمالي المبيعات">
        <Link class="b" href="/admin/reports"><AppIcon name="chart" /> تقرير الأرباح</Link>
        <Link class="b primary" href="/admin/invoices/new"><AppIcon name="plus" /> فاتورة جديدة</Link>
    </PageHead>

    <section class="figures" aria-label="المبيعات والأرباح">
        <template v-for="(period, key) in { today: 'اليوم', month: 'هذا الشهر' }" :key="key">
            <div class="figure">
                <span>مبيعات {{ period }}</span>
                <b class="num">{{ money(sales[key].total) }}</b>
                <small>{{ n(sales[key].count) }} فاتورة · {{ n(sales[key].pieces) }} قطعة</small>
            </div>
            <div class="figure">
                <span>ربح {{ period }}</span>
                <b class="num"><ProfitValue :value="sales[key].profit" :state="sales[key].profit_state" /></b>
                <small>{{ NOTE[sales[key].profit_state] }}</small>
            </div>
        </template>
    </section>

    <FilterBar path="/admin/invoices" :filters="filters" :shown="invoices.length" placeholder="رقم الفاتورة أو اسم العميل أو الجوال أو منتج">
        <template #default="{ values }">
            <select v-model="values.loc" class="in" aria-label="المقر">
                <option value="">كل المقرات</option>
                <option v-for="place in $page.props.locations" :key="place.id" :value="String(place.id)">{{ place.name }}</option>
            </select>
            <select v-model="values.status" class="in" aria-label="الحالة">
                <option value="">كل الحالات</option>
                <option value="paid">مدفوعة</option>
                <option value="cancelled">ملغاة</option>
            </select>
        </template>
    </FilterBar>

    <section class="card">
        <EmptyState v-if="!invoices.length" icon="receipt" :text="filtered ? 'لا توجد فواتير مطابقة' : 'لا توجد فواتير بعد'" />
        <div v-else class="table-wrap">
            <table class="table">
                <thead>
                    <tr>
                        <th>الفاتورة</th>
                        <th>العميل</th>
                        <th class="wide">المقر</th>
                        <th class="c wide">القطع</th>
                        <th class="e">الإجمالي</th>
                        <th class="e wide">الربح</th>
                        <th class="c wide">الحالة</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="invoice in invoices" :key="invoice.id" :class="{ off: invoice.status === 'cancelled' }" @click="router.visit('/admin/invoices/' + invoice.id)">
                        <td class="nowrap">
                            <Link class="name num" :href="'/admin/invoices/' + invoice.id" @click.stop>#{{ invoice.id }}</Link>
                            <small class="num">{{ when(invoice.created_at) }}</small>
                        </td>
                        <td>
                            {{ invoice.customer || 'عميل نقدي' }}
                            <span v-if="invoice.status === 'cancelled'" class="tag bad narrow-only">ملغاة</span>
                        </td>
                        <td class="wide nowrap"><LocationName :id="invoice.location_id" /></td>
                        <td class="c wide num">{{ n(invoice.pieces) }}</td>
                        <td class="e num nowrap"><b>{{ money(invoice.total) }}</b></td>
                        <td class="e wide num nowrap"><ProfitValue :value="invoice.profit" :state="invoice.profit_state" /></td>
                        <td class="c wide"><span class="tag" :class="invoice.status === 'cancelled' ? 'bad' : 'ok'">{{ invoice.status === 'cancelled' ? 'ملغاة' : 'مدفوعة' }}</span></td>
                    </tr>
                </tbody>
            </table>
        </div>
    </section>
</template>

<style scoped>
tbody tr {
    cursor: pointer;
}
.tag .i {
    width: 14px;
    height: 14px;
}
@media (min-width: 900px) {
    .narrow-only {
        display: none;
    }
}
</style>
