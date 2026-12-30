// SPDX-License-Identifier: GPL-2.0-only
//! The Python process that reads the widgets of an application on Linux (#4429).
//!
//! It stays for all reads of a test process. The first design started Python for each read and
//! asked one question at a time: 0.4 s for 257 widgets, and each step reads them many times.

use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{Mutex, PoisonError},
};

const SCRIPT: &str = include_str!("atspi_reader.py");

static READER: Mutex<Option<Reader>> = Mutex::new(None);

/// The widgets of the process `pid` as a JSON list. An application without a window has none.
///
/// Example: `parse_a11y_tree_json(&atspi_reader::read_tree(pid)?)`.
pub(crate) fn read_tree(pid: u32) -> Result<String, String> {
    let mut slot = READER.lock().unwrap_or_else(PoisonError::into_inner);
    let mut reader = match slot.take() {
        Some(reader) => reader,
        None => Reader::start(SCRIPT)?,
    };
    // After an error the reader is not used again, and the next read starts a new one.
    let tree = reader.read(pid)?;
    *slot = Some(reader);
    Ok(tree)
}

struct Reader {
    process: Child,
    questions: ChildStdin,
    answers: BufReader<ChildStdout>,
}

impl Reader {
    /// The process ends when this side of its input closes, thus also when the test stops.
    fn start(script: &str) -> Result<Self, String> {
        let mut process = Command::new("python3")
            .args(["-c", script])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|cause| format!("start python3 for AT-SPI: {cause}"))?;
        let questions = process.stdin.take().ok_or("AT-SPI reader: no input pipe")?;
        let answers = process
            .stdout
            .take()
            .ok_or("AT-SPI reader: no output pipe")?;
        Ok(Self {
            process,
            questions,
            answers: BufReader::new(answers),
        })
    }

    fn read(&mut self, pid: u32) -> Result<String, String> {
        let refusal = |cause: std::io::Error| format!("AT-SPI probe for pid {pid}: {cause}");
        writeln!(self.questions, "{pid}").map_err(refusal)?;
        let mut line = String::new();
        self.answers.read_line(&mut line).map_err(refusal)?;
        if line.is_empty() {
            let end = self.process.wait().map_err(refusal)?;
            return Err(format!(
                "AT-SPI probe for pid {pid}: python3 ended with {end}; its error is in the log"
            ));
        }
        Ok(line)
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::{Reader, SCRIPT};

    #[test]
    fn one_process_answers_each_question() {
        let echo =
            "import os, sys\nfor line in sys.stdin: print([int(line), os.getpid()], flush=True)";
        let mut reader = Reader::start(echo).unwrap();
        let process = reader.process.id();
        for pid in [7, 8] {
            assert_eq!(reader.read(pid).unwrap(), format!("[{pid}, {process}]\n"));
        }
    }

    #[test]
    fn a_process_that_ends_gives_its_exit_status() {
        let mut reader = Reader::start("import sys\nsys.stdin.readline()\nsys.exit(3)").unwrap();
        let refusal = reader.read(41).unwrap_err();
        assert!(
            refusal.contains("pid 41") && refusal.contains('3'),
            "{refusal}"
        );
    }

    #[test]
    fn the_script_reads_each_field_of_a_node() {
        let node = crate::A11yNode {
            name: String::new(),
            role: String::new(),
            bounds: None,
            enabled: true,
            checked: false,
            focused: false,
            value: String::new(),
            modal: false,
        };
        let fields = serde_json::to_value(node).unwrap();
        for field in fields.as_object().unwrap().keys() {
            assert!(SCRIPT.contains(&format!("\"{field}\":")), "{field}");
        }
    }
}
