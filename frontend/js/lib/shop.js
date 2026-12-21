/** Puts values into a text: fill('Photo {n}', { n: 2 }). */
export function fill(text, values) {
    return Object.entries(values).reduce((out, [key, value]) => out.replaceAll(`{${key}}`, value), text);
}

/** The right plural form for a number: forms has the CLDR names (one, two, few, many, other). */
export function plural(forms, n, locale) {
    return fill(forms[new Intl.PluralRules(locale).select(n)] ?? forms.other, { n });
}

/** 1200 -> "1,200 ل.س", the same as the server writes it. */
export function money(value, currency) {
    const number = Number(value).toLocaleString('en-US', { maximumFractionDigits: 2 });
    return currency ? `${number} ${currency}` : number;
}

export function whatsapp(number, message) {
    return `https://wa.me/${number.replace(/\D/g, '')}?text=${encodeURIComponent(message)}`;
}

/** Makes spellings of the same Arabic word equal for the search: أ/ا, ة/ه, ى/ي and vowel marks. */
export function normalize(text) {
    return String(text ?? '')
        .toLocaleLowerCase()
        .replace(/[أإآ]/g, 'ا')
        .replace(/ة/g, 'ه')
        .replace(/ى/g, 'ي')
        .replace(/[\u064B-\u0652\u0640]/g, '')
        .trim();
}
