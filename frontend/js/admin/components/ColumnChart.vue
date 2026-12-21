<script setup>
import { computed, ref, useTemplateRef } from 'vue';
import { compact, money } from '../lib/format';

/**
 * Columns over time on one axis, oldest first (on the right, as Arabic is read).
 * The first series is the grey context when there are two; losses hang below the line in red.
 */
const props = defineProps({
    label: { type: String, required: true },
    /** [{ key, label, title, values: [number|null], note, mark, disabled }] */
    columns: { type: Array, required: true },
    /** [{ name, tone: 'context' | 'good' }] */
    series: { type: Array, required: true },
    selected: { type: String, default: null },
    /** The columns can be picked. */
    pick: { type: Boolean, default: false },
});
const emit = defineEmits(['pick']);

const box = useTemplateRef('box');
const active = ref(null);
const tip = ref({});

const scale = computed(() => {
    const values = props.columns.flatMap((column) => column.values).filter((value) => value !== null);
    const max = Math.max(0, ...values);
    const min = Math.min(0, ...values);
    const rough = (max - min || 1) / 4;
    const power = 10 ** Math.floor(Math.log10(rough));
    const step = [1, 2, 2.5, 5, 10].map((m) => m * power).find((s) => s >= rough);
    const low = Math.floor(min / step) * step;
    const high = Math.max(Math.ceil(max / step) * step, step);
    const ticks = [];
    for (let value = low; value <= high + step / 2; value += step) ticks.push(Math.round(value * 100) / 100);
    return { low, high, ticks };
});
const at = (value) => ((value - scale.value.low) / (scale.value.high - scale.value.low)) * 100;
const bar = (value) => ({ bottom: `${at(Math.min(0, value))}%`, height: `${Math.abs(at(value) - at(0))}%` });

function show(column, event) {
    active.value = column;
    const outer = box.value.getBoundingClientRect();
    const rect = event.currentTarget.getBoundingClientRect();
    const middle = rect.left + rect.width / 2 - outer.left;
    // The tooltip is up to 220px wide and stays inside the card.
    tip.value = { left: `${Math.min(Math.max(middle, 110), Math.max(outer.width - 110, 110))}px` };
}
const spoken = (column) =>
    `${column.title}: ${props.series.map((s, i) => (column.values[i] === null ? '' : `${s.name} ${money(column.values[i])}`)).filter(Boolean).join('، ')}`;
</script>

<template>
    <figure ref="box" class="chart" @mouseleave="active = null">
        <figcaption v-if="series.length > 1" class="legend">
            <span v-for="item in series" :key="item.name"><i :class="item.tone"></i>{{ item.name }}</span>
            <span v-if="scale.low < 0"><i class="bad"></i>خسارة</span>
        </figcaption>
        <div class="frame">
            <div class="axis num" aria-hidden="true">
                <span v-for="tick in scale.ticks" :key="tick" dir="ltr" :style="{ bottom: at(tick) + '%' }">{{ compact(tick) }}</span>
            </div>
            <div class="scroll">
                <div class="plot" role="group" :aria-label="label" :style="{ minWidth: columns.length * 30 + 'px' }">
                    <i v-for="tick in scale.ticks" :key="tick" class="grid" :class="{ zero: tick === 0 }" :style="{ bottom: at(tick) + '%' }"></i>
                    <component
                        :is="pick ? 'button' : 'div'"
                        v-for="column in columns"
                        :key="column.key"
                        class="column"
                        :type="pick ? 'button' : null"
                        :role="pick ? null : 'img'"
                        :tabindex="pick ? null : 0"
                        :disabled="pick && column.disabled ? true : null"
                        :aria-label="spoken(column)"
                        :aria-pressed="pick ? column.key === selected : null"
                        :class="{ on: column.key === selected, dim: selected && column.key !== selected }"
                        @mouseenter="show(column, $event)"
                        @focus="show(column, $event)"
                        @blur="active = null"
                        @click="pick && emit('pick', column.key)"
                    >
                        <span class="bars">
                            <span v-for="(value, index) in column.values" :key="index" class="slot">
                                <span
                                    v-if="value"
                                    class="bar"
                                    :class="[value < 0 ? 'bad down' : series[index].tone]"
                                    :style="bar(value)"
                                >
                                    <span v-if="column.mark && index === 0" class="value num">{{ compact(value) }}</span>
                                </span>
                            </span>
                        </span>
                        <span class="day num">{{ column.label }}</span>
                    </component>
                </div>
            </div>
        </div>
        <div v-if="active" class="tip" :style="tip" aria-hidden="true">
            <template v-for="(item, index) in series" :key="item.name">
                <p v-if="active.values[index] !== null">
                    <i :class="active.values[index] < 0 ? 'bad' : item.tone"></i>
                    <b class="num">{{ money(active.values[index]) }}</b>
                    <span v-if="series.length > 1">{{ item.name }}</span>
                </p>
            </template>
            <small>{{ active.title }}<template v-if="active.note"> · {{ active.note }}</template></small>
        </div>
    </figure>
</template>

<style scoped>
.chart {
    position: relative;
    margin: 0;
}
.legend {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 20px;
    margin-bottom: 20px;
    font-size: 14px;
}
.legend span,
.tip p {
    display: flex;
    align-items: center;
    gap: 8px;
}
.legend i,
.tip i {
    flex: none;
    width: 12px;
    height: 12px;
}
.context {
    background: var(--chart-context);
}
.good {
    background: var(--chart-good);
}
.bad {
    background: var(--chart-bad);
}
.frame {
    display: flex;
    gap: 8px;
}
.axis {
    position: relative;
    flex: none;
    width: 44px;
    height: 220px;
    margin-top: 16px;
    color: var(--ink-muted);
    font-size: 12px;
}
.axis span {
    position: absolute;
    inset-inline-end: 0;
    line-height: 16px;
    transform: translateY(8px);
}
.scroll {
    flex: 1;
    min-width: 0;
    padding-top: 16px;
    overflow-x: auto;
}
.plot {
    position: relative;
    display: flex;
    height: 220px;
    margin-bottom: 28px;
}
.grid {
    position: absolute;
    inset-inline: 0;
    height: 1px;
    background: var(--line);
}
.grid.zero {
    background: var(--ink-muted);
}
.column {
    position: relative;
    flex: 1;
    min-width: 0;
    height: 220px;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
}
button.column {
    cursor: pointer;
}
button.column:disabled {
    cursor: default;
}
.column:hover,
.column.on {
    background: rgba(118, 84, 61, 0.1);
}
.column:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: -2px;
}
.column.dim .bars {
    opacity: 0.55;
}
.bars {
    display: flex;
    justify-content: center;
    gap: 2px;
    height: 100%;
    padding-inline: 12%;
}
.slot {
    position: relative;
    flex: 1;
    max-width: 24px;
    height: 100%;
}
.bar {
    position: absolute;
    inset-inline: 0;
    min-height: 2px;
    border-radius: 4px 4px 0 0;
}
.bar.down {
    border-radius: 0 0 4px 4px;
}
.value {
    position: absolute;
    inset-block-end: calc(100% + 2px);
    left: 50%;
    color: var(--ink);
    font-size: 12px;
    font-weight: 500;
    line-height: 14px;
    transform: translateX(-50%);
}
.day {
    position: absolute;
    inset-block-start: calc(100% + 6px);
    inset-inline: -4px;
    color: var(--ink-muted);
    font-size: 12px;
    text-align: center;
    white-space: nowrap;
}
.column.on .day {
    color: var(--ink);
    font-weight: 600;
}
.tip {
    position: absolute;
    top: 0;
    z-index: 5;
    box-sizing: border-box;
    width: max-content;
    max-width: 220px;
    padding: 8px 12px;
    background: var(--ink);
    color: var(--ham);
    font-size: 14px;
    pointer-events: none;
    transform: translateX(-50%);
}
.tip p {
    margin: 0;
}
.tip b {
    font-weight: 600;
}
.tip small {
    display: block;
}
@media print {
    .bar {
        print-color-adjust: exact;
    }
    .scroll {
        overflow: visible;
    }
}
</style>
