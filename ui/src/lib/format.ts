import type { Progress } from '#lib/api.ts';
import { lang, t, type Lang } from '#lib/i18n.svelte.ts';

const relativeFor = (l: Lang) => new Intl.RelativeTimeFormat(l === 'fa' ? 'fa-IR' : 'en', { numeric: 'auto' });
const STEPS: [Intl.RelativeTimeFormatUnit, number][] = [
	['year', 31_536_000],
	['month', 2_592_000],
	['week', 604_800],
	['day', 86_400],
	['hour', 3_600],
	['minute', 60]
];

/** "2 hours ago", "yesterday", "just now". */
export function ago(unixSeconds: number, now = Date.now() / 1000): string {
	const diff = unixSeconds - now;
	const relative = relativeFor(lang.value);
	for (const [unit, seconds] of STEPS) {
		if (Math.abs(diff) >= seconds) return relative.format(Math.round(diff / seconds), unit);
	}
	return t('format.just_now');
}

export function seconds(ms: number): string {
	return ms < 10_000 ? (ms / 1000).toFixed(1) : String(Math.round(ms / 1000));
}

// Pasted text is stored as Markdown; to the reader both are text.
const KIND_NAMES = {
	pdf: 'PDF',
	markdown: 'Text',
	text: 'Text',
	web: 'Web page',
	docx: 'Word document',
	epub: 'EPUB',
	youtube: 'YouTube video',
	audio: 'Recording'
} as const;

export function sourceMeta(kind: keyof typeof KIND_NAMES, pages: number | null): string {
	const name = t(`format.kind.${kind}`);
	if (!pages) return name;
	return `${name}, ${pages === 1 ? t('format.pages_one') : t('format.pages', { count: pages })}`;
}

/** "1:02:03" or "2:45". */
export function clock(seconds: number): string {
	const s = Math.floor(seconds);
	const mmss = `${String(Math.floor(s / 60) % 60)}:${String(s % 60).padStart(2, '0')}`;
	return s >= 3600 ? `${Math.floor(s / 3600)}:${mmss.padStart(5, '0')}` : mmss;
}

/** Where a recording's transcription is, for a source's meta line. */
export function transcribingNote(p: Progress): string {
	const mb = (bytes: number) => Math.round(bytes / 1_000_000);
	if (p.stage === 'failed') return `${p.problem} ${t('format.tries_again')}`;
	if (p.stage === 'downloading')
		return p.total
			? t('format.dl_transcriber_mb', { done: mb(p.done), total: mb(p.total) })
			: t('format.dl_transcriber');
	if (p.stage === 'listening' && p.done)
		return t('format.transcribing_time', {
			time: p.total
				? `${clock(p.done)} ${t('format.time_of', { total: clock(p.total) })}`
				: clock(p.done)
		});
	if (p.stage === 'listening') return t('format.transcribing');
	return t('format.transcribing_waiting');
}

/** Where the OCR of a scanned PDF is, for a source's meta line. */
export function readingNote(p: Progress): string {
	const mb = (bytes: number) => Math.round(bytes / 1_000_000);
	if (p.stage === 'failed') return `${p.problem} ${t('format.tries_again')}`;
	if (p.stage === 'downloading')
		return p.total
			? t('format.dl_reader_mb', { done: mb(p.done), total: mb(p.total) })
			: t('format.dl_reader');
	if (p.stage === 'reading') return t('format.reading', { done: p.done, total: p.total });
	return t('format.reading_waiting');
}

/** Where the embedding of a notebook's passages is, under the source list. */
export function embeddingNote(p: Progress): string {
	const mb = (bytes: number) => Math.round(bytes / 1_000_000);
	if (p.stage === 'downloading')
		return p.total
			? t('format.embedding_dl_mb', { done: mb(p.done), total: mb(p.total) })
			: t('format.embedding_dl');
	if (p.stage === 'failed') return t('format.embedding_off', { problem: p.problem });
	if (p.stage === 'embedding' && p.total)
		return t('format.embedding', { percent: Math.floor((p.done / p.total) * 100) });
	return t('format.embedding_waiting');
}
