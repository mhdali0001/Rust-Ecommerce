import { usePage } from '@inertiajs/vue3';

const shared = () => usePage().props;

/** 1234.5 -> "1,235" (whole numbers with separators). */
export const n = (value) => Math.round(Number(value) || 0).toLocaleString('en-US');

/** 1200 -> "1,200 ل.س" in the shop's currency. */
export function money(value) {
    const number = Number(value || 0).toLocaleString('en-US', { maximumFractionDigits: 2 });
    const { currency } = shared().settings;
    return currency ? `${number} ${currency}` : number;
}

export const usd = (value) => `$${Number(value).toLocaleString('en-US', { maximumFractionDigits: 2 })}`;

export const percent = (value) => `${Number(value).toLocaleString('en-US', { maximumFractionDigits: 1 })}%`;

/** Short amounts for chart axes: 12500 -> "12.5K". */
export const compact = (value) =>
    Math.abs(value) >= 10000
        ? Number(value).toLocaleString('en-US', { notation: 'compact', maximumFractionDigits: 1 })
        : Number(value).toLocaleString('en-US');

/** "2026-12-21 18:05:00" -> "اليوم 18:05". Dates come from the server's clock, never the browser's. */
export function when(stamp) {
    if (!stamp) return '';
    const day = stamp.slice(0, 10);
    const time = stamp.slice(11, 16);
    const today = shared().today;
    if (day === today) return `اليوم ${time}`;
    if (day === addDays(today, -1)) return `أمس ${time}`;
    return `${day} ${time}`;
}

export function addDays(day, count) {
    const date = new Date(`${day}T00:00:00Z`);
    date.setUTCDate(date.getUTCDate() + count);
    return date.toISOString().slice(0, 10);
}

const WEEKDAYS = ['الأحد', 'الإثنين', 'الثلاثاء', 'الأربعاء', 'الخميس', 'الجمعة', 'السبت'];
export const weekday = (day) => WEEKDAYS[new Date(`${day}T00:00:00Z`).getUTCDay()];

export const locationName = (id) => shared().locations.find((l) => l.id === id)?.name ?? '';

/** Search text in which spellings of the same Arabic word are equal. */
export { normalize } from '../../lib/shop';

export const STOCK_LABEL = { ok: 'متوفر', low: 'منخفض', out: 'نفد' };
export const MOVE_LABEL = { in: 'إدخال', out: 'إخراج', transfer: 'نقل', adjust: 'جرد' };
