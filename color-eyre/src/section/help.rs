//! Provides an extension trait for attaching `Section` to error reports.
use crate::{
    Section,
    config::Theme,
    eyre::{Report, Result},
};
use indenter::indented;
use owo_colors::OwoColorize;
use std::fmt::Write;
use std::fmt::{self, Display};

impl Section for Report {
    type Return = Report;

    fn note<D>(mut self, note: D) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        if let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() {
            handler
                .sections
                .push(HelpInfo::Note(Box::new(note), handler.theme));
        }

        self
    }

    #[inline]
    fn note_if<D>(self, note: Option<D>) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        match note {
            Some(note) => self.note(note),
            None => self,
        }
    }

    fn with_note<D, F>(mut self, note: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> D,
    {
        if let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() {
            handler
                .sections
                .push(HelpInfo::Note(Box::new(note()), handler.theme));
        }

        self
    }

    fn with_note_if<D, F>(mut self, note: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> Option<D>,
    {
        let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() else {
            return self;
        };

        let Some(note) = note() else {
            return self;
        };

        handler
            .sections
            .push(HelpInfo::Note(Box::new(note), handler.theme));

        self
    }

    fn warning<D>(mut self, warning: D) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        if let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() {
            handler
                .sections
                .push(HelpInfo::Warning(Box::new(warning), handler.theme));
        }

        self
    }

    #[inline]
    fn warning_if<D>(self, warning: Option<D>) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        match warning {
            Some(warning) => self.warning(warning),
            None => self,
        }
    }

    fn with_warning<D, F>(mut self, warning: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> D,
    {
        if let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() {
            handler
                .sections
                .push(HelpInfo::Warning(Box::new(warning()), handler.theme));
        }

        self
    }

    fn with_warning_if<D, F>(mut self, warning: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> Option<D>,
    {
        let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() else {
            return self;
        };

        let Some(warning) = warning() else {
            return self;
        };

        handler
            .sections
            .push(HelpInfo::Warning(Box::new(warning), handler.theme));

        self
    }

    fn suggestion<D>(mut self, suggestion: D) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        if let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() {
            handler
                .sections
                .push(HelpInfo::Suggestion(Box::new(suggestion), handler.theme));
        }

        self
    }

    #[inline]
    fn suggestion_if<D>(self, suggestion: Option<D>) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        match suggestion {
            Some(suggestion) => self.suggestion(suggestion),
            None => self,
        }
    }

    fn with_suggestion<D, F>(mut self, suggestion: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> D,
    {
        if let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() {
            handler
                .sections
                .push(HelpInfo::Suggestion(Box::new(suggestion()), handler.theme));
        }

        self
    }

    fn with_suggestion_if<D, F>(mut self, suggestion: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> Option<D>,
    {
        let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() else {
            return self;
        };

        let Some(suggestion) = suggestion() else {
            return self;
        };

        handler
            .sections
            .push(HelpInfo::Suggestion(Box::new(suggestion), handler.theme));

        self
    }

    fn with_section<D, F>(mut self, section: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> D,
    {
        if let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() {
            let section = Box::new(section());
            handler.sections.push(HelpInfo::Custom(section));
        }

        self
    }

    fn with_section_if<D, F>(mut self, section: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> Option<D>,
    {
        let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() else {
            return self;
        };

        let Some(section) = section() else {
            return self;
        };

        handler.sections.push(HelpInfo::Custom(Box::new(section)));

        self
    }

    fn section<D>(mut self, section: D) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        if let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() {
            let section = Box::new(section);
            handler.sections.push(HelpInfo::Custom(section));
        }

        self
    }

    #[inline]
    fn section_if<D>(self, section: Option<D>) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        match section {
            Some(section) => self.section(section),
            None => self,
        }
    }

    fn error<E2>(mut self, error: E2) -> Self::Return
    where
        E2: std::error::Error + Send + Sync + 'static,
    {
        if let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() {
            let error = error.into();
            handler.sections.push(HelpInfo::Error(error, handler.theme));
        }

        self
    }

    #[inline]
    fn error_if<E>(self, error: Option<E>) -> Self::Return
    where
        E: std::error::Error + Send + Sync + 'static,
    {
        match error {
            Some(error) => self.error(error),
            None => self,
        }
    }

    fn with_error<E2, F>(mut self, error: F) -> Self::Return
    where
        F: FnOnce() -> E2,
        E2: std::error::Error + Send + Sync + 'static,
    {
        if let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() {
            let error = error().into();
            handler.sections.push(HelpInfo::Error(error, handler.theme));
        }

        self
    }

    fn with_error_if<E, F>(mut self, error: F) -> Self::Return
    where
        F: FnOnce() -> Option<E>,
        E: std::error::Error + Send + Sync + 'static,
    {
        let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() else {
            return self;
        };

        let Some(error) = error() else {
            return self;
        };

        handler
            .sections
            .push(HelpInfo::Error(Box::new(error), handler.theme));

        self
    }

    fn suppress_backtrace(mut self, suppress: bool) -> Self::Return {
        if let Some(handler) = self.handler_mut().downcast_mut::<crate::Handler>() {
            handler.suppress_backtrace = suppress;
        }

        self
    }
}

impl<T, E> Section for Result<T, E>
where
    E: Into<Report>,
{
    type Return = Result<T, Report>;

    fn note<D>(self, note: D) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.note(note))
    }

    #[inline]
    fn note_if<D>(self, note: Option<D>) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.note_if(note))
    }

    fn with_note<D, F>(self, note: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> D,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.note(note()))
    }

    #[inline]
    fn with_note_if<D, F>(self, note: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> Option<D>,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.with_note_if(note))
    }

    fn warning<D>(self, warning: D) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.warning(warning))
    }

    #[inline]
    fn warning_if<D>(self, warning: Option<D>) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.warning_if(warning))
    }

    fn with_warning<D, F>(self, warning: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> D,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.warning(warning()))
    }

    #[inline]
    fn with_warning_if<D, F>(self, warning: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> Option<D>,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.with_warning_if(warning))
    }

    fn suggestion<D>(self, suggestion: D) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.suggestion(suggestion))
    }

    #[inline]
    fn suggestion_if<D>(self, suggestion: Option<D>) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.suggestion_if(suggestion))
    }

    fn with_suggestion<D, F>(self, suggestion: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> D,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.suggestion(suggestion()))
    }

    #[inline]
    fn with_suggestion_if<D, F>(self, suggestion: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> Option<D>,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.with_suggestion_if(suggestion))
    }

    fn with_section<D, F>(self, section: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> D,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.section(section()))
    }

    #[inline]
    fn with_section_if<D, F>(self, section: F) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
        F: FnOnce() -> Option<D>,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.with_section_if(section))
    }

    fn section<D>(self, section: D) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.section(section))
    }

    #[inline]
    fn section_if<D>(self, section: Option<D>) -> Self::Return
    where
        D: Display + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.section_if(section))
    }

    fn error<E2>(self, error: E2) -> Self::Return
    where
        E2: std::error::Error + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.error(error))
    }

    #[inline]
    fn error_if<E2>(self, error: Option<E2>) -> Self::Return
    where
        E2: std::error::Error + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.error_if(error))
    }

    fn with_error<E2, F>(self, error: F) -> Self::Return
    where
        F: FnOnce() -> E2,
        E2: std::error::Error + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.error(error()))
    }

    #[inline]
    fn with_error_if<E2, F>(self, error: F) -> Self::Return
    where
        F: FnOnce() -> Option<E2>,
        E2: std::error::Error + Send + Sync + 'static,
    {
        self.map_err(|error| error.into())
            .map_err(|report| report.with_error_if(error))
    }

    fn suppress_backtrace(self, suppress: bool) -> Self::Return {
        self.map_err(|error| error.into())
            .map_err(|report| report.suppress_backtrace(suppress))
    }
}

pub(crate) enum HelpInfo {
    Error(Box<dyn std::error::Error + Send + Sync + 'static>, Theme),
    Custom(Box<dyn Display + Send + Sync + 'static>),
    Note(Box<dyn Display + Send + Sync + 'static>, Theme),
    Warning(Box<dyn Display + Send + Sync + 'static>, Theme),
    Suggestion(Box<dyn Display + Send + Sync + 'static>, Theme),
}

impl Display for HelpInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HelpInfo::Note(note, theme) => {
                write!(f, "{}: {}", "Note".style(theme.help_info_note), note)
            }
            HelpInfo::Warning(warning, theme) => write!(
                f,
                "{}: {}",
                "Warning".style(theme.help_info_warning),
                warning
            ),
            HelpInfo::Suggestion(suggestion, theme) => write!(
                f,
                "{}: {}",
                "Suggestion".style(theme.help_info_suggestion),
                suggestion
            ),
            HelpInfo::Custom(section) => write!(f, "{section}"),
            HelpInfo::Error(error, theme) => {
                // a lot here
                let errors = std::iter::successors(
                    Some(error.as_ref() as &(dyn std::error::Error + 'static)),
                    |e| e.source(),
                );

                write!(f, "Error:")?;
                for (n, error) in errors.enumerate() {
                    writeln!(f)?;
                    write!(indented(f).ind(n), "{}", error.style(theme.help_info_error))?;
                }

                Ok(())
            }
        }
    }
}

impl fmt::Debug for HelpInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HelpInfo::Note(note, ..) => f
                .debug_tuple("Note")
                .field(&format_args!("{note}"))
                .finish(),
            HelpInfo::Warning(warning, ..) => f
                .debug_tuple("Warning")
                .field(&format_args!("{warning}"))
                .finish(),
            HelpInfo::Suggestion(suggestion, ..) => f
                .debug_tuple("Suggestion")
                .field(&format_args!("{suggestion}"))
                .finish(),
            HelpInfo::Custom(custom, ..) => f
                .debug_tuple("CustomSection")
                .field(&format_args!("{custom}"))
                .finish(),
            HelpInfo::Error(error, ..) => f.debug_tuple("Error").field(error).finish(),
        }
    }
}
