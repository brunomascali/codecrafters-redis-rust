use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take},
    character::complete::{crlf, not_line_ending, u32 as dec_u32},
    combinator::map,
    multi::count,
    sequence::{delimited, terminated},
};

#[derive(Debug, Clone, PartialEq)]
pub enum Resp {
    String(String),
    Array(Vec<String>),
}

pub fn parse(input: &str) -> IResult<&str, Resp> {
    alt((
        map(parse_string, Resp::String),
        map(parse_array, Resp::Array),
    ))
    .parse(input)
}

pub fn parse_string(input: &str) -> IResult<&str, String> {
    alt((parse_simple_string, parse_bulk_string)).parse(input)
}

// `+<text>\r\n`
fn parse_simple_string(input: &str) -> IResult<&str, String> {
    map(delimited(tag("+"), not_line_ending, crlf), String::from).parse(input)
}

// `$<len>\r\n<data>\r\n`
fn parse_bulk_string(input: &str) -> IResult<&str, String> {
    let (input, len) = delimited(tag("$"), dec_u32, crlf).parse(input)?;
    map(terminated(take(len), crlf), String::from).parse(input)
}

// `*<n>\r\n` followed by n strings
pub fn parse_array(input: &str) -> IResult<&str, Vec<String>> {
    println!("input: {}", input);
    let (input, n) = delimited(tag("*"), dec_u32, crlf).parse(input)?;
    count(parse_string, n as usize).parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_string() {
        assert_eq!(parse("+PING\r\n"), Ok(("", Resp::String("PING".into()))));
    }

    #[test]
    fn bulk_string() {
        assert_eq!(
            parse("$5\r\nhello\r\n"),
            Ok(("", Resp::String("hello".into())))
        );
    }

    #[test]
    fn array_of_bulk_strings() {
        assert_eq!(
            parse("*2\r\n$4\r\nECHO\r\n$3\r\nhey\r\n"),
            Ok(("", Resp::Array(vec!["ECHO".into(), "hey".into()])))
        );
    }

    #[test]
    fn leaves_rest_unconsumed() {
        assert_eq!(
            parse("*1\r\n$4\r\nPING\r\n+extra"),
            Ok(("+extra", Resp::Array(vec!["PING".into()])))
        );
    }
}
