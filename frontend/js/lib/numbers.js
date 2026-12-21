/** Formats a statistic: "6.000+" (tr, ar), "6,000+" (en); Turkish puts the percent sign first: "%90". */
export function formatStat(value, decimals, suffix, locale) {
    const number = new Intl.NumberFormat(locale === 'en' ? 'en' : 'tr-TR', {
        minimumFractionDigits: decimals,
        maximumFractionDigits: decimals,
        useGrouping: true,
    }).format(value);

    return suffix === '%' && locale === 'tr' ? `%${number}` : `${number}${suffix}`;
}
