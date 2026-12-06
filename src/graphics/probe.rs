use std::{
    collections::VecDeque,
    io::{self, Write},
    time::{Duration, Instant},
};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use rustix::event::{PollFd, PollFlags, poll};

use super::CellPixels;

#[derive(Default)]
pub(super) struct Reply {
    pub(super) supported: bool,
    pub(super) text_scaling: bool,
    pub(super) pixels: Option<CellPixels>,
    pub(super) keys: VecDeque<KeyEvent>,
    device_attributes: bool,
}

pub(super) fn query(id: u32) -> Reply {
    let mut output = io::stdout().lock();
    if write!(
        output,
        "\x1b[1;1H\x1b[6n\x1b]66;w=2; \x1b\\\x1b[6n\x1b]66;s=2; \x1b\\\x1b[6n\x1b_Gi={id},s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[16t\x1b[c"
    )
    .and_then(|()| output.flush())
    .is_err()
    {
        return Reply::default();
    }
    drop(output);

    let input = io::stdin();
    let deadline = Instant::now() + Duration::from_millis(120);
    let mut received = Vec::new();
    let mut chunk = [0; 128];
    while received.len() < 1024 {
        let Some(left) = deadline.checked_duration_since(Instant::now()) else {
            break;
        };
        let mut descriptors = [PollFd::new(&input, PollFlags::IN)];
        let timeout = left.as_millis().max(1) as i32;
        match poll(&mut descriptors, timeout) {
            Ok(0) => break,
            Err(rustix::io::Errno::INTR) => continue,
            Err(_) => break,
            Ok(_) => {}
        }
        match rustix::io::read(&input, &mut chunk) {
            Ok(0) => break,
            Ok(count) => received.extend_from_slice(&chunk[..count]),
            Err(rustix::io::Errno::INTR) => continue,
            Err(_) => break,
        }
        let result = parse(&received, id);
        if result.device_attributes {
            return result;
        }
    }
    parse(&received, id)
}

fn parse(bytes: &[u8], id: u32) -> Reply {
    let mut reply = Reply::default();
    let mut cursor_reports = Vec::with_capacity(3);
    let mut rest = bytes;
    let request_id = format!("i={id}");
    while let Some((&head, tail)) = rest.split_first() {
        if let Some(apc) = rest.strip_prefix(b"\x1b_G") {
            let Some(end) = apc.windows(2).position(|pair| pair == b"\x1b\\") else {
                break;
            };
            if let Ok(part) = std::str::from_utf8(&apc[..end]) {
                if let Some((keys, "OK")) = part.split_once(';') {
                    reply.supported |= keys.split(',').any(|key| key == request_id);
                }
            }
            rest = &apc[end + 2..];
        } else if let Some(csi) = rest.strip_prefix(b"\x1b[") {
            let Some(end) = csi.iter().position(|value| (0x40..=0x7e).contains(value)) else {
                break;
            };
            let sequence = &csi[..=end];
            if sequence.starts_with(b"?") && sequence.ends_with(b"c") {
                reply.device_attributes = true;
            } else if let Some(column) = sequence
                .strip_prefix(b"1;")
                .and_then(|s| s.strip_suffix(b"R"))
            {
                cursor_reports.push(column);
            } else if let Some(size) = sequence
                .strip_prefix(b"6;")
                .and_then(|s| s.strip_suffix(b"t"))
            {
                reply.pixels = parse_pixels(size);
            } else if let Some(key) = terminal_key(sequence) {
                reply.keys.push_back(key);
            }
            rest = &csi[end + 1..];
        } else if let Some(ss3) = rest.strip_prefix(b"\x1bO") {
            if let Some((&key, suffix)) = ss3.split_first() {
                if let Some(key) = terminal_key(&[key]) {
                    reply.keys.push_back(key);
                }
                rest = suffix;
            } else {
                break;
            }
        } else if head == 27 && !tail.is_empty() {
            // A complete Alt chord or another escape sequence is unrelated to the query.
            // Do not send its trailing byte through as a bare shortcut.
            rest = &tail[1..];
        } else {
            if let Some(event) = plain_key(head) {
                reply.keys.push_back(event);
            }
            rest = tail;
        }
    }
    reply.text_scaling = cursor_reports == [b"1", b"3", b"5"];
    reply
}

fn parse_pixels(bytes: &[u8]) -> Option<CellPixels> {
    let (rows, columns) = std::str::from_utf8(bytes).ok()?.split_once(';')?;
    let (height, width) = (rows.parse().ok()?, columns.parse().ok()?);
    (width > 0 && height > 0).then_some(CellPixels { width, height })
}

fn terminal_key(sequence: &[u8]) -> Option<KeyEvent> {
    let key = match sequence {
        b"A" => KeyCode::Up,
        b"B" => KeyCode::Down,
        b"C" => KeyCode::Right,
        b"D" => KeyCode::Left,
        b"Z" => return Some(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT)),
        _ => return None,
    };
    Some(KeyEvent::from(key))
}

fn plain_key(byte: u8) -> Option<KeyEvent> {
    let key = match byte {
        3 => return Some(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        9 => KeyCode::Tab,
        10 | 13 => KeyCode::Enter,
        27 => KeyCode::Esc,
        32..=126 => KeyCode::Char(char::from(byte)),
        _ => return None,
    };
    Some(KeyEvent::from(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reply_parsing_filters_protocol_bytes_and_retains_keys_in_order() {
        let parsed = parse(b"2\x1b_Gi=7;OK\x1b\\\x1b[6;18;8t\x1b[D\x1b[?61;22cq", 7);
        assert!(parsed.supported && parsed.device_attributes);
        assert_eq!(
            parsed.pixels,
            Some(CellPixels {
                width: 8,
                height: 18
            })
        );
        assert_eq!(
            parsed
                .keys
                .into_iter()
                .map(|event| event.code)
                .collect::<Vec<_>>(),
            [KeyCode::Char('2'), KeyCode::Left, KeyCode::Char('q')]
        );
    }

    #[test]
    fn mismatched_or_negative_replies_cannot_enable_graphics() {
        assert!(!parse(b"\x1b_Gi=7;EINVAL\x1b\\\x1b[?61c", 7).supported);
        assert!(!parse(b"\x1b_Gi=8;OK\x1b\\\x1b[?61c", 7).supported);
    }

    #[test]
    fn headline_requires_confirmed_two_cell_scaling() {
        assert!(parse(b"\x1b[1;1R\x1b[1;3R\x1b[1;5R\x1b[?61c", 7).text_scaling);
        assert!(!parse(b"\x1b[1;1R\x1b[1;3R\x1b[1;3R\x1b[?61c", 7).text_scaling);
        assert!(!parse(b"\x1b[1;1R\x1b[1;3R\x1b[?61c", 7).text_scaling);
    }
}
