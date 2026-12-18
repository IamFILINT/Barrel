//! Questions and answers: asking with streamed, cited answers, and the saved conversations.

use std::collections::HashSet;
use std::convert::Infallible;
use std::sync::PoisonError;
use std::time::Instant;

use axum::Json;
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use bowerbird_core::ask::{self, Answer, Citation, Exchange, Timings};
use bowerbird_core::cite::{self, Piece};
use bowerbird_core::export;
use bowerbird_core::index::Index;
use bowerbird_core::notebook::{Notebook, letter_index};
use bowerbird_core::retrieve::{self, Context, Passage, WebSource};
use bowerbird_core::search;
use bowerbird_core::settings::Settings;
use bowerbird_core::web;
use futures::Stream;
use serde::{Deserialize, Serialize};

use crate::sources::{FigureView, cited_figures};
use crate::{ApiError, ApiResult, AppState, Body, blocking, notebook_dir, open_notebook};

/// Earlier turns sent with a question, so follow-ups make sense.
const HISTORY_TURNS: usize = 3;

#[derive(Deserialize)]
pub(crate) struct Question {
    question: String,
    /// Search scope: web, notebook, or hybrid.
    #[serde(default = "default_scope")]
    scope: String,
    /// Research depth: quick, deep, or comprehensive.
    #[serde(default = "default_depth")]
    depth: String,
    /// Let the model pick sections from the outline first (legacy, derived from depth).
    #[serde(default)]
    _deep: bool,
    /// Conversation to continue. Without one, the question starts a new one.
    chat: Option<String>,
    /// Source IDs to exclude from this chat.
    #[serde(default)]
    excluded_sources: Vec<String>,
}

fn default_scope() -> String {
    "hybrid".to_string()
}

fn default_depth() -> String {
    "quick".to_string()
}

/// Streams the answer as server-sent events: `passages` (the conversation id,
/// and how many passages from which sources), `text` (a JSON string), `cite`
/// (a checked citation), then `done` (the saved turn) or `error`.
pub(crate) async fn ask_question(
    State(state): State<AppState>,
    UrlPath(slug): UrlPath<String>,
    Body(body): Body<Question>,
) -> ApiResult<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>> {
    let started = Instant::now();
    if body.question.trim().is_empty() {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "Type a question first.".into(),
        ));
    }
    {
        let (library, slug, chat) = (state.library.clone(), slug.clone(), body.chat.clone());
        blocking(move || {
            let nb = Notebook::open(&notebook_dir(&library, &slug)?)?;
            if let Some(chat) = &chat {
                nb.item_path("chats", chat, "jsonl")?;
            }
            usable_sources(&nb)
        })
        .await?;
    }
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<SseEvent>();
    tokio::spawn(async move {
        // The channel closes when the reader leaves. Dropping `run_ask` then
        // stops the model stream, so an answer nobody reads isn't billed to
        // the end or saved.
        let outcome = tokio::select! {
            outcome = run_ask(state, slug, body, started, tx.clone()) => outcome,
            () = tx.closed() => return,
        };
        if let Err(ApiError(_, message)) = outcome {
            send_event(&tx, "error", &serde_json::json!({ "error": message }));
        }
    });
    let events =
        futures::stream::unfold(
            rx,
            |mut rx| async move { rx.recv().await.map(|e| (Ok(e), rx)) },
        );
    Ok(Sse::new(events).keep_alive(KeepAlive::default()))
}

pub(crate) fn send_event(
    tx: &tokio::sync::mpsc::UnboundedSender<SseEvent>,
    name: &str,
    data: &(impl Serialize + ?Sized),
) {
    let _ = tx.send(
        SseEvent::default()
            .event(name)
            .data(serde_json::to_string(data).unwrap_or_default()),
    );
}

/// Refuses work that needs sources when every source is switched off.
pub(crate) fn usable_sources(nb: &Notebook) -> ApiResult<()> {
    if !nb.sources.is_empty() && nb.included().next().is_none() {
        return Err(ApiError(
            StatusCode::BAD_REQUEST,
            "Every source is switched off. Switch one on first.".into(),
        ));
    }
    Ok(())
}

/// A conversation's turns, oldest first. A line cut short by a crash
/// shouldn't hide the rest.
pub(crate) fn read_chat(nb: &Notebook, id: &str) -> ApiResult<Vec<Answer>> {
    match std::fs::read_to_string(nb.item_path("chats", id, "jsonl")?) {
        Ok(raw) => Ok(raw
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(bowerbird_core::Error::from(e).into()),
    }
}

/// What a web search needs from the notebook before it runs: the titles of
/// the reader's own uploads, so a question they already answer needs no
/// search; the addresses already among the sources, so a found page isn't
/// fetched again under a second letter; and the next free letter, which the
/// found pages are cited by.
async fn notebook_web_context(
    state: &AppState,
    slug: &str,
) -> (Vec<String>, HashSet<String>, usize) {
    let (state, slug) = (state.clone(), slug.to_string());
    blocking(
        move || -> ApiResult<(Vec<String>, HashSet<String>, usize)> {
            let lock = state.lock_for(&slug);
            let _guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
            let nb = Notebook::open(&notebook_dir(&state.library, &slug)?)?;
            let owned = nb
                .sources
                .iter()
                .filter(|s| !s.excluded && s.url.is_none())
                .map(|s| s.title.clone())
                .collect();
            let urls = nb.sources.iter().filter_map(|s| s.url.clone()).collect();
            let first_letter = nb
                .sources
                .iter()
                .filter_map(|s| letter_index(&s.letter))
                .map(|n| n + 1)
                .max()
                .unwrap_or(0);
            Ok((owned, urls, first_letter))
        },
    )
    .await
    .unwrap_or_default()
}

/// How many web pages one question pulls in when it asks for a web search.
const WEB_SOURCES_MAX: usize = 4;

/// Searches the web for a question and turns the pages found into passages
/// for the answer. Nothing is saved: a page joins the notebook only when
/// the reader saves it, so a search can't grow the notebook on its own.
/// What failed, and why, is reported as it happens; a partial result keeps
/// what succeeded.
#[expect(
    clippy::too_many_arguments,
    reason = "each argument is a separate input the caller already holds"
)]
async fn fetch_web_evidence(
    state: &AppState,
    slug: &str,
    question: &str,
    coverage: retrieve::Coverage,
    force: bool,
    client: &genai::Client,
    model: &str,
    tx: &tokio::sync::mpsc::UnboundedSender<SseEvent>,
) -> ApiResult<(Vec<Passage>, Vec<WebSource>)> {
    let settings = state.settings().clone();
    let reach = state.reach;
    let (owned, known_urls, first_letter) = notebook_web_context(state, slug).await;
    // Asking for the web searches whatever the model thought of the
    // question. In hybrid scope the model judges whether the notebook
    // already covers it, and an answer that it needs no fresh information
    // means there is nothing to search for.
    let queries = if force {
        search::queries(client, model, question).await?
    } else {
        search::queries_if_needed(
            client,
            model,
            question,
            &owned,
            coverage == retrieve::Coverage::Strong,
        )
        .await?
    };
    if queries.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    send_event(
        tx,
        "web_search",
        &serde_json::json!({ "queries": &queries, "coverage": coverage }),
    );
    let outcomes =
        futures::future::join_all(queries.iter().map(|query| search::search(&settings, query)))
            .await;
    // One query failing says nothing about the others; what they found is kept.
    let (searched, failed): (Vec<_>, Vec<_>) = outcomes.into_iter().partition(Result::is_ok);
    let failed: Vec<bowerbird_core::Error> = failed.into_iter().filter_map(Result::err).collect();
    let mut hits = search::merge(searched.into_iter().filter_map(Result::ok).collect());
    // A page already among the sources is cited from the notebook, not
    // fetched again beside it.
    hits.retain(|hit| !known_urls.contains(&hit.url));
    hits.truncate(WEB_SOURCES_MAX);
    if hits.is_empty() {
        send_event(
            tx,
            "web_error",
            &serde_json::json!({
                "stage": "search",
                "status": if failed.is_empty() { "no-results" } else { "failed" },
                "provider": provider(&settings),
                "message": search_problem(&failed, &queries),
                "queries": &queries,
            }),
        );
        return Ok((Vec::new(), Vec::new()));
    }
    if !failed.is_empty() {
        send_event(
            tx,
            "web_error",
            &serde_json::json!({
                "stage": "search",
                "status": "partial",
                "provider": provider(&settings),
                "message": search_problem(&failed, &queries),
                "queries": &queries,
            }),
        );
    }
    // Fetched together, before the lock, so a slow site doesn't hold the notebook.
    let fetches = futures::future::join_all(hits.into_iter().map(|hit| async move {
        match web::fetch(&hit.url, reach).await {
            Ok(page) => Ok((hit.url, page)),
            // The reason each page failed, so a warning can name them.
            Err(e) => Err((hit.url, e.to_string())),
        }
    }))
    .await;
    let (fetched, failed): (Vec<_>, Vec<_>) = fetches.into_iter().partition(Result::is_ok);
    let failed: Vec<(String, String)> = failed.into_iter().filter_map(Result::err).collect();
    let pages: Vec<(String, web::Page)> = fetched.into_iter().filter_map(Result::ok).collect();
    // Reading a page's text is the slow part, so it runs off the async
    // runtime; a page with nothing readable in it is reported like a fetch
    // that failed, beside the pages that did work.
    let (passages, sources, unreadable) =
        blocking(move || Ok(retrieve::web_evidence(pages, first_letter))).await?;
    let lagging: Vec<(String, String)> = failed.into_iter().chain(unreadable).collect();
    if passages.is_empty() {
        send_event(
            tx,
            "web_error",
            &serde_json::json!({
                "stage": "fetch",
                "status": "failed",
                "message": fetch_problem(&lagging),
                "urls": lagging.iter().map(|(url, _)| url).collect::<Vec<_>>(),
            }),
        );
        return Ok((Vec::new(), Vec::new()));
    }
    if !lagging.is_empty() {
        send_event(
            tx,
            "web_error",
            &serde_json::json!({
                "stage": "fetch",
                "status": "partial",
                "message": fetch_problem(&lagging),
                "urls": lagging.iter().map(|(url, _)| url).collect::<Vec<_>>(),
            }),
        );
    }
    send_event(
        tx,
        "web_sources",
        &serde_json::json!({
            "sites": sources.iter().map(|source| source.url.clone()).collect::<Vec<_>>(),
            "sources": &sources,
        }),
    );
    Ok((passages, sources))
}

/// The backend the settings pick, named as the UI names it.
fn provider(settings: &Settings) -> &'static str {
    match settings.search.backend {
        search::Backend::DuckDuckGo => "DuckDuckGo",
        search::Backend::SearXng => "SearXNG",
    }
}

/// Why a web search left the answer without the pages it wanted, for the
/// warning the UI shows. Searches that all failed, some failed, or found
/// nothing are different problems.
fn search_problem(failed: &[bowerbird_core::Error], queries: &[String]) -> String {
    if failed.is_empty() {
        return format!(
            "No pages were found for {}.",
            if queries.len() == 1 {
                "that search".to_string()
            } else {
                "those searches".to_string()
            }
        );
    }
    let why = failed
        .iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    if failed.len() == queries.len() {
        format!("Every search failed: {why}")
    } else {
        format!(
            "{} of {} searches failed: {why}",
            failed.len(),
            queries.len()
        )
    }
}

/// Why pages that were found couldn't be fetched, one line naming each.
fn fetch_problem(failed: &[(String, String)]) -> String {
    let why = failed
        .iter()
        .map(|(url, message)| format!("{url}: {message}"))
        .collect::<Vec<_>>()
        .join(" ");
    if failed.len() == 1 {
        format!("A page couldn't be fetched: {why}")
    } else {
        format!("{} pages couldn't be fetched: {why}", failed.len())
    }
}

/// Notes and past conversations whose text mentions the question's terms,
/// formatted as extra context the answer may draw on. Kept separate from
/// sourced passages: a match here is supporting material, not a citable
/// passage with a stable label.
fn notebook_context(nb: &Notebook, question: &str) -> String {
    let needle = question.trim().to_lowercase();
    let terms: Vec<&str> = bowerbird_core::index::query_terms(question);
    if needle.is_empty() && terms.is_empty() {
        return String::new();
    }
    let matches = |haystack: &str| {
        let lower = haystack.to_lowercase();
        (!needle.is_empty() && lower.contains(&needle))
            || (!terms.is_empty() && terms.iter().all(|t| lower.contains(t)))
    };

    let mut out = String::new();
    let mut count = 0usize;
    const MAX: usize = 6;

    if let Ok(items) = nb.items("notes", "md") {
        for item in items {
            if count >= MAX {
                break;
            }
            let Ok((title, body)) = nb.read_note(&item.id) else {
                continue;
            };
            let plain = ask::plain_text(&body);
            if matches(&title) || matches(&plain) {
                out.push_str(&format!(
                    "\nNote “{}”:\n{}\n",
                    title,
                    retrieve::snippet_around(&plain, question, 300)
                ));
                count += 1;
            }
        }
    }

    if let Ok(items) = nb.items("chats", "jsonl") {
        for item in items {
            if count >= MAX {
                break;
            }
            let Ok(turns) = read_chat(nb, &item.id) else {
                continue;
            };
            let Some(first) = turns.first() else {
                continue;
            };
            let chat_title = first.question.clone();
            for turn in turns.iter() {
                if count >= MAX {
                    break;
                }
                let plain = ask::plain_text(&turn.text);
                if matches(&turn.question) || matches(&plain) {
                    out.push_str(&format!(
                        "\nEarlier conversation “{}”:\n{}\n",
                        chat_title,
                        retrieve::snippet_around(&plain, question, 300)
                    ));
                    count += 1;
                }
            }
        }
    }

    if out.is_empty() {
        String::new()
    } else {
        format!(
            "\n---\nFrom this notebook's notes and past conversations:{}\n---",
            out
        )
    }
}

async fn run_ask(
    state: AppState,
    slug: String,
    body: Question,
    started: Instant,
    tx: tokio::sync::mpsc::UnboundedSender<SseEvent>,
) -> ApiResult<()> {
    let question = body.question.trim().to_string();
    let scope = body.scope.clone();
    let depth = body.depth.clone();
    let is_deep = depth == "deep" || depth == "comprehensive";
    let is_web_scope = scope == "web" || scope == "hybrid";
    let is_notebook_scope = scope == "notebook" || scope == "hybrid";

    let (history, chat, search, coverage, foreign, deep, style, mut plain, chat_excluded) = {
        let (state, slug, deep, chat, question) = (
            state.clone(),
            slug.clone(),
            is_deep,
            body.chat,
            question.clone(),
        );
        blocking(move || {
            // Before opening: the sync below drops what the opened notebook
            // doesn't list, such as a source added while waiting for the lock.
            let lock = state.lock_for(&slug);
            let _guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
            let dir = notebook_dir(&state.library, &slug)?;
            let nb = Notebook::open(&dir)?;
            let style = nb.chat.clone();
            let chat = chat.unwrap_or_else(|| nb.new_item_id("chats", "jsonl"));
            let log = read_chat(&nb, &chat)?;
            let history: Vec<Exchange> = log[log.len().saturating_sub(HISTORY_TURNS)..]
                .iter()
                .map(Exchange::from)
                .collect();
            // Chat-level excluded sources: from the last answer and the request.
            let chat_excluded: Vec<String> = log
                .last()
                .map(|a| a.excluded_sources.clone())
                .unwrap_or_default()
                .into_iter()
                .chain(body.excluded_sources.clone())
                .collect();
            let search =
                retrieve::search_text(&question, history.last().map(|e| e.question.as_str()));
            let (index, _) = Index::open_synced(&nb)?;
            // How much of the question the user's own documents answer, read
            // from the retrieval itself: the web is searched when they don't
            // cover it, not when the answer merely sounds unsure.
            let coverage = retrieve::coverage(&index, &nb, &search, &chat_excluded)?;
            let foreign = retrieve::foreign_question(&index, &nb, &search, &chat_excluded)?;

            // Scope: notebook - only use notebook sources, no web search
            // Scope: web - only use web search, no notebook sources
            // Scope: hybrid - use both (current behavior)
            let use_notebook = is_notebook_scope && !nb.sources.is_empty();

            // With no sources and notebook scope, this is an ordinary conversation
            if !use_notebook {
                return Ok((
                    history,
                    chat,
                    search,
                    coverage,
                    foreign,
                    None,
                    style,
                    true,
                    chat_excluded,
                ));
            }

            // For quick depth, do simple retrieval without outline
            if !is_deep {
                return Ok((
                    history,
                    chat,
                    search,
                    coverage,
                    foreign,
                    None,
                    style,
                    false,
                    chat_excluded,
                ));
            }

            // Deep or comprehensive: do outline-based retrieval
            let ids: Vec<&str> = nb
                .sources
                .iter()
                .filter(|s| !s.excluded && !chat_excluded.contains(&s.id))
                .map(|s| s.id.as_str())
                .collect();
            let outline = retrieve::outline(&index, &nb, &ids, true, &chat_excluded)?;
            Ok((
                history,
                chat,
                search,
                coverage,
                foreign,
                Some((nb, outline)),
                style,
                false,
                chat_excluded,
            ))
        })
        .await?
    };
    // The model is fixed to the operator's endpoint; a notebook style or
    // request can't switch it.
    let (model, thinking) = state.settings().for_notebook(&style);
    let session = format!("{slug}:{chat}");
    let client = ask::client_for_session(state.settings.clone(), thinking, &session)?;
    let (helper_client, helper_model) =
        ask::helper_for_session(&state.settings, &client, &model, &session)?;
    // Pages a web search finds answer the question beside the notebook's
    // own passages; they join the notebook only when the reader saves one.
    let mut web_passages: Vec<Passage> = Vec::new();
    let mut web_sources: Vec<WebSource> = Vec::new();
    // `search` carries the previous question into a short follow-up, so an old
    // chat searches for what the follow-up is actually about.
    let auto_web_search = state.settings().search.auto_web_search && is_web_scope;
    if auto_web_search {
        match fetch_web_evidence(
            &state,
            &slug,
            &search,
            coverage,
            scope == "web",
            &helper_client,
            &helper_model,
            &tx,
        )
        .await
        {
            Ok((passages, sources)) if !passages.is_empty() => {
                plain = false;
                web_passages = passages;
                web_sources = sources;
            }
            // No search was needed, or found nothing: the answer carries on
            // from the notebook rather than failing with the search.
            Ok(_) => {}
            // A search that failed says so before the answer, rather than
            // being answered as though the web had been searched.
            Err(ApiError(_, message)) => {
                send_event(
                    &tx,
                    "web_error",
                    &serde_json::json!({ "stage": "search", "status": "failed", "message": message }),
                );
            }
        }
    }
    // A question in another language than the sources is searched in theirs
    // as well; the answer still follows the question's language.
    let search = match foreign {
        Some(sample) => {
            let translated =
                ask::translate_for_search(&helper_client, &helper_model, &search, &sample).await?;
            format!("{translated} {search}")
        }
        None => search,
    };
    let picks = match &deep {
        Some((nb, outline)) => {
            Some(ask::pick_sections(&helper_client, &helper_model, nb, outline, &search).await?)
        }
        None => None,
    };

    // In web scope the notebook contributes nothing, even when it has
    // sources: the answer is written from the pages just fetched.
    let include_notebook = is_notebook_scope;
    let (nb, ctx, prompt) = if plain {
        let (state, slug, question) = (state.clone(), slug.clone(), question.clone());
        blocking(move || -> ApiResult<(Notebook, Context, String)> {
            let lock = state.lock_for(&slug);
            let _guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
            let nb = Notebook::open(&notebook_dir(&state.library, &slug)?)?;
            let ctx = Context {
                hits: Vec::new(),
                passages: Vec::new(),
                web: Vec::new(),
            };
            Ok((nb, ctx, question))
        })
        .await?
    } else {
        let (question, state, slug, chat_excluded, web_passages, web_sources) = (
            question.clone(),
            state.clone(),
            slug.clone(),
            chat_excluded.clone(),
            web_passages,
            web_sources,
        );
        blocking(move || -> ApiResult<(Notebook, Context, String)> {
            let lock = state.lock_for(&slug);
            let _guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
            let nb = Notebook::open(&notebook_dir(&state.library, &slug)?)?;
            let (index, _) = Index::open_synced(&nb)?;
            let mut ctx = if include_notebook {
                let mut ctx = match &picks {
                    Some(picks) => {
                        retrieve::gather_with_sections(&index, &nb, &search, picks, &chat_excluded)?
                    }
                    None => retrieve::gather(&index, &nb, &search, &chat_excluded)?,
                };
                if ctx.passages.is_empty() {
                    ctx = retrieve::gather_overview(&index, &nb, &chat_excluded)?;
                }
                ctx
            } else {
                Context {
                    hits: Vec::new(),
                    passages: Vec::new(),
                    web: Vec::new(),
                }
            };
            // Web passages take what room the notebook's left in the prompt,
            // and only the pages that made it in are named in the outline
            // and saved with the answer.
            let mut used: usize = ctx.passages.iter().map(|p| p.text.len()).sum();
            let mut kept: Vec<Passage> = Vec::new();
            for passage in web_passages {
                if used + passage.text.len() <= retrieve::CHAR_BUDGET {
                    used += passage.text.len();
                    kept.push(passage);
                }
            }
            let kept_ids: HashSet<&str> = kept.iter().map(|p| p.source_id.as_str()).collect();
            ctx.web = web_sources
                .into_iter()
                .filter(|source| kept_ids.contains(source.id.as_str()))
                .collect();
            ctx.passages.extend(kept);
            let mut prompt = ask::prompt(&index, &nb, &ctx, &question)?;
            // Notes and earlier conversations whose text mentions the
            // question's terms join as extra context, not citable passages.
            let ctx_text = notebook_context(&nb, &question);
            if !ctx_text.is_empty() {
                prompt.push_str(&ctx_text);
            }
            Ok((nb, ctx, prompt))
        })
        .await?
    };
    if !plain && ctx.passages.is_empty() {
        return Err(ApiError(
            StatusCode::NOT_FOUND,
            "This notebook has no readable text yet. Add a PDF, a link, or pasted text first."
                .into(),
        ));
    }
    let mut letters: Vec<String> = Vec::new();
    for passage in &ctx.passages {
        let letter = match nb.source(&passage.source_id) {
            Some(source) => Some(source.letter.clone()),
            None => ctx
                .web
                .iter()
                .find(|source| source.id == passage.source_id)
                .map(|source| source.letter.clone()),
        };
        if let Some(letter) = letter
            && !letters.contains(&letter)
        {
            letters.push(letter);
        }
    }
    send_event(
        &tx,
        "passages",
        &serde_json::json!({ "chat": chat, "count": ctx.passages.len(), "sources": letters }),
    );

    let system = if plain {
        ask::plain_system_prompt(&nb.chat)
    } else {
        ask::system_prompt(&nb.chat)
    };
    let mut thinking_buf = String::new();
    let mut answer = ask::answer(
        &client,
        &model,
        &system,
        started,
        &question,
        prompt,
        &ctx,
        &history,
        thinking,
        |event| match event {
            ask::Event::Text(text) => send_event(&tx, "text", text),
            ask::Event::Citation(c) => send_event(&tx, "cite", c),
            ask::Event::Thinking(text) => {
                thinking_buf.push_str(text);
                send_event(&tx, "thinking", text);
            }
        },
    )
    .await?;
    answer.thinking = thinking_buf;
    answer.deep = (depth == "deep" || depth == "comprehensive") && !plain;
    answer.excluded_sources = chat_excluded;
    answer.web = ctx.web.clone();

    // The answer is finished; hand it over before asking the model for
    // follow-up questions. That is a second model call and used to hold the
    // finished text behind a spinner for as long as it took.
    let (ts, answer_text) = (answer.ts, answer.text.clone());
    let turn = {
        let state = state.clone();
        let slug = slug.clone();
        blocking(move || {
            // Concurrent answers finish out of order. The lock keeps their
            // JSONL lines from interleaving while still letting both stream.
            let lock = state.lock_for(&slug);
            let _guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
            nb.append_chat(&chat, &answer)?;
            TurnView::new(answer, &Index::open(&nb.index_path())?)
        })
        .await?
    };
    send_event(&tx, "done", &turn);

    // Suggestions for what to ask next. A failure here must not lose the answer
    // that has already been written, so it falls back to no suggestions.
    if let Ok(next) = ask::follow_ups(&client, &model, &question, &answer_text).await {
        send_event(
            &tx,
            "followups",
            &serde_json::json!({ "ts": ts, "follow_ups": next }),
        );
    }
    Ok(())
}

/// Answer text split by the core's citation parser, so the UI never parses markers itself.
#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum PieceView {
    Text {
        text: String,
    },
    /// Index into `TurnView::citations`.
    Cite {
        cite: usize,
    },
}

#[derive(Serialize)]
pub(crate) struct TurnView {
    ts: u64,
    question: String,
    model: String,
    pieces: Vec<PieceView>,
    citations: Vec<Citation>,
    timings: Timings,
    deep: bool,
    /// Questions a reader could ask next.
    follow_ups: Vec<String>,
    /// Pictures in the passages the answer cites.
    figures: Vec<FigureView>,
    /// Web pages the answer cited that aren't saved in the notebook yet.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    web: Vec<WebSource>,
}

impl TurnView {
    fn new(answer: Answer, index: &Index) -> ApiResult<TurnView> {
        let figures = cited_figures(index, &answer.citations)?;
        Ok(TurnView {
            figures,
            ..TurnView::from(answer)
        })
    }
}

/// Text with citation markers, split into text and numbered citations.
pub(crate) fn pieces(text: &str) -> Vec<PieceView> {
    let mut parser = cite::Parser::default();
    let mut pieces = parser.feed(text);
    pieces.extend(parser.finish());
    let mut next_cite = 0;
    pieces
        .into_iter()
        .map(|p| match p {
            Piece::Text(text) => PieceView::Text { text },
            Piece::Cite { .. } => {
                next_cite += 1;
                PieceView::Cite {
                    cite: next_cite - 1,
                }
            }
        })
        .collect()
}

impl From<Answer> for TurnView {
    fn from(a: Answer) -> Self {
        TurnView {
            ts: a.ts,
            question: a.question,
            model: a.model,
            pieces: pieces(&a.text),
            citations: a.citations,
            timings: a.timings,
            deep: a.deep,
            follow_ups: a.follow_ups,
            figures: Vec::new(),
            web: a.web,
        }
    }
}

#[derive(Serialize)]
pub(crate) struct ChatSummary {
    id: String,
    /// The conversation's first question.
    title: String,
    turns: usize,
    updated: u64,
}

pub(crate) async fn list_chats(
    State(state): State<AppState>,
    UrlPath(slug): UrlPath<String>,
) -> ApiResult<Json<Vec<ChatSummary>>> {
    blocking(move || {
        let nb = open_notebook(&state, &slug)?;
        let mut out = Vec::new();
        for item in nb.items("chats", "jsonl")? {
            let turns = read_chat(&nb, &item.id)?;
            let Some(first) = turns.first() else {
                continue;
            };
            out.push(ChatSummary {
                title: first.question.clone(),
                turns: turns.len(),
                id: item.id,
                updated: item.updated,
            });
        }
        Ok(Json(out))
    })
    .await
}

/// A conversation's turns; none for a conversation not started yet.
pub(crate) async fn chat(
    State(state): State<AppState>,
    UrlPath((slug, id)): UrlPath<(String, String)>,
) -> ApiResult<Json<Vec<TurnView>>> {
    blocking(move || {
        let nb = open_notebook(&state, &slug)?;
        let index = Index::open(&nb.index_path())?;
        read_chat(&nb, &id)?
            .into_iter()
            .map(|answer| TurnView::new(answer, &index))
            .collect::<ApiResult<_>>()
            .map(Json)
    })
    .await
}

pub(crate) async fn export_chat(
    State(state): State<AppState>,
    UrlPath((slug, id)): UrlPath<(String, String)>,
) -> ApiResult<Response> {
    blocking(move || {
        let nb = open_notebook(&state, &slug)?;
        let turns = read_chat(&nb, &id)?;
        if turns.is_empty() {
            return Err(ApiError(
                StatusCode::NOT_FOUND,
                "This conversation is empty.".into(),
            ));
        }
        let markdown = export::chat_markdown(&nb, &turns);
        let filename = format!("{slug}-{id}.md");
        let mut headers = HeaderMap::new();
        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/markdown; charset=utf-8"),
        );
        if let Ok(disposition) = HeaderValue::from_str(&format!(
            "attachment; filename=\"{}\"",
            filename.replace('"', "")
        )) {
            headers.insert(header::CONTENT_DISPOSITION, disposition);
        }
        Ok((headers, markdown).into_response())
    })
    .await
}

pub(crate) async fn delete_chat(
    State(state): State<AppState>,
    UrlPath((slug, id)): UrlPath<(String, String)>,
) -> ApiResult<StatusCode> {
    blocking(move || {
        let lock = state.lock_for(&slug);
        let _guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
        open_notebook(&state, &slug)?.delete_item("chats", &id, "jsonl")?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::tests::test_state;

    #[tokio::test(flavor = "multi_thread")]
    async fn a_question_waiting_for_the_notebook_keeps_what_was_added_meanwhile() {
        let (state, library) = test_state("ask-race");
        let mut nb = Notebook::open_or_create(&library.join("history"), "History").unwrap();
        nb.add_text("Westphalia", "The Peace of Westphalia was signed in 1648.")
            .unwrap();
        Index::open_synced(&nb).unwrap();
        // The question arrives during a slow upload, which holds the lock.
        let lock = state.lock_for("history");
        let guard = lock.lock().unwrap();
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let asking = tokio::spawn(run_ask(
            state.clone(),
            "history".to_string(),
            Question {
                question: "When was the peace signed?".to_string(),
                scope: "hybrid".to_string(),
                depth: "quick".to_string(),
                _deep: false,
                chat: None,
                excluded_sources: Vec::new(),
            },
            Instant::now(),
            tx,
        ));
        std::thread::sleep(Duration::from_millis(200));
        // The upload indexes its source, whose vectors took time to make.
        nb.add_text("Augsburg", "The Peace of Augsburg came earlier, in 1555.")
            .unwrap();
        let (mut index, _) = Index::open_synced(&nb).unwrap();
        let rows = index.unembedded(100).unwrap();
        index
            .store_vectors(&rows, &vec![vec![0.0; 4]; rows.len()])
            .unwrap();
        let vectors = index.vector_count().unwrap();
        drop(guard);
        // It stops at the model, which has no key here.
        let _ = asking.await;
        let index = Index::open(&nb.index_path()).unwrap();
        assert_eq!(index.vector_count().unwrap(), vectors);
    }
}
