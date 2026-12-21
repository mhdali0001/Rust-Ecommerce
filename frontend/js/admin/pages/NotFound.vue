<script setup>
import { Link } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import EmptyState from '../components/EmptyState.vue';
import PageHead from '../components/PageHead.vue';
</script>

<template>
    <PageHead title="الصفحة غير موجودة" />
    <section class="card narrow">
        <EmptyState icon="alert" text="هذه الصفحة غير موجودة أو نُقلت.">
            <Link class="b primary" href="/admin"><AppIcon name="back" /> الرئيسية</Link>
        </EmptyState>
    </section>
</template>
