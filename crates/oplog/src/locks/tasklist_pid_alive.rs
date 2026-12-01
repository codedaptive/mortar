//! Reads the output of `tasklist /FI "PID eq <pid>" /FO CSV /NH` as "is the process alive?". It reads the CSV rows
//! as bytes and only the PID field, never tasklist's message, which Windows translates; any doubt answers alive.

/// False only when tasklist succeeded and no CSV row's PID field (the second) is `pid`. A failed run, an
/// unterminated quote or a PID field that is not a decimal counts as alive: a lock is never taken over on doubt.
#[cfg_attr(unix, allow(dead_code))] // only the Windows probe calls it
pub(crate) fn tasklist_pid_alive(exit_success: bool, stdout: &[u8], pid: u32) -> bool {
    if !exit_success {
        return true;
    }
    let body = stdout.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(stdout);
    body.split(|&b| b == b'\n').any(|line| line_says_alive(line, pid))
}

/// True when the line is `pid`'s row or cannot be read. Only a line opening with a quote is a row: tasklist quotes
/// every CSV field, and its unquoted INFO message may itself hold commas.
fn line_says_alive(line: &[u8], pid: u32) -> bool {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    if !line.starts_with(b"\"") {
        return false;
    }
    match csv_fields(line) {
        None => true,
        Some(fields) => fields.get(1).is_some_and(|field| pid_field_alive(field, pid)),
    }
}

/// True when the PID field names `pid`, or is not a decimal that fits u32 (the probe's output is not understood).
fn pid_field_alive(field: &[u8], pid: u32) -> bool {
    std::str::from_utf8(field)
        .ok()
        .filter(|text| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|text| text.parse::<u32>().ok())
        .is_none_or(|row_pid| row_pid == pid)
}

/// Splits one CSV row into its fields: a quoted field runs to its closing quote, `""` inside it is one quote and a
/// comma inside it is data. None when a quote is left open.
fn csv_fields(line: &[u8]) -> Option<Vec<Vec<u8>>> {
    let mut fields = Vec::new();
    let mut field = Vec::new();
    let mut in_quotes = false;
    let mut bytes = line.iter().copied().peekable();
    while let Some(b) = bytes.next() {
        match (in_quotes, b) {
            (true, b'"') if bytes.peek() == Some(&b'"') => {
                field.push(b'"');
                bytes.next();
            }
            (true, b'"') => in_quotes = false,
            (false, b'"') => in_quotes = true,
            (false, b',') => fields.push(std::mem::take(&mut field)),
            _ => field.push(b),
        }
    }
    if in_quotes {
        return None;
    }
    fields.push(field);
    Some(fields)
}
