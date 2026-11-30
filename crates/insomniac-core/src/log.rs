use std::io::{self, IsTerminal, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Error,
    Info,
    Debug,
}

pub struct Logger {
    level: Level,
    use_color: bool,
}

impl Logger {
    pub fn new(verbose: bool, use_color: bool) -> Self {
        Self {
            level: if verbose { Level::Debug } else { Level::Info },
            use_color,
        }
    }

    pub fn with_level(mut self, level: Level) -> Self {
        self.level = level;
        self
    }

    pub fn error(&self, message: &str) {
        self.log(Level::Error, message);
    }

    pub fn info(&self, message: &str) {
        self.log(Level::Info, message);
    }

    pub fn debug(&self, message: &str) {
        self.log(Level::Debug, message);
    }

    fn enabled(&self, level: Level) -> bool {
        match self.level {
            Level::Debug => true,
            Level::Info => level != Level::Debug,
            Level::Error => level == Level::Error,
        }
    }

    pub fn log_to(&self, writer: &mut dyn Write, level: Level, message: &str) -> io::Result<()> {
        if !self.enabled(level) {
            return Ok(());
        }

        let prefix = match level {
            Level::Error => "ERROR",
            Level::Info => "INFO",
            Level::Debug => "DEBUG",
        };

        if self.use_color {
            let color = match level {
                Level::Error => "\x1b[31m",
                Level::Info => "\x1b[32m",
                Level::Debug => "\x1b[36m",
            };
            writeln!(writer, "{color}{prefix}\x1b[0m {message}")?;
        } else {
            writeln!(writer, "{prefix} {message}")?;
        }
        Ok(())
    }

    fn log(&self, level: Level, message: &str) {
        let mut stderr = io::stderr();
        let _ = self.log_to(&mut stderr, level, message);
    }
}

pub fn stderr_is_tty() -> bool {
    io::stderr().is_terminal()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logger_gating_suppresses_debug_at_info_level() {
        let logger = Logger::new(false, false);
        let mut output = Vec::new();
        logger
            .log_to(&mut output, Level::Debug, "hidden 1")
            .unwrap();
        logger
            .log_to(&mut output, Level::Info, "visible ok")
            .unwrap();
        assert_eq!(String::from_utf8(output).unwrap(), "INFO visible ok\n");
    }

    #[test]
    fn logger_verbose_emits_debug() {
        let logger = Logger::new(true, false);
        let mut output = Vec::new();
        logger
            .log_to(&mut output, Level::Debug, "detail 42")
            .unwrap();
        logger
            .log_to(&mut output, Level::Info, "visible ok")
            .unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "DEBUG detail 42\nINFO visible ok\n"
        );
    }

    #[test]
    fn logger_error_only_level_suppresses_info_and_debug() {
        let logger = Logger::new(false, false).with_level(Level::Error);
        let mut output = Vec::new();
        logger
            .log_to(&mut output, Level::Debug, "hidden debug")
            .unwrap();
        logger
            .log_to(&mut output, Level::Info, "hidden info")
            .unwrap();
        logger
            .log_to(&mut output, Level::Error, "visible error")
            .unwrap();
        assert_eq!(String::from_utf8(output).unwrap(), "ERROR visible error\n");
    }
}
