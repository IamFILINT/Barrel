//! Picks the passages a question gets answered from: keyword hits fused with
//! hits by meaning, their neighbors in the same section, and for Deep search,
//! whole sections the model asked for.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use sha2::{Digest, Sha256};

use crate::Result;
use crate::chunk;
use crate::doc;
use crate::embed::Embedder;
use crate::index::{ChunkRow, Hit, Index, query_terms};
use crate::notebook::{Notebook, Source, letter_for};
use crate::pdf;
use crate::web;

pub const HITS: usize = 8;
/// Keyword candidates considered when ranking.
const CANDIDATES: usize = 24;
/// Extra hits so a source without a top-8 hit still gets its best passage.
/// Questions that span two sources otherwise lose the weaker one.
const DIVERSITY_EXTRA: usize = 3;
/// Upper bound on passage text sent with one question.
pub const CHAR_BUDGET: usize = 40_000;
const OUTLINE_LINES_PER_SOURCE: usize = 40;
/// Reciprocal rank fusion's damping constant, from Cormack et al. (2009).
const RRF_K: f64 = 60.0;
/// Weight of the keyword list against the list by meaning in the fusion.
/// Questions worded differently from their source are found more often with
/// meaning weighted higher, while keyword hits still lift exact names and
/// numbers.
const KEYWORD_WEIGHT: f64 = 0.3;

#[derive(Debug, Clone, PartialEq)]
pub struct Passage {
    /// Source letter + chunk ord, e.g. "B12". The model cites this.
    pub label: String,
    pub source_id: String,
    pub ord: u32,
    pub page_start: Option<u32>,
    pub page_end: Option<u32>,
    pub section: String,
    pub text: String,
}

/// A web page cited from evidence fetched for one question. Search results
/// are not notebook sources: they answer the question that found them and
/// stay out of the notebook until the reader saves one.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebSource {
    /// `web-` plus the first 12 hex digits of the address's SHA-256, so the
    /// same page is named the same way in every answer that cites it.
    pub id: String,
    /// The letter its passages are cited by, following the notebook's.
    pub letter: String,
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct Context {
    pub hits: Vec<Hit>,
    pub passages: Vec<Passage>,
    /// Web evidence beside the notebook's own passages.
    pub web: Vec<WebSource>,
}

/// The id a fetched page is cited by before it joins the notebook.
pub fn web_source_id(url: &str) -> String {
    let digest = Sha256::digest(url.as_bytes());
    let hex: String = digest[..6].iter().map(|b| format!("{b:02x}")).collect();
    format!("web-{hex}")
}

/// Outline lines for fetched pages, in the notebook outline's wording.
pub fn web_outline(web: &[WebSource]) -> String {
    let mut out = String::new();
    for source in web {
        let origin = reqwest::Url::parse(&source.url)
            .ok()
            .and_then(|url| url.host_str().map(str::to_owned))
            .map(|host| format!(", from the web at {host}"))
            .unwrap_or_default();
        out.push_str(&format!(
            "{}. {} (Web{origin})\n",
            source.letter, source.title
        ));
    }
    out
}

/// Passages and source records for pages a web search fetched, lettered
/// after the notebook's own sources. A page that yields no readable text
/// joins `failures` with its reason, so one bad page costs only itself.
pub fn web_evidence(
    pages: Vec<(String, web::Page)>,
    first_letter: usize,
) -> (Vec<Passage>, Vec<WebSource>, Vec<(String, String)>) {
    let mut passages = Vec::new();
    let mut sources = Vec::new();
    let mut failures = Vec::new();
    for (url, page) in pages {
        let extracted = if let Some(video) = &page.transcript {
            Ok((
                video.title.clone(),
                doc::markdown(video.markdown.clone()),
                true,
            ))
        } else if page.is_pdf() {
            let title = pdf::title(&page.bytes).unwrap_or_else(|| web::file_name(&url));
            pdf::extract_bytes(&page.bytes).map(|doc| (title, doc, false))
        } else {
            page.html()
                .and_then(|html| web::extract(&html, Some(&url)))
                .map(|(title, mut doc)| {
                    // Figures aren't saved for one answer; their marks would
                    // only reach the model as replacement characters.
                    doc.take_marks();
                    (
                        if title.trim().is_empty() {
                            url.clone()
                        } else {
                            title
                        },
                        doc,
                        true,
                    )
                })
        };
        let (title, doc, markdown) = match extracted {
            Ok(extracted) => extracted,
            Err(e) => {
                failures.push((url, e.to_string()));
                continue;
            }
        };
        let chunks = chunk::split(&doc, markdown);
        if chunks.is_empty() {
            failures.push((url, "No readable text could be read from this page.".into()));
            continue;
        }
        let letter = letter_for(first_letter + sources.len());
        let id = web_source_id(&url);
        for chunk in chunks {
            passages.push(Passage {
                label: format!("{letter}{}", chunk.ord),
                source_id: id.clone(),
                ord: chunk.ord,
                page_start: chunk.page_start,
                page_end: chunk.page_end,
                section: chunk.section,
                text: chunk.text,
            });
        }
        sources.push(WebSource {
            id,
            letter,
            title,
            url,
        });
    }
    (passages, sources, failures)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionRef {
    pub source_id: String,
    /// Position in the source's section list.
    pub ord: usize,
}

#[derive(Default)]
struct Picker {
    rows: Vec<ChunkRow>,
    seen: HashSet<(String, u32)>,
    used: usize,
}

impl Picker {
    fn add(&mut self, row: ChunkRow) {
        if self.used + row.text.len() > CHAR_BUDGET
            || !self.seen.insert((row.source_id.clone(), row.ord))
        {
            return;
        }
        self.used += row.text.len();
        self.rows.push(row);
    }

    fn into_passages(self, nb: &Notebook, chat_excluded: &[String]) -> Vec<Passage> {
        let position = |id: &str| {
            nb.sources
                .iter()
                .position(|s| s.id == id)
                .unwrap_or(usize::MAX)
        };
        let mut rows = self.rows;
        rows.sort_by_key(|r| (position(&r.source_id), r.ord));
        rows.into_iter()
            .filter_map(|r| {
                let source = nb.source(&r.source_id)?;
                if source.excluded || chat_excluded.contains(&source.id) {
                    return None;
                }
                Some(Passage {
                    label: format!("{}{}", source.letter, r.ord),
                    source_id: r.source_id,
                    ord: r.ord,
                    page_start: r.page_start,
                    page_end: r.page_end,
                    section: r.section,
                    text: r.text,
                })
            })
            .collect()
    }
}

/// Passages for a question: its hits, each with its neighbors. A question no
/// keyword matches, such as "Summarize the key points" or one worded unlike
/// the sources, also gets an overview of every source in the room the
/// passages nearest in meaning leave.
pub fn gather(
    index: &Index,
    nb: &Notebook,
    question: &str,
    chat_excluded: &[String],
) -> Result<Context> {
    let (hits, keyword_matched) = rank(index, nb, question)?;
    let mut picker = Picker::default();
    pick_hits(index, &hits, &mut picker)?;
    if !keyword_matched {
        pick_overview(index, nb, &mut picker, chat_excluded)?;
    }
    Ok(Context {
        passages: picker.into_passages(nb, chat_excluded),
        hits,
        web: Vec::new(),
    })
}

/// What to search for a question. A short follow-up such as "why?" has too
/// few words of its own, so the previous question's words are searched too.
pub fn search_text(question: &str, previous: Option<&str>) -> String {
    match previous {
        Some(previous) if query_terms(question).len() < 3 => format!("{previous} {question}"),
        _ => question.to_string(),
    }
}

/// Below this share of a question's terms found in the sources, the question
/// is taken to be in another language than they are.
const KNOWN_SHARE_MIN: f64 = 0.5;
/// Characters of each source's opening shown to the model to name its language.
const SAMPLE_CHARS: usize = 300;

/// When few of the question's words occur in the sources, as when it is asked
/// in another language, the openings of a few sources, from which the model
/// can tell what language to search in.
pub fn foreign_question(
    index: &Index,
    nb: &Notebook,
    search: &str,
    chat_excluded: &[String],
) -> Result<Option<String>> {
    if index.known_share(search)? >= KNOWN_SHARE_MIN {
        return Ok(None);
    }
    let mut openings = Vec::new();
    for source in nb
        .sources
        .iter()
        .filter(|s| !s.excluded && !chat_excluded.contains(&s.id))
        .take(3)
    {
        if let Some(row) = index.chunk(&source.id, 0)? {
            openings.push(row.text.chars().take(SAMPLE_CHARS).collect::<String>());
        }
    }
    Ok((!openings.is_empty()).then(|| openings.join("\n\n")))
}

/// How much of a question the user's own documents already answer, read from
/// the retrieval itself rather than from the answer's confidence. It decides
/// whether the web is worth searching on top of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Coverage {
    /// No uploaded source is switched on, so nothing is covered.
    None,
    /// Few of the question's terms occur in the sources: they may not answer it.
    Weak,
    /// The sources already answer a question like this.
    Strong,
}

/// What the user's own documents answer of a question. Pages fetched from the
/// web don't count: they may be out of date, so an old chat must not stop a
/// fresh search.
pub fn coverage(
    index: &Index,
    nb: &Notebook,
    search: &str,
    chat_excluded: &[String],
) -> Result<Coverage> {
    let included = nb
        .sources
        .iter()
        .filter(|s| !s.excluded && !chat_excluded.contains(&s.id))
        .count();
    if included == 0 {
        return Ok(Coverage::None);
    }
    Ok(if index.known_share(search)? >= KNOWN_SHARE_MIN {
        Coverage::Strong
    } else {
        Coverage::Weak
    })
}

/// An overview of every source: the opening of each section, then the text
/// that follows, with the budget shared evenly between sources.
pub fn gather_overview(index: &Index, nb: &Notebook, chat_excluded: &[String]) -> Result<Context> {
    let mut picker = Picker::default();
    pick_overview(index, nb, &mut picker, chat_excluded)?;
    Ok(Context {
        passages: picker.into_passages(nb, chat_excluded),
        hits: Vec::new(),
        web: Vec::new(),
    })
}

/// Adds an overview of every source in the budget `picker` has left.
fn pick_overview(
    index: &Index,
    nb: &Notebook,
    picker: &mut Picker,
    chat_excluded: &[String],
) -> Result<()> {
    let included_count = nb
        .sources
        .iter()
        .filter(|s| !s.excluded && !chat_excluded.contains(&s.id))
        .count();
    let share = (CHAR_BUDGET - picker.used) / included_count.max(1);
    for source in nb
        .sources
        .iter()
        .filter(|s| !s.excluded && !chat_excluded.contains(&s.id))
    {
        let rows = index.chunks_between(&source.id, 0, usize::MAX)?;
        let opens_section = |i: usize| i == 0 || rows[i].section != rows[i - 1].section;
        let order = (0..rows.len())
            .filter(|&i| opens_section(i))
            .chain((0..rows.len()).filter(|&i| !opens_section(i)));
        let mut used = 0;
        for i in order {
            if used + rows[i].text.len() > share {
                continue;
            }
            used += rows[i].text.len();
            picker.add(rows[i].clone());
        }
    }
    Ok(())
}

/// The top hits in the sources answers use, plus the best hit of each source
/// that ranks among the candidates but not in the top `HITS`, and whether any
/// keyword matched. Keyword hits are fused with hits by meaning once the
/// search model and vectors are there.
pub fn rank(index: &Index, nb: &Notebook, question: &str) -> Result<(Vec<Hit>, bool)> {
    // Loading the model takes a second or two; skip it while nothing is embedded.
    let embedder = if index.vector_count()? > 0 {
        Embedder::shared()
    } else {
        None
    };
    let filter = nb
        .sources
        .iter()
        .any(|s| s.excluded)
        .then(|| nb.included().map(|s| s.id.as_str()).collect::<Vec<&str>>());
    let keyword = match &filter {
        Some(ids) => index.search_in(question, CANDIDATES, ids)?,
        None => index.search(question, CANDIDATES)?,
    };
    let dense = match embedder.as_deref() {
        Some(embedder) => {
            index.dense_search(&embedder.query(question)?, CANDIDATES, filter.as_deref())?
        }
        None => Vec::new(),
    };
    Ok((diversify(fuse(&keyword, &dense)), !keyword.is_empty()))
}

/// Weighted reciprocal rank fusion: each list adds weight / (k + rank) to a
/// chunk's score.
pub fn fuse(keyword: &[Hit], dense: &[Hit]) -> Vec<Hit> {
    if dense.is_empty() {
        return keyword.to_vec();
    }
    let mut scores: HashMap<i64, Hit> = HashMap::new();
    for (list, weight) in [(keyword, KEYWORD_WEIGHT), (dense, 1.0)] {
        for (rank, hit) in list.iter().enumerate() {
            let entry = scores.entry(hit.chunk_id).or_insert(Hit {
                score: 0.0,
                ..hit.clone()
            });
            entry.score += weight / (RRF_K + rank as f64 + 1.0);
        }
    }
    let mut fused: Vec<Hit> = scores.into_values().collect();
    fused.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then(a.chunk_id.cmp(&b.chunk_id))
    });
    fused
}

pub fn diversify(candidates: Vec<Hit>) -> Vec<Hit> {
    let mut out: Vec<Hit> = candidates.iter().take(HITS).cloned().collect();
    for hit in candidates.into_iter().skip(HITS) {
        if out.len() == HITS + DIVERSITY_EXTRA {
            break;
        }
        if !out.iter().any(|h| h.source_id == hit.source_id) {
            out.push(hit);
        }
    }
    out
}

/// Ranked hits first, then each hit's neighbors within the same section.
fn pick_hits(index: &Index, hits: &[Hit], picker: &mut Picker) -> Result<()> {
    let mut hit_rows = Vec::new();
    for hit in hits {
        if let Some(row) = index.chunk(&hit.source_id, hit.ord)? {
            hit_rows.push(row.clone());
            picker.add(row);
        }
    }
    for row in &hit_rows {
        for ord in [row.ord.checked_sub(1), row.ord.checked_add(1)]
            .into_iter()
            .flatten()
        {
            if let Some(neighbor) = index.chunk(&row.source_id, ord)?
                && neighbor.section == row.section
            {
                picker.add(neighbor);
            }
        }
    }
    Ok(())
}

/// Keyword hits first, then the chunks of each picked section, within the budget.
pub fn gather_with_sections(
    index: &Index,
    nb: &Notebook,
    question: &str,
    picks: &[SectionRef],
    chat_excluded: &[String],
) -> Result<Context> {
    let (hits, _) = rank(index, nb, question)?;
    let mut picker = Picker::default();
    for hit in &hits {
        if let Some(row) = index.chunk(&hit.source_id, hit.ord)? {
            picker.add(row);
        }
    }
    for pick in picks {
        let sections = index.sections(&pick.source_id)?;
        let Some(section) = sections.get(pick.ord) else {
            continue;
        };
        let end = sections[pick.ord + 1..]
            .iter()
            .find(|s| s.depth <= section.depth)
            .map_or(usize::MAX, |s| s.start);
        for row in index.chunks_between(&pick.source_id, section.start, end)? {
            picker.add(row);
        }
    }
    Ok(Context {
        passages: picker.into_passages(nb, chat_excluded),
        hits,
        web: Vec::new(),
    })
}

/// Source list with each source's headings, for the prompt. With
/// `section_ids`, headings carry ids like `A§3` that Deep search can pick.
pub fn outline(
    index: &Index,
    nb: &Notebook,
    source_ids: &[&str],
    section_ids: bool,
    chat_excluded: &[String],
) -> Result<String> {
    let mut out = String::new();
    for source in nb
        .sources
        .iter()
        .filter(|s| source_ids.contains(&s.id.as_str()) && !chat_excluded.contains(&s.id))
    {
        let pages = index
            .pages(&source.id)?
            .map(|p| format!(", {p} pages"))
            .unwrap_or_default();
        let origin = match source
            .url
            .as_deref()
            .and_then(|url| reqwest::Url::parse(url).ok())
            .and_then(|url| url.host_str().map(str::to_owned))
        {
            // The host lets the model name the site in its prose.
            Some(host) => format!(", from the web at {host}"),
            None => String::new(),
        };
        out.push_str(&format!(
            "{}. {} ({:?}{origin}{pages})\n",
            source.letter, source.title, source.kind
        ));
        let sections = index.sections(&source.id)?;
        let limit = if section_ids {
            usize::MAX
        } else {
            OUTLINE_LINES_PER_SOURCE
        };
        for (ord, s) in sections.iter().enumerate().take(limit) {
            let indent = "  ".repeat(s.depth as usize);
            if section_ids {
                out.push_str(&format!("{indent}{}§{ord} {}\n", source.letter, s.title));
            } else {
                out.push_str(&format!("{indent}{}\n", s.title));
            }
        }
        if sections.len() > limit {
            out.push_str(&format!("  ({} more headings)\n", sections.len() - limit));
        }
    }
    Ok(out)
}

/// One passage hit returned by interactive notebook/library search.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PassageHit {
    pub label: String,
    pub source_id: String,
    pub source_title: String,
    pub letter: String,
    pub ord: u32,
    pub page_start: Option<u32>,
    pub section: String,
    pub snippet: String,
    pub score: f64,
}

/// Similarity below which a passage found only by meaning is left out of
/// interactive search. The search model always has a nearest passage, so
/// without a floor every query finds something. Measured on a notebook of 12
/// English and Serbian sources: the best passage scored 0.32 to 0.76 for 14
/// keyword and concept queries, and 0.08 to 0.24 for 13 off-topic and
/// nonsense ones. Answers don't use it: `rank` wants the nearest passages
/// whatever their score.
const MEANING_FLOOR: f64 = 0.28;

/// Characters of a passage shown with a search hit.
const SNIPPET_CHARS: usize = 220;

/// The query as a vector for `search_passages`, or None while the notebook
/// has no vectors or the search model isn't downloaded.
pub fn query_vector(index: &Index, query: &str) -> Result<Option<Vec<f32>>> {
    // Loading the model takes a second or two; skip it while nothing is embedded.
    if index.vector_count()? == 0 {
        return Ok(None);
    }
    Embedder::shared()
        .map(|embedder| embedder.query(query))
        .transpose()
}

/// Interactive search over a notebook's passages, without a model call:
/// keyword hits fused with the passages near `vector` in meaning. `vector`
/// comes from `query_vector`, which a search over several notebooks computes
/// once. When neither finds anything, passages that contain the query as
/// typed are returned, which finds part of a word.
pub fn search_passages(
    index: &Index,
    nb: &Notebook,
    query: &str,
    vector: Option<&[f32]>,
    limit: usize,
    include_excluded: bool,
) -> Result<Vec<PassageHit>> {
    let query = query.trim();
    if query.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    let filter = (!include_excluded && nb.sources.iter().any(|s| s.excluded))
        .then(|| nb.included().map(|s| s.id.as_str()).collect::<Vec<&str>>());
    let fetch_limit = limit.max(CANDIDATES);
    let keyword = match &filter {
        Some(ids) => index.search_in(query, fetch_limit, ids)?,
        None => index.search(query, fetch_limit)?,
    };
    let mut dense = match vector {
        Some(vector) => index.dense_search(vector, fetch_limit, filter.as_deref())?,
        None => Vec::new(),
    };
    dense.retain(|hit| hit.score >= MEANING_FLOOR);
    let mut out = Vec::new();
    for hit in fuse(&keyword, &dense).into_iter().take(limit) {
        let Some(source) = nb.source(&hit.source_id) else {
            continue;
        };
        if let Some(row) = index.chunk(&hit.source_id, hit.ord)? {
            out.push(passage_hit(source, row, query, hit.score));
        }
    }
    if !out.is_empty() {
        return Ok(out);
    }
    let needle = query.to_lowercase();
    let searched = nb
        .sources
        .iter()
        .filter(|s| include_excluded || !s.excluded);
    for source in searched {
        for row in index.chunks_between(&source.id, 0, usize::MAX)? {
            if row.text.to_lowercase().contains(&needle)
                || row.section.to_lowercase().contains(&needle)
            {
                out.push(passage_hit(source, row, query, 0.1));
                if out.len() == limit {
                    return Ok(out);
                }
            }
        }
    }
    Ok(out)
}

fn passage_hit(source: &Source, row: ChunkRow, query: &str, score: f64) -> PassageHit {
    PassageHit {
        label: format!("{}{}", source.letter, row.ord),
        source_id: source.id.clone(),
        source_title: source.title.clone(),
        letter: source.letter.clone(),
        ord: row.ord,
        page_start: row.page_start,
        snippet: snippet_around(&row.text, query, SNIPPET_CHARS),
        section: row.section,
        score,
    }
}

/// Short single-line excerpt centered around the first match of `query` (or
/// its first matching term), falling back to the start of `text`.
pub fn snippet_around(text: &str, query: &str, max_chars: usize) -> String {
    let flat: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let total = flat.chars().count();
    if total <= max_chars {
        return flat;
    }
    let lower = flat.to_lowercase();
    let needle = query.trim().to_lowercase();
    let match_byte = (!needle.is_empty())
        .then(|| lower.find(&needle))
        .flatten()
        .or_else(|| {
            query_terms(query)
                .into_iter()
                .find_map(|term| lower.find(&term))
        });
    let match_char = match_byte.map_or(0, |b| lower[..b].chars().count());
    let start_char = match_char.saturating_sub(max_chars / 3);
    let end_char = (start_char + max_chars).min(total);
    let start_char = end_char.saturating_sub(max_chars);
    let excerpt: String = flat
        .chars()
        .skip(start_char)
        .take(end_char - start_char)
        .collect();
    let mut out = String::new();
    if start_char > 0 {
        out.push('…');
    }
    out.push_str(excerpt.trim());
    if end_char < total {
        out.push('…');
    }
    out
}

/// "B§12" -> section 12 of source B.
pub fn parse_section_id(nb: &Notebook, id: &str) -> Option<SectionRef> {
    let (letter, ord) = id.trim().split_once('§')?;
    Some(SectionRef {
        source_id: nb.source_by_letter(letter)?.id.clone(),
        ord: ord.parse().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(source: &str, ord: u32) -> Hit {
        Hit {
            chunk_id: i64::from(ord),
            source_id: source.into(),
            ord,
            score: 0.0,
        }
    }

    #[test]
    fn diversify_gives_each_ranked_source_a_passage() {
        let mut candidates: Vec<Hit> = (0..12).map(|i| hit("a", i)).collect();
        candidates.insert(10, hit("b", 0));
        candidates.push(hit("b", 1));
        candidates.push(hit("c", 0));
        let sources: Vec<(String, u32)> = diversify(candidates)
            .into_iter()
            .map(|h| (h.source_id, h.ord))
            .collect();
        let mut expected: Vec<(String, u32)> = (0..8).map(|i| ("a".to_string(), i)).collect();
        expected.push(("b".into(), 0));
        expected.push(("c".into(), 0));
        assert_eq!(sources, expected);
    }

    #[test]
    fn fusion_ranks_chunks_both_searches_found_first() {
        let keyword = [hit("a", 0), hit("a", 1), hit("a", 2)];
        let dense = [hit("a", 2), hit("a", 3)];
        let order: Vec<u32> = fuse(&keyword, &dense).into_iter().map(|h| h.ord).collect();
        assert_eq!(order, [2, 3, 0, 1]);
        assert_eq!(fuse(&keyword, &[]), keyword);
    }

    #[test]
    fn short_follow_ups_search_with_the_previous_question() {
        let previous = Some("How do bowerbirds decorate bowers?");
        assert!(search_text("why blue?", previous).starts_with("How do bowerbirds"));
        assert_eq!(
            search_text("Which colors do satin bowerbirds prefer?", previous),
            "Which colors do satin bowerbirds prefer?"
        );
        assert_eq!(search_text("why?", None), "why?");
    }

    #[test]
    fn overview_reads_every_source_when_no_keyword_matches() {
        let dir = std::env::temp_dir().join(format!("bowerbird-overview-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut nb = Notebook::open_or_create(&dir, "Birds").unwrap();
        // Longer than the whole budget, so without a fair share it would crowd out B.
        let long = "Satin bowerbirds paint their bowers with chewed plants.\n\n".repeat(1_000);
        nb.add_text(
            "Satin",
            &format!("# Bowers\n{long}# Diet\nFruit and insects.\n"),
        )
        .unwrap();
        nb.add_text("Vogelkop", "Moss mats sorted by color.")
            .unwrap();
        let (index, _) = Index::open_synced(&nb).unwrap();
        let passages = gather(&index, &nb, "Summarize the key points", &[])
            .unwrap()
            .passages;
        assert_eq!(
            passages,
            gather_overview(&index, &nb, &[]).unwrap().passages
        );
        assert!(
            passages.iter().any(|p| p.label == "B0"),
            "every source gets passages"
        );
        assert!(
            passages
                .iter()
                .any(|p| p.text.contains("Fruit and insects")),
            "each section's opening comes before the rest of a long section"
        );
        let satin: usize = passages
            .iter()
            .filter(|p| p.label.starts_with('A'))
            .map(|p| p.text.len())
            .sum();
        assert!(satin <= CHAR_BUDGET / 2);
    }

    /// Downloads the search model (about 200 MB), so it runs only with
    /// BOWERBIRD_LIVE=1.
    #[tokio::test]
    async fn questions_worded_unlike_the_sources_are_found_by_meaning() {
        if std::env::var("BOWERBIRD_LIVE").as_deref() != Ok("1") {
            eprintln!("skipped: set BOWERBIRD_LIVE=1 to download the search model");
            return;
        }
        crate::embed::download_for_tests().await;
        let dir = std::env::temp_dir().join(format!("bowerbird-meaning-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut nb = Notebook::open_or_create(&dir, "Birds").unwrap();
        nb.add_text(
            "Tax",
            "Value added tax is charged at each stage of production.",
        )
        .unwrap();
        let bowers = nb
            .add_text(
                "Bowers",
                "The male gathers blue bottle caps and berries to decorate his bower.",
            )
            .unwrap();
        let (mut index, _) = Index::open_synced(&nb).unwrap();
        let embedder = Embedder::shared().unwrap();
        let rows = index.unembedded(10).unwrap();
        let vectors = embedder.documents(&rows).unwrap();
        index.store_vectors(&rows, &vectors).unwrap();

        let question = "Which colours does the bird collect?";
        assert!(index.search(question, CANDIDATES).unwrap().is_empty());
        let (hits, keyword_matched) = rank(&index, &nb, question).unwrap();
        assert!(!keyword_matched);
        assert_eq!(
            hits.first().map(|h| h.source_id.as_str()),
            Some(bowers.id.as_str())
        );
        let passages = gather(&index, &nb, question, &[]).unwrap().passages;
        assert!(
            passages.iter().any(|p| p.label == "A0"),
            "the overview still comes along"
        );
    }

    #[test]
    fn switched_off_sources_are_not_searched_or_summarized() {
        let dir = std::env::temp_dir().join(format!("bowerbird-off-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut nb = Notebook::open_or_create(&dir, "History").unwrap();
        // More matching text in A than the whole budget, so an unfiltered
        // search or overview would hold only A.
        let a = nb
            .add_text(
                "Treaties",
                &"The treaty of Westphalia ended the war.\n\n".repeat(1_200),
            )
            .unwrap();
        nb.add_text("Utrecht", "The treaty of Utrecht ended another war.")
            .unwrap();
        nb.set_excluded(&a.id, true).unwrap();
        let (index, _) = Index::open_synced(&nb).unwrap();
        let passages = gather(&index, &nb, "treaty war", &[]).unwrap().passages;
        assert!(!passages.is_empty());
        assert!(passages.iter().all(|p| p.label.starts_with('B')));
        let overview = gather_overview(&index, &nb, &[]).unwrap().passages;
        assert!(!overview.is_empty() && overview.iter().all(|p| p.label.starts_with('B')));
    }

    #[test]
    fn coverage_reads_what_the_uploaded_documents_answer() {
        let dir = std::env::temp_dir().join(format!("bowerbird-coverage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut nb = Notebook::open_or_create(&dir, "History").unwrap();
        nb.add_text("Westphalia", "The Peace of Westphalia was signed in 1648.")
            .unwrap();
        let (index, _) = Index::open_synced(&nb).unwrap();
        assert_eq!(
            coverage(&index, &nb, "When was the peace of Westphalia signed?", &[]).unwrap(),
            Coverage::Strong
        );
        assert_eq!(
            coverage(&index, &nb, "Who won the last world cup?", &[]).unwrap(),
            Coverage::Weak
        );
        let empty = Notebook::open_or_create(&dir.join("empty"), "Empty").unwrap();
        let (empty_index, _) = Index::open_synced(&empty).unwrap();
        assert_eq!(
            coverage(&empty_index, &empty, "anything at all", &[]).unwrap(),
            Coverage::None
        );
    }

    #[test]
    fn interactive_passage_search_finds_keywords_and_partial_substrings() {
        let dir = std::env::temp_dir().join(format!("bowerbird-search-p-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut nb = Notebook::open_or_create(&dir, "Birds").unwrap();
        nb.add_text(
            "Satin",
            "# Courtship\nThe satin bowerbird gathers ultramarine bottle caps.",
        )
        .unwrap();
        let (index, _) = Index::open_synced(&nb).unwrap();
        let hits = search_passages(&index, &nb, "ultramarine", None, 5, false).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].label, "A0");
        assert!(hits[0].snippet.contains("ultramarine"));
        // Substring fallback finds fragments FTS5 tokenization doesn't match.
        let sub = search_passages(&index, &nb, "ramari", None, 5, false).unwrap();
        assert_eq!(sub.len(), 1);
        assert_eq!(sub[0].label, "A0");
    }

    #[test]
    fn cjk_foreign_question_search_text_and_passages() {
        let dir = std::env::temp_dir().join(format!("bowerbird-cjk-ret-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut nb = Notebook::open_or_create(&dir, "读书").unwrap();
        nb.add_text("笔记", "这是一本关于投资与心理学的读书笔记。")
            .unwrap();
        let (index, _) = Index::open_synced(&nb).unwrap();

        assert!(
            foreign_question(&index, &nb, "投资的心理学是什么？", &[])
                .unwrap()
                .is_none(),
            "same-language Chinese question must not trigger translation"
        );
        assert!(
            foreign_question(&index, &nb, "What does this book say about investing?", &[])
                .unwrap()
                .is_some(),
            "English question against Chinese source should still trigger translation"
        );

        let previous = Some("这本书讲了什么关于投资的内容？");
        assert_eq!(
            search_text("投资与心理学有什么关系？", previous),
            "投资与心理学有什么关系？"
        );
        assert!(search_text("为什么？", previous).starts_with("这本书讲了什么"));

        let hits = search_passages(&index, &nb, "投资", None, 5, false).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].label, "A0");
        assert!(hits[0].snippet.contains("投资"));
    }

    /// Downloads the search model (about 200 MB), so it runs only with
    /// BOWERBIRD_LIVE=1.
    #[tokio::test]
    async fn interactive_search_by_meaning_leaves_out_passages_far_from_the_query() {
        if std::env::var("BOWERBIRD_LIVE").as_deref() != Ok("1") {
            eprintln!("skipped: set BOWERBIRD_LIVE=1 to download the search model");
            return;
        }
        crate::embed::download_for_tests().await;
        let dir = std::env::temp_dir().join(format!("bowerbird-floor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut nb = Notebook::open_or_create(&dir, "Birds").unwrap();
        nb.add_text(
            "Tax",
            "Value added tax is charged at each stage of production.",
        )
        .unwrap();
        nb.add_text(
            "Bowers",
            "The male gathers ultramarine bottle caps and berries to decorate his bower.",
        )
        .unwrap();
        let (mut index, _) = Index::open_synced(&nb).unwrap();
        let rows = index.unembedded(10).unwrap();
        let vectors = Embedder::shared().unwrap().documents(&rows).unwrap();
        index.store_vectors(&rows, &vectors).unwrap();
        let labels = |query: &str| -> Vec<String> {
            let vector = query_vector(&index, query).unwrap();
            assert!(vector.is_some(), "the notebook has vectors");
            search_passages(&index, &nb, query, vector.as_deref(), 5, false)
                .unwrap()
                .into_iter()
                .map(|hit| hit.label)
                .collect()
        };
        // No word in common with the source: only its meaning finds it, and
        // the tax passage is too far from the question to come along.
        assert_eq!(labels("Which colours does the bird collect?"), ["B0"]);
        assert!(labels("asdfgh").is_empty());
        // Part of a word matches no keyword and nothing in meaning.
        assert_eq!(labels("ramari"), ["B0"]);
    }
}
