<script setup>
import { computed, reactive, ref, watch } from 'vue';
import AppIcon from './AppIcon.vue';
import { filter } from '../lib/actions';

/** Search and filters above a list from the server. The slot holds the selects: v-model them on `values`. */
const props = defineProps({
    path: { type: String, required: true },
    filters: { type: Object, required: true },
    placeholder: { type: String, required: true },
    shown: { type: Number, required: true },
    limit: { type: Number, default: 300 },
});
const values = reactive({ ...props.filters });
const extra = computed(() => Object.entries(props.filters).filter(([key, value]) => key !== 'q' && value).length);
const open = ref(extra.value > 0);

let timer;
watch(values, () => {
    clearTimeout(timer);
    timer = setTimeout(() => filter(props.path, values), 350);
});
const reset = () => Object.keys(values).forEach((key) => (values[key] = ''));
</script>

<template>
    <form class="card tools" role="search" @submit.prevent="filter(path, values)">
        <div class="in-row">
            <input v-model="values.q" type="search" class="in" enterkeyhint="search" autocomplete="off" :placeholder="placeholder" :aria-label="placeholder" />
            <button type="button" class="b toggle" :aria-expanded="open" @click="open = !open">
                <AppIcon name="settings" /> تصفية <b v-if="extra" class="num">{{ extra }}</b>
            </button>
        </div>
        <div class="filters" :class="{ open }">
            <slot :values="values" />
            <label class="date">من <input v-model="values.from" type="date" class="in" /></label>
            <label class="date">إلى <input v-model="values.to" type="date" class="in" /></label>
        </div>
        <p v-if="extra || filters.q || shown >= limit" class="row between muted" role="status">
            <span>{{ shown >= limit ? `يُعرض آخر ${limit} — استخدم التصفية للوصول إلى الأقدم` : `${shown} نتيجة` }}</span>
            <button v-if="extra || filters.q" type="button" class="link" @click="reset">مسح التصفية</button>
        </p>
    </form>
</template>

<style scoped>
.tools {
    display: grid;
    gap: 12px;
    padding: var(--space-2);
}
p {
    margin: 0;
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
.date {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
}
@media (min-width: 900px) {
    .toggle {
        display: none;
    }
    .filters {
        display: grid;
        grid-template-columns: repeat(auto-fit, minmax(170px, 1fr));
    }
}
</style>
