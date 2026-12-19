//! Web search, for finding new sources. SearXNG, run by the user, is the
//! recommended backend. DuckDuckGo's HTML page needs no setup but may refuse
//! automated searches. No paid API-key backends remain.

use std::time::Duration;

use dom_query::{Document, Selection};
use serde::{Deserialize, Serialize};

use crate::settings::Settings;
use crate::{Error, Result, ask};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    #[default]
    DuckDuckGo,
    SearXng,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SearchSettings {
    #[serde(default)]
    pub backend: Backend,
    /// Base address of the user's SearXNG, such as `http://localhost:8888`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub searxng_url: Option<String>,
    /// When true, the assistant decides per question whether the web is
    /// needed and searches it on its own. When false, questions are answered
    /// without searching the web.
    #[serde(default = "default_auto_web_search")]
    pub auto_web_search: bool,
}

impl Default for SearchSettings {
    fn default() -> Self {
        Self {
            backend: Backend::default(),
            searxng_url: None,
            auto_web_search: default_auto_web_search(),
        }
    }
}

fn default_auto_web_search() -> bool {
    true
}

/// No search service takes a user API key. DuckDuckGo and SearXNG are the
/// only backends and neither requires a key.
pub const KEYS: [(&str, &str); 0] = [];

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Hit {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

const TIMEOUT: Duration = Duration::from_secs(15);
/// Results kept from each query.
pub const PER_QUERY: usize = 6;

const QUERIES_SYSTEM: &str = "You write web search queries that find good sources for the user's research question.
Reply with JSON only, in the form {\"queries\": [\"…\", \"…\", \"…\"]}.
Write three queries that approach the question from different sides, each specific enough to find in-depth articles, papers, or reference pages rather than news snippets. Write them in the language of the question.";

const DECIDE_SYSTEM: &str = "You decide whether a question needs fresh information from the web, and write the search queries when it does.
Reply with JSON only, in the form {\"queries\": [\"…\", \"…\", \"…\"]}.
Search the web when the answer depends on facts that may be recent, uncertain, or missing from the user's own documents: current events, prices, people, products, laws, statistics, or anything you are not sure you know. Pages fetched from the web earlier do not count as coverage; search again when the answer may have changed since then.
Reply {\"queries\": []} only when the question is ordinary conversation, writing or coding help, maths, or is clearly answered by the user's uploaded documents listed below.
When you do search, write three queries that approach the question from different sides, each specific enough to find in-depth articles, papers, or reference pages rather than news snippets. Write them in the language of the question.";

/// What the model decides about searching the web for a question: these
/// queries, or that its answer stands without fresh facts.
#[derive(Debug, Clone, PartialEq)]
pub enum Decision {
    /// The searches it wants run.
    Search(Vec<String>),
    /// It wrote no queries, trusting what it already knows.
    Skip,
}

/// Three search queries for a research question, written by the model. The
/// question itself is the fallback, so Find sources always searches.
pub async fn queries(client: &genai::Client, model: &str, question: &str) -> Result<Vec<String>> {
    Ok(
        match decide(client, model, QUERIES_SYSTEM, question, question).await? {
            Decision::Search(queries) => queries,
            // Find sources searches whatever the model thought of the question.
            Decision::Skip => vec![question.to_string()],
        },
    )
}

/// Search queries the model judges a question needs, or an empty list when it
/// decides the web would add nothing. `owned` lists the titles of the documents
/// the user uploaded, so a question they already answer needs no search. Pages
/// fetched from the web earlier are not included: they may be out of date.
/// `covered` reports that the notebook already answered a question like this.
pub async fn queries_if_needed(
    client: &genai::Client,
    model: &str,
    question: &str,
    owned: &[String],
    covered: bool,
) -> Result<Vec<String>> {
    let mut prompt = if owned.is_empty() {
        question.to_string()
    } else {
        format!(
            "The user's uploaded documents are titled: {}.\n\nQuestion: {question}",
            owned.join(", ")
        )
    };
    if covered {
        prompt.push_str("\n\nThe uploaded documents already answer a question like this one.");
    }
    Ok(
        match decide(client, model, DECIDE_SYSTEM, &prompt, question).await? {
            Decision::Search(queries) => queries,
            Decision::Skip => Vec::new(),
        },
    )
}

/// What a model decides about searching for `question`, asked with `prompt`
/// under the `system` that tells it how to answer.
pub async fn decide(
    client: &genai::Client,
    model: &str,
    system: &str,
    prompt: &str,
    question: &str,
) -> Result<Decision> {
    let reply = ask::complete(
        client,
        model,
        system,
        prompt.to_string(),
        crate::settings::Thinking::Off,
    )
    .await?;
    Ok(decision(&reply, question))
}

/// What a reply from the search-deciding prompt means: the queries it lists,
/// or that it listed none. A reply that can't be read is not a decision to
/// skip. Needing no search is a decision; failing to say so is not, so an
/// unreadable reply, or one listing nothing usable, searches for the question.
pub fn decision(reply: &str, question: &str) -> Decision {
    #[derive(Deserialize)]
    struct Written {
        queries: Vec<String>,
    }
    let written =
        ask::json_object(reply).and_then(|json| serde_json::from_str::<Written>(json).ok());
    let queries: Vec<String> = written
        .iter()
        .flat_map(|w| &w.queries)
        .map(|q| q.trim().to_string())
        .filter(|q| !q.is_empty())
        .take(5)
        .collect();
    match written {
        // The model answered: it searches what it listed, and nothing when it
        // listed nothing.
        Some(_) if queries.is_empty() => Decision::Skip,
        _ => Decision::Search(if queries.is_empty() {
            vec![question.to_string()]
        } else {
            queries
        }),
    }
}

fn client() -> Result<reqwest::Client> {
    crate::http::client()
        .timeout(TIMEOUT)
        .user_agent(concat!(
            "Mozilla/5.0 (compatible; Bowerbird/",
            env!("CARGO_PKG_VERSION"),
            ")"
        ))
        .build()
        .map_err(|e| Error::Http(e.to_string()))
}

/// Searches with the backend chosen in Settings.
pub async fn search(settings: &Settings, query: &str) -> Result<Vec<Hit>> {
    let http = client()?;
    let hits = match settings.search.backend {
        Backend::DuckDuckGo => duckduckgo(&http, query).await?,
        Backend::SearXng => {
            let base = settings
                .search
                .searxng_url
                .as_deref()
                .filter(|u| !u.trim().is_empty())
                .ok_or_else(|| {
                    Error::Invalid("Add your SearXNG address in Settings first.".into())
                })?;
            let url = url(
                &format!("{}/search", base.trim().trim_end_matches('/')),
                &[("q", query), ("format", "json")],
            )?;
            parse_searxng(&text(|| http.get(url.clone()), "SearXNG").await?)
        }
    };
    Ok(hits.into_iter().take(PER_QUERY).collect())
}

fn url(base: &str, params: &[(&str, &str)]) -> Result<reqwest::Url> {
    reqwest::Url::parse_with_params(base, params)
        .map_err(|e| Error::Invalid(format!("{base} isn't a usable address: {e}")))
}

async fn text(request: impl Fn() -> reqwest::RequestBuilder, service: &str) -> Result<String> {
    let response = crate::retry::with_retries(
        || request().send(),
        |e: &reqwest::Error| crate::retry::transient_status(e.status().map(|s| s.as_u16())),
    )
    .await
    .map_err(|e| {
        Error::Http(if e.is_timeout() {
            format!("{service} took too long to answer.")
        } else {
            format!(
                "Bowerbird couldn't reach {service}. Check the address and your internet connection."
            )
        })
    })?;
    let status = response.status();
    match status.as_u16() {
        401 | 403 if service == "SearXNG" => {
            return Err(Error::Http(
                "Your SearXNG doesn't allow JSON results. Add json under search: formats in its settings.yml."
                    .into(),
            ));
        }
        401 | 403 => {
            return Err(Error::Http(format!(
                "{service} rejected the request. Check your configuration in Settings."
            )));
        }
        429 => {
            return Err(Error::Http(format!(
                "{service} is limiting searches right now. Wait a minute, then try again."
            )));
        }
        _ if !status.is_success() => {
            return Err(Error::Http(format!(
                "{service} answered with an error ({status})."
            )));
        }
        _ => {}
    }
    response
        .text()
        .await
        .map_err(|e| Error::Http(format!("{service} broke off its answer: {e}")))
}

fn hits(value: Option<&serde_json::Value>, title: &str, url: &str, snippet: &str) -> Vec<Hit> {
    let field = |item: &serde_json::Value, key: &str| {
        item.get(key)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .trim()
            .to_string()
    };
    value
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .map(|item| Hit {
            title: field(item, title),
            url: field(item, url),
            snippet: field(item, snippet),
        })
        .filter(|h| h.url.starts_with("http"))
        .collect()
}

fn json(raw: &str) -> serde_json::Value {
    serde_json::from_str(raw).unwrap_or_default()
}

fn parse_searxng(raw: &str) -> Vec<Hit> {
    hits(json(raw).get("results"), "title", "url", "content")
}

/// Reads the results out of a page; None when it finds none.
type PageReader = fn(&str) -> Option<Vec<Hit>>;

/// DuckDuckGo's two pages of plain results, each with the function that
/// reads it. They are laid out differently and change at different times,
/// so the second is read when the first has no results Bowerbird can find.
const DUCKDUCKGO_PAGES: [(&str, PageReader); 2] = [
    ("https://html.duckduckgo.com/html/", parse_duckduckgo),
    ("https://lite.duckduckgo.com/lite/", parse_duckduckgo_lite),
];

/// What DuckDuckGo's page for a search it won't run has all over it.
const DUCKDUCKGO_REFUSAL: &str = "anomaly-modal";

/// The request for one of DuckDuckGo's pages. It's a POST with the search in
/// its form body, sent like a browser's search submit: the pages serve results
/// to that and refuse a plain GET.
fn duckduckgo_request<'a>(
    http: &'a reqwest::Client,
    url: reqwest::Url,
    query: &'a str,
) -> impl Fn() -> reqwest::RequestBuilder + 'a {
    move || {
        http.post(url.clone())
            .form(&[("q", query)])
            .header(
                "Accept",
                "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
            )
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("Origin", "https://duckduckgo.com")
            .header("Referer", "https://duckduckgo.com/")
            .header("Sec-Fetch-Dest", "document")
            .header("Sec-Fetch-Mode", "navigate")
            .header("Sec-Fetch-Site", "same-origin")
            .header("Sec-Fetch-User", "?1")
            .header("Upgrade-Insecure-Requests", "1")
    }
}

async fn duckduckgo(http: &reqwest::Client, query: &str) -> Result<Vec<Hit>> {
    let mut refused = false;
    let mut error = None;
    for (address, parse) in DUCKDUCKGO_PAGES {
        let url = url(address, &[("q", query)])?;
        let page = match text(duckduckgo_request(http, url, query), "DuckDuckGo").await {
            Ok(page) => page,
            // One page failing, or having changed its layout, says nothing
            // about the other. The last failure is kept for the end.
            Err(e) => {
                error = Some(e);
                continue;
            }
        };
        if page.contains(DUCKDUCKGO_REFUSAL) {
            refused = true;
            continue;
        }
        if let Some(hits) = parse(&page) {
            return Ok(hits);
        }
    }
    if refused {
        return Err(Error::Http(
            "DuckDuckGo is refusing automated searches right now. Set up SearXNG in Settings."
                .into(),
        ));
    }
    if let Some(error) = error {
        return Err(error);
    }
    Err(Error::Http(
        "Bowerbird couldn't read DuckDuckGo's results. Its pages may have changed: look for a newer Bowerbird, or set up SearXNG in Settings."
            .into(),
    ))
}

/// Results from DuckDuckGo's HTML page; None when Bowerbird finds none in it.
fn parse_duckduckgo(page: &str) -> Option<Vec<Hit>> {
    let hits: Vec<Hit> = Document::from(page)
        .select("div.result")
        .iter()
        .filter_map(|result| {
            let link = result.select("a.result__a");
            duckduckgo_hit(
                &link.attr("href")?,
                text_of(&link),
                text_of(&result.select("a.result__snippet")),
            )
        })
        .collect();
    (!hits.is_empty()).then_some(hits)
}

/// Results from DuckDuckGo's lite page, a table with a `result-link` anchor
/// in one row and a `result-snippet` cell in the next.
fn parse_duckduckgo_lite(page: &str) -> Option<Vec<Hit>> {
    let hits: Vec<Hit> = Document::from(page)
        .select("tr")
        .iter()
        .filter_map(|row| {
            let link = row.select("a.result-link");
            duckduckgo_hit(
                &link.attr("href")?,
                text_of(&link),
                // The snippet is in the row after the link's.
                text_of(&row.next_sibling().select("td.result-snippet")),
            )
        })
        .collect();
    (!hits.is_empty()).then_some(hits)
}

/// The text of a match, with its runs of whitespace collapsed to one space.
fn text_of(matched: &Selection) -> String {
    matched
        .text()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A result, with its address taken out of DuckDuckGo's redirect, which
/// carries the target in `uddg`.
fn duckduckgo_hit(href: &str, title: String, snippet: String) -> Option<Hit> {
    let url = decode_entities(href);
    let url = reqwest::Url::parse(&format!("https:{}", url.trim_start_matches("https:")))
        .ok()
        .and_then(|u| {
            u.query_pairs()
                .find(|(k, _)| k == "uddg")
                .map(|(_, v)| v.into_owned())
        })
        .unwrap_or(url);
    (url.starts_with("http") && !title.is_empty()).then_some(Hit {
        title,
        url,
        snippet,
    })
}

/// Addresses in DuckDuckGo's redirects are entity-encoded, and its pages
/// sometimes encode them twice. The parser decodes them once already.
fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

/// Results of several queries in rank order, each address once.
pub fn merge(lists: Vec<Vec<Hit>>) -> Vec<Hit> {
    let longest = lists.iter().map(Vec::len).max().unwrap_or(0);
    let mut out: Vec<Hit> = Vec::new();
    for rank in 0..longest {
        for list in &lists {
            if let Some(hit) = list.get(rank) {
                let key = hit
                    .url
                    .split('#')
                    .next()
                    .unwrap_or(&hit.url)
                    .trim_end_matches('/');
                if !out.iter().any(|h| {
                    h.url
                        .split('#')
                        .next()
                        .unwrap_or(&h.url)
                        .trim_end_matches('/')
                        == key
                }) {
                    out.push(hit.clone());
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duckduckgo_results_lose_the_redirect_and_entities() {
        let page = r#"<div class="result"><h2><a rel="nofollow" class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fen.wikipedia.org%2Fwiki%2FPeace_of_Westphalia&amp;rut=abc">Peace of <b>Westphalia</b> - Wikipedia</a></h2>
            <a class="result__snippet" href="x">The treaties of <b>1648</b> ended the Thirty Years&#x27; War &amp; more.</a></div>
            <div class="result"><a class="result__a" href="https://example.org/direct">Direct link</a></div>"#;
        let hits = parse_duckduckgo(page).unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(
            hits[0].url,
            "https://en.wikipedia.org/wiki/Peace_of_Westphalia"
        );
        assert_eq!(hits[0].title, "Peace of Westphalia - Wikipedia");
        assert_eq!(
            hits[0].snippet,
            "The treaties of 1648 ended the Thirty Years' War & more."
        );
        assert_eq!(hits[1].url, "https://example.org/direct");
        assert!(parse_duckduckgo("<html>If this persists, please email us.</html>").is_none());
    }

    #[test]
    fn duckduckgo_s_lite_page_gives_the_same_results_from_its_table() {
        // Two results cut from the lite page as DuckDuckGo served it. The rows
        // are wrapped in a table because that is what carries them: a parser
        // drops rows outside one.
        let page = r#"<table><tr><td valign="top">1.&nbsp;</td><td>
            <a rel="nofollow" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fen.wikipedia.org%2Fwiki%2FPeace_of_Westphalia&rut=e9a4" class='result-link'>Peace of Westphalia - Wikipedia</a></td></tr>
            <tr><td>&nbsp;&nbsp;&nbsp;</td><td class='result-snippet'>
              The <b>Peace</b> <b>of</b> <b>Westphalia</b> was a series of treaties that ended the Thirty Years' War in <b>1648</b>.
            </td></tr>
            <tr><td>&nbsp;&nbsp;&nbsp;</td><td><span class='link-text'>en.wikipedia.org/wiki/Peace_of_Westphalia</span></td></tr>
            <tr><td valign="top">2.&nbsp;</td><td>
            <a rel="nofollow" href="https://example.org/direct" class='result-link'>Direct link</a></td></tr>
            <tr><td><a href="/lite/?q=next">Next page</a></td></tr></table>"#;
        let hits = parse_duckduckgo_lite(page).unwrap();
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert_eq!(
            hits[0].url,
            "https://en.wikipedia.org/wiki/Peace_of_Westphalia"
        );
        assert_eq!(hits[0].title, "Peace of Westphalia - Wikipedia");
        assert_eq!(
            hits[0].snippet,
            "The Peace of Westphalia was a series of treaties that ended the Thirty Years' War in 1648."
        );
        assert_eq!(hits[1].url, "https://example.org/direct");
        assert_eq!(hits[1].snippet, "");
        assert!(
            parse_duckduckgo_lite(
                r#"<table><tr><td><a href="/x">No results here</a></td></tr></table>"#
            )
            .is_none()
        );
    }

    #[test]
    fn results_are_read_whatever_the_attribute_order_or_quoting() {
        let html = r#"<div class="result"><a class="result__a" href="https://a.org/one" rel="nofollow">One</a><a class="result__snippet">About one.</a></div>
            <div class="result"><a class="result__a" href='https://a.org/two'>Two</a></div>"#;
        let hits = parse_duckduckgo(html).unwrap();
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].url, "https://a.org/one");
        assert_eq!(hits[1].title, "Two");
        assert_eq!(hits[1].snippet, "");

        let lite = r#"<table><tr><td><a class='result-link' href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fa.org%2Fone">One</a></td></tr>
            <tr><td class='result-snippet'>About one.</td></tr>
            <tr><td><a href="https://a.org/two">No class here</a></td></tr></table>"#;
        let hits = parse_duckduckgo_lite(lite).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].url, "https://a.org/one");
        assert_eq!(hits[0].snippet, "About one.");
    }

    #[test]
    fn a_page_whose_layout_changed_gives_no_results_rather_than_junk() {
        let broken = r##"<div class="result"><a class="result__a">No address anywhere</a></div>
            <div class="result"><a class="result__a" href="#">Just a fragment</a></div>"##;
        assert!(parse_duckduckgo(broken).is_none());
        assert!(
            parse_duckduckgo_lite(
                r#"<table><tr><td><a class="result-link">No address</a></td></tr></table>"#
            )
            .is_none()
        );
    }

    /// Calls DuckDuckGo, so it runs only with BOWERBIRD_LIVE=1. Each page is
    /// read by itself: while one still gives results, a search hides that
    /// the other has changed.
    #[tokio::test]
    async fn each_duckduckgo_page_still_gives_results() {
        if std::env::var("BOWERBIRD_LIVE").as_deref() != Ok("1") {
            eprintln!("skipped: set BOWERBIRD_LIVE=1 to call DuckDuckGo");
            return;
        }
        let http = client().unwrap();
        for (address, parse) in DUCKDUCKGO_PAGES {
            let url = url(address, &[("q", "Peace of Westphalia 1648")]).unwrap();
            // A page that didn't arrive, or a refusal, says nothing about the
            // page's layout. The workflow run shows the warning.
            let page = match text(
                duckduckgo_request(&http, url, "Peace of Westphalia 1648"),
                "DuckDuckGo",
            )
            .await
            {
                Ok(page) if !page.contains(DUCKDUCKGO_REFUSAL) => page,
                Ok(_) => {
                    println!("::warning title=Skipped: {address}::It refused the search.");
                    continue;
                }
                Err(e) => {
                    println!("::warning title=Skipped: {address}::{e}");
                    continue;
                }
            };
            let hits = parse(&page).unwrap_or_default();
            assert!(hits.len() >= 3, "{address} gave {} results", hits.len());
            assert!(
                hits.iter().all(|hit| hit.url.starts_with("http")),
                "{hits:?}"
            );
        }
    }

    /// The contract DuckDuckGo's pages answer to: a POST with the search in
    /// its form body and a browser's headers. Built, not sent.
    #[tokio::test]
    fn a_duckduckgo_request_posts_the_search_in_its_form_body() {
        let http = client().unwrap();
        let url = url(
            "https://html.duckduckgo.com/html/",
            &[("q", "peace treaty 1648")],
        )
        .unwrap();
        let request = duckduckgo_request(&http, url, "peace treaty 1648")()
            .build()
            .unwrap();
        assert_eq!(request.method(), reqwest::Method::POST);
        assert_eq!(
            request.url().as_str(),
            "https://html.duckduckgo.com/html/?q=peace+treaty+1648"
        );
        let header = |name: &str| {
            request
                .headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_string()
        };
        assert_eq!(header("Content-Type"), "application/x-www-form-urlencoded");
        assert!(
            header("Accept").contains("text/html"),
            "{}",
            header("Accept")
        );
        assert_eq!(header("Origin"), "https://duckduckgo.com");
        assert_eq!(header("Referer"), "https://duckduckgo.com/");
        assert_eq!(header("Sec-Fetch-Dest"), "document");
        assert_eq!(header("Sec-Fetch-Mode"), "navigate");
        assert_eq!(header("Sec-Fetch-Site"), "same-origin");
        assert_eq!(header("Sec-Fetch-User"), "?1");
        assert_eq!(header("Upgrade-Insecure-Requests"), "1");
        let body = request
            .body()
            .and_then(|b| b.as_bytes())
            .unwrap_or_default();
        assert_eq!(std::str::from_utf8(body).unwrap(), "q=peace+treaty+1648");
    }

    #[test]
    fn the_queries_a_reply_lists_are_trimmed_and_capped_at_five() {
        let reply = r#"{"queries": [" zero-width room ", "", "  ", "second", "third", "fourth", "fifth", "sixth"]}"#;
        assert_eq!(
            decision(reply, "the question"),
            Decision::Search(vec![
                "zero-width room".into(),
                "second".into(),
                "third".into(),
                "fourth".into(),
                "fifth".into(),
            ])
        );
    }

    #[test]
    fn a_reply_that_lists_no_queries_is_a_decision_to_skip_the_search() {
        assert_eq!(
            decision(r#"{"queries": []}"#, "the question"),
            Decision::Skip
        );
        assert_eq!(
            decision(r#"{"queries": ["  "]}"#, "the question"),
            Decision::Skip
        );
    }

    #[test]
    fn an_unreadable_reply_searches_for_the_question_itself() {
        for reply in ["", "not json", r#"{"nope": []}"#] {
            assert_eq!(
                decision(reply, "the question"),
                Decision::Search(vec!["the question".into()]),
                "{reply}"
            );
        }
    }

    #[test]
    fn searxng_results_are_read() {
        let searxng = r#"{"results": [{"url": "https://a.org/x", "title": "A", "content": "about a"}, {"url": "ftp://no", "title": "B"}]}"#;
        assert_eq!(
            parse_searxng(searxng),
            [Hit {
                title: "A".into(),
                url: "https://a.org/x".into(),
                snippet: "about a".into()
            }]
        );
        assert!(parse_searxng("not json").is_empty());
    }

    #[test]
    fn merged_results_alternate_queries_and_keep_each_page_once() {
        let hit = |url: &str| Hit {
            title: url.into(),
            url: url.into(),
            snippet: String::new(),
        };
        let merged = merge(vec![
            vec![hit("https://a.org/1"), hit("https://a.org/2")],
            vec![hit("https://a.org/1/"), hit("https://b.org/1#history")],
            vec![hit("https://b.org/1")],
        ]);
        let urls: Vec<&str> = merged.iter().map(|h| h.url.as_str()).collect();
        assert_eq!(
            urls,
            ["https://a.org/1", "https://b.org/1", "https://a.org/2"]
        );
    }
}
