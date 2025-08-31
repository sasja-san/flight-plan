#![allow(unused_imports)]
#![allow(unused_mut)]
#![allow(unused_imports)]
#![allow(unused_mut)]
#![allow(unused_variables)]
#![allow(dead_code)]
#![allow(non_upper_case_globals)]
#![allow(deprecated)]
#![allow(unused_parens)]
#![allow(clippy::len_zero)]
#![allow(clippy::from_str_radix_10)]

use std::result;

use encoding_rs::SHIFT_JIS;
use nom;
use nom::{
  IResult,
  Parser,
  bytes::complete::{tag, take_while_m_n},
  character::char,
  combinator::map_res
};

// const DECODE_JIS: bool = false;



pub fn p_jizz(i: &[u8]) -> IResult<&[u8], String> {
    let cc = ",".as_bytes()[0]; // comma char
    let (rem, jizz) = nom::bytes::complete::take_till( |c| {c == cc })(i)?;
    let utf8_string = SHIFT_JIS.decode(jizz).0.to_string();
    Ok( (rem, utf8_string) )
}

fn is_digit(b: u8) -> bool {
    // 48: ascii '0'
    // 57: ascii '9'
    48 <= b && b <= 57
}

pub fn p_u32(i: &[u8]) -> IResult<&[u8], u32> {
    let (i, bs) = nom::bytes::take_while1( is_digit ).parse(i)?;
    let cs      = String::from_utf8_lossy(bs);
    let n       = u32::from_str_radix(&cs, 10).unwrap();
    Ok( (i, n) )
}

pub fn p_comma(i: &[u8]) -> IResult<&[u8], &[u8]> {
    let p = nom::bytes::complete::tag(",");
    p(i)
}

pub fn p_time(i: &[u8]) -> IResult<&[u8], String> {
    fn p_at(i: &[u8]) -> IResult<&[u8], &[u8]> {
        nom::bytes::complete::tag("@")(i)
    }
    fn p_colon(i: &[u8]) -> IResult<&[u8], &[u8]> {
        nom::bytes::complete::tag(":")(i)
    }
    fn p_digs(m: usize, n: usize, i: &[u8]) -> IResult<&[u8], &[u8]> {
        take_while_m_n(m,n, |b: u8| { 48 <= b && b <= 57 })(i)
    }
    fn p_dashes(i: &[u8]) -> IResult<&[u8], &[u8]> {
        nom::bytes::complete::tag("--")(i)
    }

    // "@19:44" "@0:00" "@7:15"
    fn p_num_time(i: &[u8]) -> IResult<&[u8], (&[u8],&[u8],&[u8],&[u8])> {
        let ps = (
            p_at,
            // (x,y) --> (x, f(y))
            |s| { p_digs(1,2,s) },
            p_colon,
            |s| { p_digs(2,2,s) }
        );
        nom::sequence::tuple( ps ).parse(i)
    }

    // "@--:--" 
    fn p_dash_time(i: &[u8]) -> IResult<&[u8], (&[u8],&[u8],&[u8],&[u8])> {
        let ps = ( p_at, p_dashes, p_colon, p_dashes );
        nom::sequence::tuple( ps ).parse(i)
    }

    let mut p_time = nom::branch::alt( (p_num_time, p_dash_time) );

    let (rem, (at, h, col, m) ) =  p_time.parse(i)?;
    let (at, h, col, m) = (String::from_utf8_lossy( at).to_string(),
                           String::from_utf8_lossy(  h).to_string(),
                           String::from_utf8_lossy(col).to_string(),
                           String::from_utf8_lossy(  m).to_string());

    let ret = format!("{at}{h}{col}{m}").to_string();
    Ok( (rem, ret) )
}




// stupid code, but it's for serde properties
pub fn is_true (pb: &bool) -> bool {  *pb }
pub fn is_false(pb: &bool) -> bool { !*pb }


use serde::{Serialize, Deserialize};
#[derive(
    Clone, Debug,
    PartialOrd, Ord, 
    PartialEq, Eq,
    Serialize, Deserialize)]
pub struct ScenarioLine
{
    pub entry_time      : String,  // @9:44
    pub departure_time  : String,  // @10:29
    pub unk1_time       : String,  // @0:00
    pub unk2_num        : u32,     // 65536 <-- u16 only reaches 65535
    pub unk3_num        : u32,     // 0
    pub airline_name_jp : String,  // ICﾎﾛﾝ航空
    pub airline_name_en : String,  // Holon Air
    pub airline_icao    : String,  // ICH
    pub flight_1_site   : String,  // Okinawa
    pub flight_1_num    : String,  // 1476
    pub flight_2_site   : String,  // Okinawa
    pub flight_2_num    : String,  // 1477
    pub unk4_num        : u32,     // 17563648
    pub unk5_num        : u32,     // 23596423
    pub unk6_num        : u32,     // 23351346
    pub unk7_num        : u32,     // 0
}

// X   = ['b','c','d']
// i   = &X[0..2] == &['b','c','d']
// rem = &X[1..2] == &['c','d']

pub fn p_scenario_line(i: &[u8]) -> IResult<&[u8], ScenarioLine>
{
    fn fix_vec<T>((bs,v): (&[u8], T)) -> (Vec<u8>, T) {
        let vec = bs.to_vec();
        (vec, v)
    }

    let (i, entry_time     ): (&[u8], String) = p_time.parse(i)?;
    let (i, departure_time ): (&[u8], String) = nom::sequence::preceded(p_comma,p_time).parse(i)?;
    let (i, unk1_time      ): (&[u8], String) = nom::sequence::preceded(p_comma,p_time).parse(i)?;
    let (i, unk2_num       ): (&[u8], u32   ) = nom::sequence::preceded(p_comma,p_u32).parse(i)?;
    let (i, unk3_num       ): (&[u8], u32   ) = nom::sequence::preceded(p_comma,p_u32).parse(i)?;
    let (i, airline_name_jp): (&[u8], String) = nom::sequence::preceded(p_comma,p_jizz).parse(i)?;
    let (i, airline_name_en): (&[u8], String) = nom::sequence::preceded(p_comma,p_jizz).parse(i)?;
    let (i, airline_icao   ): (&[u8], String) = nom::sequence::preceded(p_comma,p_jizz).parse(i)?;
    let (i, flight_1_site  ): (&[u8], String) = nom::sequence::preceded(p_comma,p_jizz).parse(i)?;
    let (i, flight_1_num   ): (&[u8], String) = nom::sequence::preceded(p_comma,p_jizz).parse(i)?;
    let (i, flight_2_site  ): (&[u8], String) = nom::sequence::preceded(p_comma,p_jizz).parse(i)?;
    let (i, flight_2_num   ): (&[u8], String) = nom::sequence::preceded(p_comma,p_jizz).parse(i)?;
    let (i, unk4_num       ): (&[u8], u32   ) = nom::sequence::preceded(p_comma,p_u32).parse(i)?;
    let (i, unk5_num       ): (&[u8], u32   ) = nom::sequence::preceded(p_comma,p_u32).parse(i)?;
    let (i, unk6_num       ): (&[u8], u32   ) = nom::sequence::preceded(p_comma,p_u32).parse(i)?;
    let (i, unk7_num       ): (&[u8], u32   ) = nom::sequence::preceded(p_comma,p_u32).parse(i)?;


    let s_line: ScenarioLine = ScenarioLine { 
        entry_time,     departure_time, unk1_time,
        unk2_num,       unk3_num,   
        airline_name_jp, airline_name_en,
        airline_icao,
        flight_1_site, flight_1_num,   
        flight_2_site, flight_2_num,   
        unk4_num,   unk5_num,   unk6_num,   unk7_num,   
    };

    Ok( (i, s_line) )
}

/*
pub fn parse_line_alternate(i: &str) -> nom::IResult<&str, Mount> {
	let (i, device) = nom::combinator::map_parser(not_whitespace, transform_escaped)(i)?; // device
	let (i, _) = nom::character::complete::space1(i)?;
	let (i, mount_point) = nom::combinator::map_parser(not_whitespace, transform_escaped)(i)?; // mount_point
	let (i, _) = nom::character::complete::space1(i)?;
	let (i, file_system_type) = not_whitespace(i)?; // file_system_type
	let (i, _) = nom::character::complete::space1(i)?;
	let (i, options) = mount_opts(i)?; // options
	let (i, _) = nom::combinator::all_consuming(nom::sequence::tuple((
		nom::character::complete::space1,
		nom::character::complete::char('0'),
		nom::character::complete::space1,
		nom::character::complete::char('0'),
		nom::character::complete::space0)))(i)?;
        let v = Mount {
		device: device,
		mount_point: mount_point,
		file_system_type: file_system_type.to_string(),
		options:options
	};
	Ok((i, v))
}

*/
