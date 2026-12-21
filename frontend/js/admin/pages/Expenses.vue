<script setup>
import { computed, reactive, watch } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import DeltaValue from '../components/DeltaValue.vue';
import EmptyState from '../components/EmptyState.vue';
import LocationName from '../components/LocationName.vue';
import PageHead from '../components/PageHead.vue';
import RankList from '../components/RankList.vue';
import { act, ui } from '../lib/actions';
import { money, n, usd } from '../lib/format';

const props = defineProps({
    month: { type: Object, required: true },
    category: { type: String, default: '' },
    expenses: { type: Array, required: true },
    byCategory: { type: Array, required: true },
    total: { type: Number, required: true },
    previousTotal: { type: Number, required: true },
    categories: { type: Array, required: true },
    editing: { type: Object, default: null },
});

const today = () => new Date().toISOString().slice(0, 10);
const blank = () => ({ id: '', spent_on: props.month.current === props.month.ym ? today() : `${props.month.ym}-01`, category: '', amount: '', currency: 'try', location_id: '', note: '' });
const form = reactive(blank());
watch(
    () => [props.editing, props.month.ym],
    () => {
        const e = props.editing;
        Object.assign(
            form,
            e
                ? {
                      id: e.id,
                      spent_on: e.spent_on,
                      category: e.category,
                      amount: e.amount_usd ?? e.amount,
                      currency: e.amount_usd ? 'usd' : 'try',
                      location_id: e.location_id ? String(e.location_id) : '',
                      note: e.note ?? '',
                  }
                : blank(),
        );
    },
    { immediate: true },
);

const link = (extra = {}) => {
    const query = new URLSearchParams({ m: props.month.ym, ...(props.category ? { cat: props.category } : {}), ...extra });
    return `/admin/expenses?${query}`;
};
const go = (ym) => router.get('/admin/expenses', { m: ym, ...(props.category ? { cat: props.category } : {}) });
const cancel = () => router.get('/admin/expenses', { m: props.month.ym }, { preserveScroll: true });

async function save() {
    const worked = await act('save-expense', { ...form });
    if (worked && !props.editing) Object.assign(form, blank());
}
const remove = (item) =>
    act('delete-expense', { id: item.id }, { confirm: `حذف مصروف «${item.category}» بمبلغ ${money(item.amount)}؟`, label: 'حذف', danger: true });
const suggestions = computed(() => props.categories);
</script>

<template>
    <PageHead title="المصاريف" lead="إيجار ورواتب وكهرباء وكل ما يُصرف على المحل — يُخصم من الربح في التقرير">
        <Link class="b" href="/admin/reports"><AppIcon name="chart" /> تقرير الأرباح</Link>
    </PageHead>

    <nav class="row between card pad" aria-label="الشهر">
        <button type="button" class="b" @click="go(month.prev)"><AppIcon name="back" /> الشهر السابق</button>
        <h2 class="num">{{ month.name }}</h2>
        <button type="button" class="b" :disabled="month.ym >= month.current" @click="go(month.next)">الشهر التالي <AppIcon name="back" /></button>
    </nav>

    <section class="figures" aria-label="ملخص الشهر">
        <div class="figure">
            <span>مصاريف {{ month.name }}</span>
            <b class="num">{{ money(total) }}</b>
            <small>
                <DeltaValue :now="total" :before="previousTotal || null" vs="عن الشهر السابق" :up-is-good="false">{{ n(expenses.length) }} مصروف</DeltaValue>
            </small>
        </div>
    </section>

    <div class="two">
        <section class="card">
            <div class="card-head"><h2>{{ editing ? 'تعديل مصروف' : 'مصروف جديد' }}</h2></div>
            <form class="pad stack" @submit.prevent="save">
                <label class="f">
                    <span>التاريخ</span>
                    <input v-model="form.spent_on" type="date" class="in" required />
                </label>
                <label class="f">
                    <span>النوع</span>
                    <input v-model="form.category" class="in" list="expense-types" maxlength="60" required placeholder="مثال: إيجار" />
                    <datalist id="expense-types"><option v-for="name in suggestions" :key="name" :value="name" /></datalist>
                </label>
                <div class="f">
                    <span>المبلغ</span>
                    <div class="in-row">
                        <input v-model="form.amount" class="in" inputmode="decimal" required aria-label="المبلغ" />
                        <div class="seg" role="radiogroup" aria-label="العملة">
                            <label><input v-model="form.currency" type="radio" value="try" /><span>{{ $page.props.settings.currency }}</span></label>
                            <label><input v-model="form.currency" type="radio" value="usd" /><span>$</span></label>
                        </div>
                    </div>
                </div>
                <label class="f">
                    <span>المقر (اختياري)</span>
                    <select v-model="form.location_id" class="in">
                        <option value="">عام</option>
                        <option v-for="place in $page.props.locations" :key="place.id" :value="String(place.id)">{{ place.name }}</option>
                    </select>
                </label>
                <label class="f">
                    <span>ملاحظة (اختياري)</span>
                    <input v-model="form.note" class="in" maxlength="200" />
                </label>
                <div class="row">
                    <button type="submit" class="b primary" :disabled="ui.busy">{{ editing ? 'حفظ التعديل' : 'إضافة المصروف' }}</button>
                    <button v-if="editing" type="button" class="b" @click="cancel">إلغاء</button>
                </div>
            </form>
        </section>

        <section class="card">
            <div class="card-head"><h2>حسب النوع</h2></div>
            <EmptyState v-if="!byCategory.length" icon="wallet" text="لا توجد مصاريف في هذا الشهر" />
            <RankList v-else :items="byCategory" :value="(item) => item.total">
                <template #name="{ item }">
                    <Link class="name" :href="link({ cat: item.name })">{{ item.name }}</Link>
                </template>
                <template #amount="{ item }">{{ money(item.total) }}</template>
                <template #more="{ item }">{{ total ? Math.round((item.total / total) * 100) : 0 }}% من مصاريف الشهر</template>
            </RankList>
        </section>
    </div>

    <section class="card">
        <div class="card-head">
            <h2>قائمة المصاريف</h2>
            <Link v-if="category" class="b sm" :href="link({ cat: '' })"><AppIcon name="x" /> {{ category }}</Link>
        </div>
        <EmptyState v-if="!expenses.length" icon="wallet" text="لا توجد مصاريف مطابقة" />
        <div v-else class="table-wrap">
            <table class="table">
                <thead>
                    <tr><th>التاريخ</th><th>النوع</th><th class="wide">المقر</th><th class="wide">ملاحظة</th><th class="e">المبلغ</th><th><span class="sr-only">إجراءات</span></th></tr>
                </thead>
                <tbody>
                    <tr v-for="item in expenses" :key="item.id">
                        <td class="num nowrap">{{ item.spent_on }}</td>
                        <td>{{ item.category }}</td>
                        <td class="wide"><LocationName v-if="item.location_id" :id="item.location_id" /><template v-else>—</template></td>
                        <td class="wide">{{ item.note || '—' }}</td>
                        <td class="e num nowrap">
                            {{ money(item.amount) }}
                            <small v-if="item.amount_usd" class="muted">{{ usd(item.amount_usd) }}</small>
                        </td>
                        <td class="nowrap">
                            <Link class="b sm" :href="link({ edit: item.id })" :aria-label="'تعديل ' + item.category"><AppIcon name="edit" /></Link>
                            <button type="button" class="b sm" :aria-label="'حذف ' + item.category" @click="remove(item)"><AppIcon name="trash" /></button>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    </section>
</template>
