/** Which language's files to use when a catalog is missing in the current one. */
const FILE_LOCALES = { tr: ['tr', 'en'], en: ['en', 'tr'], ar: ['ar', 'en', 'tr'] };

/** Joins the catalog data with the texts of the current language. */
export function catalogCards(catalogs, names, content, locale) {
    return catalogs.map((catalog) => {
        const texts = content.items[catalog.nameKey];
        const fileLocale = FILE_LOCALES[locale].find((candidate) => catalog.files[candidate]) ?? null;
        const files = fileLocale ? catalog.files[fileLocale] : null;
        const available = catalog.status === 'available' && Boolean(files?.pages.length);

        return {
            id: catalog.id,
            color: catalog.color,
            name: names[catalog.nameKey],
            familyLabel: texts.family,
            descriptor: texts.descriptor,
            text: texts.text,
            available,
            alcoholFree: catalog.alcoholFree,
            coverPhoto: catalog.coverPhoto ?? null,
            fallbackNote: available && fileLocale !== locale ? content.fallbackNote : '',
            files: available ? files : null,
            pdfName: `AROMENZA-${catalog.id}-${fileLocale}.pdf`,
        };
    });
}
