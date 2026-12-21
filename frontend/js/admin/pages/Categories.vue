<script setup>
import { reactive, watch } from 'vue';
import { Link } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import EmptyState from '../components/EmptyState.vue';
import PageHead from '../components/PageHead.vue';
import { act, ui } from '../lib/actions';
import { n } from '../lib/format';

const props = defineProps({ categories: { type: Array, required: true } });
const names = reactive({});
watch(
    () => props.categories,
    (list) => list.forEach(({ name }) => (names[name] = name)),
    { immediate: true },
);

function rename(old) {
    const name = names[old].trim();
    const merge = props.categories.some((item) => item.name === name && name !== old);
    act('rename-category', { old, new_name: name }, merge ? { confirm: `الفئة «${name}» موجودة. دمج «${old}» معها؟`, label: 'دمج الفئتين' } : {});
}
const remove = ({ name, n: count }) =>
    act('delete-category', { old: name }, { confirm: `حذف الفئة «${name}»؟ منتجاتها (${n(count)}) لن تُحذف، لكنها تصبح بدون فئة.`, label: 'حذف الفئة', danger: true });
const pathOf = (name) => `/admin/products?category=${encodeURIComponent(name)}`;
</script>

<template>
    <PageHead title="الفئات" lead="تغيير الاسم يُطبَّق على كل منتجات الفئة">
        <Link class="b" href="/admin/products"><AppIcon name="back" /> المنتجات</Link>
    </PageHead>
    <section class="card narrow">
        <EmptyState v-if="!categories.length" icon="tag" text="لا توجد فئات بعد. تُضاف الفئة من صفحة المنتج في حقل «الفئة»." />
        <ul v-else class="list">
            <li v-for="item in categories" :key="item.name">
                <form class="grow in-row" @submit.prevent="rename(item.name)">
                    <input v-model="names[item.name]" class="in" maxlength="60" required :aria-label="'اسم الفئة ' + item.name" />
                    <button type="submit" class="b" :disabled="ui.busy || !names[item.name]?.trim() || names[item.name].trim() === item.name">حفظ</button>
                </form>
                <Link class="link num nowrap" :href="pathOf(item.name)">{{ n(item.n) }} منتج</Link>
                <button type="button" class="b icon danger" :aria-label="'حذف الفئة ' + item.name" title="حذف الفئة" @click="remove(item)"><AppIcon name="trash" /></button>
            </li>
        </ul>
        <div class="pad muted">
            <p>اكتب اسم فئة موجودة لدمج الفئتين في فئة واحدة. لإضافة فئة جديدة اكتبها في حقل «الفئة» عند إضافة منتج أو تعديله.</p>
        </div>
    </section>
</template>

<style scoped>
.pad {
    border-top: 1px solid var(--line);
    font-size: 14px;
}
p {
    margin: 0;
}
@media (max-width: 639px) {
    .list > li {
        flex-wrap: wrap;
    }
    .in-row {
        flex-basis: 100%;
    }
    .link {
        margin-inline-end: auto;
    }
}
</style>
