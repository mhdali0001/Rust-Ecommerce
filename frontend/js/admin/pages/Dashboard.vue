<script setup>
import { computed, ref } from 'vue';
import { Link, usePage } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import ColumnChart from '../components/ColumnChart.vue';
import DeltaValue from '../components/DeltaValue.vue';
import EmptyState from '../components/EmptyState.vue';
import LocationName from '../components/LocationName.vue';
import MoveList from '../components/MoveList.vue';
import PageHead from '../components/PageHead.vue';
import ProductThumb from '../components/ProductThumb.vue';
import ProfitValue from '../components/ProfitValue.vue';
import SplitBar from '../components/SplitBar.vue';
import { openMove } from '../lib/actions';
import { money, n, percent, usd, weekday } from '../lib/format';
import { searchProducts } from '../lib/products';

const props = defineProps({
    stock: { type: Object, required: true },
    alerts: { type: Array, required: true },
    sales: { type: Object, required: true },
    week: { type: Array, required: true },
    previousWeek: { type: Number, required: true },
    recent: { type: Array, required: true },
    products: { type: Array, required: true },
});

const page = usePage().props;
const rate = computed(() => page.settings.usd_rate);

const ACTIONS = [
    { type: 'in', icon: 'plus', title: 'إدخال بضاعة', text: 'استلام إلى أحد المقرين' },
    { type: 'out', icon: 'minus', title: 'إخراج أو بيع', text: 'مع فاتورة بيع تلقائية' },
    { type: 'transfer', icon: 'swap', title: 'نقل بين المقرين', text: 'من مقر إلى الآخر' },
    { type: 'adjust', icon: 'check', title: 'جرد وتصحيح', text: 'مطابقة العدد الفعلي' },
];

const weekTotal = computed(() => props.week.reduce((sum, day) => sum + day.total, 0));
const weekCount = computed(() => props.week.reduce((sum, day) => sum + day.n, 0));
const weekDays = computed(() => {
    const best = Math.max(...props.week.map((day) => day.total));
    return props.week.map((day) => {
        const today = day.day === page.today;
        const [, month, date] = day.day.split('-').map(Number);
        return {
            key: day.day,
            label: today ? 'اليوم' : weekday(day.day).replace(/^ال/, ''),
            title: `${weekday(day.day)} ${date}/${month}`,
            values: [day.total],
            note: `${n(day.n)} فاتورة`,
            mark: day.total > 0 && (today || day.total === best),
        };
    });
});

const gone = computed(() => props.alerts.filter((product) => product.total <= 0).length);
/** A ready list for the supplier: the contact is picked in WhatsApp. */
const orderList = computed(() => {
    const lines = props.alerts.map((p) => `• ${p.name}${p.code ? ` (${p.code})` : ''} — المتبقي ${n(p.total)}`);
    return `https://wa.me/?text=${encodeURIComponent([`قائمة طلب بضاعة — ${page.settings.shop_name}`, ...lines].join('\n'))}`;
});

// Most money tied up first; products without a cost come last.
const search = ref('');
const all = ref(false);
const capital = (p) => (p.cost === null ? null : Math.max(0, p.total) * p.cost);
const sorted = computed(() => [...props.products].sort((a, b) => (capital(b) ?? -1) - (capital(a) ?? -1) || a.name.localeCompare(b.name, 'ar')));
const costs = computed(() => {
    if (search.value.trim()) return searchProducts(sorted.value, search.value, Infinity);
    return all.value ? sorted.value : sorted.value.slice(0, 8);
});
const known = computed(() => props.stock.expected_profit + props.stock.cost);
</script>

<template>
    <PageHead title="الرئيسية" lead="نظرة سريعة على مخزون المقرين">
        <Link href="/admin/products/new" class="b"><AppIcon name="plus" /> منتج جديد</Link>
        <Link href="/admin/invoices/new" class="b primary"><AppIcon name="receipt" /> فاتورة جديدة</Link>
    </PageHead>

    <section v-if="!products.length" class="card pad row between">
        <div class="grow">
            <h2 class="h2">أهلاً بك</h2>
            <p class="muted">ابدأ بإضافة منتجاتك مع كمياتها في كل مقر، ثم سجّل كل إدخال أو إخراج أو نقل.</p>
        </div>
        <Link href="/admin/products/new" class="b primary"><AppIcon name="plus" /> أضف أول منتج</Link>
    </section>

    <section v-if="page.counts.reviews" class="note row between">
        <span class="grow">
            <b>{{ page.counts.reviews === 1 ? 'تقييم جديد' : `${n(page.counts.reviews)} تقييمات جديدة` }} بانتظار موافقتك</b>
            <small>انشر المناسب منها ليظهر في صفحة المنتج وفي نتائج Google</small>
        </span>
        <Link href="/admin/reviews" class="b sm">مراجعة</Link>
    </section>

    <section class="quick" aria-label="حركات سريعة">
        <button v-for="action in ACTIONS" :key="action.type" type="button" @click="openMove(action.type)">
            <AppIcon :name="action.icon" />
            <span><b>{{ action.title }}</b><small>{{ action.text }}</small></span>
        </button>
    </section>

    <section class="figures" aria-label="أرقام اليوم">
        <Link href="/admin/invoices" class="figure">
            <span>مبيعات اليوم</span>
            <b class="num">{{ money(sales.today.total) }}</b>
            <small>
                {{ n(sales.today.count) }} فاتورة
                <template v-if="sales.today.count && sales.today.profit_state !== 'none'">
                    · ربح <ProfitValue :value="sales.today.profit" :state="sales.today.profit_state" />
                </template>
            </small>
        </Link>
        <Link href="/admin/products" class="figure">
            <span>المنتجات</span>
            <b class="num">{{ n(stock.products) }}</b>
            <small>{{ n(stock.categories) }} فئة</small>
        </Link>
        <div v-for="place in page.locations" :key="place.id" class="figure">
            <span><LocationName :id="place.id" /></span>
            <b class="num">{{ n(stock['q' + place.id]) }}</b>
            <small>قطعة</small>
        </div>
        <a href="#costs" class="figure">
            <span>قيمة المخزون</span>
            <b class="num">{{ money(stock.value) }}</b>
            <small>{{ stock.cost > 0 ? `بالتكلفة ${stock.cost_missing ? '≈ ' : ''}${money(stock.cost)}` : 'حسب سعر البيع' }}</small>
        </a>
        <a href="#reorder" class="figure" :class="{ warn: alerts.length }">
            <span>تنبيهات</span>
            <b class="num">{{ n(alerts.length) }}</b>
            <small>{{ gone ? `${n(gone)} نفدت كمياتها` : 'لا يوجد نفاد' }}</small>
        </a>
    </section>

    <div class="two form">
        <section class="card">
            <div class="card-head">
                <h2>مبيعات آخر 7 أيام</h2>
                <Link class="link" href="/admin/reports">تقرير الأرباح</Link>
            </div>
            <div class="pad">
                <p class="week">
                    <b class="num">{{ money(weekTotal) }}</b>
                    <span class="muted">
                        {{ n(weekCount) }} فاتورة ·
                        <DeltaValue :now="weekTotal" :before="previousWeek" vs="عن الأسبوع السابق">لا مبيعات في الأسبوع السابق للمقارنة</DeltaValue>
                    </span>
                </p>
                <ColumnChart label="مبيعات آخر 7 أيام" :columns="weekDays" :series="[{ name: 'المبيعات', tone: 'good' }]" />
                <details class="more">
                    <summary>عرض الأرقام في جدول</summary>
                    <table class="table">
                        <thead><tr><th>اليوم</th><th class="c">الفواتير</th><th class="e">المبيعات</th></tr></thead>
                        <tbody>
                            <tr v-for="(day, index) in week" :key="day.day">
                                <td>{{ weekDays[index].title }}</td>
                                <td class="c num">{{ n(day.n) }}</td>
                                <td class="e num">{{ money(day.total) }}</td>
                            </tr>
                        </tbody>
                    </table>
                </details>
            </div>
        </section>

        <section class="card">
            <div class="card-head"><h2>القطع في كل مقر</h2><span class="muted num">{{ n(stock.q1 + stock.q2) }} قطعة</span></div>
            <div class="pad"><SplitBar :first="stock.q1" :second="stock.q2" :show="n" /></div>
            <template v-if="stock.cost > 0">
                <div class="card-head line"><h2>رأس المال في كل مقر</h2><span class="muted num">{{ money(stock.cost) }}</span></div>
                <div class="pad"><SplitBar :first="stock.cost1" :second="stock.cost2" :show="money" /></div>
            </template>
        </section>
    </div>

    <div class="two">
        <section id="reorder" class="card">
            <div class="card-head">
                <h2>تحتاج إعادة طلب</h2>
                <div v-if="alerts.length" class="row">
                    <a class="b sm" :href="orderList" target="_blank" rel="noopener" title="أرسل القائمة للمورد عبر واتساب"><AppIcon name="message" /> أرسل القائمة</a>
                    <Link class="link" href="/admin/products?low=1">عرض الكل</Link>
                </div>
            </div>
            <EmptyState v-if="!alerts.length" icon="ok" text="كل المنتجات بكميات جيدة" />
            <ul v-else class="list">
                <li v-for="product in alerts.slice(0, 8)" :key="product.id">
                    <ProductThumb :src="product.image" :name="product.name" />
                    <div class="grow">
                        <Link :href="'/admin/products/' + product.id" class="name">{{ product.name }}</Link>
                        <small>
                            <template v-for="(place, index) in page.locations" :key="place.id">{{ index ? ' · ' : '' }}{{ place.name }}: {{ n(product['q' + place.id]) }}</template>
                        </small>
                    </div>
                    <span class="tag" :class="product.status">{{ product.status === 'out' ? 'نفد' : `متبقي ${n(product.total)}` }}</span>
                    <button type="button" class="b icon sm" :aria-label="'إدخال كمية من ' + product.name" title="إدخال" @click="openMove('in', product.id)"><AppIcon name="plus" /></button>
                </li>
            </ul>
        </section>

        <section class="card">
            <div class="card-head"><h2>آخر الحركات</h2><Link class="link" href="/admin/log">السجل الكامل</Link></div>
            <EmptyState v-if="!recent.length" icon="history" text="لا توجد حركات بعد" />
            <MoveList v-else :moves="recent" />
        </section>
    </div>

    <section v-if="products.length" id="costs" class="card">
        <div class="card-head">
            <h2>تكلفة المنتجات</h2>
            <Link class="link num" href="/admin/settings#usd">{{ rate > 0 ? `$1 = ${money(rate)}` : 'حدّد سعر الدولار' }}</Link>
        </div>
        <div class="pad stack">
            <div class="figures">
                <div class="figure">
                    <span>رأس المال في المخزون</span>
                    <b class="num">{{ money(stock.cost) }}</b>
                    <small dir="auto">{{ rate > 0 && stock.cost > 0 ? `≈ ${usd(Math.round(stock.cost / rate))}` : 'تكلفة القطع الموجودة' }}</small>
                </div>
                <div class="figure">
                    <span>قيمتها بسعر البيع</span>
                    <b class="num">{{ money(known) }}</b>
                    <small>للمنتجات المعروفة تكلفتها</small>
                </div>
                <div class="figure">
                    <span>الربح المتوقع عند بيعها</span>
                    <b class="num"><ProfitValue :value="stock.cost > 0 ? stock.expected_profit : null" /></b>
                    <small>{{ known > 0 ? `هامش ${percent((stock.expected_profit / known) * 100)} من سعر البيع` : 'أدخل التكلفة والسعر' }}</small>
                </div>
                <Link v-if="stock.cost_missing" href="/admin/products?nc=1" class="figure warn">
                    <span>بلا تكلفة</span>
                    <b class="num">{{ n(stock.cost_missing) }} منتج</b>
                    <small>لها رصيد ولا يُعرف ربحها</small>
                </Link>
            </div>
            <input v-model="search" type="search" class="in" placeholder="ابحث عن منتج لمعرفة تكلفته" aria-label="بحث في تكلفة المنتجات" />
        </div>
        <div class="table-wrap">
            <table class="table">
                <thead>
                    <tr>
                        <th>المنتج</th>
                        <th class="c wide">الكمية</th>
                        <th class="e">تكلفة القطعة</th>
                        <th class="e wide">سعر البيع</th>
                        <th class="e wide">ربح القطعة</th>
                        <th class="e">تكلفة المخزون</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="product in costs" :key="product.id">
                        <td><Link :href="'/admin/products/' + product.id" class="name">{{ product.name }}</Link></td>
                        <td class="c num wide">{{ n(product.total) }}</td>
                        <td class="e num">
                            <template v-if="product.cost !== null">{{ money(product.cost) }}</template>
                            <Link v-else class="link" :href="'/admin/products/' + product.id">أدخلها</Link>
                            <small v-if="product.cost_usd !== null" dir="ltr">{{ usd(product.cost_usd) }}</small>
                        </td>
                        <td class="e num wide">{{ product.price > 0 ? money(product.price) : '—' }}</td>
                        <td class="e num wide"><ProfitValue :value="product.cost !== null && product.price > 0 ? product.price - product.cost : null" /></td>
                        <td class="e num"><b>{{ capital(product) === null ? '—' : money(capital(product)) }}</b></td>
                    </tr>
                    <tr v-if="!costs.length"><td colspan="6" class="muted">لا يوجد منتج بهذا الاسم</td></tr>
                </tbody>
            </table>
        </div>
        <button v-if="!search && products.length > 8" type="button" class="b ghost block" @click="all = !all">
            {{ all ? 'عرض أقل' : `عرض كل المنتجات (${n(products.length)})` }}
        </button>
    </section>
</template>

<style scoped>
p {
    margin: 0;
}
.quick {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
}
.quick button {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 64px;
    padding: 10px 16px;
    border: 1px solid var(--line-strong);
    border-radius: 0;
    background: var(--paper);
    color: var(--ink);
    text-align: start;
    cursor: pointer;
}
.quick button:hover {
    border-color: var(--ink);
    background: var(--ink);
    color: var(--ham);
}
.quick b,
.quick small {
    display: block;
}
.quick b {
    font-weight: 500;
}
.quick small {
    opacity: 0.75;
}
.week {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 16px;
    margin-bottom: var(--space-2);
}
.week b.num {
    font-size: 24px;
    font-weight: 600;
}
.card-head.line {
    border-top: 1px solid var(--line);
}
@media (max-width: 639px) {
    .quick small {
        display: none;
    }
}
@media (min-width: 1100px) {
    .quick {
        grid-template-columns: repeat(4, minmax(0, 1fr));
    }
}
</style>
