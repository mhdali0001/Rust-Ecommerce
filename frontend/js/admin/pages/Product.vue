<script setup>
import { computed, reactive, ref, watch } from 'vue';
import { Link, usePage } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import EmptyState from '../components/EmptyState.vue';
import ImageFields from '../components/ImageFields.vue';
import LocationName from '../components/LocationName.vue';
import MoveList from '../components/MoveList.vue';
import PageHead from '../components/PageHead.vue';
import ScanButton from '../components/ScanButton.vue';
import { act, openMove, ui } from '../lib/actions';
import { money, n, percent, usd } from '../lib/format';

const props = defineProps({
    product: { type: Object, default: null },
    gallery: { type: Array, required: true },
    categories: { type: Array, required: true },
    occasions: { type: Array, required: true },
    maxImages: { type: Number, required: true },
    movements: { type: Array, required: true },
});
const settings = usePage().props.settings;

const list = computed(() =>
    props.product?.archived_at ? { href: '/admin/archive', text: 'الأرشيف' } : { href: '/admin/products', text: 'المنتجات' },
);

const code = new URLSearchParams(usePage().url.split('?')[1] ?? '').get('code') ?? '';
const initial = () => ({
    id: props.product?.id ?? '',
    name: props.product?.name ?? '',
    code: props.product?.code ?? code,
    category: props.product?.category ?? '',
    brand: props.product?.brand ?? '',
    price: props.product ? props.product.price : '',
    cost_usd: props.product?.cost_usd ?? '',
    min_qty: props.product?.min_qty ?? '',
    description: props.product?.description ?? '',
    occasions: [...(props.product?.occasions ?? [])],
    is_public: props.product ? Boolean(props.product.is_public) : true,
    featured: Boolean(props.product?.featured_at),
    open_1: '',
    open_2: '',
    image: null,
    remove_image: false,
    images: [],
    remove_images: [],
    main_image: '',
});
const form = reactive(initial());
// After saving, the pictures come back from the server: forget the picked files.
const saved = ref(0);
watch(
    () => props.product?.id,
    () => Object.assign(form, initial()),
);

/** The cost in the local currency and what one piece earns. */
const cost = computed(() => (form.cost_usd === '' ? null : Number(form.cost_usd) * settings.usd_rate));
const earns = computed(() => {
    const price = Number(form.price);
    if (!price || !cost.value) return null;
    const value = price - cost.value;
    return { value, margin: (value / price) * 100 };
});
const legacy = computed(() => (props.product && props.product.cost_usd === null ? props.product.cost_local : null));

async function save(again = false) {
    const worked = await act('save-product', { ...form, again }, { back: usePage().url });
    if (worked) {
        Object.assign(form, initial());
        saved.value++;
    }
}
function archive() {
    const { id, name, total } = props.product;
    const stock = total > 0 ? ` ورصيده (${n(total)} قطعة) لن يدخل في حسابات المخزون حتى تستعيده.` : '';
    act('archive-product', { id }, { confirm: `أرشفة «${name}»؟ يختفي من المتجر والقوائم.${stock}`, label: 'أرشفة' });
}
const remove = () =>
    act('delete-product', { id: props.product.id }, { back: list.value.href, confirm: `سيُحذف «${props.product.name}» وكل حركاته نهائياً. هل أنت متأكد؟`, label: 'حذف نهائي', danger: true });
</script>

<template>
    <PageHead :title="product ? product.name : 'منتج جديد'">
        <a v-if="product?.storePath && settings.store_enabled" class="b" :href="product.storePath" target="_blank" rel="noopener"><AppIcon name="external" /> عرض في المتجر</a>
        <Link class="b" :href="list.href"><AppIcon name="back" /> {{ list.text }}</Link>
    </PageHead>

    <div v-if="product?.archived_at" class="note row between">
        <span class="grow">
            <b>هذا المنتج مؤرشف منذ <bdi>{{ product.archived_at.slice(0, 10) }}</bdi></b>
            <small>لا يظهر في المتجر ولا في القوائم، وتاريخه محفوظ</small>
        </span>
        <button type="button" class="b primary sm" @click="act('restore-product', { id: product.id })"><AppIcon name="undo" /> استعادة</button>
    </div>

    <div :class="product ? 'two form' : 'narrow'">
        <form class="card pad" autocomplete="off" @submit.prevent="save()">
            <ImageFields :key="saved" v-model="form" :product="product" :gallery="gallery" :max="maxImages" />

            <h2 class="h2">بيانات المنتج</h2>
            <div class="fields cols">
                <div class="f full">
                    <label for="name">اسم المنتج</label>
                    <input id="name" v-model="form.name" class="in" required maxlength="150" :autofocus="!product" />
                </div>
                <div class="f">
                    <label for="code">الكود أو الباركود <span class="muted">(اختياري)</span></label>
                    <div class="in-row">
                        <input id="code" v-model="form.code" class="in" maxlength="60" dir="ltr" />
                        <ScanButton @code="form.code = $event" />
                    </div>
                </div>
                <div class="f">
                    <label for="category">الفئة</label>
                    <input id="category" v-model="form.category" class="in" maxlength="60" list="categories" />
                    <datalist id="categories"><option v-for="name in categories" :key="name" :value="name"></option></datalist>
                </div>
                <div class="f full">
                    <label for="brand">العلامة التجارية <span class="muted">(اختياري)</span></label>
                    <input id="brand" v-model="form.brand" class="in" maxlength="80" :placeholder="settings.shop_name" />
                    <small>تظهر في Google مع المنتج. إن تُركت فارغة يُستخدم اسم المتجر.</small>
                </div>
            </div>

            <h2 class="h2">السعر والتكلفة</h2>
            <div class="fields cols">
                <div class="f">
                    <label for="price">سعر البيع <span v-if="settings.currency" class="muted">({{ settings.currency }})</span></label>
                    <input id="price" v-model="form.price" type="number" class="in" min="0" step="0.01" inputmode="decimal" />
                </div>
                <div class="f">
                    <label for="cost">تكلفة القطعة بالدولار <span class="muted">(اختياري)</span></label>
                    <input id="cost" v-model="form.cost_usd" type="number" class="in" min="0" step="0.01" inputmode="decimal" dir="ltr" />
                    <small v-if="cost">= <span class="num">{{ money(Math.round(cost)) }}</span></small>
                </div>
            </div>
            <p v-if="settings.usd_rate <= 0" class="note"><AppIcon name="alert" /><span>لم يُحدد سعر الدولار بعد، فلا تُحسب التكلفة. <Link class="link" href="/admin/settings#usd">حدّده من الإعدادات</Link></span></p>
            <p v-if="legacy !== null && form.cost_usd === ''" class="note">
                <AppIcon name="alert" />
                <span>
                    التكلفة مسجلة سابقاً بالعملة المحلية: <b class="inline">{{ money(legacy) }}</b> وما زالت تُستخدم في الحساب.
                    <template v-if="settings.usd_rate > 0">
                        تعادل <bdi>{{ usd(legacy / settings.usd_rate) }}</bdi> بسعر اليوم —
                        <button type="button" class="link" @click="form.cost_usd = Math.round((legacy / settings.usd_rate) * 100) / 100">استخدمها</button>
                    </template>
                </span>
            </p>
            <p class="earns" :class="{ muted: !earns }" aria-live="polite">
                <template v-if="earns">
                    ربح القطعة <b class="num" :class="earns.value < 0 ? 'bad-text' : 'good'">{{ money(Math.round(earns.value)) }}</b> — هامش {{ percent(earns.margin) }}
                </template>
                <template v-else>أدخل السعر والتكلفة لمعرفة ربح كل قطعة. التكلفة لا تظهر للزبائن.</template>
            </p>
            <div class="fields cols">
                <div class="f">
                    <label for="min">حد التنبيه</label>
                    <input id="min" v-model="form.min_qty" type="number" class="in" min="0" step="1" inputmode="numeric" />
                    <small>ننبهك عندما يصل الإجمالي لهذا العدد</small>
                </div>
            </div>

            <h2 class="h2">في المتجر</h2>
            <div class="fields">
                <div class="f">
                    <label for="description">وصف يظهر للزبائن <span class="muted">(اختياري)</span></label>
                    <textarea id="description" v-model="form.description" class="in" rows="4" maxlength="1000" placeholder="المقاس، الخامة، المحتويات"></textarea>
                </div>
                <fieldset class="f">
                    <legend>مناسبات الهدية <span class="muted">(اختياري)</span></legend>
                    <div class="chips">
                        <label v-for="name in occasions" :key="name">
                            <input v-model="form.occasions" type="checkbox" :value="name" /><span>{{ name }}</span>
                        </label>
                    </div>
                </fieldset>
                <label class="check"><input v-model="form.is_public" type="checkbox" /> إظهار هذا المنتج في المتجر</label>
                <label class="check"><input v-model="form.featured" type="checkbox" /> <span>من «الأكثر رواجاً» <small class="muted">يظهر في أوائل المتجر بشارة مميزة</small></span></label>
            </div>

            <template v-if="!product">
                <h2 class="h2">الرصيد الافتتاحي <span class="muted">(اختياري)</span></h2>
                <div class="fields cols">
                    <div v-for="place in $page.props.locations" :key="place.id" class="f">
                        <label :for="'open' + place.id"><LocationName :id="place.id" /></label>
                        <input :id="'open' + place.id" v-model="form['open_' + place.id]" type="number" class="in" min="0" step="1" inputmode="numeric" placeholder="0" />
                    </div>
                </div>
            </template>

            <div class="form-foot">
                <button type="submit" class="b primary" :disabled="ui.busy"><AppIcon name="ok" /> حفظ</button>
                <button v-if="!product" type="button" class="b" :disabled="ui.busy" @click="$event.target.form.reportValidity() && save(true)">حفظ وإضافة آخر</button>
                <Link class="b ghost" :href="list.href">إلغاء</Link>
            </div>
        </form>

        <div v-if="product" class="stack">
            <section class="card">
                <div class="card-head"><h2>الرصيد الحالي</h2><span class="tag num" :class="product.status">{{ n(product.total) }} قطعة</span></div>
                <div class="pad">
                    <div class="stock">
                        <div v-for="place in $page.props.locations" :key="place.id"><LocationName :id="place.id" /><b class="num">{{ n(product['q' + place.id]) }}</b></div>
                    </div>
                    <div class="moves">
                        <button type="button" class="b" @click="openMove('in', product.id)"><AppIcon name="plus" /> إدخال</button>
                        <button type="button" class="b" @click="openMove('out', product.id)"><AppIcon name="minus" /> إخراج</button>
                        <button type="button" class="b" @click="openMove('transfer', product.id)"><AppIcon name="swap" /> نقل</button>
                        <button type="button" class="b" @click="openMove('adjust', product.id)"><AppIcon name="check" /> جرد</button>
                    </div>
                </div>
            </section>
            <section class="card">
                <div class="card-head"><h2>آخر الحركات</h2><Link class="link" :href="'/admin/log?q=' + encodeURIComponent(product.name)">الكل</Link></div>
                <EmptyState v-if="!movements.length" icon="history" text="لا توجد حركات بعد" />
                <MoveList v-else :moves="movements.slice(0, 12)" :products="false" />
            </section>
            <section class="card pad stack">
                <div v-if="!product.archived_at" class="row between">
                    <span class="grow"><b>أرشفة المنتج</b><small class="muted block">يختفي من المتجر والقوائم، ويبقى تاريخه وفواتيره</small></span>
                    <button type="button" class="b" @click="archive"><AppIcon name="archive" /> أرشفة</button>
                </div>
                <div class="row between">
                    <span class="grow"><b>حذف المنتج</b><small class="muted block">يحذف رصيده وسجل حركاته نهائياً</small></span>
                    <button type="button" class="b danger" @click="remove"><AppIcon name="trash" /> حذف</button>
                </div>
            </section>
        </div>
    </div>
</template>

<style scoped>
.note,
.earns {
    margin: var(--space-2) 0;
}
.inline {
    display: inline;
}
.block {
    display: block;
}
.chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
}
.chips label {
    position: relative;
    cursor: pointer;
}
.chips input {
    position: absolute;
    opacity: 0;
}
.chips span {
    display: block;
    padding: 7px 14px;
    border: 1px solid var(--line-strong);
    background: var(--paper);
    font-size: 14px;
}
.chips input:checked + span {
    border-color: var(--ink);
    background: var(--ink);
    color: var(--ham);
}
.chips input:focus-visible + span {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
}
.stock {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2);
}
.stock b {
    display: block;
    font-size: 26px;
    font-weight: 600;
}
.moves {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 8px;
    margin-top: var(--space-2);
}
</style>
