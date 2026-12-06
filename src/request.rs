use std::{
    array,
    io::{self, Write},
};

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

pub trait Encode {
    fn encode<W: Write>(&self, w: &mut W) -> io::Result<usize>;
}

impl Encode for Request {
    fn encode<W: Write>(&self, w: &mut W) -> io::Result<usize> {
        match self {
            Request::Ping => w.write(b"+PONG\r\n"),
            Echo(args) => w.write(format!("${}\r\n{}\r\n", args.len(), args).as_bytes()),
        }
    }
}
