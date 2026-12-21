<script setup>
import { Link } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import EmptyState from '../components/EmptyState.vue';
import FilterBar from '../components/FilterBar.vue';
import MoveList from '../components/MoveList.vue';
import PageHead from '../components/PageHead.vue';
import { MOVE_LABEL } from '../lib/format';

const props = defineProps({
    movements: { type: Array, required: true },
    filters: { type: Object, required: true },
});
const filtered = Object.values(props.filters).some(Boolean);
</script>

<template>
    <PageHead title="سجل الحركات" lead="كل إدخال وإخراج ونقل وجرد، الأحدث أولاً">
        <a class="b" href="/admin/export/stock.csv" download><AppIcon name="download" /> تصدير المخزون</a>
    </PageHead>

    <FilterBar path="/admin/log" :filters="filters" :shown="movements.length" placeholder="ابحث باسم المنتج أو رمزه أو الملاحظة">
        <template #default="{ values }">
            <select v-model="values.type" class="in" aria-label="النوع">
                <option value="">كل الأنواع</option>
                <option v-for="(label, key) in MOVE_LABEL" :key="key" :value="key">{{ label }}</option>
            </select>
            <select v-model="values.loc" class="in" aria-label="المقر">
                <option value="">كل المقرات</option>
                <option v-for="place in $page.props.locations" :key="place.id" :value="String(place.id)">{{ place.name }}</option>
            </select>
            <label class="inline">من <input v-model="values.from" type="date" class="in" /></label>
            <label class="inline">إلى <input v-model="values.to" type="date" class="in" /></label>
        </template>
    </FilterBar>

    <section class="card">
        <EmptyState v-if="!movements.length" icon="history" :text="filtered ? 'لا توجد حركات مطابقة' : 'لا توجد حركات بعد'">
            <Link v-if="!filtered" class="b" href="/admin/products"><AppIcon name="back" /> المنتجات</Link>
        </EmptyState>
        <MoveList v-else :moves="movements" />
    </section>
</template>

<style scoped>
.inline {
    display: inline-flex;
    gap: 6px;
    align-items: center;
}
</style>
