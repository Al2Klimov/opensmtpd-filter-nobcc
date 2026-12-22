use std::io::{Result, Write};

pub(crate) fn join_write_bytes<'a>(
    writer: &mut dyn Write,
    sep: &[u8],
    mut parts: impl Iterator<Item = &'a [u8]>,
) -> Result<()> {
    match parts.next() {
        None => {}
        Some(first) => {
            writer.write_all(first)?;

            for part in parts {
                writer.write_all(sep)?;
                writer.write_all(part)?;
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_write_bytes_empty_input() {
        let mut buf = Vec::<u8>::new();
        join_write_bytes(&mut buf, b"|", std::iter::empty()).unwrap();
        assert!(buf.is_empty());
    }

    #[test]
    fn join_write_bytes_single_part() {
        let mut buf = Vec::<u8>::new();
        join_write_bytes(&mut buf, b"|", [b"hello".as_slice()].into_iter()).unwrap();
        assert_eq!(buf, b"hello");
    }

    #[test]
    fn join_write_bytes_multiple_parts() {
        let mut buf = Vec::<u8>::new();
        join_write_bytes(
            &mut buf,
            b"|",
            [b"a".as_slice(), b"b".as_slice(), b"c".as_slice()].into_iter(),
        )
        .unwrap();
        assert_eq!(buf, b"a|b|c");
    }
}
