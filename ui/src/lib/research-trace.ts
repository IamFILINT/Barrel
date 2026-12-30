import type { Reading, ResearchDepth, SearchScope, WebWarning } from './api.ts';

export type ResearchEvidence = {
	scope: SearchScope;
	depth: ResearchDepth;
	reading: Reading | null;
	queries: string[];
	sites: string[];
	context: string[];
	warnings: WebWarning[];
};

export type AnswerOutcome = 'running' | 'completed' | 'failed' | 'cancelled';
export type StepStatus = AnswerOutcome | 'partial' | 'empty' | 'unconfirmed';
export type TraceStep = {
	id: 'request' | 'search' | 'fetch' | 'passages' | 'context' | 'writing' | 'citations' | 'saved';
	status: StepStatus;
	count?: number;
	unverified?: number;
	items?: string[];
};

export function summarizeTrace(
	evidence: ResearchEvidence,
	outcome: AnswerOutcome,
	writing: boolean,
	citations: { total: number; unverified: number }
): TraceStep[] {
	const { queries, sites, context, reading, warnings } = evidence;
	const steps: TraceStep[] = [{ id: 'request', status: 'completed' }];
	const unique = (values: string[]) => [...new Set(values.filter(Boolean))];
	const reportFor = (stage: string) => {
		const reports = warnings.filter((item) => item.stage === stage);
		if (reports.some((item) => item.status === 'failed')) return 'failed';
		if (reports.some((item) => item.status === 'partial')) return 'partial';
		if (reports.some((item) => item.status === 'no-results')) return 'empty';
		return reports.length ? 'unconfirmed' : null;
	};
	const unfinished = outcome === 'completed' ? 'unconfirmed' : outcome;
	const searchStatus = reportFor('search');
	const fetchStatus = reportFor('fetch');
	const queryItems = unique(queries);
	const siteItems = unique(sites);
	const contextItems = unique(context);
	if (queryItems.length || searchStatus) {
		steps.push({
			id: 'search',
			status: searchStatus ?? (siteItems.length || fetchStatus ? 'completed' : unfinished),
			count: queryItems.length || undefined,
			items: queryItems
		});
	}
	if (siteItems.length || fetchStatus) {
		steps.push({ id: 'fetch', status: fetchStatus ?? 'completed', count: siteItems.length || undefined, items: siteItems });
	}
	if (reading && reading.count > 0) {
		steps.push({ id: 'passages', status: 'completed', count: reading.count, items: unique(reading.sources) });
	}
	if (contextItems.length) {
		steps.push({ id: 'context', status: 'completed', count: contextItems.length, items: contextItems });
	}
	if (writing || outcome === 'completed') steps.push({ id: 'writing', status: outcome });
	if (citations.total > 0) {
		steps.push({
			id: 'citations',
			status: citations.unverified ? 'partial' : 'completed',
			count: citations.total,
			unverified: citations.unverified
		});
	}
	if (outcome === 'completed') steps.push({ id: 'saved', status: 'completed' });
	return steps;
}
