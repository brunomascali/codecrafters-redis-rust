use std::array;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::{complete::tag, take_until},
    character::{
        complete::u32 as dec_u32,
        streaming::{alphanumeric1, crlf, digit1},
    },
    combinator::{map, value},
    multi::count,
    number,
    sequence::{delimited, preceded, terminated},
};

use crate::{request::Request::Echo, resp::Resp};

#[derive(Debug, Clone)]
pub enum Request {
    Ping,
    Echo(String),
}

impl Request {
    pub fn from_resp(resp: &Resp) -> Option<Self> {
        match resp {
            Resp::String(s) if s.eq_ignore_ascii_case("ping") => Some(Self::Ping),
            Resp::Array(parts) => match parts.as_slice() {
                [cmd] if cmd.eq_ignore_ascii_case("ping") => Some(Self::Ping),
                [cmd, arg] if cmd.eq_ignore_ascii_case("echo") => Some(Self::Echo(arg.clone())),
                _ => None,
            },
            _ => None,
        }
    }
}
