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
    LPush(String, Vec<String>),
    LRange(String, isize, isize),
    LLen(String),
    LPop(String, Option<usize>),
}

impl Request {
    pub fn from_resp(resp: &Resp) -> Option<Self> {
        match resp {
            Resp::BulkString(s) if s.eq_ignore_ascii_case("ping") => Some(Self::Ping),
            Resp::Array(items) => {
                let parts: Vec<String> = items
                    .iter()
                    .map(|r| r.as_str().map(String::from))
                    .collect::<Option<_>>()?;
                Self::from_parts(&parts)
            }
            _ => None,
        }
    }

    fn from_parts(parts: &[String]) -> Option<Self> {
        match parts {
            [cmd] if cmd.eq_ignore_ascii_case("ping") => Some(Self::Ping),
            [cmd, arg] if cmd.eq_ignore_ascii_case("echo") => Some(Self::Echo(arg.clone())),
            [cmd, a, b] if cmd.eq_ignore_ascii_case("set") => Some(Self::Set(a.clone(), b.clone())),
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
            [cmd, a, values @ ..] if cmd.eq_ignore_ascii_case("rpush") => {
                Some(Self::RPush(a.clone(), values.to_vec()))
            }
            [cmd, a, values @ ..] if cmd.eq_ignore_ascii_case("lpush") => {
                Some(Self::LPush(a.clone(), values.to_vec()))
            }
            [cmd, a, b, c] if cmd.eq_ignore_ascii_case("lrange") => {
                let b = isize::from_str_radix(&b, 10).unwrap();
                let c = isize::from_str_radix(&c, 10).unwrap();
                Some(Self::LRange(a.clone(), b, c))
            }
            [cmd, a] if cmd.eq_ignore_ascii_case("llen") => Some(Self::LLen(a.clone())),
            [cmd, a] if cmd.eq_ignore_ascii_case("lpop") => Some(Self::LPop(a.clone(), None)),
            [cmd, a, b] if cmd.eq_ignore_ascii_case("lpop") => {
                let n = usize::from_str_radix(&b, 10).unwrap();
                Some(Self::LPop(a.clone(), Some(n)))
            }
            _ => None,
        }
    }
}

pub trait Encode {
    fn encode<W: Write>(&self, w: &mut W, engine: &mut Engine) -> io::Result<usize>;
}

impl Encode for Request {
    fn encode<W: Write>(&self, w: &mut W, engine: &mut Engine) -> io::Result<usize> {
        match self {
            Ping => w.write(b"+PONG\r\n"),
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
                    return w.write(format!(":{}\r\n", list.len()).as_bytes());
                }
                _ => w.write(WRONGTYPE),
            },
            LPush(key, _) => match engine.get(key) {
                Some(Value::List(list)) => {
                    return w.write(format!(":{}\r\n", list.len()).as_bytes());
                }
                _ => w.write(WRONGTYPE),
            },
            LRange(key, b, c) => {
                let items = engine
                    .lrange(key.clone(), *b, *c)
                    .into_iter()
                    .filter_map(|v| match v {
                        Value::String(s) => Some(Resp::BulkString(s)),
                        Value::List(_) => None,
                    })
                    .collect();
                Resp::Array(items).encode(w)?;
                Ok(0)
            }
            LLen(key) => match engine.get(key) {
                Some(Value::List(l)) => w.write(format!(":{}\r\n", l.len()).as_bytes()),
                _ => w.write(b":0\r\n"),
            },
            LPop(key, n) => match n {
                Some(n) => {
                    let mut v = Vec::with_capacity(*n);

                    for _ in 0..*n {
                        if let Some(s) = engine.lpop(key) {
                            v.push(s);
                        } else {
                            break;
                        }
                    }
                    let mut bytes = w.write(format!("*{}\r\n", v.len()).as_bytes())?;
                    for a in v {
                        bytes += w.write(format!("${}\r\n{}\r\n", a.len(), a).as_bytes())?;
                    }
                    Ok(bytes)
                }
                None => match engine.lpop(key) {
                    Some(s) => w.write(format!("${}\r\n{}\r\n", s.len(), s).as_bytes()),
                    None => todo!(),
                },
            },
        }
    }
}
