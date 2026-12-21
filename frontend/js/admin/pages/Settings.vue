<script setup>
import { reactive } from 'vue';
import AppIcon from '../components/AppIcon.vue';
import PageHead from '../components/PageHead.vue';
import { act, ui } from '../lib/actions';
import { n } from '../lib/format';

const props = defineProps({
    values: { type: Object, required: true },
    categories: { type: Array, default: () => [] },
    legacyCosts: { type: Number, default: 0 },
    pendingCosts: { type: Object, default: () => ({ lines: 0, invoices: 0 }) },
    defaultWhatsapp: { type: String, default: '' },
});
const page = reactive({
    ...props.values,
    store_enabled: props.values.store_enabled === '1',
    store_hide_out: props.values.store_hide_out === '1',
});
import { usePage } from '@inertiajs/vue3';
const loc = reactive(Object.fromEntries(usePage().props.locations.map((place) => ['loc_' + place.id, place.name])));
const rate = reactive({ usd_rate: props.values.usd_rate });
const pass = reactive({ current_password: '', new_password: '', confirm_password: '' });

const save = () => act('save-settings', { ...page, store_enabled: page.store_enabled ? 1 : 0, store_hide_out: page.store_hide_out ? 1 : 0, ...loc });
const saveRate = () => act('save-usd', { usd_rate: rate.usd_rate });
const convert = () =>
    act('convert-costs', {}, { confirm: `تحويل تكلفة ${n(props.legacyCosts)} منتج من الليرة إلى الدولار بسعر الصرف الحالي؟`, label: 'تحويل' });
const backfill = () => act('backfill-costs');
async function changePassword() {
    if (await act('change-password', { ...pass })) Object.keys(pass).forEach((key) => (pass[key] = ''));
}
const logout = () => act('logout');
</script>

<template>
    <PageHead title="الإعدادات" lead="بيانات المحل والمتجر وسعر الدولار والأمان" />

    <form class="stack" @submit.prevent="save">
        <section class="card">
            <div class="card-head"><h2>بيانات المحل والفاتورة</h2></div>
            <div class="pad grid2">
                <label class="f"><span>اسم المحل</span><input v-model="page.shop_name" class="in" maxlength="60" /></label>
                <label class="f"><span>رمز العملة</span><input v-model="page.currency" class="in" maxlength="10" /></label>
                <label class="f"><span>هاتف المحل</span><input v-model="page.shop_phone" class="in" maxlength="40" dir="ltr" /></label>
                <label class="f"><span>العنوان</span><input v-model="page.shop_address" class="in" maxlength="120" /></label>
                <label class="f wide2"><span>نص أسفل الفاتورة</span><input v-model="page.invoice_footer" class="in" maxlength="200" /></label>
            </div>
        </section>

        <section class="card">
            <div class="card-head"><h2>المتجر</h2></div>
            <div class="pad grid2">
                <label class="check"><input v-model="page.store_enabled" type="checkbox" /> المتجر مفتوح للزبائن</label>
                <label class="check"><input v-model="page.store_hide_out" type="checkbox" /> إخفاء المنتجات التي نفدت</label>
                <label class="f">
                    <span>واتساب الطلبات</span>
                    <input v-model="page.store_whatsapp" class="in" dir="ltr" inputmode="tel" :placeholder="defaultWhatsapp" />
                    <small class="muted">اتركه فارغاً لاستخدام رقم AROMENZA ({{ defaultWhatsapp }})</small>
                </label>
                <label class="f"><span>إنستغرام</span><input v-model="page.store_instagram" class="in" dir="ltr" placeholder="aromenza" /></label>
                <label class="f wide2"><span>عبارة تحت اسم المتجر</span><input v-model="page.store_tagline" class="in" maxlength="120" /></label>
            </div>
        </section>

        <section class="card">
            <div class="card-head"><h2>التوصيل والإرجاع</h2><small class="muted">تظهر للزبون في صفحة المنتج</small></div>
            <div class="pad grid2">
                <label class="f"><span>مدة الإرجاع (أيام)</span><input v-model="page.return_days" class="in" inputmode="numeric" /></label>
                <span></span>
                <label class="f"><span>أقل مدة توصيل (أيام)</span><input v-model="page.ship_days_min" class="in" inputmode="numeric" /></label>
                <label class="f"><span>أطول مدة توصيل (أيام)</span><input v-model="page.ship_days_max" class="in" inputmode="numeric" /></label>
                <label class="f"><span>أقل رسوم توصيل</span><input v-model="page.ship_fee_min" class="in" inputmode="decimal" /></label>
                <label class="f"><span>أعلى رسوم توصيل</span><input v-model="page.ship_fee_max" class="in" inputmode="decimal" /></label>
            </div>
        </section>

        <section class="card">
            <div class="card-head"><h2>المقرات</h2></div>
            <div class="pad grid2">
                <label v-for="place in $page.props.locations" :key="place.id" class="f">
                    <span>مقر {{ place.id }}</span>
                    <input v-model="loc['loc_' + place.id]" class="in" maxlength="60" :placeholder="place.name" />
                </label>
            </div>
        </section>

        <div class="row"><button type="submit" class="b primary" :disabled="ui.busy"><AppIcon name="check" /> حفظ الإعدادات</button></div>
    </form>

    <section id="usd" class="card">
        <div class="card-head"><h2>سعر الدولار</h2><small v-if="values.usd_rate_at" class="muted">آخر تحديث {{ values.usd_rate_at }}</small></div>
        <div class="pad stack">
            <form class="in-row" @submit.prevent="saveRate">
                <label class="grow f"><span>1 دولار = ({{ $page.props.settings.currency }})</span><input v-model="rate.usd_rate" class="in" inputmode="decimal" dir="ltr" /></label>
                <button type="submit" class="b" :disabled="ui.busy">حفظ السعر</button>
            </form>
            <p class="muted">تكلفة المنتجات والمصاريف المدخلة بالدولار تُحسب بهذا السعر.</p>
            <div v-if="legacyCosts" class="note">
                <AppIcon name="alert" />
                <span>
                    <b>{{ n(legacyCosts) }} منتج تكلفته بالليرة القديمة</b>
                    <button type="button" class="b sm" :disabled="ui.busy" @click="convert">تحويلها إلى دولار</button>
                </span>
            </div>
            <div v-if="pendingCosts.lines" class="note">
                <AppIcon name="alert" />
                <span>
                    <b>{{ n(pendingCosts.lines) }} بند في {{ n(pendingCosts.invoices) }} فاتورة بلا تكلفة محفوظة</b>
                    <button type="button" class="b sm" :disabled="ui.busy" @click="backfill">حسابها الآن</button>
                </span>
            </div>
        </div>
    </section>

    <section class="card">
        <div class="card-head"><h2>بياناتك</h2></div>
        <div class="pad row">
            <a class="b" href="/admin/export/stock.csv" download><AppIcon name="download" /> المخزون (Excel)</a>
            <a class="b" href="/admin/export/backup.sql" download><AppIcon name="db" /> نسخة احتياطية كاملة</a>
        </div>
    </section>

    <section class="card">
        <div class="card-head"><h2>الأمان</h2></div>
        <form class="pad stack narrow" @submit.prevent="changePassword">
            <label class="f"><span>كلمة المرور الحالية</span><input v-model="pass.current_password" type="password" class="in" autocomplete="current-password" required /></label>
            <label class="f"><span>كلمة المرور الجديدة (8 أحرف على الأقل)</span><input v-model="pass.new_password" type="password" class="in" minlength="8" autocomplete="new-password" required /></label>
            <label class="f"><span>تأكيد كلمة المرور الجديدة</span><input v-model="pass.confirm_password" type="password" class="in" minlength="8" autocomplete="new-password" required /></label>
            <div class="row">
                <button type="submit" class="b" :disabled="ui.busy"><AppIcon name="lock" /> تغيير كلمة المرور</button>
                <button type="button" class="b" :disabled="ui.busy" @click="logout"><AppIcon name="logout" /> تسجيل الخروج</button>
            </div>
        </form>
    </section>
</template>

<style scoped>
.grid2 {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
    gap: var(--space-3, 16px);
}
.wide2 {
    grid-column: 1 / -1;
}
.check {
    display: flex;
    gap: 8px;
    align-items: center;
}
</style>
