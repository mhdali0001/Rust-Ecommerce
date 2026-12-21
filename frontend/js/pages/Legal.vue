<script setup>
import LegalInline from '../components/legal/LegalInline.vue';

defineProps({
    content: { type: Object, required: true },
    common: { type: Object, required: true },
});
</script>

<template>
    <div class="page">
        <div class="col">
            <p v-if="common.legal.turkishOnly" class="note">{{ common.legal.turkishOnly }}</p>
            <article lang="tr" dir="ltr" aria-labelledby="legal-title">
                <h1 id="legal-title" v-reveal>{{ content.title }}</h1>
                <template v-for="(block, index) in content.blocks" :key="index">
                    <h2 v-if="block.type === 'heading'">{{ block.text }}</h2>
                    <p v-else-if="block.type === 'paragraph'"><LegalInline :parts="block.inline" /></p>
                    <ul v-else-if="block.type === 'list'">
                        <li v-for="(item, itemIndex) in block.items" :key="itemIndex"><LegalInline :parts="item" /></li>
                    </ul>
                    <div v-else-if="block.type === 'table'" class="table-wrap">
                        <table>
                            <thead>
                                <tr>
                                    <th v-for="heading in block.head" :key="heading" scope="col">{{ heading }}</th>
                                </tr>
                            </thead>
                            <tbody>
                                <tr v-for="(row, rowIndex) in block.rows" :key="rowIndex">
                                    <td v-for="(cell, cellIndex) in row" :key="cellIndex">{{ cell }}</td>
                                </tr>
                            </tbody>
                        </table>
                    </div>
                </template>
                <p v-if="content.updated" class="updated">{{ content.updatedLabel }}: {{ content.updated }}</p>
            </article>
        </div>
    </div>
</template>

<style scoped>
.page {
    padding: var(--section-space-mobile) var(--gutter);
}
.col {
    max-width: 720px;
    margin: 0 auto;
}
.note {
    margin: 0 0 var(--space-4);
    padding: var(--space-2) var(--space-3);
    background: var(--ham-raised);
    border-inline-start: var(--border-strong) solid var(--line-strong);
    color: var(--ink-muted);
    font-size: var(--fs-kb-body);
}
article {
    font-family: var(--font-text);
    font-size: var(--fs-kb-body);
    line-height: 1.7;
    text-align: left;
    color: var(--ink);
}
h1 {
    margin: 0 0 var(--space-5);
    font-size: var(--fs-kb-h2-mobile);
    font-weight: 500;
    line-height: 1.3;
    color: var(--ink);
}
h2 {
    margin: var(--space-5) 0 var(--space-1);
    font-size: var(--fs-kb-h3-mobile);
    font-weight: 500;
    line-height: 1.4;
    color: var(--ink);
}
p,
ul {
    margin: 0 0 var(--space-2);
}
ul {
    padding-inline-start: 22px;
}
li + li {
    margin-top: var(--space-1);
}
.table-wrap {
    margin: 0 0 var(--space-2);
    overflow-x: auto;
}
table {
    width: 100%;
    border-collapse: collapse;
    font-size: 15px;
    background: var(--ham-raised);
}
th,
td {
    padding: 12px 14px;
    border: var(--border-hairline) solid var(--line-strong);
    text-align: left;
    vertical-align: top;
}
th {
    font-weight: 600;
    color: var(--ink);
}
.updated {
    margin-top: var(--space-6);
    padding-top: var(--space-3);
    border-top: var(--border-hairline) solid var(--line);
    font-size: 14px;
    color: var(--ink-muted);
}
@media (min-width: 761px) {
    .page {
        padding-block: var(--section-space);
    }
    h1 {
        font-size: var(--fs-kb-h2);
        line-height: var(--lh-kb-h2);
    }
}
</style>
