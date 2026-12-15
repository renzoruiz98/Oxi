use std::io::{self, IsTerminal, Read};

use anyhow::{Context, bail};

/// Resolves the prompt for `oxi run`: the argument if given, stdin otherwise.
pub fn resolve(arg: Option<String>) -> anyhow::Result<String> {
    if let Some(prompt) = arg {
        return non_empty(prompt);
    }

    let stdin = io::stdin();
    // With no pipe attached, reading would block waiting for the user to type
    if stdin.is_terminal() {
        bail!("no prompt given: pass it as an argument or pipe it through stdin");
    }
    from_reader(stdin.lock())
}

fn from_reader(mut reader: impl Read) -> anyhow::Result<String> {
    let mut input = String::new();
    reader
        .read_to_string(&mut input)
        .context("failed to read the prompt from stdin")?;
    non_empty(input)
}

// Surrounding whitespace is dropped so `echo hello` doesn't send a trailing newline
fn non_empty(prompt: String) -> anyhow::Result<String> {
    let prompt = prompt.trim();
    if prompt.is_empty() {
        bail!("the prompt is empty");
    }
    Ok(prompt.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argument_takes_precedence_and_is_trimmed() {
        assert_eq!(resolve(Some("  hi \n".into())).unwrap(), "hi");
    }

    #[test]
    fn blank_argument_is_rejected() {
        assert!(resolve(Some("   ".into())).is_err());
    }

    #[test]
    fn reads_from_a_reader() {
        assert_eq!(from_reader("hello\n".as_bytes()).unwrap(), "hello");
    }

    #[test]
    fn empty_input_is_rejected() {
        assert!(from_reader("".as_bytes()).is_err());
    }
}
