//! The text of each line that a frame paints, in paint order. Only a build with debug selectors
//! records it. In other builds each type here is empty and each method does nothing.

#[cfg(any(feature = "inspector", debug_assertions))]
pub(crate) use recorded::*;
#[cfg(not(any(feature = "inspector", debug_assertions)))]
pub(crate) use skipped::*;

#[cfg(any(feature = "inspector", debug_assertions))]
mod recorded {
    use crate::SharedString;
    use std::ops::Range;

    #[derive(Default)]
    pub(crate) struct PaintedTexts(Vec<SharedString>);

    /// A place in the painted texts.
    pub(crate) type TextMark = usize;

    /// The painted texts between two places.
    pub(crate) type TextRange = Range<usize>;

    impl PaintedTexts {
        /// Records a line of text. An empty line shows nothing, so it is left out.
        pub(crate) fn push(&mut self, text: &SharedString) {
            if !text.is_empty() {
                self.0.push(text.clone());
            }
        }

        pub(crate) fn clear(&mut self) {
            self.0.clear();
        }

        pub(crate) fn mark(&self) -> TextMark {
            self.0.len()
        }

        /// An empty range at the end, for the text that paints next.
        pub(crate) fn start(&self) -> TextRange {
            self.0.len()..self.0.len()
        }

        /// Takes into `range` the texts painted since it started.
        pub(crate) fn end(&self, range: &mut TextRange) {
            range.end = self.0.len();
        }

        /// Copies the texts of `rendered` between the `marks`. Gives the function that moves a
        /// range inside the marks to the copy.
        pub(crate) fn reuse(
            &mut self,
            rendered: &Self,
            marks: Range<TextMark>,
        ) -> impl Fn(&TextRange) -> TextRange + use<> {
            let shift = self.0.len();
            let from = marks.start;
            self.0.extend_from_slice(&rendered.0[marks]);
            move |range| range.start - from + shift..range.end - from + shift
        }

        /// The texts in `range`, joined with line breaks.
        pub(crate) fn join(&self, range: &TextRange) -> Option<String> {
            Some(self.0[range.clone()].join("\n"))
        }
    }
}

#[cfg(not(any(feature = "inspector", debug_assertions)))]
mod skipped {
    use crate::SharedString;
    use std::ops::Range;

    #[derive(Default)]
    pub(crate) struct PaintedTexts;

    pub(crate) type TextMark = ();

    pub(crate) type TextRange = ();

    impl PaintedTexts {
        pub(crate) fn push(&mut self, _text: &SharedString) {}

        pub(crate) fn clear(&mut self) {}

        pub(crate) fn mark(&self) -> TextMark {}

        pub(crate) fn start(&self) -> TextRange {}

        pub(crate) fn end(&self, _range: &mut TextRange) {}

        pub(crate) fn reuse(
            &mut self,
            _rendered: &Self,
            _marks: Range<TextMark>,
        ) -> impl Fn(&TextRange) -> TextRange + use<> {
            |_| ()
        }

        pub(crate) fn join(&self, _range: &TextRange) -> Option<String> {
            None
        }
    }
}
