<script setup>
import { computed } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import ColumnChart from '../components/ColumnChart.vue';
import DeltaValue from '../components/DeltaValue.vue';
import EmptyState from '../components/EmptyState.vue';
import LocationName from '../components/LocationName.vue';
import PageHead from '../components/PageHead.vue';
import ProfitValue from '../components/ProfitValue.vue';
import RankList from '../components/RankList.vue';
import { filter } from '../lib/actions';
import { locationName, money, n, percent } from '../lib/format';

const props = defineProps({
    totals: { type: Object, required: true },
    previous: { type: Object, required: true },
    years: { type: Array, required: true },
    breakdown: { type: Object, required: true },
    /** The month whose details are shown (2026-12), or null for the whole period. */
    selected: { type: String, default: null },
    months: { type: Array, required: true },
    range: { type: Object, required: true },
});
const print = () => window.print();
const PERIODS = { 3: '3 أشهر', 6: '6 أشهر', 12: '12 شهراً', 24: '24 شهراً' };
const NOTE = { none: 'أدخل تكلفة المنتجات لمعرفته', partial: 'تقريبي — بعض المنتجات بلا تكلفة' };

const hasData = computed(() => props.totals.n > 0 || props.totals.expenses > 0);
const period = computed(() => [props.months[0], props.months.at(-1)].map((month) => month.name).join(' — '));
const best = computed(() => props.months.reduce((top, month) => ((month.profit ?? 0) > (top?.profit ?? 0) ? month : top), null));
const chart = computed(() =>
    props.months.map((month) => ({
        key: month.ym,
        label: `${Number(month.ym.slice(5))}/${month.ym.slice(2, 4)}`,
        title: month.name,
        values: [month.sales, month.n ? month.profit : null],
        note: `${n(month.n)} فاتورة${month.state === 'partial' ? ' · الربح تقريبي' : ''}`,
        disabled: !month.n,
    })),
);
/** Newest first, each with the month before it. */
const table = computed(() => props.months.map((month, index) => ({ ...month, before: props.months[index - 1] })).reverse());
const about = (state) => (state === 'partial' ? '≈ ' : '');
const netState = (state) => (state === 'empty' ? 'full' : state);

const go = (key) => filter('/admin/reports', { r: key });
const pick = (ym) =>
    router.get('/admin/reports', { r: props.range.key, ...(ym && ym !== props.selected ? { m: ym } : {}) }, { preserveState: true, preserveScroll: true });

const selectedName = computed(() => props.months.find((month) => month.ym === props.selected)?.name ?? props.range.label);
const placeSales = computed(() => props.breakdown.locs.reduce((sum, place) => sum + place.sales, 0));
const topProducts = computed(() => props.breakdown.products.filter((item) => item.profit !== null).slice(0, 8));
const topCategories = computed(() => props.breakdown.cats.filter((item) => item.profit !== null));
const placeId = (place) => (props.breakdown.locs.length ? null : null) ?? [1, 2].find((id) => locationName(id) === place.name) ?? null;
</script>

<template>
    <PageHead title="تقرير الأرباح" :lead="`${range.label} · ${period}`">
        <Link class="b" href="/admin/expenses"><AppIcon name="wallet" /> المصاريف</Link>
        <button type="button" class="b" @click="print"><AppIcon name="printer" /> طباعة</button>
        <a class="b" :href="'/admin/export/report.csv?r=' + range.key" download><AppIcon name="download" /> تصدير Excel</a>
    </PageHead>

    <section class="row no-print" aria-label="الفترة">
        <div class="seg periods" role="radiogroup" aria-label="الفترة">
            <label v-for="(text, key) in PERIODS" :key="key">
                <input type="radio" name="period" :value="key" :checked="range.key === key" @change="go(key)" /><span>{{ text }}</span>
            </label>
        </div>
        <select class="in year" aria-label="سنة كاملة" :value="range.key.startsWith('y') ? range.key : ''" @change="go($event.target.value || '12')">
            <option value="">سنة كاملة</option>
            <option v-for="year in years" :key="year" :value="'y' + year">سنة {{ year }}</option>
        </select>
    </section>

    <section v-if="!hasData" class="card">
        <EmptyState icon="chart" :text="'لا توجد مبيعات في ' + range.label">
            <Link class="b primary" href="/admin/invoices/new"><AppIcon name="plus" /> فاتورة جديدة</Link>
        </EmptyState>
    </section>
    <template v-else>
        <section class="figures" aria-label="أرقام الفترة">
            <div class="figure">
                <span>المبيعات</span>
                <b class="num">{{ money(totals.sales) }}</b>
                <small><DeltaValue :now="totals.sales" :before="previous.n ? previous.sales : null" vs="عن الفترة السابقة">{{ n(totals.n) }} فاتورة</DeltaValue></small>
            </div>
            <div class="figure">
                <span>ربح المبيعات</span>
                <b class="num"><ProfitValue :value="totals.profit" :state="totals.state" /></b>
                <small>{{ totals.margin === null ? NOTE[totals.state] : `هامش ${about(totals.state)}${percent(totals.margin)} بعد التكلفة والخصومات` }}</small>
            </div>
            <Link class="figure" href="/admin/expenses">
                <span>المصاريف</span>
                <b class="num">{{ money(totals.expenses) }}</b>
                <small>
                    <DeltaValue :now="totals.expenses" :before="previous.expenses || null" vs="عن الفترة السابقة" :up-is-good="false">
                        {{ totals.expenses > 0 ? 'إيجار، رواتب، كهرباء' : 'أضفها ليظهر الصافي الحقيقي' }}
                    </DeltaValue>
                </small>
            </Link>
            <div class="figure">
                <span>الصافي بعد المصاريف</span>
                <b class="num"><ProfitValue :value="totals.net" :state="netState(totals.state)" /></b>
                <small><DeltaValue :now="totals.net" :before="previous.net" vs="عن الفترة السابقة">{{ totals.net === null ? NOTE[totals.state] : 'ربح المبيعات ناقص المصاريف' }}</DeltaValue></small>
            </div>
        </section>

        <section class="card">
            <div class="card-head">
                <h2>المبيعات والربح شهرياً</h2>
                <small v-if="best && best.profit > 0" class="muted">أفضل شهر: {{ best.name }} بربح {{ about(best.state) }}{{ money(best.profit) }}</small>
            </div>
            <div class="pad">
                <ColumnChart
                    label="المبيعات والربح لكل شهر. القيم نفسها في جدول تفاصيل الأشهر."
                    :columns="chart"
                    :series="[{ name: 'المبيعات', tone: 'context' }, { name: 'الربح', tone: 'good' }]"
                    :selected="selected"
                    pick
                    @pick="pick"
                />
                <p class="muted hint no-print">اضغط على شهر لعرض مصادر ربحه أدناه.</p>
            </div>
        </section>

        <section class="card">
            <div class="card-head">
                <h2>تفاصيل الأشهر</h2>
                <small v-if="totals.state === 'partial'" class="muted">≈ تقريبي: بعض المنتجات المباعة بلا تكلفة مسجلة</small>
            </div>
            <div class="table-wrap">
                <table class="table">
                    <thead>
                        <tr>
                            <th>الشهر</th>
                            <th class="c wide">الفواتير</th>
                            <th class="c wide">القطع</th>
                            <th class="e">المبيعات</th>
                            <th class="e wide">الخصومات</th>
                            <th class="e wide">التكلفة</th>
                            <th class="e">الربح</th>
                            <th class="c wide">الهامش</th>
                            <th class="e wide">المصاريف</th>
                            <th class="e">الصافي</th>
                            <th class="c wide">عن الشهر السابق</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="month in table" :key="month.ym" :class="{ off: !month.n, on: month.ym === selected }">
                            <td class="nowrap">
                                <button v-if="month.n" type="button" class="name plain" @click="pick(month.ym)">{{ month.name }}</button>
                                <template v-else>{{ month.name }}</template>
                                <small v-if="month.current">جارٍ</small>
                            </td>
                            <td class="c wide num">{{ n(month.n) }}</td>
                            <td class="c wide num">{{ month.n ? n(month.pieces) : '—' }}</td>
                            <td class="e num nowrap">{{ month.n ? money(month.sales) : '—' }}</td>
                            <td class="e wide num nowrap">{{ month.disc > 0 ? money(month.disc) : '—' }}</td>
                            <td class="e wide num nowrap">{{ month.cost > 0 ? about(month.state) + money(month.cost) : '—' }}</td>
                            <td class="e num nowrap"><ProfitValue v-if="month.n" :value="month.profit" :state="month.state" /><template v-else>—</template></td>
                            <td class="c wide num nowrap">{{ month.margin === null ? '—' : about(month.state) + percent(month.margin) }}</td>
                            <td class="e wide num nowrap">
                                <Link v-if="month.expenses > 0" class="name" :href="'/admin/expenses?m=' + month.ym">{{ money(month.expenses) }}</Link><template v-else>—</template>
                            </td>
                            <td class="e num nowrap"><ProfitValue v-if="month.n || month.expenses" :value="month.net" :state="netState(month.state)" /><template v-else>—</template></td>
                            <td class="c wide num"><DeltaValue :now="month.n ? month.profit : null" :before="month.before?.n ? month.before.profit : null">—</DeltaValue></td>
                        </tr>
                    </tbody>
                    <tfoot>
                        <tr>
                            <td>المجموع</td>
                            <td class="c wide num">{{ n(totals.n) }}</td>
                            <td class="c wide num">{{ n(totals.pieces) }}</td>
                            <td class="e num nowrap">{{ money(totals.sales) }}</td>
                            <td class="e wide num nowrap">{{ totals.disc > 0 ? money(totals.disc) : '—' }}</td>
                            <td class="e wide num nowrap">{{ totals.cost > 0 ? about(totals.state) + money(totals.cost) : '—' }}</td>
                            <td class="e num nowrap"><ProfitValue :value="totals.profit" :state="totals.state" /></td>
                            <td class="c wide num nowrap">{{ totals.margin === null ? '—' : about(totals.state) + percent(totals.margin) }}</td>
                            <td class="e wide num nowrap">{{ totals.expenses > 0 ? money(totals.expenses) : '—' }}</td>
                            <td class="e num nowrap"><ProfitValue :value="totals.net" :state="netState(totals.state)" /></td>
                            <td class="wide"></td>
                        </tr>
                    </tfoot>
                </table>
            </div>
        </section>

        <div class="row between sources">
            <h2>مصادر الربح: {{ selectedName }}</h2>
            <button v-if="selected" type="button" class="b sm no-print" @click="pick(null)"><AppIcon name="x" /> الفترة كاملة</button>
        </div>
        <div v-if="breakdown.missing_lines" class="note">
            <AppIcon name="alert" />
            <span>
                <b>مبيعات بقيمة {{ money(breakdown.missing_sales) }} بلا تكلفة مسجلة ({{ n(breakdown.missing_lines) }} بند)</b>
                <small>الربح المعروض لا يشملها، لذلك هو تقريبي. أدخل تكلفة القطعة في صفحة كل منتج.</small>
            </span>
        </div>
        <section v-if="breakdown.locs.length" class="figures">
            <div v-for="place in breakdown.locs" :key="place.name" class="figure">
                <span><LocationName v-if="placeId(place)" :id="placeId(place)" /><template v-else>{{ place.name }}</template></span>
                <b class="num"><ProfitValue :value="place.profit" :state="place.state" /></b>
                <small>من مبيعات {{ money(place.sales) }} · {{ n(place.n) }} فاتورة · {{ percent(Math.round((place.sales / (placeSales || 1)) * 100)) }} من المبيعات</small>
            </div>
        </section>
        <div class="two">
            <section class="card">
                <div class="card-head"><h2>الأعلى ربحاً</h2><small class="muted">قبل خصومات الفواتير</small></div>
                <EmptyState v-if="!topProducts.length" icon="coins" text="أدخل تكلفة المنتجات لمعرفة أرباحها" />
                <RankList v-else :items="topProducts" :value="(item) => item.profit">
                    <template #name="{ item }"><Link v-if="item.pid" class="name" :href="'/admin/products/' + item.pid">{{ item.name }}</Link><template v-else>{{ item.name }}</template></template>
                    <template #amount="{ item }"><ProfitValue :value="item.profit" :state="item.state" /></template>
                    <template #more="{ item }">{{ n(item.qty) }} قطعة · مبيعات {{ money(item.sales) }}</template>
                </RankList>
            </section>
            <section class="card">
                <div class="card-head"><h2>الربح حسب الفئة</h2><small class="muted">قبل خصومات الفواتير</small></div>
                <EmptyState v-if="!topCategories.length" icon="tag" text="لا توجد بيانات تكلفة كافية" />
                <RankList v-else :items="topCategories" :value="(item) => item.profit">
                    <template #amount="{ item }"><ProfitValue :value="item.profit" :state="item.state" /></template>
                    <template #more="{ item }">{{ n(item.qty) }} قطعة · مبيعات {{ money(item.sales) }}</template>
                </RankList>
            </section>
        </div>
    </template>
</template>

<style scoped>
.periods {
    flex: 1;
    max-width: 460px;
}
.year {
    width: auto;
}
.hint {
    margin: 0;
    font-size: 14px;
}
.plain {
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
}
tr.on {
    background: var(--amber-soft);
}
.sources {
    margin-top: var(--space-2);
}
.sources h2 {
    font-family: inherit;
    font-size: 20px;
    font-weight: 600;
}
</style>
