<script setup>
import { computed, ref } from 'vue';
import { Link } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import EmptyState from '../components/EmptyState.vue';
import LocationName from '../components/LocationName.vue';
import PageHead from '../components/PageHead.vue';
import ProductThumb from '../components/ProductThumb.vue';
import { act } from '../lib/actions';
import { money, n } from '../lib/format';
import { searchProducts } from '../lib/products';

const props = defineProps({ products: { type: Array, required: true } });
const search = ref('');
const rows = computed(() => (search.value.trim() ? searchProducts(props.products, search.value, Infinity) : props.products));
const stock = computed(() => props.products.reduce((sum, product) => sum + product.total, 0));

const remove = ({ id, name }) =>
    act('delete-product', { id }, { confirm: `حذف «${name}» نهائياً مع رصيده وسجل حركاته؟ الفواتير السابقة تبقى.`, label: 'حذف نهائي', danger: true });
</script>

<template>
    <PageHead title="أرشيف المنتجات" lead="منتجات لم تعد تُباع: مخفية من المتجر والقوائم، وتاريخها محفوظ">
        <Link class="b" href="/admin/products"><AppIcon name="back" /> المنتجات</Link>
    </PageHead>

    <section v-if="!products.length" class="card">
        <EmptyState icon="archive" text="الأرشيف فارغ. أرشِف المنتج الذي لم يعد يُباع من صفحته." />
    </section>
    <template v-else>
        <p v-if="stock > 0" class="note">
            <AppIcon name="alert" />
            <span>لبعض المنتجات المؤرشفة رصيد ({{ n(stock) }} قطعة) لا يدخل في حسابات المخزون. استعدها أو أخرج كمياتها.</span>
        </p>
        <input v-model="search" type="search" class="in" placeholder="ابحث في الأرشيف بالاسم أو الكود أو الفئة" aria-label="بحث في الأرشيف" />
        <section class="card">
            <EmptyState v-if="!rows.length" icon="search" text="لا توجد نتائج في الأرشيف" />
            <ul v-else class="list">
                <li v-for="product in rows" :key="product.id">
                    <ProductThumb :src="product.image" :full="product.full" :name="product.name" />
                    <div class="grow">
                        <Link class="name" :href="'/admin/products/' + product.id">{{ product.name }}</Link>
                        <small>
                            {{ [product.code, product.category, product.price > 0 && money(product.price)].filter(Boolean).join(' · ') }}
                            · أُرشف <bdi>{{ product.archived_at.slice(0, 10) }}</bdi>
                        </small>
                        <small v-if="product.total > 0" class="row">
                            <span v-for="place in $page.props.locations" :key="place.id"><LocationName :id="place.id" /> {{ n(product['q' + place.id]) }}</span>
                        </small>
                    </div>
                    <button type="button" class="b sm" @click="act('restore-product', { id: product.id })"><AppIcon name="undo" /> استعادة</button>
                    <button type="button" class="b icon sm danger" :aria-label="'حذف ' + product.name + ' نهائياً'" title="حذف نهائي" @click="remove(product)"><AppIcon name="trash" /></button>
                </li>
            </ul>
        </section>
    </template>
</template>

<style scoped>
.note {
    margin: 0;
}
</style>
