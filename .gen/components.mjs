// Temporary helper: writes the small dashboard components. Deleted after use.
import { writeFileSync } from 'node:fs';

const dir = 'frontend/js/admin/components/';
const files = {
    'AppIcon.vue': `<script setup>
import { ICONS } from '../lib/icons';

defineProps({ name: { type: String, required: true } });
</script>

<template>
    <!-- eslint-disable-next-line vue/no-v-html : fixed drawings from lib/icons.js -->
    <svg class="i" viewBox="0 0 24 24" aria-hidden="true" v-html="ICONS[name]" />
</template>
`,
    'EmptyState.vue': `<script setup>
import AppIcon from './AppIcon.vue';

defineProps({ icon: { type: String, required: true }, text: { type: String, required: true } });
</script>

<template>
    <div class="empty">
        <AppIcon :name="icon" />
        <p>{{ text }}</p>
        <slot />
    </div>
</template>

<style scoped>
.empty {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 12px;
    padding: var(--space-4) var(--space-3);
    color: var(--ink-muted);
}
.empty .i {
    width: 28px;
    height: 28px;
    stroke-width: 1.4;
}
p {
    margin: 0;
}
</style>
`,
    'PageHead.vue': `<script setup>
/** The title of a page, one line about it, and its main buttons. */
defineProps({ title: { type: String, required: true }, lead: { type: String, default: '' } });
</script>

<template>
    <header class="head">
        <div class="grow">
            <h1>{{ title }}</h1>
            <p v-if="lead">{{ lead }}</p>
        </div>
        <div v-if="$slots.default" class="row no-print"><slot /></div>
    </header>
</template>

<style scoped>
.head {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: 12px var(--space-3);
}
h1 {
    font-family: inherit;
    font-size: clamp(22px, 3vw, 30px);
    font-weight: 600;
    line-height: 1.4;
    overflow-wrap: anywhere;
}
p {
    margin: 2px 0 0;
    color: var(--ink-muted);
}
</style>
`,
    'ProductThumb.vue': `<script setup>
import { ui } from '../lib/actions';

/** A small product picture. With \`full\` it opens large. */
const props = defineProps({
    src: { type: String, default: null },
    full: { type: String, default: null },
    name: { type: String, required: true },
    size: { type: Number, default: 44 },
});
const enlarge = () => (ui.picture = { src: props.full, name: props.name });
</script>

<template>
    <button v-if="src && full" type="button" class="thumb" :style="{ '--s': size + 'px' }" :aria-label="'تكبير صورة ' + name" @click.stop="enlarge">
        <img :src="src" alt="" loading="lazy" />
    </button>
    <span v-else class="thumb" :style="{ '--s': size + 'px' }" aria-hidden="true">
        <img v-if="src" :src="src" alt="" loading="lazy" />
        <template v-else>{{ [...name][0] }}</template>
    </span>
</template>

<style scoped>
.thumb {
    display: inline-grid;
    place-items: center;
    flex: none;
    width: var(--s);
    height: var(--s);
    padding: 0;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: 0;
    background: var(--oud-soft);
    color: var(--oud);
    font-weight: 500;
}
button.thumb {
    cursor: zoom-in;
}
img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    background: var(--paper);
}
</style>
`,
    'ProfitValue.vue': `<script setup>
import { money } from '../lib/format';

/** state: full, partial (some costs are missing: approximate) or none (unknown). */
defineProps({ value: { type: Number, default: null }, state: { type: String, default: 'full' } });
</script>

<template>
    <span v-if="value === null || state === 'none'" class="muted" title="أدخل تكلفة المنتجات لمعرفة الربح">—</span>
    <span v-else :class="value < 0 ? 'bad-text' : 'good'">
        {{ state === 'partial' ? '≈ ' : '' }}{{ value < 0 ? 'خسارة ' : '' }}{{ money(Math.abs(value)) }}
    </span>
</template>
`,
    'DeltaValue.vue': `<script setup>
import { computed } from 'vue';
import { percent } from '../lib/format';

/** The change against an earlier value. The arrow and text carry the meaning, the colour only supports it. */
const props = defineProps({
    now: { type: Number, default: null },
    before: { type: Number, default: null },
    vs: { type: String, default: '' },
    /** For expenses a rise is bad. */
    upIsGood: { type: Boolean, default: true },
});
const change = computed(() =>
    props.now === null || props.before === null || Math.abs(props.before) < 0.005
        ? null
        : ((props.now - props.before) / Math.abs(props.before)) * 100,
);
</script>

<template>
    <span v-if="change !== null" class="nowrap">
        <b :class="change >= 0 === upIsGood ? 'good' : 'bad-text'">{{ change >= 0 ? '▲' : '▼' }} {{ percent(Math.abs(change)) }}</b>
        {{ vs }}
    </span>
    <slot v-else />
</template>

<style scoped>
b {
    font-weight: 500;
}
</style>
`,
    'LocationName.vue': `<script setup>
import { locationName } from '../lib/format';

defineProps({ id: { type: Number, required: true } });
</script>

<template>
    <span class="place"><i class="dot" :class="'l' + id"></i>{{ locationName(id) }}</span>
</template>

<style scoped>
.place {
    display: inline-flex;
    align-items: center;
    gap: 6px;
}
</style>
`,
    'MoveText.vue': `<script setup>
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
`,
    'MoveList.vue': `<script setup>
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
`,
    'MoveQty.vue': `<script setup>
import { computed } from 'vue';
import { n } from '../lib/format';

const props = defineProps({ move: { type: Object, required: true } });
/** A stock count that found fewer pieces is stored as a movement out of the location. */
const sign = computed(() => {
    const { type, to_loc: to } = props.move;
    if (type === 'transfer') return '';
    return type === 'in' || (type === 'adjust' && to) ? '+' : '−';
});
</script>

<template>
    <b class="num nowrap" dir="ltr" :class="{ good: sign === '+', 'bad-text': sign === '−' }">{{ sign }}{{ n(move.qty) }}</b>
</template>
`,
};
for (const [name, text] of Object.entries(files)) writeFileSync(dir + name, text);
console.log(Object.keys(files).length, 'components');
