//! Aturan alamat web yang boleh disimpan. Penyaring ini tidak menjamin semua rahasia terdeteksi.
use url::{form_urlencoded, Url};

const MAX_URL: usize = 8192;
const SECRETS: &[&str] = &[
    "code", "sig", "pwd", "passwd", "passcode", "apikey", "session", "sessionid", "sid", "otp", "ticket", "jwt", "auth",
    "authorization", "credential", "samlresponse", "samlrequest", "oauthverifier", "magic", "authkey", "accesskey",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebAddress {
    pub url: String,
    /// Ada bagian berisi akses pribadi yang dibuang dari alamat aslinya.
    pub cleaned: bool,
}

fn is_secret(key: &str) -> bool {
    let key: String = key.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect();
    let ends = ["token", "signature", "secret", "password", "credential"];
    SECRETS.contains(&key.as_str()) || ends.iter().any(|end| key.ends_with(end))
}

/// Memeriksa juga alamat lain yang dititipkan sebagai nilai, misalnya `next=https://…?token=…`.
fn has_secret(text: &str) -> bool {
    let pairs = text.split(['?', '&', '#', ';']).filter_map(|part| part.split_once('='));
    pairs.into_iter().any(|(key, value)| !value.is_empty() && is_secret(key))
}

fn pair_has_secret(pair: &str) -> bool {
    form_urlencoded::parse(pair.as_bytes()).any(|(key, value)| has_secret(&format!("{key}={value}")))
}

/// None untuk alamat yang tidak boleh disimpan sama sekali: selain HTTP(S), atau berisi nama dan kata sandi.
pub fn check_url(raw: &str) -> Option<WebAddress> {
    let mut url = Url::parse(raw).ok().filter(|_| raw.len() <= MAX_URL)?;
    let plain = matches!(url.scheme(), "http" | "https") && url.username().is_empty() && url.password().is_none();
    if !plain || url.host_str().is_none() {
        return None;
    }
    let query = url.query().unwrap_or_default().to_owned();
    let safe: Vec<_> = query.split('&').filter(|pair| !pair_has_secret(pair)).collect();
    let bad_query = safe.len() < query.split('&').count();
    let bad_fragment = url.fragment().is_some_and(|f| has_secret(f) || pair_has_secret(f));
    if !bad_query && !bad_fragment {
        return Some(WebAddress { url: raw.into(), cleaned: false });
    }
    if bad_query {
        url.set_query(Some(safe.join("&").as_str()).filter(|q| !q.is_empty()));
    }
    if bad_fragment {
        url.set_fragment(None);
    }
    Some(WebAddress { url: url.into(), cleaned: true })
}

/// Situs dan halamannya tanpa parameter, supaya nilai pribadi tidak tampil di layar.
pub fn page(url: &str) -> String {
    let Ok(url) = Url::parse(url) else { return String::new() };
    format!("{}{}", url.host_str().unwrap_or_default(), url.path().trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(raw: &str) -> Option<(String, bool)> {
        check_url(raw).map(|a| (a.url, a.cleaned))
    }

    #[test]
    fn keeps_ordinary_addresses_exactly() {
        for raw in [
            "https://contoh.id/Artikel?id=42&urut=a%20b#Bagian-2",
            "http://localhost:3000",
            "https://contoh.id/?q=token+adalah&codec=av1&kosong=&token=",
            "https://contoh.id/#/daftar?halaman=2",
        ] {
            assert_eq!(clean(raw), Some((raw.into(), false)), "{raw}");
        }
    }

    #[test]
    fn removes_only_the_private_part() {
        for (raw, expected) in [
            ("https://a.id/x?id=1&access_token=RAHASIA&b=%C3%A9", "https://a.id/x?id=1&b=%C3%A9"),
            ("https://a.id/masuk?code=RAHASIA", "https://a.id/masuk"),
            ("https://a.id/f?X-Amz-Signature=RAHASIA&v=2", "https://a.id/f?v=2"),
            ("https://a.id/x?%74oken=RAHASIA", "https://a.id/x"),
            ("https://a.id/x?next=https%3A%2F%2Fb.id%2F%3Ftoken%3DRAHASIA", "https://a.id/x"),
            ("https://a.id/x#id_token=RAHASIA", "https://a.id/x"),
            ("https://a.id/x#/reset?token=RAHASIA", "https://a.id/x"),
        ] {
            assert_eq!(clean(raw), Some((expected.into(), true)), "{raw}");
        }
    }

    #[test]
    fn refuses_what_must_never_be_saved() {
        for raw in [
            "https://nama:sandi@a.id/", "https://nama@a.id/", "chrome://settings", "file:///C:/a.txt", "javascript:alert(1)",
            "about:blank", "data:text/html,x", "chrome-extension://abc/x.html", "", "a.id",
        ] {
            assert_eq!(clean(raw), None, "{raw}");
        }
        assert_eq!(clean(&format!("https://a.id/{}", "x".repeat(MAX_URL))), None);
    }

    #[test]
    fn page_shows_no_parameters() {
        assert_eq!(page("https://a.id/b/c/?kunci=RAHASIA#x"), "a.id/b/c");
    }
}
