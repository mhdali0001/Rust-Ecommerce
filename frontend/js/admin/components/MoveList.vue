<script setup>
import { Link } from '@inertiajs/vue3';
import MoveQty from './MoveQty.vue';
import MoveText from './MoveText.vue';
import { MOVE_LABEL, when } from '../lib/format';

defineProps({ moves: { type: Array, required: true }, products: { type: Boolean, default: true } });
</script>

<template>
    <ul class="list">
        <li v-for="move in moves" :key="move.id">
            <span class="tag">{{ MOVE_LABEL[move.type] }}</span>
            <div class="grow">
                <Link v-if="products" :href="'/admin/products/' + move.product_id" class="name">{{ move.product_name }}</Link>
                <small><MoveText :move="move" note /></small>
            </div>
            <div class="end">
                <MoveQty :move="move" />
                <small class="nowrap">{{ when(move.created_at) }}</small>
            </div>
        </li>
    </ul>
</template>

<style scoped>
.tag {
    min-width: 56px;
    justify-content: center;
}
.end {
    text-align: end;
}
</style>
