//! The words shared by the Ruztpi applications, kept in `lang/*.txt` apart from the code.
//! Indonesian is the default; the locale picks another language if there is a file for it.

use std::{collections::HashMap, sync::OnceLock};

/// Language files: a code such as "id" and the text of the file (`key = text` lines).
pub type Files = &'static [(&'static str, &'static str)];

const DEFAULT: &str = "id";

/// The shared words.
pub static COMMON: Catalog = Catalog::new(&[("id", include_str!("../lang/id.txt")), ("en", include_str!("../lang/en.txt"))]);

/// A shared word in the language of the system. An unknown key comes back as it is.
pub fn t(key: &'static str) -> &'static str {
    COMMON.t(key)
}

/// The language in use: "id" or "en".
pub fn lang() -> &'static str {
    static LANG: OnceLock<&str> = OnceLock::new();
    LANG.get_or_init(|| {
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()));
        lang_of(locale.as_deref())
    })
}

/// "en_US.UTF-8" is "en"; a locale without a language file, "C" included, is the default.
fn lang_of(locale: Option<&str>) -> &'static str {
    let code = locale.unwrap_or("").split(['_', '.', '@']).next().unwrap_or("");
    COMMON.files.iter().map(|f| f.0).find(|&c| c == code).unwrap_or(DEFAULT)
}

/// Replaces `{0}`, `{1}`, ... with `args`.
pub fn fill(text: &str, args: &[&str]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let arg = rest.find('}').and_then(|end| Some((end, *args.get(rest[1..end].parse::<usize>().ok()?)?)));
        match arg {
            Some((end, arg)) => {
                out.push_str(arg);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

/// A label without the `&` that marks its access key.
pub fn plain(text: &str) -> String {
    text.replacen('&', "", 1)
}

/// An application's own words on top of the shared ones.
pub struct Catalog {
    files: Files,
    words: OnceLock<HashMap<&'static str, &'static str>>,
}

fn parse(text: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('=').map(|(k, v)| (k.trim(), v.trim())))
}

impl Catalog {
    pub const fn new(files: Files) -> Self {
        Catalog { files, words: OnceLock::new() }
    }

    /// The text for `key`: in the language of the system, else in Indonesian, from this catalog
    /// before the shared one. An unknown key comes back as it is.
    pub fn t(&self, key: &'static str) -> &'static str {
        self.words.get_or_init(|| self.load(lang())).get(key).copied().unwrap_or(key)
    }

    fn load(&self, lang: &str) -> HashMap<&'static str, &'static str> {
        let mut words = HashMap::new();
        // Later entries win.
        for code in [DEFAULT, lang] {
            for files in [COMMON.files, self.files] {
                for (_, text) in files.iter().filter(|f| f.0 == code) {
                    words.extend(parse(text));
                }
            }
        }
        words
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_key() {
        let keys = |text| {
            let mut keys: Vec<_> = parse(text).map(|w| w.0).collect();
            keys.sort_unstable();
            let n = keys.len();
            keys.dedup();
            assert_eq!(keys.len(), n, "a key is listed twice");
            keys
        };
        let default = keys(COMMON.files[0].1);
        for (code, text) in COMMON.files {
            assert_eq!(keys(text), default, "{code}");
        }
    }

    #[test]
    fn picks_the_language() {
        assert_eq!(lang_of(Some("en_US.UTF-8")), "en");
        assert_eq!(lang_of(Some("id_ID")), "id");
        assert_eq!(lang_of(Some("C.UTF-8")), "id");
        assert_eq!(lang_of(None), "id");
    }

    #[test]
    fn application_words_come_first() {
        static APP: Catalog = Catalog::new(&[("id", "file.open = Bukalah\nx.hello = Halo {0}"), ("en", "x.hello = Hello {0}")]);
        let en = APP.load("en");
        assert_eq!(en["x.hello"], "Hello {0}");
        assert_eq!(en["file.open"], "Open", "a shared word in the right language beats another language");
        assert_eq!(APP.load("id")["file.open"], "Bukalah");
        assert_eq!(fill("{0} dari {1} {x}", &["2", "5"]), "2 dari 5 {x}");
        assert_eq!(plain("Ba&ntuan"), "Bantuan");
    }
}
