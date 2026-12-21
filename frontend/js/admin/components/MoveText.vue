<script setup>
import { Link } from '@inertiajs/vue3';
import LocationName from './LocationName.vue';

/** Where a movement happened, and its note. */
defineProps({ move: { type: Object, required: true }, note: { type: Boolean, default: false } });
</script>

<template>
    <span class="text">
        <template v-if="move.type === 'transfer'">
            <LocationName :id="move.from_loc" /> ← <LocationName :id="move.to_loc" />
        </template>
        <LocationName v-else-if="move.from_loc || move.to_loc" :id="move.to_loc ?? move.from_loc" />
        <template v-if="note">
            <template v-if="move.invoice_id">
                · <Link :href="'/admin/invoices/' + move.invoice_id">فاتورة #{{ move.invoice_id }}</Link>
            </template>
            <template v-if="move.note"> · {{ move.note }}</template>
        </template>
    </span>
</template>
