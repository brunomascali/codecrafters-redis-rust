use std::{
    array,
    cmp::min,
    io::{self, Write},
    time::{Duration, Instant},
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

use crate::{
    engine::{Engine, Value},
    request::Request::*,
    resp::Resp,
};

const WRONGTYPE: &[u8] = b"-WRONGTYPE Operation against a key holding the wrong kind of value\r\n";

#[derive(Debug, Clone)]
pub enum Request {
    Ping,
    Echo(String),
    Set(String, String),
    SetExpiry(String, String, Instant),
    Get(String),
    RPush(String, Vec<String>),
}

impl Request {
    pub fn from_resp(resp: &Resp) -> Option<Self> {
        match resp {
            Resp::String(s) if s.eq_ignore_ascii_case("ping") => Some(Self::Ping),
            Resp::Array(parts) => match &parts.as_slice()[0..min(parts.len(), 5)] {
                [cmd] if cmd.eq_ignore_ascii_case("ping") => Some(Self::Ping),
                [cmd, arg] if cmd.eq_ignore_ascii_case("echo") => Some(Self::Echo(arg.clone())),
                [cmd, a, b] if cmd.eq_ignore_ascii_case("set") => {
                    Some(Self::Set(a.clone(), b.clone()))
                }
                [cmd, a, b, c, d]
                    if cmd.eq_ignore_ascii_case("set") && c.eq_ignore_ascii_case("ex") =>
                {
                    let seconds = u64::from_str_radix(&d, 10).unwrap();
                    let expiration = Instant::now() + Duration::from_secs(seconds);
                    Some(Self::SetExpiry(a.clone(), b.clone(), expiration))
                }
                [cmd, a, b, c, d]
                    if cmd.eq_ignore_ascii_case("set") && c.eq_ignore_ascii_case("px") =>
                {
                    let millis = u64::from_str_radix(&d, 10).unwrap();
                    let expiration = Instant::now() + Duration::from_millis(millis);
                    Some(Self::SetExpiry(a.clone(), b.clone(), expiration))
                }
                [cmd, a] if cmd.eq_ignore_ascii_case("get") => Some(Self::Get(a.clone())),
                [cmd, a] if cmd.eq_ignore_ascii_case("rpush") => {
                    let values = parts.as_slice()[2..].to_vec();
                    Some(Self::RPush(a.clone(), values))
                }
                _ => None,
            },
            _ => None,
        }
    }
}

pub trait Encode {
    fn encode<W: Write>(&self, w: &mut W, engine: &Engine) -> io::Result<usize>;
}

impl Encode for Request {
    fn encode<W: Write>(&self, w: &mut W, engine: &Engine) -> io::Result<usize> {
        match self {
            Request::Ping => w.write(b"+PONG\r\n"),
            Echo(args) => w.write(format!("${}\r\n{}\r\n", args.len(), args).as_bytes()),
            Set(_, _) => w.write(b"+OK\r\n"),
            SetExpiry(_, _, _) => w.write(b"+OK\r\n"),
            Get(key) => match engine.get(key) {
                Some(Value::String(s)) => w.write(format!("${}\r\n{}\r\n", s.len(), s).as_bytes()),
                Some(Value::List(_)) => w.write(WRONGTYPE),
                None => w.write(b"$-1\r\n"),
            },
            RPush(key, _) => match engine.get(key) {
                Some(Value::List(list)) => {
                    println!("kkkkkkkkkk");
                    return w.write(format!(":{}\r\n", list.len()).as_bytes());
                }
                _ => w.write(WRONGTYPE),
            },
        }
    }
}
