export type Lang = 'en' | 'fa';

const KEY = 'barrel.lang';

/** The language the device asks for, used until a choice is made. */
function detect(): Lang {
	if (typeof navigator === 'undefined') return 'en';
	const langs: readonly string[] =
		navigator.languages?.length ? navigator.languages : [navigator.language || ''];
	return langs.some((l) => /^(fa|pes|prs)([-_]|$)/i.test(l)) ? 'fa' : 'en';
}

/** What the reader stored: a language, or 'auto' to follow the system. */
function stored(): Lang | 'auto' | null {
	if (typeof localStorage === 'undefined') return null;
	const saved = localStorage.getItem(KEY);
	return saved === 'fa' || saved === 'en' || saved === 'auto' ? saved : null;
}

/** The language to start with: a stored choice, or the system's. */
function initial(): Lang {
	const saved = stored();
	return saved === null || saved === 'auto' ? detect() : saved;
}

let _lang = $state<Lang>(initial());
let _auto = $state(stored() === 'auto');

function persist(saved: Lang | 'auto') {
	if (typeof localStorage !== 'undefined') localStorage.setItem(KEY, saved);
}

export const lang = {
	get value(): Lang {
		return _lang;
	},
	set value(v: Lang) {
		_lang = v;
		_auto = false;
		persist(v);
	}
};

/** Auto mode: follow the system language until a choice is made. */
export const langAuto = {
	get value(): boolean {
		return _auto;
	},
	/** Go back to following the system language. */
	system() {
		_auto = true;
		persist('auto');
		_lang = detect();
	},
	/** Move through auto → fa → en → auto. */
	cycle() {
		const current: Lang | 'auto' = _auto ? 'auto' : _lang;
		const order: readonly (Lang | 'auto')[] = ['auto', 'fa', 'en'];
		const next = order[(order.indexOf(current) + 1) % order.length];
		if (next === 'auto') this.system();
		else lang.value = next;
	}
};

export function setLang(v: Lang) {
	lang.value = v;
}

// While following the system, a change to the device language changes the UI.
if (typeof window !== 'undefined') {
	window.addEventListener('languagechange', () => {
		if (langAuto.value) _lang = detect();
	});
}

export function dir(l: Lang = lang.value) {
	return l === 'fa' ? 'rtl' : 'ltr';
}

type Dict = Record<string, Record<Lang, string>>;

export const dict: Dict = {
	// General
	'app.name': { en: 'Barrel', fa: 'بَرِل' },
	'settings': { en: 'Settings', fa: 'تنظیمات' },
	'library': { en: 'Library', fa: 'کتابخانه' },
	'chat': { en: 'Chat', fa: 'چت' },
	'close': { en: 'Close', fa: 'بستن' },
	'cancel': { en: 'Cancel', fa: 'انصراف' },
	'save': { en: 'Save', fa: 'ذخیره' },
	'delete': { en: 'Delete', fa: 'حذف' },
	'edit': { en: 'Edit', fa: 'ویرایش' },
	'create': { en: 'Create', fa: 'ساختن' },
	'add': { en: 'Add', fa: 'افزودن' },
	'remove': { en: 'Remove', fa: 'حذف' },
	'clear': { en: 'Clear', fa: 'پاک کردن' },
	'search': { en: 'Search', fa: 'جستجو' },
	'loading': { en: 'Loading…', fa: 'در حال بارگذاری…' },
	'error': { en: 'Error', fa: 'خطا' },
	'retry': { en: 'Retry', fa: 'تلاش مجدد' },

	// Masthead / Navigation
	'theme': { en: 'Theme', fa: 'تم' },
	'theme.auto': { en: 'Auto', fa: 'خودکار' },
	'theme.light': { en: 'Light', fa: 'روشن' },
	'theme.dark': { en: 'Dark', fa: 'تیره' },
	'language': { en: 'Language', fa: 'زبان' },
	'language.auto': { en: 'Auto (system)', fa: 'خودکار (سیستم)' },
	'language.en': { en: 'English', fa: 'انگلیسی' },
	'language.fa': { en: 'Persian', fa: 'فارسی' },

	// Home / search landing
	'home.example_prompts': { en: 'Try asking', fa: 'این‌ها را بپرسید' },
	'home.recent_work': { en: 'Recent', fa: 'آخرین کارها' },

	// Chat landing
	'chat.greeting': { en: 'Hi, what can I do for you?', fa: 'سلام، چطور می‌توانم کمکتان کنم؟' },
	'chat.subtitle': {
		en: 'Ask anything, or attach sources to answer from your own documents.',
		fa: 'هر چیزی بپرسید، یا منبعی بیفزایید تا از اسناد خودتان پاسخ بگیرید.'
	},
	'chat.history': { en: 'Chats', fa: 'گفتگوها' },
	'chat.new': { en: 'New chat', fa: 'گفتگوی جدید' },
	'chat.history_empty': { en: 'No conversations yet.', fa: 'هنوز گفتگویی نیست.' },
	'chat.turn_count': { en: '{count} turns', fa: '{count} نوبت' },
	'chat.sources': { en: 'Sources', fa: 'منابع' },
	'chat.add_source': { en: 'Add source', fa: 'افزودن منبع' },
	'chat.citations': { en: 'Citations', fa: 'ارجاعات' },
	'chat.close_citations': { en: 'Close citations', fa: 'بستن ارجاعات' },
	'chat.unverified': { en: 'not found in the sources', fa: 'در منابع یافت نشد' },
	'suggest.summarize': { en: 'Summarize a document', fa: 'خلاصه کردن یک سند' },
	'suggest.compare': { en: 'Compare two sources', fa: 'مقایسه دو منبع' },
	'suggest.explain': { en: 'Explain a topic simply', fa: 'توضیح ساده یک موضوع' },
	'suggest.find': { en: 'Find the key ideas', fa: 'یافتن ایده‌های کلیدی' },
	'chat.follow_up': { en: 'Follow up', fa: 'پیگیری' },
	'chat.follow_up.simpler': { en: 'Explain more simply', fa: 'توضیح ساده‌تر' },
	'chat.follow_up.deeper': { en: 'Go deeper', fa: 'پژوهش عمیق‌تر' },
	'chat.follow_up.key': { en: 'Key points', fa: 'نکات کلیدی' },
	'chat.follow_up.simpler_q': { en: 'Explain this more simply: {question}', fa: 'این را ساده‌تر توضیح بده: {question}' },
	'chat.follow_up.deeper_q': { en: 'Go deeper into: {question}', fa: 'عمیق‌تر بگو: {question}' },
	'chat.follow_up.key_q': { en: 'Give me the key points of: {question}', fa: 'نکات کلیدی این را بگو: {question}' },
	'chat.placeholder': { en: 'Message Barrel', fa: 'پیام به بَرِل' },
	'chat.placeholder.with_sources': { en: 'Message Barrel, using the {count} sources', fa: 'پیام به بَرِل، با {count} منبع' },
	'chat.placeholder.one_source': { en: 'Message Barrel, using the source', fa: 'پیام به بَرِل، با این منبع' },
	'chat.exclude_source': { en: 'Exclude {title} from this chat', fa: 'استثنای {title} از این چت' },
	'chat.include_source': { en: 'Include {title} in this chat', fa: 'شمول {title} در این چت' },
	'turn.show_more': { en: 'Show more', fa: 'نمایش بیشتر' },
	'turn.show_less': { en: 'Show less', fa: 'نمایش کمتر' },
	'turn.try_again': { en: 'Try again', fa: 'دوباره امتحان کن' },
	'turn.stopped': { en: 'Stopped.', fa: 'متوقف شد.' },
	'turn.open_settings': { en: 'Open Settings', fa: 'باز کردن تنظیمات' },
	'turn.show_thinking': { en: 'Show thinking', fa: 'نمایش استدلال' },
	'turn.hide_thinking': { en: 'Hide thinking', fa: 'پنهان کردن استدلال' },
	'turn.thinking_label': { en: "The model's thinking", fa: 'استدلال مدل' },
	'turn.save_note': { en: 'Save to note', fa: 'ذخیره در یادداشت' },
	'turn.saved_open': { en: 'Saved; open the note', fa: 'ذخیره شد؛ یادداشت را باز کن' },
	'turn.stop': { en: 'Stop', fa: 'توقف' },
	'turn.dismiss': { en: 'Dismiss', fa: 'بستن' },
	'studio.thinking_label': { en: 'Studio model thinking', fa: 'استدلال مدل کارگاه' },
	'studio.reading_sources': { en: 'Reading sources, {seconds} s', fa: 'خواندن منابع، {seconds} ثانیه' },
	'studio.thinking_s': { en: 'Thinking, {seconds} s', fa: 'استدلال، {seconds} ثانیه' },
	'studio.writing_s': { en: 'Writing, {seconds} s', fa: 'نوشتن، {seconds} ثانیه' },
	'studio.notice': { en: '{what} ({detail}). It opens when ready.', fa: '{what} ({detail}). وقتی آماده شد باز می‌شود.' },
	'studio.stopped': { en: '{what} stopped before finishing. Try again.', fa: '{what} پیش از پایان متوقف شد. دوباره امتحان کن.' },
	'studio.writing.flashcards': { en: 'Writing flashcards', fa: 'نوشتن کارت‌های فیش' },
	'studio.writing.quiz': { en: 'Writing a quiz', fa: 'نوشتن آزمون' },
	'studio.writing.mindmap': { en: 'Drawing a mind map', fa: 'کشیدن نقشه ذهنی' },
	'studio.writing.table': { en: 'Building a table', fa: 'ساختن جدول' },
	'studio.writing.slides': { en: 'Making slides', fa: 'ساختن اسلاید' },
	'studio.writing.infographic': { en: 'Laying out an infographic', fa: 'طراحی اینفوگرافیک' },
	'studio.writing.audio': { en: 'Writing an audio overview', fa: 'نوشتن مرور صوتی' },
	'studio.ready.flashcards': { en: 'Flashcards ready.', fa: 'کارت‌های فیش آماده است.' },
	'studio.ready.quiz': { en: 'Quiz ready.', fa: 'آزمون آماده است.' },
	'studio.ready.mindmap': { en: 'Mind map ready.', fa: 'نقشه ذهنی آماده است.' },
	'studio.ready.table': { en: 'Table ready.', fa: 'جدول آماده است.' },
	'studio.ready.slides': { en: 'Slides ready.', fa: 'اسلایدها آماده است.' },
	'studio.ready.infographic': { en: 'Infographic ready.', fa: 'اینفوگرافیک آماده است.' },
	'studio.ready.audio': {
		en: 'Audio overview script ready; recording it now.',
		fa: 'متن مرور صوتی آماده است؛ اکنون ضبط می‌شود.'
	},
	'composer.question': { en: 'Question', fa: 'پرسش' },
	'turn.picture': { en: 'Picture', fa: 'تصویر' },
	'turn.picture_label': { en: '{caption}, from source {letter}', fa: '{caption}، از منبع {letter}' },
	'turn.writing_s': { en: 'Writing, {seconds} s', fa: 'نوشتن، {seconds} ثانیه' },
	'turn.thinking_s': { en: 'Thinking, {seconds} s', fa: 'استدلال، {seconds} ثانیه' },
	'turn.no_citations': { en: 'No citations.', fa: 'بدون ارجاع.' },
	'turn.quote_one': { en: 'Its quote was found in the sources.', fa: 'نقل‌قول آن در منابع یافت شد.' },
	'turn.quotes_all': { en: 'All {count} quotes were found in the sources.', fa: 'همه {count} نقل‌قول در منابع یافت شد.' },
	'turn.quotes_missing': {
		en: "{missing} of {total} quotes weren't found in the sources.",
		fa: '{missing} از {total} نقل‌قول در منابع یافت نشد.'
	},
	'draft.writing_label': { en: 'Writing {title}', fa: 'نوشتن {title}' },
	'draft.close': { en: 'Close the draft', fa: 'بستن پیش‌نویس' },
	'draft.thinking_status': {
		en: "Thinking, {seconds} s. It's saved to your notes even if you close this.",
		fa: 'استدلال، {seconds} ثانیه. حتی اگر این را ببندید، در یادداشت‌هایتان ذخیره می‌شود.'
	},
	'draft.writing_status': {
		en: "Writing from the sources, {seconds} s. It's saved to your notes even if you close this.",
		fa: 'نوشتن از منابع، {seconds} ثانیه. حتی اگر این را ببندید، در یادداشت‌هایتان ذخیره می‌شود.'
	},
	'draft.writing_status_plain': {
		en: "Writing from the sources. It's saved to your notes even if you close this.",
		fa: 'نوشتن از منابع. حتی اگر این را ببندید، در یادداشت‌هایتان ذخیره می‌شود.'
	},
	'send': { en: 'Send', fa: 'ارسال' },
	'stop': { en: 'Stop all', fa: 'توقف همه' },
	'deep': { en: 'Deep search', fa: 'جستجوی عمیق' },
	'deep_hint': {
		en: 'Deep search reads every source\u2019s outline first, then whole sections that fit. Slower, finds more.',
		fa: 'جستجوی عمیق نخست فهرست همه منابع را می‌خواند و سپس بخش‌های مرتبط را. کندتر، دقیق‌تر.'
	},
	'web': { en: 'Search the web', fa: 'جست‌وجو در وب' },
	'web_hint': {
		en: 'Searches the web for this question, answers from the pages it finds, and lets you save any of them. Takes a moment.',
		fa: 'برای این پرسش در وب جست‌وجو می‌کند، از صفحه‌های یافته‌شده پاسخ می‌دهد و می‌توانید هرکدام را ذخیره کنید. کمی زمان می‌برد.'
	},
	'web.searching': { en: 'Web search', fa: 'جست‌وجو در وب' },
	'web.site': { en: '1 site', fa: '۱ سایت' },
	'web.sites': { en: '{count} sites', fa: '{count} سایت' },
	'web.save': { en: 'Save', fa: 'ذخیره' },
	'web.saving': { en: 'Saving…', fa: 'در حال ذخیره…' },
	'web.saved': { en: 'Saved', fa: 'ذخیره شد' },
	'model_profile': { en: 'Model profile', fa: 'پروفایل مدل' },
	'model.default': { en: 'Default model', fa: 'مدل پیش‌فرض' },

	// Composer / Sources
	'add_sources': { en: 'Add sources', fa: 'افزودن منابع' },
	'sources_count': { en: '{count} sources', fa: '{count} منبع' },
	'sources_one': { en: '{count} source', fa: '{count} منبع' },
	'no_sources': { en: 'No sources', fa: 'بدون منبع' },

	// Composer scope selector
	'composer.scope_label': { en: 'Search scope', fa: 'محدوده جستجو' },
	'composer.scope_web': { en: 'Web', fa: 'وب' },
	'composer.scope_web_hint': { en: 'Search the web using this question only. Notebook sources and earlier answers are not used.', fa: 'فقط با همین پرسش در وب جست‌وجو کن؛ از منابع دفترچه و پاسخ‌های قبلی استفاده نمی‌شود.' },
	'composer.scope_notebook': { en: 'Notebook', fa: 'دفترچه' },
	'composer.scope_notebook_hint': { en: 'Search only your notebook sources. No web search is performed.', fa: 'فقط در منابع دفترچه‌چه شما جستجو می‌کند. جستجوی وب انجام نمی‌شود.' },
	'composer.scope_hybrid': { en: 'Hybrid', fa: 'ترکیبی' },
	'composer.scope_hybrid_hint': { en: 'Combine notebook sources with web search. Web search runs when your sources don’t fully cover the question.', fa: 'منابع دفترچه‌چه را با جستجوی وب ترکیب می‌کند. جستجوی وب زمانی اجرا می‌شود که منابع شما پرسش را کامل پوشش ندهد.' },

	// Composer research depth selector
	'composer.depth_label': { en: 'Research depth', fa: 'عمق تحقیق' },
	'composer.depth_quick': { en: 'Quick', fa: 'سریع' },
	'composer.depth_quick_hint': { en: 'Quick answer using a single retrieval pass.', fa: 'پاسخ سریع با یک بار بازیابی.' },
	'composer.depth_deep': { en: 'Deep', fa: 'عمیق' },
	'composer.depth_deep_hint': { en: 'Deep search reads each source’s outline first, then whole sections that fit. Slower, finds more.', fa: 'جستجوی عمیق نخست فهرست همه منابع را می‌خواند و سپس بخش‌های مرتبط را. کندتر، دقیق‌تر.' },
	'composer.depth_comprehensive': { en: 'Comprehensive', fa: 'جامع' },
	'composer.depth_comprehensive_hint': { en: 'Comprehensive research combines deep notebook search with web research and multi-step reasoning.', fa: 'تحقیق جامع، جستجوی عمیق در دفترچه را با جستجوی وب و استدلال چندمرحله‌ای ترکیب می‌کند.' },

	// Navigation
	'nav.new_search': { en: 'New Search', fa: 'جستجوی جدید' },
	'nav.library': { en: 'Library', fa: 'کتابخانه' },
	'nav.settings': { en: 'Settings', fa: 'تنظیمات' },

	// Sidebar
	'sidebar.open_menu': { en: 'Open menu', fa: 'باز کردن منو' },
	'sidebar.close_menu': { en: 'Close sidebar', fa: 'بستن نوار کناری' },
	'sidebar.main_navigation': { en: 'Main navigation', fa: 'ناوبری اصلی' },
	'sidebar.recent_notebooks': { en: 'Recent notebooks', fa: 'دفاتر اخیر' },
	'sidebar.loading': { en: 'Loading…', fa: 'بارگذاری…' },

	// Library
	'library.title': { en: 'Notebooks', fa: 'دفترها' },
	'library.empty': { en: 'A notebook holds the sources you want to ask about: PDFs, web pages, or pasted text.', fa: 'یک دفتر، منابعی را نگه می‌دارد که می‌خواهید درباره‌شان بپرسید: پی‌دی‌اف، صفحات وب، یا متن کپی‌شده.' },
	'library.empty2': { en: 'Everything stays on this computer as plain files in your Barrel library.', fa: 'همه چیز روی این دستگاه، به عنوان فایل‌های ساده در کتابخانه بَرِل شما باقی می‌ماند.' },
	'library.new': { en: 'New notebook', fa: 'دفتر جدید' },
	'library.name_placeholder': { en: 'Name the notebook', fa: 'نام دفتر را وارد کنید' },
	'library.creating': { en: 'Creating…', fa: 'در حال ساخت…' },
	'library.search_placeholder': { en: 'Search across all notebooks…', fa: 'جستجو در همه دفترها…' },
	'library.searching': { en: 'Searching…', fa: 'جستجو…' },
	'library.no_matches': { en: 'No matches for “{query}”.', fa: 'هیچ نتیجه‌ای برای «{query}» یافت نشد.' },
	'library.results.notebooks': { en: 'Notebooks', fa: 'دفترها' },
	'library.results.passages': { en: 'Passages', fa: 'مقطعات' },
	'library.results.notes': { en: 'Notes', fa: 'یادداشت‌ها' },
	'library.results.chats': { en: 'Conversations', fa: 'مکالمات' },
	'library.source_count': { en: '{count} sources', fa: '{count} منبع' },
	'library.source_one': { en: '{count} source', fa: '{count} منبع' },
	'library.updated': { en: 'Updated {time}', fa: 'به‌روزرسانی {time}' },

	// AddSources dialog
	'add_sources.title': { en: 'Add sources', fa: 'افزودن منابع' },
	'add_sources.drop_main': { en: 'Choose files or drop files/folders here', fa: 'فایل‌ها را انتخاب کنید یا اینجا رها کنید' },
	'add_sources.drop_hint': { en: 'PDF, Word, EPUB, Markdown, plain text, audio/video recordings, or .zip archives, up to {mb} MB each', fa: 'پی‌دی‌اف، ورد، ای‌پاب، مارک‌داون، متن ساده، ضبط‌های صوتی/تصویری، یا آرشیوهای zip، حداکثر {mb} مگابایت' },
	'add_sources.folder': { en: 'Or choose a folder', fa: 'یا یک پوشه انتخاب کنید' },
	'add_sources.link_label': { en: 'Web page, PDF, or YouTube link', fa: 'صفحه وب، پی‌دی‌اف، یا لینک یوتیوب' },
	'add_sources.link_placeholder': { en: 'https:// (supports YouTube videos & playlists)', fa: 'https:// (ویدیو و پلی‌لیست یوتیوب پشتیبانی می‌شود)' },
	'add_sources.add_link': { en: 'Add link', fa: 'افزودن لینک' },
	'add_sources.adding': { en: 'Adding…', fa: 'در حال افزودن…' },
	'add_sources.multiple': { en: 'Add multiple links', fa: 'افزودن چند لینک' },
	'add_sources.multiple_label': { en: 'One web page, PDF, or YouTube link per line', fa: 'یک صفحه وب، پی‌دی‌اف، یا لینک یوتیوب در هر خط' },
	'add_sources.multiple_placeholder': { en: 'https://example.org/one\nhttps://example.org/two', fa: 'https://example.org/one\nhttps://example.org/two' },
	'add_sources.add_links': { en: 'Add links', fa: 'افزودن لینک‌ها' },
	'add_sources.adding_links': { en: 'Adding {done} of {total}…', fa: 'در حال افزودن {done} از {total}…' },
	'add_sources.paste': { en: 'Paste text', fa: 'چسباندن متن' },
	'add_sources.paste_title': { en: 'Title', fa: 'عنوان' },
	'add_sources.paste_title_placeholder': { en: 'Pasted text', fa: 'متن چسبانده شده' },
	'add_sources.paste_text_label': { en: 'Text', fa: 'متن' },
	'add_sources.add_text': { en: 'Add text', fa: 'افزودن متن' },
	'add_sources.find': { en: 'Find sources on the web', fa: 'یافتن منابع در وب' },
	'add_sources.find_label': { en: 'What do you want to read about?', fa: 'درباره چه می‌خواهید بخوانید؟' },
	'add_sources.find_placeholder': { en: 'How did the Peace of Westphalia change diplomacy?', fa: 'مثال: صلح وستفالیا چگونه دیپلماسی را تغییر داد؟' },
	'add_sources.search': { en: 'Search', fa: 'جستجو' },
	'add_sources.searching': { en: 'Searching…', fa: 'جستجو…' },
	'add_sources.search_hint': { en: 'Writing searches and reading the results. This takes about half a minute.', fa: 'نوشتن جستجوها و خواندن نتایج. حدود نیم دقیقه طول می‌کشد.' },
	'add_sources.nothing_found': { en: 'Nothing found. Try wording the question differently.', fa: 'هیچ نتیجه‌ای پیدا نشد. سوال را با کلمات دیگر بپرسید.' },
	'add_sources.already': { en: 'already source {letter}', fa: 'منبع {letter} از قبل وجود دارد' },
	'add_sources.add_chosen': { en: 'Add {count} source(s)', fa: 'افزودن {count} منبع' },
	'add_sources.research': { en: 'Research & write report', fa: 'تحقیق و نوشتن گزارش' },
	'add_sources.researching': { en: 'Adding sources and writing report…', fa: 'در حال افزودن منابع و نوشتن گزارش…' },

	// Tool cards
	'tool.confirm': { en: 'Confirm', fa: 'تأیید' },
	'tool.running': { en: 'Running…', fa: 'در حال اجرا…' },
	'tool.failed': { en: 'The tool failed.', fa: 'ابزار ناموفق بود.' },
	'tool.undo': { en: 'Undo', fa: 'بازگردانی' },
	'tool.undoing': { en: 'Undoing…', fa: 'در حال بازگردانی…' },
	'tool.undone': { en: 'Restored', fa: 'بازگردانی شد' },

	// OCR scripts
	'ocr.script.latin': { en: 'Latin (English & European)', fa: 'لاتین (انگلیسی و اروپایی)' },
	'ocr.script.cyrillic': {
		en: 'Cyrillic (Russian, Ukrainian, Serbian, Bulgarian)',
		fa: 'سیریلیک (روسی، اوکراینی، صربی، بلغاری)'
	},
	'ocr.script.multilingual': {
		en: 'Chinese, Japanese & English (Multilingual)',
		fa: 'چینی، ژاپنی و انگلیسی (چندزبانه)'
	},
	'ocr.script.korean': { en: 'Korean (Hangul & English)', fa: 'کره‌ای (هانگول و انگلیسی)' },
	'ocr.script.arabic': { en: 'Arabic', fa: 'عربی' },
	'ocr.script.persian': { en: 'Persian (Farsi)', fa: 'فارسی' },
	'ocr.script.devanagari': {
		en: 'Devanagari (Hindi, Marathi, Nepali)',
		fa: 'دواناگری (هندی، مراتی، نپالی)'
	},
	'ocr.script.greek': { en: 'Greek', fa: 'یونانی' },
	'ocr.script.thai': { en: 'Thai', fa: 'تایلندی' },
	'ocr.script.tamil': { en: 'Tamil', fa: 'تامیلی' },
	'ocr.script.telugu': { en: 'Telugu', fa: 'تلوگو' },

	// Format helpers
	'format.just_now': { en: 'just now', fa: 'همین حالا' },
	'format.kind.pdf': { en: 'PDF', fa: 'PDF' },
	'format.kind.markdown': { en: 'Text', fa: 'متن' },
	'format.kind.text': { en: 'Text', fa: 'متن' },
	'format.kind.web': { en: 'Web page', fa: 'صفحه وب' },
	'format.kind.docx': { en: 'Word document', fa: 'سند Word' },
	'format.kind.epub': { en: 'EPUB', fa: 'EPUB' },
	'format.kind.youtube': { en: 'YouTube video', fa: 'ویدیو یوتیوب' },
	'format.kind.audio': { en: 'Recording', fa: 'ضبط' },
	'format.pages_one': { en: '1 page', fa: '۱ صفحه' },
	'format.pages': { en: '{count} pages', fa: '{count} صفحه' },
	'format.tries_again': { en: 'Barrel tries again the next time it starts.', fa: 'بَرِل دفعه بعد که آغاز شود دوباره تلاش می‌کند.' },
	'format.transcribing_waiting': { en: 'Waiting to be transcribed', fa: 'در انتظار پیاده‌سازی متن' },
	'format.transcribing': { en: 'Transcribing', fa: 'در حال پیاده‌سازی متن' },
	'format.transcribing_time': { en: 'Transcribing, {time}', fa: 'پیاده‌سازی متن، {time}' },
	'format.time_of': { en: 'of {total}', fa: 'از {total}' },
	'format.dl_transcriber': { en: 'Downloading the transcriber', fa: 'بارگیری رونویس‌کننده' },
	'format.dl_transcriber_mb': {
		en: 'Downloading the transcriber, {done} of {total} MB',
		fa: 'بارگیری رونویس‌کننده، {done} از {total} مگابایت'
	},
	'format.reading_waiting': { en: 'Waiting to read the scanned pages', fa: 'در انتظار خواندن صفحه‌های اسکن‌شده' },
	'format.reading': { en: 'Reading scanned pages, {done} of {total}', fa: 'خواندن صفحه‌های اسکن‌شده، {done} از {total}' },
	'format.dl_reader': { en: 'Downloading the text reader', fa: 'بارگیری متن‌خوان' },
	'format.dl_reader_mb': {
		en: 'Downloading the text reader, {done} of {total} MB',
		fa: 'بارگیری متن‌خوان، {done} از {total} مگابایت'
	},
	'format.embedding_waiting': { en: 'Waiting to index by meaning', fa: 'در انتظار نمایه‌سازی معنایی' },
	'format.embedding_dl': { en: 'Downloading the search model', fa: 'بارگیری مدل جست‌وجو' },
	'format.embedding_dl_mb': {
		en: 'Downloading the search model, {done} of {total} MB',
		fa: 'بارگیری مدل جست‌وجو، {done} از {total} مگابایت'
	},
	'format.embedding_off': {
		en: 'Search by meaning is off: {problem} Keyword search still works.',
		fa: 'جست‌وجوی معنایی خاموش است: {problem} جست‌وجوی واژه‌ای همچنان کار می‌کند.'
	},
	'format.embedding': {
		en: 'Indexing by meaning, {percent}%. Keyword search works meanwhile.',
		fa: 'نمایه‌سازی معنایی، {percent}٪. جست‌وجوی واژه‌ای در این میان کار می‌کند.'
	},

	// Shared labels
	'app.primary_nav': { en: 'Primary navigation', fa: 'ناوبری اصلی' },
	'app.secondary_nav': { en: 'Secondary navigation', fa: 'ناوبری دوم' },
	'web.sources_label': { en: 'Web sources', fa: 'منابع وب' },
	'web.source_one': { en: '1 source', fa: '۱ منبع' },
	'web.sources_count': { en: 'Sources ({count})', fa: 'منابع ({count})' },
	'cited.quotes_label': { en: 'Quotes in this text', fa: 'نقل‌قول‌های این متن' },
	'mark.not_found': { en: 'Not found in the source.', fa: 'در منبع یافت نشد.' },
	'mark.more': { en: 'and {count} more', fa: 'و {count} مورد دیگر' },
	'drop.add_to': { en: 'Drop to add to {title}', fa: 'رها کنید تا به {title} افزوده شود' },

	// Notebook page / Source pane
	'content.close_scrim': { en: 'Close contents', fa: 'بستن فهرست' },
	'content.title': { en: 'Contents', fa: 'فهرست' },
	'content.sections': { en: 'Sections', fa: 'بخش‌ها' },
	'content.sources': { en: 'Sources', fa: 'منابع' },
	'content.study': { en: 'Study', fa: 'مطالعه' },
	'content.notes': { en: 'Notes', fa: 'یادداشت‌ها' },
	'content.conversations': { en: 'Conversations', fa: 'گفت‌وگوها' },
	'content.activity': { en: 'Activity', fa: 'فعالیت' },
	'content.collapse': { en: 'Collapse', fa: 'جمع کردن' },
	'content.close': { en: 'Close', fa: 'بستن' },
	'content.use_title': { en: 'Use in answers and study sets', fa: 'استفاده در پاسخ‌ها و مجموعه‌های مطالعه' },
	'content.use_source': { en: 'Use {title} in answers', fa: 'استفاده از {title} در پاسخ‌ها' },
	'content.source_label': { en: '{title}, source {letter}', fa: '{title}، منبع {letter}' },
	'content.switched_off': { en: 'switched off', fa: 'خاموش' },
	'content.off_all': { en: 'All switched off.', fa: 'همه خاموش شدند.' },
	'content.off_count': { en: '{count} switched off.', fa: '{count} مورد خاموش شد.' },
	'content.switch_on_all': { en: 'Switch all on', fa: 'روشن کردن همه' },
	'content.adding': { en: 'Adding…', fa: 'در حال افزودن…' },
	'content.add_source': { en: 'Add a source', fa: 'افزودن منبع' },
	'content.flashcards': { en: 'Flashcards', fa: 'کارت‌های فیش' },
	'content.quiz': { en: 'Quiz', fa: 'آزمون' },
	'content.mind_map': { en: 'Mind map', fa: 'نقشه ذهنی' },
	'content.table': { en: 'Table', fa: 'جدول' },
	'content.slides': { en: 'Slides', fa: 'اسلایدها' },
	'content.infographic': { en: 'Infographic', fa: 'اینفوگرافیک' },
	'content.audio': { en: 'Audio overview', fa: 'مرور صوتی' },
	'content.report': { en: 'Report', fa: 'گزارش' },
	'content.new_conversation': { en: 'New conversation', fa: 'گفت‌وگوی جدید' },
	'content.writing_report': { en: 'Writing a {name}…', fa: 'نوشتن {name}…' },
	'content.activity_adding': { en: 'Adding {name}…', fa: 'افزودن {name}…' },
	'content.card_one': { en: '1 card', fa: '۱ کارت' },
	'content.cards': { en: '{count} cards', fa: '{count} کارت' },
	'content.due': { en: '{count} due', fa: '{count} سررسید' },
	'content.question_one': { en: '1 question', fa: '۱ پرسش' },
	'content.questions': { en: '{count} questions', fa: '{count} پرسش' },
	'content.best_score': { en: 'best score {best} of {total}', fa: 'بهترین امتیاز {best} از {total}' },
	'content.table_meta': { en: 'Table, {rows}', fa: 'جدول، {rows}' },
	'content.row_one': { en: '1 row', fa: '۱ ردیف' },
	'content.rows': { en: '{count} rows', fa: '{count} ردیف' },
	'content.slide_one': { en: '1 slide', fa: '۱ اسلاید' },
	'content.slides_count': { en: '{count} slides', fa: '{count} اسلاید' },
	'content.audio_minutes': { en: 'Audio, {count} min', fa: 'صوت، {count} دقیقه' },
	'content.audio_recording': { en: 'Audio, recording…', fa: 'صوت، در حال ضبط…' },
	'content.nothing_running': { en: 'Nothing running.', fa: 'کاری در حال اجرا نیست.' },
	'notebook.back': { en: 'Notebooks', fa: 'دفترها' },
	'notebook.contents': { en: 'Contents', fa: 'فهرست' },
	'notebook.search_title': { en: 'Search this notebook (Ctrl+K)', fa: 'جست‌وجو در این دفتر (Ctrl+K)' },
	'notebook.answer_style': { en: 'Answer style', fa: 'سبک پاسخ' },
	'notebook.style': { en: 'Style', fa: 'سبک' },
	'notebook.style_custom': { en: 'your own', fa: 'دلخواه' },
	'notebook.export': { en: 'Export', fa: 'خروجی' },
	'notebook.rename': { en: 'Rename', fa: 'تغییر نام' },
	'notebook.try_again': { en: 'Try again', fa: 'دوباره امتحان کن' },
	'notebook.opening': { en: 'Opening the notebook…', fa: 'در حال باز کردن دفتر…' },
	'notebook.name_label': { en: 'Notebook name', fa: 'نام دفتر' },
	'notebook.delete_confirm': {
		en: 'Delete {title}? Its folder moves to .trash in your Barrel library, so you can still get it back from there.',
		fa: 'دفتر {title} حذف شود؟ پوشه آن در کتابخانه بَرِل به .trash منتقل می‌شود، پس می‌توانید آن را از آن‌جا بازگردانید.'
	},
	'notebook.delete_note': { en: 'Delete notebook', fa: 'حذف دفتر' },
	'search.sheet_label': { en: 'Search this notebook', fa: 'جست‌وجو در این دفتر' },
	'search.close': { en: 'Close search', fa: 'بستن جست‌وجو' },
	'search.title': { en: 'Search notebook', fa: 'جست‌وجوی دفتر' },
	'search.sub': {
		en: 'Finds matching passages (keyword & meaning), notes, and conversations without calling a model.',
		fa: 'بخش‌های مرتبط (بر پایه واژه و معنا)، یادداشت‌ها و گفت‌وگوها را بدون فراخوانی مدل پیدا می‌کند.'
	},
	'search.query_label': { en: 'Search query', fa: 'عبارت جست‌وجو' },
	'search.placeholder': { en: 'Search passages, notes, and chats…', fa: 'جست‌وجو در بخش‌ها، یادداشت‌ها و گفت‌وگوها…' },
	'search.include_excluded': { en: 'Include switched-off sources', fa: 'شامل منابع خاموش‌شده' },
	'search.filter': { en: 'Filter results', fa: 'پالایش نتایج' },
	'search.all': { en: 'All ({count})', fa: 'همه ({count})' },
	'search.passages_count': { en: 'Passages ({count})', fa: 'بخش‌ها ({count})' },
	'search.notes_count': { en: 'Notes ({count})', fa: 'یادداشت‌ها ({count})' },
	'search.chats_count': { en: 'Chats ({count})', fa: 'گفت‌وگوها ({count})' },
	'search.no_matches': { en: 'No matches for “{query}”.', fa: 'هیچ نتیجه‌ای برای «{query}» یافت نشد.' },
	'search.untitled_note': { en: 'Untitled note', fa: 'یادداشت بی‌عنوان' },
	'search.turn': { en: 'Turn {turn}', fa: 'نوبت {turn}' },
	'search.hint': {
		en: 'Type a word, phrase, or concept to search this notebook instantly.',
		fa: 'برای جست‌وجوی فوری در این دفتر، یک واژه، عبارت یا مفهوم بنویسید.'
	},
	'source.pane.title': { en: 'Sources', fa: 'منابع' },
	'source.where_pages': { en: 'Pages {from}–{to}', fa: 'صفحه‌های {from}–{to}' },
	'source.where_page': { en: 'Page {page}', fa: 'صفحه {page}' },
	'source.cited_label': { en: 'Cited passages from {title}', fa: 'بخش‌های ارجاع‌شده از {title}' },
	'source.close_passage': { en: 'Close passage', fa: 'بستن بخش' },
	'source.close_source': { en: 'Close source', fa: 'بستن منبع' },
	'source.name_label': { en: 'Source name', fa: 'نام منبع' },
	'source.passages_count': { en: '{count} passages', fa: '{count} بخش' },
	'source.open_site': { en: 'Open {site} ↗', fa: 'باز کردن {site} ↗' },
	'source.open_site_lower': { en: 'open {site}', fa: 'باز کردن {site}' },
	'source.re_reading': { en: 'Re-reading…', fa: 'در حال خواندن دوباره…' },
	'source.re_read': { en: 'Re-read scan', fa: 'خواندن دوباره اسکن' },
	'source.remove_confirm': {
		en: 'Remove {title} from this notebook? Answers that cite it keep their text.',
		fa: 'منبع {title} از این دفتر حذف شود؟ پاسخ‌هایی که به آن ارجاع می‌دهند متن خود را نگه می‌دارند.'
	},
	'source.remove_source': { en: 'Remove source', fa: 'حذف منبع' },
	'source.unverified': {
		en: "The answer quoted words that aren't in this passage: “{quote}”. Treat that sentence as unsupported.",
		fa: 'پاسخ واژه‌هایی نقل کرده که در این بخش نیستند: «{quote}». آن جمله را بی‌پشتوانه بدانید.'
	},
	'source.loading': { en: 'Loading the passage…', fa: 'در حال بارگذاری بخش…' },
	'source.hide_page': { en: 'Hide the page', fa: 'پنهان کردن صفحه' },
	'source.see_page': { en: 'See page {page} as printed', fa: 'دیدن صفحه {page} به شکل چاپی' },
	'source.transcribing_done': {
		en: "{note}. The transcript appears here when it's done.",
		fa: '{note}. متن پیاده‌شده وقتی آماده شد اینجا می‌آید.'
	},
	'source.reading_done': {
		en: "{note}. The text appears here when it's done.",
		fa: '{note}. متن وقتی آماده شد اینجا می‌آید.'
	},
	'source.couldnt_read': { en: "Barrel couldn't read this source. {error}", fa: 'بَرِل نتوانست این منبع را بخواند. {error}' },
	'source.no_text': { en: 'This source has no text Barrel can read.', fa: 'این منبع متنی ندارد که بَرِل بتواند بخواند.' },
	'source.previous': { en: 'Previous', fa: 'پیشین' },
	'source.next': { en: 'Next', fa: 'پسین' },
	'source.passage_of': { en: 'Passage {ord} of {total}', fa: 'بخش {ord} از {total}' },
	'source.pane.exclude': { en: 'Exclude', fa: 'استثنا' },
	'source.pane.include': { en: 'Include', fa: 'شمول' },
	'source.pane.remove': { en: 'Remove', fa: 'حذف' },
	'source.pane.open': { en: 'Open', fa: 'باز کردن' },

	// Sign in
	'signin.title': { en: 'Sign in to Barrel', fa: 'ورود به بَرِل' },
	'signin.password': { en: 'Password', fa: 'رمز عبور' },
	'signin.submit': { en: 'Sign in', fa: 'ورود' },
	'signin.incorrect': { en: 'Incorrect password', fa: 'رمز عبور نادرست' },
	'signin.hint_before': { en: 'The password is the ', fa: 'رمز عبور همان ' },
	'signin.hint_after': {
		en: ' this server was started with. This browser stays signed in for 30 days.',
		fa: ' است که این سرور با آن آغاز شده. این مرورگر ۳۰ روز وارد مانده می‌ماند.'
	},

	// Settings page
	'trace.title': { en: 'Research activity', fa: 'فعالیت پژوهش' },
	'trace.status.running': { en: 'In progress', fa: 'در حال انجام' },
	'trace.status.completed': { en: 'Completed', fa: 'انجام شد' },
	'trace.status.partial': { en: 'Partial', fa: 'ناقص' },
	'trace.status.failed': { en: 'Failed', fa: 'ناموفق' },
	'trace.status.cancelled': { en: 'Stopped', fa: 'متوقف شد' },
	'trace.status.empty': { en: 'No results', fa: 'بدون نتیجه' },
	'trace.status.unconfirmed': { en: 'Unconfirmed', fa: 'تأیید نشده' },
	'trace.step.request': { en: 'Question submitted', fa: 'پرسش ثبت شد' },
	'trace.step.search': { en: 'Web search', fa: 'جست‌وجوی وب' },
	'trace.step.fetch': { en: 'Web pages', fa: 'صفحه‌های وب' },
	'trace.step.passages': { en: 'Selected passages: {count}', fa: 'بخش‌های انتخاب‌شده: {count}' },
	'trace.step.context': { en: 'Notebook context: {count}', fa: 'زمینهٔ دفترچه: {count}' },
	'trace.step.writing': { en: 'Answer writing', fa: 'نوشتن پاسخ' },
	'trace.step.citations': { en: 'Citation checks: {count}', fa: 'بررسی استنادها: {count}' },
	'trace.step.saved': { en: 'Answer stored in this conversation', fa: 'پاسخ در این گفت‌وگو ثبت شد' },
	'trace.unverified': { en: 'Unverified quotes: {count}', fa: 'نقل‌قول‌های تأییدنشده: {count}' },
	'trace.live': { en: 'Waiting for the answer · {seconds}s', fa: 'در انتظار پاسخ · {seconds} ثانیه' },
	'quick.title': { en: 'Search all notebooks', fa: 'جست‌وجو در همهٔ دفترچه‌ها' },
	'quick.label': { en: 'Search library', fa: 'جست‌وجوی کتابخانه' },
	'quick.placeholder': { en: 'Notebook, passage, note, or conversation…', fa: 'دفترچه، متن منبع، یادداشت یا گفت‌وگو…' },
	'quick.local': { en: 'Searches your Barrel library only. Nothing goes to the web or the AI model.', fa: 'فقط در کتابخانهٔ بَرِل جست‌وجو می‌کند؛ چیزی به وب یا مدل هوش مصنوعی نمی‌فرستد.' },
	'quick.keys': { en: '↑ ↓ Choose · Enter Open · Esc Close', fa: '↑ ↓ انتخاب · Enter باز کردن · Esc بستن' },
	'quick.recent': { en: 'Recent notebooks', fa: 'دفترچه‌های اخیر' },
	'quick.searching': { en: 'Searching…', fa: 'در حال جست‌وجو…' },
	'quick.empty': { en: 'No matches.', fa: 'نتیجه‌ای پیدا نشد.' },
	'quick.no_notebooks': { en: 'No notebooks yet.', fa: 'هنوز دفترچه‌ای نداری.' },
	'quick.more_text': { en: 'Type another character to search source text.', fa: 'برای جست‌وجو در متن منابع، یک نویسهٔ دیگر بنویس.' },
	'quick.unavailable': { en: 'Text search failed. Try again; notebook titles may still match.', fa: 'جست‌وجوی متن انجام نشد. دوباره امتحان کن؛ جست‌وجوی عنوان دفترچه‌ها ممکن است همچنان کار کند.' },
	'quick.list_unavailable': { en: 'Could not load recent notebooks.', fa: 'دفترچه‌های اخیر بارگیری نشدند.' },
	'quick.notebook': { en: 'Notebook', fa: 'دفترچه' },
	'quick.passage': { en: 'Passage', fa: 'متن منبع' },
	'quick.note': { en: 'Note', fa: 'یادداشت' },
	'quick.chat': { en: 'Conversation', fa: 'گفت‌وگو' },
	'quick.untitled': { en: 'Untitled', fa: 'بدون عنوان' },
	'quick.page': { en: 'Page {page}', fa: 'صفحهٔ {page}' },
	'settings.title': { en: 'Settings', fa: 'تنظیمات' },
	'settings.filter': { en: 'Search settings', fa: 'جستجوی تنظیمات' },
	'settings.no_match': { en: 'No matching categories', fa: 'دسته‌ای پیدا نشد' },
	'settings.appearance': { en: 'Appearance', fa: 'ظاهر' },
	'settings.language_hint': {
		en: 'Barrel follows your system language until you choose one. Click to pick Auto, Persian, or English.',
		fa: 'بَرِل تا زمانی که شما انتخاب کنید زبان سیستم شما را دنبال می‌کند. برای انتخاب خودکار، فارسی یا انگلیسی کلیک کنید.'
	},
	'settings.model': { en: 'Model', fa: 'مدل' },
	'settings.model_hint': {
		en: 'The application operator configures the model. This test sends only a short sample prompt, not notebook content.',
		fa: 'مدل را مدیر برنامه تنظیم می‌کند. این آزمایش فقط یک پیام نمونه می‌فرستد، نه محتوای دفترچه.'
	},
	'settings.model_test': { en: 'Test model connection', fa: 'آزمایش اتصال مدل' },
	'settings.model_testing': { en: 'Testing connection…', fa: 'در حال آزمایش اتصال…' },
	'settings.model_ok': { en: 'The model answered successfully.', fa: 'مدل با موفقیت پاسخ داد.' },
	'settings.ocr': { en: 'Scanned PDFs (OCR)', fa: 'پی‌دی‌اف‌های اسکن‌شده (OCR)' },
	'settings.web_search': { en: 'Web search', fa: 'جستجوی وب' },
	'settings.search_hint': {
		en: 'Used by Find sources on the web, in Add sources.',
		fa: 'در «یافتن منابع در وب»، در افزودن منابع استفاده می‌شود.'
	},
	'settings.search_with': { en: 'Search with', fa: 'جستجو با' },
	'settings.search_with.duckduckgo': { en: 'DuckDuckGo', fa: 'داک‌داک‌گو' },
	'settings.search_with.searxng': { en: 'SearXNG', fa: 'سراینگ' },
	'settings.search.duckduckgo': {
		en: 'Needs no setup. DuckDuckGo sometimes refuses automated searches; Barrel says so when it does.',
		fa: 'بدون نیاز به تنظیم. داک‌داک‌گو گاهی جستجوهای خودکار را رد می‌کند؛ بَرِل در آن صورت اطلاع می‌دهد.'
	},
	'settings.search.searxng': {
		en: 'A search engine you run yourself, free and private. Turn on JSON results in its settings.yml.',
		fa: 'موتور جستجویی که خودتان میزبانی می‌کنید، رایگان و خصوصی. نتایج JSON را در settings.yml آن روشن کنید.'
	},
	'settings.searxng_url': { en: 'SearXNG address', fa: 'آدرس سراینگ' },
	'settings.search_saved': { en: 'Saved.', fa: 'ذخیره شد.' },
	'settings.auto_web_search': { en: 'Search the web automatically', fa: 'جستجوی خودکار در وب' },
	'settings.auto_web_search_hint': {
		en: 'In Hybrid mode, let Barrel decide whether to search the web. Turning this off does not disable a question you explicitly send in Web mode.',
		fa: 'در حالت ترکیبی، بَرِل می‌تواند تصمیم بگیرد که در وب جست‌وجو کند. خاموش کردن این گزینه، جست‌وجوی صریح در حالت وب را غیرفعال نمی‌کند.'
	},
	'settings.loading': { en: 'Loading settings…', fa: 'در حال بارگذاری تنظیمات…' },
	'settings.providers': { en: 'Model providers', fa: 'ارائه‌دهندگان مدل' },
	'settings.provider.name': { en: 'Name', fa: 'نام' },
	'settings.provider.url': { en: 'Base URL', fa: 'آدرس پایه' },
	'settings.provider.key': { en: 'API key', fa: 'کلید API' },
	'settings.provider.has_key': { en: 'Key saved', fa: 'کلید ذخیره شده' },
	'settings.provider.add': { en: 'Add provider', fa: 'افزودن ارائه‌دهنده' },
	'settings.provider.remove': { en: 'Remove', fa: 'حذف' },
	'settings.general': { en: 'General', fa: 'عمومی' },
	'settings.data_dir': { en: 'Data directory', fa: 'پوشه داده‌ها' },
	'settings.open_folder': { en: 'Open folder', fa: 'باز کردن پوشه' },
	'settings.about': { en: 'About', fa: 'درباره' },
	'settings.version': { en: 'Version', fa: 'نسخه' },

	// Answer style dialog
	'style.title': { en: 'Answer style', fa: 'سبک پاسخ' },
	'style.hint': {
		en: 'How answers in this notebook are written. Every style cites the sources.',
		fa: 'نحوه نوشتن پاسخ‌ها در این دفتر. هر سبک منابع را استناد می‌دهد.'
	},
	'style.legend': { en: 'Style', fa: 'سبک' },
	'style.default': { en: 'Default', fa: 'پیش‌فرض' },
	'style.tutor': { en: 'Tutor', fa: 'معلم' },
	'style.custom': { en: 'Your own', fa: 'دلخواه' },
	'style.default_hint': { en: 'Direct answers to the question asked.', fa: 'پاسخ مستقیم به سوال پرسیده‌شده.' },
	'style.tutor_hint': {
		en: 'Explains step by step, defines terms as they come up, and ends with a question that checks your understanding. Good for studying.',
		fa: 'گام‌به‌گام توضیح می‌دهد، اصطلاحات را تعریف می‌کند و با سوالی که درک شما را می‌سنجد پایان می‌دهد. مناسب برای مطالعه.'
	},
	'style.custom_label': { en: 'Describe how to answer', fa: 'نحوه پاسخ‌دهی را شرح دهید' },
	'style.custom_placeholder': {
		en: 'For example: Answer as a history teacher preparing me for an exam. Give dates and name the people involved.',
		fa: 'مثلاً: مانند معلم تاریخ که من را برای امتحان آماده می‌کند پاسخ دهید. تاریخ‌ها و نام افراد را ذکر کنید.'
	},
	'style.char_of': { en: 'of', fa: 'از' },
	'style.characters': { en: 'characters', fa: 'نویسه' },
	'style.length': { en: 'Length', fa: 'طول' },
	'style.shorter': { en: 'Shorter', fa: 'کوتاه‌تر' },
	'style.longer': { en: 'Longer', fa: 'بلندتر' },
	'style.thinking': { en: 'Reasoning', fa: 'استدلال' },
	'style.thinking_default': { en: 'Default from Settings', fa: 'پیش‌فرض از تنظیمات' },
	'style.thinking_model': { en: 'Model default', fa: 'پیش‌فرض مدل' },
	'style.thinking_off': { en: 'Off (fast)', fa: 'خاموش (سریع)' },
	'style.thinking_low': { en: 'Low (~1 min)', fa: 'کم (~۱ دقیقه)' },
	'style.thinking_medium': { en: 'Medium (~3 min)', fa: 'متوسط (~۳ دقیقه)' },
	'style.thinking_high': { en: 'High (~5 min)', fa: 'زیاد (~۵ دقیقه)' },
	'style.thinking_hint': { en: 'Higher levels make the model reason before answering. Off = instant answers. Model default can loop.', fa: 'سطوح بالاتر باعث می‌شود مدل قبل از پاسخ استدلال کند. خاموش = پاسخ فوری. پیش‌فرض مدل می‌تواند گیر کند.' },
	'saving': { en: 'Saving…', fa: 'در حال ذخیره…' },

	// Artifact pages
	'page.notebook': { en: 'Notebook', fa: 'دفترچه' },
	'page.skip': { en: 'Skip to the question', fa: 'رفتن به پرسش' },
	'page.start_hint': {
		en: 'Add a PDF, a link, or pasted text to start. You can also drop files anywhere on this page.',
		fa: 'برای شروع یک پی‌دی‌اف، لینک یا متن چسبانده‌شده بیفزایید. می‌توانید فایل‌ها را در هر جای این صفحه رها کنید.'
	},
	'page.export_markdown': { en: 'Export Markdown', fa: 'خروجی مارک‌داون' },
	'page.delete_conversation': { en: 'Delete this conversation', fa: 'حذف این گفت‌وگو' },
	'page.opening_map': { en: 'Opening the mind map…', fa: 'در حال باز کردن نقشه ذهنی…' },
	'page.select_topic': {
		en: 'Select a topic to open it, then ask the sources about it.',
		fa: 'یک موضوع را برای باز کردن انتخاب کنید، سپس درباره آن از منابع بپرسید.'
	},
	'page.ask_about': { en: 'Ask about this', fa: 'درباره این بپرس' },
	'page.what_to_remember': { en: 'What to remember', fa: 'آنچه باید به خاطر سپرد' },
	'page.open_all_topics': { en: 'Open every topic', fa: 'باز کردن همه موضوع‌ها' },
	'page.export_svg': { en: 'Export as SVG', fa: 'خروجی به صورت SVG' },
	'page.ask_node': {
		en: 'What do the sources say about {title}?',
		fa: 'منابع درباره {title} چه می‌گویند؟'
	},
	'page.ask_node_context': {
		en: 'What do the sources say about {title}, in the context of {where}?',
		fa: 'منابع درباره {title} در زمینه {where} چه می‌گویند؟'
	},
	'page.opening_slides': { en: 'Opening the slides…', fa: 'در حال باز کردن اسلایدها…' },
	'page.slide_of': { en: 'Slide {at} of {total}', fa: 'اسلاید {at} از {total}' },
	'page.present': { en: 'Present', fa: 'ارائه' },
	'page.print_pdf': { en: 'Print or save as PDF', fa: 'چاپ یا ذخیره به صورت PDF' },
	'page.download_pptx': { en: 'Download PowerPoint', fa: 'بارگیری پاورپوینت' },
	'page.speaker_notes': { en: 'Speaker notes', fa: 'یادداشت‌های سخنران' },
	'page.hide_notes': { en: 'Hide notes', fa: 'پنهان کردن یادداشت‌ها' },
	'page.arrow_keys': { en: 'Arrow keys move between slides.', fa: 'کلیدهای جهت‌نما بین اسلایدها جابه‌جا می‌کنند.' },
	'page.opening_infographic': { en: 'Opening the infographic…', fa: 'در حال باز کردن اینفوگرافیک…' },
	'page.download_png': { en: 'Download PNG', fa: 'بارگیری PNG' },
	'page.download_svg': { en: 'Download SVG', fa: 'بارگیری SVG' },
	'page.infographic_hint': {
		en: "Letters after a fact name the source it comes from; † marks a quote that wasn't found there.",
		fa: 'حروف پس از هر واقعیت نام منبع آن را می‌گویند؛ † نشانه نقل‌قولی است که در آن منبع یافت نشد.'
	},
	'page.printed_label': { en: 'Page {page} as printed', fa: 'صفحه {page} به شکل چاپی' },
	'page.drawing': { en: 'Drawing page {page}…', fa: 'در حال رسم صفحه {page}…' },
	'page.missed': {
		en: "Page {page}. The quoted words couldn't be placed on the printed page; the passage above shows them.",
		fa: 'صفحه {page}. واژه‌های نقل‌شده روی صفحه چاپی جای نگرفتند؛ بخش بالا آن‌ها را نشان می‌دهد.'
	},
	'page.caption_one': { en: 'Page {page}.', fa: 'صفحه {page}.' },
	'page.caption_marked': {
		en: 'Page {page}, with the quoted words marked.',
		fa: 'صفحه {page}، با نشانه‌گذاری واژه‌های نقل‌شده.'
	},
	'page.draw_error': { en: "Couldn't draw page {page}: {message}", fa: 'رسم صفحه {page} ممکن نشد: {message}' },
	'study.new_flashcards': { en: 'New flashcards', fa: 'کارت‌های فیش جدید' },
	'study.new_quiz': { en: 'New quiz', fa: 'آزمون جدید' },
	'study.new_slides': { en: 'New slides', fa: 'اسلایدهای جدید' },
	'study.new_audio': { en: 'New audio overview', fa: 'مرور صوتی جدید' },
	'study.items_cards': { en: 'Cards', fa: 'کارت‌ها' },
	'study.items_questions': { en: 'Questions', fa: 'پرسش‌ها' },
	'study.items_slides': { en: 'Slides', fa: 'اسلایدها' },
	'study.items_length': { en: 'Length', fa: 'طول' },
	'study.item_card': { en: 'card', fa: 'کارت' },
	'study.item_question': { en: 'question', fa: 'پرسش' },
	'study.item_slide': { en: 'slide', fa: 'اسلاید' },
	'study.item_line': { en: 'line', fa: 'خط' },
	'study.action_flashcards': { en: 'Write the flashcards', fa: 'نوشتن کارت‌های فیش' },
	'study.action_quiz': { en: 'Write the quiz', fa: 'نوشتن آزمون' },
	'study.action_slides': { en: 'Make the slides', fa: 'ساختن اسلایدها' },
	'study.action_audio': { en: 'Write and record it', fa: 'نوشتن و ضبط آن' },
	'study.format_label': { en: 'Format', fa: 'قالب' },
	'study.format.deep-dive': { en: 'Deep dive', fa: 'کاوش عمیق' },
	'study.format.brief': { en: 'Brief', fa: 'کوتاه' },
	'study.format.critique': { en: 'Critique', fa: 'نقد' },
	'study.format.debate': { en: 'Debate', fa: 'مناظره' },
	'study.format_desc.deep-dive': {
		en: 'Two hosts unpack the sources: one explains, the other asks what a curious listener would.',
		fa: 'دو میزبان منابع را می‌شکافند: یکی توضیح می‌دهد، دیگری آن را می‌پرسد که شنونده کنجکاو می‌پرسد.'
	},
	'study.format_desc.brief': { en: 'A couple of minutes on the essentials.', fa: 'چند دقیقه درباره نکات اصلی.' },
	'study.format_desc.critique': {
		en: 'An expert review of the sources: their strengths, their gaps, and what to question.',
		fa: 'بازبینی کارشناسانه منابع: نقاط قوت، شکاف‌ها و آنچه باید زیر پرسش رود.'
	},
	'study.format_desc.debate': {
		en: 'The hosts argue opposing sides the sources support, then say where they agree.',
		fa: 'میزبان‌ها دو سوی مخالف را که منابع پشتیبانی می‌کنند بحث می‌کنند، سپس می‌گویند کجا هم‌نظرند.'
	},
	'study.short': { en: 'Shorter (about 3 minutes)', fa: 'کوتاه‌تر (حدود ۳ دقیقه)' },
	'study.standard_min': { en: 'Standard (about 6 minutes)', fa: 'معمولی (حدود ۶ دقیقه)' },
	'study.long': { en: 'Longer (about 10 minutes)', fa: 'بلندتر (حدود ۱۰ دقیقه)' },
	'study.fewer': { en: 'Fewer ({count})', fa: 'کمتر ({count})' },
	'study.standard': { en: 'Standard ({count})', fa: 'معمولی ({count})' },
	'study.more': { en: 'More ({count})', fa: 'بیشتر ({count})' },
	'study.difficulty': { en: 'Difficulty', fa: 'دشواری' },
	'study.easy': { en: 'Easy', fa: 'آسان' },
	'study.medium': { en: 'Medium', fa: 'متوسط' },
	'study.hard': { en: 'Hard', fa: 'سخت' },
	'study.audio_hint': {
		en: '{format} Spoken in English and recorded on this computer; the first recording downloads the voices (163 MB) once.',
		fa: '{format} به انگلیسی گفته و روی این رایانه ضبط می‌شود؛ نخستین ضبط صداها را (۱۶۳ مگابایت) یک‌بار بارگیری می‌کند.'
	},
	'study.slides_hint': {
		en: 'Titles, points, and speaker notes, from an opening slide to a summary.',
		fa: 'عنوان‌ها، نکات و یادداشت‌های سخنران، از اسلاید آغازین تا خلاصه.'
	},
	'study.difficulty_hint.easy': { en: 'Key terms, people, places, and dates.', fa: 'اصطلاحات کلیدی، افراد، مکان‌ها و تاریخ‌ها.' },
	'study.difficulty_hint.medium': {
		en: 'Facts plus how and why: causes, effects, connections.',
		fa: 'واقعیت‌ها به‌همراه چگونه و چرا: علت‌ها، اثرها و پیوندها.'
	},
	'study.difficulty_hint.hard': {
		en: 'Reasoning: comparisons, consequences, applying ideas to new cases.',
		fa: 'استدلال: مقایسه‌ها، پیامدها و به‌کارگیری ایده‌ها در موارد تازه.'
	},
	'study.links_note': { en: 'Each {item} links to the passages it comes from.', fa: 'هر {item} به بخش‌هایی که از آن آمده پیوند دارد.' },
	'ocr.label': { en: 'Script for scanned pages', fa: 'خط برای صفحه‌های اسکن‌شده' },
	'ocr.hint_before': {
		en: "Each script's recognizer downloads once (8 to 16 MB) when it first reads a scanned PDF. After switching scripts, open any scanned PDF and choose ",
		fa: 'شناساگر هر خط یک‌بار (۸ تا ۱۶ مگابایت) هنگام نخستین خواندن پی‌دی‌اف اسکن‌شده بارگیری می‌شود. پس از تغییر خط، هر پی‌دی‌اف اسکن‌شده را باز کنید و '
	},
	'ocr.hint_after': { en: '.', fa: ' را برگزینید.' },
	'ocr.saved': { en: 'Saved OCR script.', fa: 'خط OCR ذخیره شد.' },
	'merge.title': { en: 'Merge notes', fa: 'ادغام یادداشت‌ها' },
	'merge.only_note': {
		en: 'This is the only note here. Save another answer or start a second note first.',
		fa: 'این تنها یادداشت اینجا است. نخست پاسخ دیگری را ذخیره کنید یا یادداشت دومی بسازید.'
	},
	'merge.legend': { en: 'Notes to merge into {title}', fa: 'یادداشت‌هایی برای ادغام در {title}' },
	'merge.hint': {
		en: 'Each note you pick is added to the end of “{title}”, under its own title, and then removed. This can\'t be undone.',
		fa: 'هر یادداشتی که برمی‌گزینید با عنوان خودش به پایان «{title}» افزوده و سپس حذف می‌شود. این کار برگشت‌پذیر نیست.'
	},
	'merge.merging': { en: 'Merging…', fa: 'در حال ادغام…' },

	// Study pane
	'study.set_label': { en: 'Study set', fa: 'مجموعه مطالعه' },
	'study.close_quiz': { en: 'Close quiz', fa: 'بستن آزمون' },
	'study.close_table': { en: 'Close table', fa: 'بستن جدول' },
	'study.close_audio': { en: 'Close audio overview', fa: 'بستن مرور صوتی' },
	'study.close_flashcards': { en: 'Close flashcards', fa: 'بستن کارت‌های فیش' },
	'study.on_topic': { en: 'on {topic}', fa: 'درباره {topic}' },
	'study.min': { en: '{count} min', fa: '{count} دقیقه' },
	'study.export_anki': { en: 'Export for Anki', fa: 'خروجی برای Anki' },
	'study.export_csv': { en: 'Export as CSV', fa: 'خروجی به صورت CSV' },
	'study.narrower': { en: 'Narrower', fa: 'باریک‌تر' },
	'study.wider': { en: 'Wider', fa: 'پهن‌تر' },
	'study.delete_confirm': { en: 'Delete {title}? Its progress goes with it.', fa: '{title} حذف شود؟ پیشرفت آن نیز از بین می‌رود.' },
	'study.source': { en: 'Source', fa: 'منبع' },
	'study.quote': { en: 'Quote', fa: 'نقل‌قول' },
	'study.source_label': { en: 'Source {letter}: {quote}', fa: 'منبع {letter}: {quote}' },
	'study.quote_not_found': { en: ', quote not found', fa: '، نقل‌قول یافت نشد' },
	'study.progress_cards': { en: '{done} done, {left} to go', fa: '{done} انجام شد، {left} مانده' },
	'study.again': { en: 'Again', fa: 'دوباره' },
	'study.got_it': { en: 'Got it', fa: 'گرفتم' },
	'study.ask_card': { en: 'Ask about this card', fa: 'درباره این کارت بپرس' },
	'study.ask_card_q': { en: 'Explain this: {front}', fa: 'این را توضیح بده: {front}' },
	'study.show_answer': { en: 'Show answer', fa: 'نمایش پاسخ' },
	'study.say_hint_before': { en: 'Say the answer to yourself first.', fa: 'نخست پاسخ را برای خودتان بگویید.' },
	'study.keys_hint': {
		en: 'Space shows it; then 1 for again, 2 for got it.',
		fa: 'فاصله آن را نشان می‌دهد؛ سپس ۱ برای دوباره، ۲ برای گرفتم.'
	},
	'study.nothing_due': { en: 'Nothing is due right now.', fa: 'اکنون چیزی سررسید نیست.' },
	'study.done_summary': {
		en: 'Done. {known} known, {again} to practise again; you went through {cards}.',
		fa: 'تمام. {known} دانسته، {again} برای تمرین دوباره؛ از {cards} گذشتید.'
	},
	'study.next_due': { en: 'The next card comes back {when}.', fa: 'کارت بعدی {when} برمی‌گردد.' },
	'study.go_through_all': { en: 'Go through all {count} cards', fa: 'گذر از همه {count} کارت' },
	'study.score': { en: '{score} of {total} right.', fa: '{score} از {total} درست.' },
	'study.best': { en: 'Your best is {best} of {total}.', fa: 'بهترین شما {best} از {total} است.' },
	'study.right_answer': { en: 'Right: {answer}', fa: 'درست: {answer}' },
	'study.the_answer': { en: 'The answer is {answer}', fa: 'پاسخ {answer} است' },
	'study.you_picked': { en: '; you picked {picked}', fa: '؛ شما {picked} را برگزیدید' },
	'study.take_again': { en: 'Take it again', fa: 'دوباره امتحان کن' },
	'study.question_progress': { en: 'Question {at} of {total}', fa: 'پرسش {at} از {total}' },
	'study.show_hint': { en: 'Show a hint', fa: 'نمایش راهنما' },
	'study.right': { en: 'Right.', fa: 'درست.' },
	'study.not_quite': { en: 'Not quite.', fa: 'نه دقیقاً.' },
	'study.next_question': { en: 'Next question', fa: 'پرسش بعدی' },
	'study.see_score': { en: 'See your score', fa: 'دیدن امتیاز' },
	'study.removed_source': { en: 'a removed source', fa: 'منبعی حذف‌شده' },

	// Notes / Study
	'note.new': { en: 'New note', fa: 'یادداشت جدید' },
	'note.title': { en: 'Title', fa: 'عنوان' },
	'note.content': { en: 'Content', fa: 'محتوا' },
	'note.close': { en: 'Close note', fa: 'بستن یادداشت' },
	'note.title_label': { en: 'Note title', fa: 'عنوان یادداشت' },
	'note.opening': { en: 'Opening…', fa: 'در حال باز کردن…' },
	'note.saved': { en: 'Saved', fa: 'ذخیره شد' },
	'note.edited': { en: 'Edited', fa: 'ویرایش شد' },
	'note.add_as_source': { en: 'Add as source', fa: 'افزودن به عنوان منبع' },
	'note.merge': { en: 'Merge notes', fa: 'ادغام یادداشت‌ها' },
	'note.delete_confirm': { en: "Delete this note? This can't be undone.", fa: 'این یادداشت حذف شود؟ این کار برگشت‌پذیر نیست.' },
	'note.delete_note': { en: 'Delete note', fa: 'حذف یادداشت' },
	'note.formatting': { en: 'Formatting', fa: 'قالب‌بندی' },
	'note.hint': {
		en: 'Write here. Start a line with # for a heading, - for a list, or > for a quote. Saved answers keep their citations.',
		fa: 'اینجا بنویسید. خط را با # برای عنوان، - برای فهرست، یا > برای نقل‌قول آغاز کنید. پاسخ‌های ذخیره‌شده ارجاعات خود را نگه می‌دارند.'
	},
	'guide.label': { en: 'Overview of the sources', fa: 'مرور منابع' },
	'guide.questions': { en: 'Questions to start with', fa: 'پرسش‌هایی برای شروع' },
	'guide.updating': {
		en: 'Updating the overview for the sources that are switched on…',
		fa: 'به‌روزرسانی مرور برای منابع روشن…'
	},
	'guide.by': { en: 'Overview by {model}. Ask anything else below.', fa: 'مرور از {model}. هر پرسش دیگری را در پایین بپرسید.' },
	'guide.reading': {
		en: 'Reading the sources to write an overview…',
		fa: 'خواندن منابع برای نوشتن مرور…'
	},
	'guide.lede': {
		en: 'Ask anything about these sources. Answers cite the passages they come from, and every quote is checked against the source.',
		fa: 'هر چیزی درباره این منابع بپرسید. پاسخ‌ها به بخش‌های منبع ارجاع می‌دهند و هر نقل‌قول با منبع سنجیده می‌شود.'
	},
	'guide.failed': { en: "Couldn't write an overview. {error}", fa: 'نوشتن مرور ممکن نشد. {error}' },
	'report.title': { en: 'New report', fa: 'گزارش جدید' },
	'report.kind': { en: 'Kind', fa: 'نوع' },
	'report.study_guide': { en: 'Study guide', fa: 'راهنمای مطالعه' },
	'report.briefing': { en: 'Briefing', fa: 'خلاصه خبری' },
	'report.timeline': { en: 'Timeline', fa: 'خط زمانی' },
	'report.faq': { en: 'FAQ', fa: 'پرسش‌های پرتکرار' },
	'report.custom': { en: 'Your own', fa: 'دلخواه' },
	'report.about.study-guide': {
		en: 'Summary, key terms with definitions, review questions with answers, and essay questions.',
		fa: 'خلاصه، اصطلاحات کلیدی با تعریف، پرسش‌های مرور با پاسخ و پرسش‌های مقاله‌ای.'
	},
	'report.about.briefing': {
		en: 'The main points by theme, with key facts and quotations, and what the sources leave open.',
		fa: 'نکات اصلی بر پایه موضوع، با واقعیت‌ها و نقل‌قول‌های کلیدی، و آنچه منابع بی‌پاسخ می‌گذارند.'
	},
	'report.about.timeline': {
		en: 'Events in date order, then the people involved and their roles.',
		fa: 'رویدادها به ترتیب تاریخ، سپس افراد درگیر و نقش‌هایشان.'
	},
	'report.about.faq': {
		en: 'Common questions about the sources with short answers, from basic to advanced.',
		fa: 'پرسش‌های رایج درباره منابع با پاسخ‌های کوتاه، از ساده تا پیشرفته.'
	},
	'report.about.custom': { en: 'Any format you describe.', fa: 'هر قالبی که شرح دهید.' },
	'report.about_suffix': {
		en: 'Every statement links to the passage it comes from.',
		fa: 'هر جمله به بخشی از منبع که از آن آمده پیوند دارد.'
	},
	'report.describe': { en: 'Describe the report', fa: 'گزارش را شرح دهید' },
	'report.describe_placeholder': {
		en: 'For example: a one-page summary for a museum visitor, with the five most important dates.',
		fa: 'مثلاً: خلاصه یک‌صفحه‌ای برای بازدیدکننده موزه، با پنج تاریخ مهم.'
	},
	'report.topic': { en: 'Topic, if you want to focus on one', fa: 'موضوع، اگر می‌خواهید روی یکی تمرکز کنید' },
	'report.topic_placeholder': { en: 'Leave empty to cover every source', fa: 'خالی بگذارید تا همه منابع پوشش داده شوند' },
	'report.submit': { en: 'Write the report', fa: 'نوشتن گزارش' },
	'table.title': { en: 'New table', fa: 'جدول جدید' },
	'table.describe_label': { en: 'What should the table collect?', fa: 'جدول چه چیزی را گرد آورد؟' },
	'table.describe_placeholder': {
		en: 'For example: battles, with date, place, commanders, and outcome',
		fa: 'مثلاً: نبردها، با تاریخ، مکان، فرماندهان و نتیجه'
	},
	'table.hint': {
		en: "Each row links to the passage it comes from. Cells stay empty where the sources don't say.",
		fa: 'هر ردیف به بخشی از منبع که از آن آمده پیوند دارد. خانه‌هایی که منبع درباره‌شان چیزی نمی‌گوید خالی می‌مانند.'
	},
	'table.submit': { en: 'Build the table', fa: 'ساختن جدول' },
	'audio.failed': { en: 'The recording failed. {error}', fa: 'ضبط انجام نشد. {error}' },
	'audio.downloading': { en: 'Downloading the voices, once{detail}.', fa: 'بارگیری صداها، یک‌بار{detail}.' },
	'audio.mb': { en: ': {done} of {total} MB', fa: ': {done} از {total} مگابایت' },
	'audio.line': { en: 'Recording line {done} of {total}.', fa: 'ضبط خط {done} از {total}.' },
	'audio.waiting': { en: 'Waiting for another recording to finish.', fa: 'در انتظار پایان ضبط دیگر.' },
	'audio.download': { en: 'Download audio', fa: 'بارگیری صوت' },
	'audio.transcript': { en: 'Transcript', fa: 'متن پیاده‌شده' },
	'audio.host.0': { en: 'First host', fa: 'میزبان نخست' },
	'audio.host.1': { en: 'Second host', fa: 'میزبان دوم' },
	'audio.play_from': { en: 'Play from {time}', fa: 'پخش از {time}' },
	'audio.source_label': { en: 'Source {letter}: {quotes}', fa: 'منبع {letter}: {quotes}' },
	'audio.source_unverified': { en: ', a quote not found', fa: '، نقل‌قولی یافت نشد' },
	'study.generate': { en: 'Generate study guide', fa: 'ساختن راهنمای مطالعه' },
	'study.questions': { en: 'Generate questions', fa: 'تولید سوالات' },
	'study.flashcards': { en: 'Generate flashcards', fa: 'تولید کارت‌های فیش' },

	// Errors / Misc
	'error.network': { en: 'Network error. Check your connection.', fa: 'خطای شبکه. اتصال را بررسی کنید.' },
	'error.unauthorized': { en: 'Unauthorized. Please sign in again.', fa: 'غیرمجاز. دوباره وارد شوید.' },
	'error.not_found': { en: 'Not found', fa: 'یافت نشد' },
	'error.server': { en: 'Server error', fa: 'خطای سرور' },
};

function translate(key: string, params?: Record<string, string | number>) {
	const entry = dict[key];
	if (!entry) return key;
	let text = entry[lang.value] ?? entry.en ?? key;
	if (params) {
		for (const [k, v] of Object.entries(params)) {
			text = text.replace(new RegExp(`\\{${k}\\}`, 'g'), String(v));
		}
	}
	return text;
}

export function t(key: string, params?: Record<string, string | number>) {
	// Accessing lang.value makes this reactive
	const _ = lang.value;
	return translate(key, params);
}

export function isRTL(): boolean {
	return lang.value === 'fa';
}