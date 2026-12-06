use std::io::{self, Write};

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take},
    character::complete::{crlf, i64 as dec_i64, not_line_ending, u32 as dec_u32},
    combinator::{map, value},
    multi::count,
    sequence::{delimited, terminated},
};

/// One RESP value. Arrays can hold any RESP value, including other arrays.
#[derive(Debug, Clone, PartialEq)]
pub enum Resp {
    /// `+OK\r\n`
    SimpleString(String),
    /// `-ERR message\r\n`
    Error(String),
    /// `:42\r\n`
    Integer(i64),
    /// `$5\r\nhello\r\n`
    BulkString(String),
    /// `$-1\r\n`
    NullBulkString,
    /// `*2\r\n...`
    Array(Vec<Resp>),
}

impl Resp {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Resp::SimpleString(s) | Resp::BulkString(s) => Some(s),
            _ => None,
        }
    }

    pub fn encode<W: Write>(&self, w: &mut W) -> io::Result<()> {
        match self {
            Resp::SimpleString(s) => write!(w, "+{s}\r\n"),
            Resp::Error(e) => write!(w, "-{e}\r\n"),
            Resp::Integer(n) => write!(w, ":{n}\r\n"),
            Resp::BulkString(s) => write!(w, "${}\r\n{s}\r\n", s.len()),
            Resp::NullBulkString => w.write_all(b"$-1\r\n"),
            Resp::Array(items) => {
                write!(w, "*{}\r\n", items.len())?;
                for item in items {
                    item.encode(w)?;
                }
                Ok(())
            }
        }
    }
}

pub fn parse(input: &str) -> IResult<&str, Resp> {
    alt((
        parse_simple_string,
        parse_error,
        parse_integer,
        parse_null_bulk_string,
        parse_bulk_string,
        parse_array,
    ))
    .parse(input)
}

// `+<text>\r\n`
fn parse_simple_string(input: &str) -> IResult<&str, Resp> {
    map(delimited(tag("+"), not_line_ending, crlf), |s: &str| {
        Resp::SimpleString(s.to_string())
    })
    .parse(input)
}

// `-<text>\r\n`
fn parse_error(input: &str) -> IResult<&str, Resp> {
    map(delimited(tag("-"), not_line_ending, crlf), |s: &str| {
        Resp::Error(s.to_string())
    })
    .parse(input)
}

// `:<n>\r\n`
fn parse_integer(input: &str) -> IResult<&str, Resp> {
    map(delimited(tag(":"), dec_i64, crlf), Resp::Integer).parse(input)
}

// `$-1\r\n` (must be tried before parse_bulk_string)
fn parse_null_bulk_string(input: &str) -> IResult<&str, Resp> {
    value(Resp::NullBulkString, tag("$-1\r\n")).parse(input)
}

// `$<len>\r\n<data>\r\n`
fn parse_bulk_string(input: &str) -> IResult<&str, Resp> {
    let (input, len) = delimited(tag("$"), dec_u32, crlf).parse(input)?;
    map(terminated(take(len), crlf), |s: &str| {
        Resp::BulkString(s.to_string())
    })
    .parse(input)
}

// `*<n>\r\n` followed by n RESP values
fn parse_array(input: &str) -> IResult<&str, Resp> {
    let (input, n) = delimited(tag("*"), dec_u32, crlf).parse(input)?;
    map(count(parse, n as usize), Resp::Array).parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bulk(s: &str) -> Resp {
        Resp::BulkString(s.into())
    }

    fn encoded(r: &Resp) -> String {
        let mut out = Vec::new();
        r.encode(&mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn parses_every_type() {
        assert_eq!(parse("+OK\r\n"), Ok(("", Resp::SimpleString("OK".into()))));
        assert_eq!(
            parse("-ERR bad\r\n"),
            Ok(("", Resp::Error("ERR bad".into())))
        );
        assert_eq!(parse(":-7\r\n"), Ok(("", Resp::Integer(-7))));
        assert_eq!(parse("$5\r\nhello\r\n"), Ok(("", bulk("hello"))));
        assert_eq!(parse("$-1\r\n"), Ok(("", Resp::NullBulkString)));
    }

    #[test]
    fn parses_command_array() {
        assert_eq!(
            parse("*2\r\n$4\r\nECHO\r\n$3\r\nhey\r\n"),
            Ok(("", Resp::Array(vec![bulk("ECHO"), bulk("hey")])))
        );
    }

    #[test]
    fn parses_nested_array() {
        assert_eq!(
            parse("*2\r\n:1\r\n*1\r\n+x\r\n"),
            Ok((
                "",
                Resp::Array(vec![
                    Resp::Integer(1),
                    Resp::Array(vec![Resp::SimpleString("x".into())]),
                ])
            ))
        );
    }

    #[test]
    fn encode_round_trips() {
        let values = [
            Resp::SimpleString("PONG".into()),
            Resp::Error("ERR oops".into()),
            Resp::Integer(3),
            bulk("hey"),
            Resp::NullBulkString,
            Resp::Array(vec![bulk("a"), Resp::Integer(2), Resp::Array(vec![])]),
        ];
        for v in values {
            assert_eq!(parse(&encoded(&v)), Ok(("", v)));
        }
    }

    #[test]
    fn encodes_wire_format() {
        assert_eq!(encoded(&Resp::NullBulkString), "$-1\r\n");
        assert_eq!(
            encoded(&Resp::Array(vec![bulk("a"), bulk("bc")])),
            "*2\r\n$1\r\na\r\n$2\r\nbc\r\n"
        );
    }
}
