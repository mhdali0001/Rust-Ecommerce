<script setup>
import { computed, reactive, ref, watch } from 'vue';
import { Link, router, usePage } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import BaseDialog from '../components/BaseDialog.vue';
import EmptyState from '../components/EmptyState.vue';
import LocationName from '../components/LocationName.vue';
import PageHead from '../components/PageHead.vue';
import ProductThumb from '../components/ProductThumb.vue';
import ScanButton from '../components/ScanButton.vue';
import { act, openMove } from '../lib/actions';
import { money, n, normalize, usd } from '../lib/format';

const props = defineProps({ products: { type: Array, required: true } });
const page = usePage();
const locations = page.props.locations;

const EMPTY = { q: '', category: '', place: '', status: '', shown: '', missing: '', sort: '' };
/** The filters live in the address, so going back from a product keeps them. */
function fromAddress() {
    const query = new URLSearchParams(page.url.split('?')[1] ?? '');
    const out = { ...EMPTY };
    for (const key in out) out[key] = query.get(key) ?? '';
    if (query.has('low')) out.status = 'alert';
    if (query.has('nc')) out.missing = 'cost';
    return out;
}
const filters = reactive(fromAddress());
const open = ref(false);
const chosen = computed(() => Object.entries(filters).filter(([key, value]) => value && key !== 'q' && key !== 'sort').length);
const reset = () => Object.assign(filters, EMPTY);

let timer;
watch(filters, () => {
    clearTimeout(timer);
    timer = setTimeout(() => {
        const query = new URLSearchParams(Object.entries(filters).filter(([, value]) => value));
        const url = page.url.split('?')[0] + (query.size ? `?${query}` : '');
        if (url !== page.url) router.replace({ url, preserveState: true, preserveScroll: true });
    }, 300);
});

const lacks = {
    image: (p) => !p.image,
    cost: (p) => p.cost === null && p.cost_usd === null,
    price: (p) => p.price <= 0,
    description: (p) => !p.has_description,
    code: (p) => !p.code,
};
const STATUS = {
    alert: { label: 'تحتاج إعادة طلب', test: (p) => p.status !== 'ok' },
    low: { label: 'كمية منخفضة', test: (p) => p.status === 'low' },
    out: { label: 'نفدت الكمية', test: (p) => p.status === 'out' },
    ok: { label: 'كمية جيدة', test: (p) => p.status === 'ok' },
};
const SHOWN = {
    shown: { label: 'ظاهر للزبائن', test: (p) => p.public },
    hidden: { label: 'مخفي عن الزبائن', test: (p) => !p.public },
    popular: { label: 'الأكثر رواجاً', test: (p) => p.featured },
};
const MISSING = {
    cost: { label: 'بلا تكلفة', test: lacks.cost },
    image: { label: 'بلا صورة', test: lacks.image },
    price: { label: 'بلا سعر', test: lacks.price },
    description: { label: 'بلا وصف', test: lacks.description },
    code: { label: 'بلا كود', test: lacks.code },
};
const PLACE = { 1: (p) => p.q1 > 0, 2: (p) => p.q2 > 0, both: (p) => p.q1 > 0 && p.q2 > 0 };
const SORT = {
    new: (a, b) => b.id - a.id,
    few: (a, b) => a.total - b.total,
    many: (a, b) => b.total - a.total,
    dear: (a, b) => b.price - a.price,
    cheap: (a, b) => a.price - b.price,
};
const count = (test) => n(props.products.filter(test).length);

const categories = computed(() => [...new Set(props.products.map((p) => p.category).filter(Boolean))].sort((a, b) => a.localeCompare(b, 'ar')));
const uncategorised = computed(() => props.products.some((p) => !p.category));

const rows = computed(() => {
    const words = normalize(filters.q).split(/\s+/).filter(Boolean);
    const list = props.products.filter(
        (p) =>
            words.every((word) => normalize(`${p.name} ${p.code ?? ''} ${p.category ?? ''}`).includes(word)) &&
            (!filters.category || (filters.category === '-' ? !p.category : p.category === filters.category)) &&
            (PLACE[filters.place]?.(p) ?? true) &&
            (STATUS[filters.status]?.test(p) ?? true) &&
            (SHOWN[filters.shown]?.test(p) ?? true) &&
            (MISSING[filters.missing]?.test(p) ?? true),
    );
    return SORT[filters.sort] ? list.sort(SORT[filters.sort]) : list;
});


/** The product whose actions are open on a phone. */
const sheet = ref(null);
function move(type) {
    const id = sheet.value.id;
    sheet.value = null;
    openMove(type, id);
}
function archive() {
    const { id, name, total } = sheet.value;
    sheet.value = null;
    const stock = total > 0 ? `، ورصيده (${n(total)}) لا يدخل في حسابات المخزون حتى تستعيده` : '';
    act('archive-product', { id }, { confirm: `أرشفة «${name}»؟ يختفي من المتجر والقوائم ويبقى تاريخه${stock}.`, label: 'أرشفة' });
}
</script>

<template>
    <PageHead title="المنتجات" :lead="`${n(products.length)} منتج في المخزون`">
        <Link href="/admin/categories" class="b"><AppIcon name="tag" /> الفئات</Link>
        <a href="/admin/export/stock.csv" class="b" download><AppIcon name="download" /> تصدير Excel</a>
        <Link href="/admin/products/new" class="b primary"><AppIcon name="plus" /> منتج جديد</Link>
    </PageHead>

    <section v-if="!products.length" class="card">
        <EmptyState icon="box" text="لم تُضف أي منتجات بعد">
            <Link href="/admin/products/new" class="b primary"><AppIcon name="plus" /> أضف أول منتج</Link>
        </EmptyState>
    </section>
    <template v-else>
        <section class="card tools" aria-label="بحث وتصفية">
            <div class="in-row">
                <input v-model="filters.q" type="search" class="in" enterkeyhint="search" autocomplete="off" placeholder="ابحث بالاسم أو الكود أو الفئة" aria-label="بحث في المنتجات" />
                <ScanButton @code="filters.q = $event" />
                <button type="button" class="b toggle" :aria-expanded="open" @click="open = !open">
                    <AppIcon name="settings" /> تصفية <b v-if="chosen" class="num">{{ chosen }}</b>
                </button>
            </div>
            <div class="filters" :class="{ open }">
                <select v-model="filters.category" class="in" aria-label="الفئة">
                    <option value="">كل الفئات</option>
                    <option v-for="name in categories" :key="name" :value="name">{{ name }}</option>
                    <option v-if="uncategorised" value="-">بدون فئة</option>
                </select>
                <select v-model="filters.place" class="in" aria-label="أين يتوفر المنتج">
                    <option value="">كل المقرات</option>
                    <option v-for="place in locations" :key="place.id" :value="String(place.id)">متوفر في {{ place.name }}</option>
                    <option value="both">متوفر في المقرين</option>
                </select>
                <select v-model="filters.status" class="in" aria-label="حالة المخزون">
                    <option value="">كل الحالات</option>
                    <option v-for="(item, key) in STATUS" :key="key" :value="key">{{ item.label }} ({{ count(item.test) }})</option>
                </select>
                <select v-model="filters.shown" class="in" aria-label="الظهور في المتجر">
                    <option value="">الظاهر والمخفي</option>
                    <option v-for="(item, key) in SHOWN" :key="key" :value="key">{{ item.label }} ({{ count(item.test) }})</option>
                </select>
                <select v-model="filters.missing" class="in" aria-label="بيانات ناقصة">
                    <option value="">كل البيانات</option>
                    <option v-for="(item, key) in MISSING" :key="key" :value="key">{{ item.label }} ({{ count(item.test) }})</option>
                </select>
                <select v-model="filters.sort" class="in" aria-label="الترتيب">
                    <option value="">الترتيب: الاسم</option>
                    <option value="new">الأحدث إضافة</option>
                    <option value="few">الأقل كمية</option>
                    <option value="many">الأكثر كمية</option>
                    <option value="dear">الأعلى سعراً</option>
                    <option value="cheap">الأقل سعراً</option>
                </select>
            </div>
            <p class="row between muted" role="status">
                <span class="num">{{ rows.length === products.length ? `${n(rows.length)} منتج` :`${n(rows.length)} من ${n(products.length)}` }}</span>
                <button v-if="chosen || filters.q" type="button" class="link" @click="reset">مسح التصفية</button>
            </p>
        </section>

        <section class="card">
            <EmptyState v-if="!rows.length" icon="search" text="لا توجد نتائج مطابقة" />
            <div v-else class="table-wrap">
                <table class="table">
                    <thead>
                        <tr>
                            <th>المنتج</th>
                            <th class="wide">الفئة</th>
                            <th class="wide">السعر والتكلفة</th>
                            <th v-for="place in locations" :key="place.id" class="c wide"><LocationName :id="place.id" /></th>
                            <th class="c">الإجمالي</th>
                            <th class="e"><span class="visually-hidden">إجراءات</span></th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="product in rows" :key="product.id">
                            <td>
                                <div class="product">
                                    <ProductThumb :src="product.image" :full="product.full" :name="product.name" />
                                    <div>
                                        <Link :href="'/admin/products/' + product.id" class="name">{{ product.name }}</Link>
                                        <span v-if="!product.public" class="tag off" title="لا يظهر في المتجر">مخفي</span>
                                        <small v-if="product.code" class="num" dir="ltr">{{ product.code }}</small>
                                        <small class="phone">
                                            <span v-if="product.price > 0" class="num">{{ money(product.price) }}</span>
                                            <span v-for="place in locations" :key="place.id" class="num"><LocationName :id="place.id" /> {{ n(product['q' + place.id]) }}</span>
                                        </small>
                                    </div>
                                </div>
                            </td>
                            <td class="wide">{{ product.category || '—' }}</td>
                            <td class="wide num nowrap">
                                {{ product.price > 0 ? money(product.price) : 'بلا سعر' }}
                                <small v-if="product.cost_usd !== null">التكلفة <bdi>{{ usd(product.cost_usd) }}</bdi></small>
                                <small v-else-if="product.cost !== null" title="مسجلة بالعملة المحلية قبل اعتماد الدولار">التكلفة {{ money(product.cost) }}</small>
                                <small v-else>بلا تكلفة</small>
                            </td>
                            <td v-for="place in locations" :key="place.id" class="c wide num" :class="{ muted: !product['q' + place.id] }">{{ n(product['q' + place.id]) }}</td>
                            <td class="c"><span class="tag num" :class="product.status" :title="STATUS[product.status].label">{{ n(product.total) }}</span></td>
                            <td class="e">
                                <div class="acts wide-only">
                                    <button
                                        type="button"
                                        class="b icon sm ghost"
                                        :class="{ hot: product.featured }"
                                        :aria-pressed="product.featured"
                                        :title="product.featured ? 'من الأكثر رواجاً — اضغط للإلغاء' : 'اجعله من الأكثر رواجاً'"
                                        :aria-label="'الأكثر رواجاً: ' + product.name"
                                        @click="act('toggle-featured', { id: product.id })"
                                    >
                                        <AppIcon name="flame" />
                                    </button>
                                    <button type="button" class="b icon sm" title="إدخال" :aria-label="'إدخال ' + product.name" @click="openMove('in', product.id)"><AppIcon name="plus" /></button>
                                    <button type="button" class="b icon sm" title="إخراج أو بيع" :aria-label="'إخراج ' + product.name" @click="openMove('out', product.id)"><AppIcon name="minus" /></button>
                                    <button type="button" class="b icon sm" title="نقل بين المقرين" :aria-label="'نقل ' + product.name" @click="openMove('transfer', product.id)"><AppIcon name="swap" /></button>
                                </div>
                                <button type="button" class="b icon ghost phone-only" :aria-label="'إجراءات ' + product.name" @click="sheet = product"><AppIcon name="more" /></button>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>
    </template>

    <BaseDialog v-if="sheet" :title="sheet.name" @close="sheet = null">
        <div class="dlg-body sheet">
            <button type="button" class="b" @click="move('in')"><AppIcon name="plus" /> إدخال</button>
            <button type="button" class="b" @click="move('out')"><AppIcon name="minus" /> إخراج أو بيع</button>
            <button type="button" class="b" @click="move('transfer')"><AppIcon name="swap" /> نقل</button>
            <button type="button" class="b" @click="move('adjust')"><AppIcon name="check" /> جرد</button>
            <Link class="b primary" :href="'/admin/products/' + sheet.id"><AppIcon name="edit" /> تعديل</Link>
            <button type="button" class="b" @click="archive"><AppIcon name="archive" /> أرشفة</button>
        </div>
    </BaseDialog>
</template>

<style scoped>
p {
    margin: 0;
}
.tools {
    display: grid;
    gap: 12px;
    padding: var(--space-2);
}
.toggle b {
    min-width: 20px;
    background: var(--amber);
    color: var(--ink);
    font-size: 13px;
    line-height: 20px;
}
.filters {
    display: none;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
}
.filters.open {
    display: grid;
}
.product {
    display: flex;
    align-items: center;
    gap: 12px;
}
.product .tag {
    margin-inline-start: 6px;
}
.phone {
    display: flex !important;
    flex-wrap: wrap;
    gap: 0 12px;
}
.acts {
    display: none;
    justify-content: flex-end;
    gap: 4px;
}
.hot,
.hot:hover {
    background: var(--amber);
    color: var(--ink);
}
.sheet {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
}
@media (max-width: 639px) {
    .table td:first-child {
        padding-inline-start: var(--space-2);
    }
    .table td:last-child {
        padding-inline: 0 8px;
    }
}
@media (min-width: 900px) {
    .toggle,
    .phone-only {
        display: none;
    }
    .phone {
        display: none !important;
    }
    .filters {
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    }
    .acts {
        display: flex;
    }
}
</style>
