//! What the host is told of its conversations: how each stands, in the words of its program (`T`), and
//! what was done there. All of it in one order, on a thread of its own, so whoever hears it may ask back.

use crate::deeds::Deed;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};

pub enum News<T> {
    Stands(T),
    Did { window: String, place: String, deed: Deed },
}

type Take<T> = Mutex<Option<Box<dyn Fn(T) + Send>>>;

struct Takers<T> {
    told: Take<T>,
    did: Take<(String, String, Deed)>,
}

impl<T> Takers<T> {
    fn hear(&self, news: News<T>) {
        fn give<W>(to: &Take<W>, what: W) {
            if let Some(take) = &*to.lock().unwrap_or_else(PoisonError::into_inner) {
                take(what);
            }
        }
        match news {
            News::Stands(told) => give(&self.told, told),
            News::Did { window, place, deed } => give(&self.did, (window, place, deed)),
        }
    }
}

/// Who hears it. Without anybody there is no thread and no [`Teller::to`].
pub struct Teller<T> {
    to: Option<Sender<News<T>>>,
    takers: Arc<Takers<T>>,
}

impl<T> Default for Teller<T> {
    fn default() -> Self {
        let takers = Takers { told: Mutex::default(), did: Mutex::default() };
        Self { to: None, takers: Arc::new(takers) }
    }
}

impl<T: Send + 'static> Teller<T> {
    pub fn telling(&mut self, take: impl Fn(T) + Send + 'static) {
        *self.takers.told.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(take));
        self.begins();
    }

    /// `take` gets the window and the place too.
    pub fn doing(&mut self, take: impl Fn(&str, &str, Deed) + Send + 'static) {
        let take = move |(window, place, deed): (String, String, Deed)| take(&window, &place, deed);
        *self.takers.did.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(take));
        self.begins();
    }

    fn begins(&mut self) {
        if self.to.is_none() {
            let (to, news) = channel();
            let takers = Arc::clone(&self.takers);
            std::thread::spawn(move || news.into_iter().for_each(|one| takers.hear(one)));
            self.to = Some(to);
        }
    }

    pub fn to(&self) -> Option<Sender<News<T>>> {
        self.to.clone()
    }
}
