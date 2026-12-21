<script setup>
import { Link } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import EmptyState from '../components/EmptyState.vue';
import PageHead from '../components/PageHead.vue';
import { act, ui } from '../lib/actions';
import { n, when } from '../lib/format';

const props = defineProps({
    tab: { type: String, required: true },
    reviews: { type: Array, required: true },
    approved: { type: Number, default: 0 },
});
const pending = () => props.tab === 'pending';
const approve = (r) => act('review-approve', { id: r.id });
const unpublish = (r) => act('review-unpublish', { id: r.id });
const remove = (r) => act('review-delete', { id: r.id }, { confirm: `حذف تقييم «${r.name}» نهائياً؟`, label: 'حذف', danger: true });
const approveAll = () => act('review-approve-all', {}, { confirm: `نشر كل التقييمات (${n(props.reviews.length)})؟`, label: 'نشر الكل' });
</script>

<template>
    <PageHead title="تقييمات الزبائن" lead="لا يظهر التقييم في المتجر قبل أن توافق عليه">
        <button v-if="pending() && reviews.length > 1" type="button" class="b primary" :disabled="ui.busy" @click="approveAll">
            <AppIcon name="check" /> نشر الكل
        </button>
    </PageHead>

    <div class="seg tabs" role="tablist">
        <Link :class="{ on: pending() }" href="/admin/reviews" role="tab" :aria-selected="pending()">بانتظار الموافقة <b class="num">{{ pending() ? reviews.length : $page.props.counts.reviews }}</b></Link>
        <Link :class="{ on: !pending() }" href="/admin/reviews?tab=approved" role="tab" :aria-selected="!pending()">منشورة <b class="num">{{ approved }}</b></Link>
    </div>

    <section class="card">
        <EmptyState v-if="!reviews.length" icon="message" :text="pending() ? 'لا توجد تقييمات بانتظار الموافقة' : 'لا توجد تقييمات منشورة'" />
        <ul v-else class="list">
            <li v-for="r in reviews" :key="r.id" class="review">
                <div class="grow">
                    <div class="row">
                        <b>{{ r.name }}</b>
                        <span class="stars" :aria-label="r.rating + ' من 5'"><AppIcon v-for="i in 5" :key="i" name="star" :class="{ dim: i > r.rating }" /></span>
                        <small class="muted">{{ when(r.created_at) }}</small>
                    </div>
                    <p v-if="r.comment" class="comment">{{ r.comment }}</p>
                    <small>على <Link class="name" :href="'/admin/products/' + r.product_id">{{ r.product_name }}</Link></small>
                </div>
                <div class="row">
                    <button v-if="pending()" type="button" class="b primary sm" :disabled="ui.busy" @click="approve(r)"><AppIcon name="check" /> نشر</button>
                    <button v-else type="button" class="b sm" :disabled="ui.busy" @click="unpublish(r)"><AppIcon name="eye" /> إلغاء النشر</button>
                    <button type="button" class="b sm" :disabled="ui.busy" :aria-label="'حذف تقييم ' + r.name" @click="remove(r)"><AppIcon name="trash" /></button>
                </div>
            </li>
        </ul>
    </section>
</template>

<style scoped>
.review {
    align-items: flex-start;
}
.comment {
    margin: 4px 0;
    white-space: pre-wrap;
}
.stars {
    display: inline-flex;
    color: var(--amber, #b8860b);
}
.stars .dim {
    opacity: 0.25;
}
</style>
