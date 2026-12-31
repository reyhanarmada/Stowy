//! Shortcut global. Yang baru didaftarkan dulu, baru yang lama dilepas.
pub const DEFAULT: &str = "ctrl+alt+space";

pub trait Registrar {
    /// false bila kombinasi tidak valid atau sudah dipakai aplikasi lain.
    fn register(&self, value: &str) -> bool;
    fn unregister(&self, value: &str);
}

pub struct Shortcut {
    value: Option<String>,
    registered: bool,
}

impl Shortcut {
    /// `stored` kosong berarti pengguna sengaja mengosongkannya.
    pub fn start(registrar: &impl Registrar, stored: Option<String>) -> Self {
        let value = Some(stored.unwrap_or_else(|| DEFAULT.into())).filter(|v| !v.is_empty());
        let registered = value.as_deref().is_some_and(|v| registrar.register(v));
        Self { value, registered }
    }

    pub fn replace(&mut self, registrar: &impl Registrar, next: Option<String>) -> Result<(), &'static str> {
        if self.registered && next == self.value {
            return Ok(());
        }
        if next.as_deref().is_some_and(|v| !registrar.register(v)) {
            return Err("E01");
        }
        if let (true, Some(old)) = (self.registered, &self.value) {
            registrar.unregister(old);
        }
        self.registered = next.is_some();
        self.value = next;
        Ok(())
    }

    pub fn value(&self) -> Option<&str> {
        self.value.as_deref()
    }

    pub fn registered(&self) -> bool {
        self.registered
    }

    pub fn stored(&self) -> String {
        self.value.clone().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Fake {
        taken: Vec<&'static str>,
        active: RefCell<Vec<String>>,
    }

    impl Registrar for Fake {
        fn register(&self, value: &str) -> bool {
            let free = !self.taken.contains(&value);
            if free {
                self.active.borrow_mut().push(value.into());
            }
            free
        }
        fn unregister(&self, value: &str) {
            self.active.borrow_mut().retain(|v| v != value);
        }
    }

    #[test]
    fn taken_shortcut_keeps_the_old_one() {
        let fake = Fake { taken: vec!["ctrl+alt+s"], ..Default::default() };
        let mut shortcut = Shortcut::start(&fake, None);
        assert_eq!(shortcut.replace(&fake, Some("ctrl+alt+s".into())), Err("E01"));
        assert_eq!((shortcut.value(), shortcut.registered()), (Some(DEFAULT), true));
        assert_eq!(*fake.active.borrow(), [DEFAULT]);
    }

    #[test]
    fn replacing_releases_the_old_one() {
        let fake = Fake::default();
        let mut shortcut = Shortcut::start(&fake, None);
        shortcut.replace(&fake, Some("ctrl+alt+s".into())).unwrap();
        assert_eq!(*fake.active.borrow(), ["ctrl+alt+s"]);
    }

    #[test]
    fn same_shortcut_stays_registered() {
        let fake = Fake::default();
        let mut shortcut = Shortcut::start(&fake, None);
        shortcut.replace(&fake, Some(DEFAULT.into())).unwrap();
        assert_eq!(*fake.active.borrow(), [DEFAULT]);
    }

    #[test]
    fn taken_default_does_not_stop_the_app() {
        let fake = Fake { taken: vec![DEFAULT], ..Default::default() };
        let shortcut = Shortcut::start(&fake, None);
        assert_eq!((shortcut.value(), shortcut.registered()), (Some(DEFAULT), false));
    }

    #[test]
    fn cleared_shortcut_stays_cleared() {
        let fake = Fake::default();
        let mut shortcut = Shortcut::start(&fake, None);
        shortcut.replace(&fake, None).unwrap();
        assert!(fake.active.borrow().is_empty());
        let reloaded = Shortcut::start(&fake, Some(shortcut.stored()));
        assert_eq!((reloaded.value(), reloaded.registered()), (None, false));
    }
}
