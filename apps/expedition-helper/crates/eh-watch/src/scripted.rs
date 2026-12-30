//! A reader for tests: it answers what the test told it to, counts what it
//! was asked, and looks at no pixel but to compare two copies.
//!
//! The test keeps a clone and changes the [`Script`] between looks:
//!
//! ```
//! use eh_watch::scripted::ScriptedReader;
//! use eh_watch::{ClientSize, Image, ListRead, ListReader};
//!
//! let script = ScriptedReader::new();
//! let mut reader: Box<dyn ListReader> = Box::new(script.clone());
//! let size = ClientSize { width: 640, height: 360 };
//! let copy = Image { width: 1, height: 1, bgra: vec![0; 4] };
//!
//! assert!(!reader.panel_open(size, &copy));
//! script.set(|s| s.open = true);
//! assert!(reader.panel_open(size, &copy));
//! assert_eq!(reader.read_list(size, &copy, &mut |_| Ok(vec![])), Ok(ListRead::NoList));
//! assert_eq!(script.asked().panel_open, 2);
//! ```

use std::sync::{Arc, Mutex, MutexGuard};

use crate::{Areas, BackendError, ClientSize, Image, ListRead, ListReader, Ocr, PixelRect};

/// The areas a script starts with: what [`ScriptedReader::new`] answers for
/// every size. Sample numbers, not the game's.
pub const SAMPLE_AREAS: Areas = Areas {
    small: PixelRect::new(20, 20, 60, 40),
    list: PixelRect::new(10, 50, 210, 350),
};

/// What a [`ScriptedReader`] answers.
#[derive(Debug, Clone)]
pub struct Script {
    /// To which area to copy; `None`: a size the reader cannot place.
    pub areas: Option<Areas>,
    /// To whether the panel is open.
    pub open: bool,
    /// To what the list holds, unless the OCR it is given fails. It runs that
    /// OCR once a read, as a real reader has to, so a test's failing OCR
    /// fails the read; the lines it gives are dropped, the script's rows
    /// already have their text.
    pub list: ListRead,
    /// To whether two copies show the same list; `None`: they do when every
    /// pixel is the same.
    pub same: Option<bool>,
    /// To whether two copies show the same rows, whatever their marks; `None`:
    /// the answer that `same` gives.
    pub same_rows: Option<bool>,
}

/// How often each question was asked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Asked {
    pub panel_open: usize,
    pub read_list: usize,
    pub same_list: usize,
    pub same_rows: usize,
}

/// See the module. Clones share one script and one count.
#[derive(Debug, Clone)]
pub struct ScriptedReader {
    shared: Arc<Mutex<(Script, Asked)>>,
}

impl Default for ScriptedReader {
    fn default() -> Self {
        ScriptedReader::new()
    }
}

impl ScriptedReader {
    /// [`SAMPLE_AREAS`], a closed panel, no list, copies compared by pixel.
    pub fn new() -> ScriptedReader {
        let script = Script {
            areas: Some(SAMPLE_AREAS),
            open: false,
            list: ListRead::NoList,
            same: None,
            same_rows: None,
        };
        ScriptedReader {
            shared: Arc::new(Mutex::new((script, Asked::default()))),
        }
    }

    fn lock(&self) -> MutexGuard<'_, (Script, Asked)> {
        self.shared.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Changes what the next questions are answered.
    pub fn set(&self, change: impl FnOnce(&mut Script)) {
        change(&mut self.lock().0);
    }

    /// What was asked so far.
    pub fn asked(&self) -> Asked {
        self.lock().1
    }
}

impl ListReader for ScriptedReader {
    fn areas(&self, _client: ClientSize) -> Option<Areas> {
        self.lock().0.areas
    }

    fn panel_open(&mut self, _client: ClientSize, _small: &Image) -> bool {
        let mut s = self.lock();
        s.1.panel_open += 1;
        s.0.open
    }

    fn read_list(
        &mut self,
        _client: ClientSize,
        list: &Image,
        ocr: &mut Ocr<'_>,
    ) -> Result<ListRead, BackendError> {
        self.lock().1.read_list += 1;
        // Not under the lock: the OCR is the test's own code.
        ocr(list)?;
        Ok(self.lock().0.list.clone())
    }

    fn same_list(&mut self, _client: ClientSize, before: &Image, now: &Image) -> bool {
        let mut s = self.lock();
        s.1.same_list += 1;
        s.0.same.unwrap_or(before == now)
    }

    fn same_rows(&mut self, _client: ClientSize, before: &Image, now: &Image) -> bool {
        let mut s = self.lock();
        s.1.same_rows += 1;
        let same = s.0.same_rows.or(s.0.same);
        same.unwrap_or(before == now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{List, Looks, Row, Unseen};

    const SIZE: ClientSize = ClientSize {
        width: 640,
        height: 360,
    };

    fn copy(shade: u8) -> Image {
        Image {
            width: 1,
            height: 1,
            bgra: vec![shade; 4],
        }
    }

    fn list(rows: Vec<Row>) -> ListRead {
        ListRead::List(List {
            panel: PixelRect::new(0, 0, 220, 360),
            list: PixelRect::new(10, 50, 210, 350),
            rows,
            looks: Looks::default(),
            odd: vec![],
            above: Unseen::No,
            below: Unseen::Yes,
        })
    }

    #[test]
    fn every_question_has_its_scripted_answer() {
        let script = ScriptedReader::new();
        let mut reader: Box<dyn ListReader> = Box::new(script.clone());
        let ok = &mut |_: &Image| Ok(Vec::new());

        // Which area, or none for a size it cannot place.
        assert_eq!(reader.areas(SIZE), Some(SAMPLE_AREAS));
        script.set(|s| s.areas = None);
        assert_eq!(reader.areas(SIZE), None);

        // Is it open.
        assert!(!reader.panel_open(SIZE, &copy(0)));
        script.set(|s| s.open = true);
        assert!(reader.panel_open(SIZE, &copy(0)));

        // What it holds: no list is not a list without rows.
        assert_eq!(reader.read_list(SIZE, &copy(0), ok), Ok(ListRead::NoList));
        script.set(|s| s.list = list(vec![]));
        assert_eq!(reader.read_list(SIZE, &copy(0), ok), Ok(list(vec![])));
        assert_ne!(list(vec![]), ListRead::NoList);
        let row = Row {
            rect: PixelRect::new(10, 50, 200, 90),
            whole: true,
            text: Some("1x Swift Alloy".to_string()),
            tiles: vec![],
        };
        script.set(|s| s.list = list(vec![row.clone()]));
        match reader.read_list(SIZE, &copy(0), ok) {
            Ok(ListRead::List(l)) => {
                assert_eq!(l.panel, PixelRect::new(0, 0, 220, 360));
                assert_eq!(l.rows, vec![row]);
                assert_eq!((l.above, l.below), (Unseen::No, Unseen::Yes));
            }
            other => panic!("{other:?}"),
        }

        // The same picture: by pixel, or as the script says.
        assert!(reader.same_list(SIZE, &copy(1), &copy(1)));
        assert!(!reader.same_list(SIZE, &copy(1), &copy(2)));
        script.set(|s| s.same = Some(true));
        assert!(reader.same_list(SIZE, &copy(1), &copy(2)));

        // The same rows: the same answer, or one of its own.
        assert!(reader.same_rows(SIZE, &copy(1), &copy(2)));
        script.set(|s| s.same = None);
        assert!(reader.same_rows(SIZE, &copy(1), &copy(1)));
        assert!(!reader.same_rows(SIZE, &copy(1), &copy(2)));
        script.set(|s| s.same_rows = Some(true));
        assert!(reader.same_rows(SIZE, &copy(1), &copy(2)));

        assert_eq!(
            script.asked(),
            Asked {
                panel_open: 2,
                read_list: 3,
                same_list: 3,
                same_rows: 4
            }
        );
    }

    #[test]
    fn a_failing_ocr_fails_the_read() {
        let script = ScriptedReader::new();
        script.set(|s| s.list = list(vec![]));
        let mut reader = script.clone();
        let error = BackendError::new("RecognizeAsync failed: a test");
        let read = reader.read_list(SIZE, &copy(0), &mut |_| Err(error.clone()));
        assert_eq!(read, Err(error));
        assert_eq!(script.asked().read_list, 1);
    }
}
