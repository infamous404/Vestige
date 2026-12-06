//! DNS answers (RFC 1035), read without trusting a byte: which address belongs to which name.
//! A malformed message gives nothing at all. Names must be plain host names (letters, digits,
//! `-`, `_`), at most 253 characters; compression pointers must point backwards, at most 16 of
//! them per name, so a loop cannot happen.
#![forbid(unsafe_code)]

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

const MAX_NAME: usize = 253;
const MAX_POINTERS: usize = 16;
/// Answer records read from one message.
const MAX_ANSWERS: u16 = 64;
const TYPE_A: u16 = 1;
const TYPE_AAAA: u16 = 28;
const CLASS_IN: u16 = 1;

/// One address a DNS answer gave a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// The name asked for (lower case), not the last alias in the chain.
    pub name: String,
    pub address: IpAddr,
}

fn be16(b: &[u8], at: usize) -> Option<u16> {
    let bytes = b.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes(bytes.try_into().ok()?))
}

/// The addresses in a DNS response. Empty for a question, an error answer or anything
/// malformed.
#[must_use]
pub fn answers(message: &[u8]) -> Vec<Answer> {
    read(message).unwrap_or_default()
}

fn read(m: &[u8]) -> Option<Vec<Answer>> {
    let flags = be16(m, 2)?;
    let is_response = flags & 0x8000 != 0;
    let opcode = (flags >> 11) & 0x0f;
    let rcode = flags & 0x0f;
    if !is_response || opcode != 0 || rcode != 0 {
        return None;
    }
    let questions = be16(m, 4)?;
    let count = be16(m, 6)?;
    let mut at = 12;
    let mut asked = None;
    for _ in 0..questions {
        let (name, next) = name(m, at)?;
        // Type and class follow the name.
        m.get(next..next.checked_add(4)?)?;
        at = next + 4;
        if questions == 1 {
            asked = Some(name);
        }
    }
    let mut out = Vec::new();
    for _ in 0..count.min(MAX_ANSWERS) {
        let (owner, next) = name(m, at)?;
        let kind = be16(m, next)?;
        let class = be16(m, next + 2)?;
        let length = usize::from(be16(m, next + 8)?);
        let data = m.get(next + 10..(next + 10).checked_add(length)?)?;
        at = next + 10 + length;
        if class != CLASS_IN {
            continue;
        }
        let address = match (kind, data.len()) {
            (TYPE_A, 4) => IpAddr::V4(Ipv4Addr::from(<[u8; 4]>::try_from(data).ok()?)),
            (TYPE_AAAA, 16) => IpAddr::V6(Ipv6Addr::from(<[u8; 16]>::try_from(data).ok()?)),
            (TYPE_A | TYPE_AAAA, _) => return None,
            _ => continue,
        };
        let name = asked.clone().unwrap_or(owner);
        if !name.is_empty() {
            out.push(Answer { name, address });
        }
    }
    Some(out)
}

/// The name at `start` and where the record goes on after it.
fn name(m: &[u8], start: usize) -> Option<(String, usize)> {
    let mut at = start;
    let mut after = None;
    let mut pointers = 0;
    let mut out = String::new();
    loop {
        let length = *m.get(at)?;
        match length & 0xc0 {
            0x00 if length == 0 => return Some((out, after.unwrap_or(at + 1))),
            0x00 => {
                let label = m.get(at + 1..at + 1 + usize::from(length))?;
                if !label
                    .iter()
                    .all(|&c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
                {
                    return None;
                }
                if !out.is_empty() {
                    out.push('.');
                }
                out.extend(label.iter().map(|&c| char::from(c.to_ascii_lowercase())));
                if out.len() > MAX_NAME {
                    return None;
                }
                at += 1 + usize::from(length);
            }
            0xc0 => {
                let target = usize::from(u16::from_be_bytes([length & 0x3f, *m.get(at + 1)?]));
                pointers += 1;
                // Backwards only: each jump lands earlier, so the walk always ends.
                if pointers > MAX_POINTERS || target >= at {
                    return None;
                }
                after.get_or_insert(at + 2);
                at = target;
            }
            // 0x40 and 0x80 are reserved label types.
            _ => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::tests::Rng;
    use crate::recorded;

    fn message(name: &str, addresses: &[IpAddr]) -> Vec<u8> {
        recorded::dns_message(name, addresses)
    }

    #[test]
    fn reads_a_and_aaaa_answers_under_the_name_asked() {
        let v6: IpAddr = "2001:db8::10".parse().unwrap();
        let m = message("Video.Example.ORG", &[[203, 0, 113, 7].into(), v6]);
        assert_eq!(
            answers(&m),
            vec![
                Answer {
                    name: "video.example.org".into(),
                    address: [203, 0, 113, 7].into()
                },
                Answer {
                    name: "video.example.org".into(),
                    address: v6
                },
            ]
        );
    }

    #[test]
    fn questions_errors_and_odd_names_give_nothing() {
        let good = message("a.example.com", &[[192, 0, 2, 1].into()]);
        let mut question = good.clone();
        question[2] &= 0x7f;
        assert!(answers(&question).is_empty());
        let mut error = good.clone();
        error[3] |= 0x03;
        assert!(answers(&error).is_empty());
        // A label with a space or a control character is refused.
        let mut odd = good.clone();
        odd[13] = b' ';
        assert!(answers(&odd).is_empty());
        // An A record with 5 bytes of data is malformed.
        let mut long = good.clone();
        let rdlen_at = long.len() - 6;
        long[rdlen_at..rdlen_at + 2].copy_from_slice(&5_u16.to_be_bytes());
        long.push(0);
        assert!(answers(&long).is_empty());
    }

    #[test]
    fn pointer_loops_and_forward_pointers_are_refused() {
        let mut m = message("a.example.com", &[[192, 0, 2, 1].into()]);
        // The answer's owner is a pointer at 0x0c (the question name). Point it at itself.
        let owner = 12 + "a.example.com".len() + 2 + 4;
        assert_eq!(m[owner], 0xc0);
        let here = u8::try_from(owner).unwrap();
        m[owner + 1] = here;
        assert!(answers(&m).is_empty());
        // Forward.
        m[owner + 1] = here + 2;
        assert!(answers(&m).is_empty());
        // A chain of backward pointers: pointer k (at 3 + 2k) needs k + 1 jumps.
        let mut chain = vec![1, b'a', 0];
        for k in 0..20_u8 {
            chain.extend([0xc0, if k == 0 { 0 } else { 3 + 2 * (k - 1) }]);
        }
        assert_eq!(name(&chain, 3 + 2 * 15).unwrap(), ("a".to_owned(), 35));
        assert!(name(&chain, 3 + 2 * 16).is_none());
    }

    #[test]
    fn names_over_253_characters_are_refused() {
        let long = [
            "a".repeat(63),
            "b".repeat(63),
            "c".repeat(63),
            "d".repeat(63),
        ]
        .join(".");
        assert!(answers(&message(&long, &[[192, 0, 2, 1].into()])).is_empty());
        let fits = [
            "a".repeat(63),
            "b".repeat(63),
            "c".repeat(63),
            "d".repeat(61),
        ]
        .join(".");
        assert_eq!(answers(&message(&fits, &[[192, 0, 2, 1].into()])).len(), 1);
    }

    #[test]
    fn truncated_oversized_and_random_messages_never_panic() {
        let m = message(
            "updates.example.org",
            &[[198, 51, 100, 1].into(), "2001:db8::1".parse().unwrap()],
        );
        for cut in 0..m.len() {
            assert!(answers(&m[..cut]).is_empty(), "cut {cut}");
        }
        let mut huge = m.clone();
        huge[6..8].copy_from_slice(&u16::MAX.to_be_bytes());
        assert!(answers(&huge).is_empty());
        let mut rng = Rng::new(7);
        for _ in 0..100_000 {
            let len = rng.below(300);
            let mut b = rng.bytes(len);
            if b.len() > 3 {
                b[2] = 0x81;
                b[3] = 0x80;
            }
            let _ = answers(&b);
            let mut changed = m.clone();
            let at = rng.below(changed.len());
            changed[at] = rng.next().to_le_bytes()[0];
            let _ = answers(&changed);
        }
    }
}
